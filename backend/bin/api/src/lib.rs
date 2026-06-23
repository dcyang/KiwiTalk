pub mod auth;
pub mod constants;
pub mod friend;
pub mod profile;

use std::ops::Deref;

use reqwest::Url;
use serde::Serialize;
use talk_api_internal::{
    client::{ApiClient, TalkHttpClient},
    config::Config,
    credential::Credential,
    ApiError, ApiResult, RequestResult,
};
use tauri::{AppHandle, Manager, Runtime, State};

use crate::constants::{TALK_AGENT, TALK_VERSION};
use kiwi_talk_system::{get_system_info, SystemInfo};

#[derive(Debug, Clone)]
#[repr(transparent)]
pub struct Client(reqwest::Client);

impl Deref for Client {
    type Target = reqwest::Client;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

type ClientState<'a> = State<'a, Client>;

/// Manage the state required by the `api` commands.
///
/// The commands themselves are registered on the application's main
/// `invoke_handler` (see `kiwi-talk-app`), so this only sets up shared state.
pub fn setup<R: Runtime>(app: &AppHandle<R>) {
    app.manage(Client(reqwest::Client::new()));
    auth::init(app);
}

fn create_api_client<'a>(client: &Client, access_token: &'a str) -> ApiClient<'a> {
    ApiClient::new(
        Credential {
            device_uuid: &get_system_info().device.device_uuid,
            access_token,
        },
        create_http_client(client),
    )
}

fn create_http_client(client: &Client) -> TalkHttpClient<'static> {
    TalkHttpClient::new(
        create_config(get_system_info()),
        Url::parse("https://katalk.kakao.com").unwrap(),
        client.0.clone(),
    )
}

fn create_config(info: &SystemInfo) -> Config<'_> {
    Config {
        language: info.device.language(),
        version: TALK_VERSION,
        agent: TALK_AGENT,
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "content")]
pub enum Response<T> {
    Success(T),
    Failure(i32),
}

fn result_to_response<T>(result: ApiResult<T>) -> RequestResult<Response<T>> {
    match result {
        Ok(res) => Ok(Response::Success(res)),
        Err(ApiError::Status(status)) => Ok(Response::Failure(status)),
        Err(ApiError::Request(request)) => Err(request),
    }
}
