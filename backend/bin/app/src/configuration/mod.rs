pub mod global;
pub mod locale;

use std::{
    fs::File,
    io::{BufReader, BufWriter},
    ops::Deref,
    path::{Path, PathBuf},
};

use anyhow::Context;
use tauri::{AppHandle, Manager, Runtime, State};
use tokio::task::spawn_blocking;

use kiwi_talk_result::TauriResult;

use self::global::GlobalConfiguration;
use kiwi_talk_system::get_system_info;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ConfigPath(PathBuf);

impl Deref for ConfigPath {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

type ConfigPathState<'a> = State<'a, ConfigPath>;

/// Manage the [`ConfigPath`] state used by the `load`/`save` commands.
///
/// The commands are registered on the application's main `invoke_handler`
/// (see `main.rs`); this only sets up shared state.
pub(super) fn setup<R: Runtime>(app: &AppHandle<R>) {
    let config_path = ConfigPath(get_system_info().data_dir.join("configuration.json"));
    app.manage(config_path);
}

#[tauri::command]
pub(super) async fn load(path: ConfigPathState<'_>) -> TauriResult<GlobalConfiguration> {
    let path = path.to_path_buf();

    Ok(spawn_blocking(move || {
        let reader = BufReader::new(File::open(path)?);

        let configuration = serde_json::from_reader::<_, GlobalConfiguration>(reader)?;

        Ok::<GlobalConfiguration, anyhow::Error>(configuration)
    })
    .await?
    .unwrap_or_default())
}

#[tauri::command]
pub(super) async fn save(
    configuration: GlobalConfiguration,
    path: ConfigPathState<'_>,
) -> TauriResult<()> {
    let path = path.to_path_buf();

    spawn_blocking(move || {
        let writer = BufWriter::new(File::create(path)?);

        serde_json::to_writer(writer, &configuration)?;

        Ok::<(), anyhow::Error>(())
    })
    .await?
    .context("cannot write configuration")?;

    Ok(())
}
