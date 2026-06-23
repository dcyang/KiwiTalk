pub mod channel;
pub mod channel_list;
mod conn;
mod constants;
mod event;
mod handler;

use handler::handle_event;
use parking_lot::RwLock;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

use anyhow::{anyhow, Context};
use headless_talk::{
    init::{config::ClientEnv, Credential, TalkInitializer},
    ClientStatus, HeadlessTalk,
};
use talk_loco_client::futures_loco_protocol::LocoClient;
use tokio::sync::mpsc;

use kiwi_talk_system::get_system_info;

use conn::checkin;
use constants::{TALK_APP_VERSION, TALK_MCCMNC, TALK_NET_TYPE, TALK_OS};

use self::{conn::create_secure_stream, event::ClientEvent};

/// Manage the [`Client`] state used by the client commands.
///
/// The commands are registered on the application's main `invoke_handler`
/// (see `kiwi-talk-app`); this only sets up shared state.
pub fn setup<R: Runtime>(app: &AppHandle<R>) {
    app.manage::<Client>(Client::new());
}

type ClientState<'a> = tauri::State<'a, Client>;

#[derive(Clone, Deserialize, Copy)]
pub enum Status {
    Unlocked,
    Locked,
}

impl From<Status> for ClientStatus {
    fn from(val: Status) -> Self {
        match val {
            Status::Unlocked => ClientStatus::Unlocked,
            Status::Locked => ClientStatus::Locked,
        }
    }
}

pub use commands::{create, created, destroy, next_event};

/// Commands live in a child module because `#[tauri::command]` re-exports its
/// generated helper macro into the parent module; defining a `pub` command in
/// the crate root would collide with that re-export.
mod commands {
    use std::task::Poll;

    use anyhow::{anyhow, Context};
    use futures::future::poll_fn;
    use headless_talk::init::Credential;
    use tauri::AppHandle;

    use kiwi_talk_api::auth::CredentialState;
    use kiwi_talk_result::TauriResult;
    use kiwi_talk_system::get_system_info;

    use super::{event::ClientEvent, ClientState, Status};

    #[tauri::command]
    pub fn created(state: ClientState<'_>) -> bool {
        state.created()
    }

    #[tauri::command(async)]
    pub async fn create(
        app: AppHandle,
        status: Status,
        cred: CredentialState<'_>,
        state: ClientState<'_>,
    ) -> TauriResult<i32> {
        let Some((user_id, access_token)) = cred
            .read()
            .as_ref()
            .map(|cred| (cred.user_id, cred.access_token.clone()))
        else {
            return Err(anyhow!("not logon").into());
        };

        state
            .create(
                app,
                status.into(),
                Credential {
                    access_token: &access_token,
                    device_uuid: &get_system_info().device.device_uuid,
                },
                user_id as _,
            )
            .await
            .context("cannot create client")?;

        Ok(0)
    }

    #[tauri::command]
    pub fn destroy(state: ClientState<'_>) -> TauriResult<()> {
        state.destroy()?;

        Ok(())
    }

    #[tauri::command(async)]
    pub async fn next_event(client: ClientState<'_>) -> TauriResult<Option<ClientEvent>> {
        Ok(poll_fn(|cx| {
            if let Ok(poll) = client.with_mut(|inner| inner.event_rx.poll_recv(cx)) {
                poll
            } else {
                Poll::Pending
            }
        })
        .await
        .transpose()?)
    }
}

#[derive(Debug)]
struct Inner {
    talk: Arc<HeadlessTalk>,
    event_rx: mpsc::Receiver<anyhow::Result<ClientEvent>>,
}

#[derive(Debug)]
pub struct Client(RwLock<Option<Inner>>);

impl Client {
    const fn new() -> Self {
        Self(RwLock::new(None))
    }

    async fn create(
        &self,
        app: AppHandle,
        status: ClientStatus,
        credential: Credential<'_>,
        user_id: i64,
    ) -> anyhow::Result<()> {
        let info = get_system_info();

        let user_dir = info.data_dir.join("userdata").join({
            let mut digest = Sha256::new();

            digest.update("user_");
            digest.update(format!("{user_id}"));

            hex::encode(digest.finalize())
        });

        tokio::fs::create_dir_all(&user_dir)
            .await
            .context("cannot create user directory")?;

        let checkin = checkin(user_id).await?;

        let client = LocoClient::new(
            create_secure_stream((checkin.host.as_str(), checkin.port as u16))
                .await
                .context("failed to create secure stream")?,
        );

        let initializer = TalkInitializer::new(
            client,
            ClientEnv {
                os: TALK_OS,
                net_type: TALK_NET_TYPE,
                app_version: TALK_APP_VERSION,
                mccmnc: TALK_MCCMNC,
                language: info.device.language(),
            },
            user_dir.join("client.db").to_string_lossy(),
        )
        .await
        .context("failed to login")?;

        let (event_tx, event_rx) = mpsc::channel(100);

        let talk = initializer
            .login(credential, status, move |res| {
                let event_tx = event_tx.clone();
                let app = app.clone();

                async move {
                    match res {
                        Ok(event) => {
                            if let Err(err) = handle_event(&app, event, event_tx.clone()).await {
                                let _ = event_tx.send(Err(err)).await;
                            }
                        }

                        Err(err) => {
                            let _ = event_tx.send(Err(err.into())).await;
                        }
                    }
                }
            })
            .await
            .context("failed to initialize client")?;

        *self.0.write() = Some(Inner {
            talk: Arc::new(talk),
            event_rx,
        });

        Ok(())
    }

    fn created(&self) -> bool {
        self.0.read().is_some()
    }

    fn with<T>(&self, f: impl FnOnce(&Inner) -> T) -> anyhow::Result<T> {
        Ok(f(self
            .0
            .read()
            .as_ref()
            .ok_or_else(|| anyhow!("client is not created"))?))
    }

    fn with_mut<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> anyhow::Result<T> {
        Ok(f(self
            .0
            .write()
            .as_mut()
            .ok_or_else(|| anyhow!("client is not created"))?))
    }

    fn talk(&self) -> anyhow::Result<Arc<HeadlessTalk>> {
        self.with(|inner| inner.talk.clone())
    }

    fn destroy(&self) -> anyhow::Result<()> {
        self.0
            .write()
            .take()
            .ok_or_else(|| anyhow!("client is not created"))?;

        Ok(())
    }
}
