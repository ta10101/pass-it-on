//! The app shell: starts Holochain inside this program, installs the rules on first launch, then
//! opens the window. Everything people see is in `ui/`.
use holochain::prelude::{AppBundleSource, InstallAppPayload};
use std::collections::HashMap;
use std::path::PathBuf;
use tauri::{AppHandle, Listener, Manager};
use tauri_plugin_holochain::{
    dev_network_config, init, on_ready, vec_to_locked, HolochainExt, HolochainPluginConfig,
    NetworkConfig, WindowOptions, EVENT_SETUP_FAILED,
};

const APP_ID: &str = "pass_it_on";
const HAPP: &[u8] = include_bytes!("../../workdir/pass_it_on.happ");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default().level(log::LevelFilter::Warn).build())
        .setup(|app| {
            let handle = app.handle().clone();
            app.handle().listen(EVENT_SETUP_FAILED, move |event| {
                log::error!("Holochain could not start: {}", event.payload());
                handle.exit(1);
            });
            let config = HolochainPluginConfig::new(data_dir(app.handle())?, network());
            app.handle().plugin(init(vec_to_locked(vec![]), config))?;
            on_ready(app.handle(), open);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

fn data_dir(app: &AppHandle) -> tauri::Result<PathBuf> {
    // Lets tests run several copies on one computer.
    #[cfg(all(debug_assertions, desktop))]
    if let Some(dir) = std::env::var_os("PIO_DATA_DIR") {
        return Ok(dir.into());
    }
    Ok(app.path().app_data_dir()?.join("holochain"))
}

/// Debug builds only ever talk to a local test server. Release builds use Holochain's public test
/// servers, which must be replaced with our own before real groups rely on the app.
fn network() -> NetworkConfig {
    if cfg!(debug_assertions) {
        dev_network_config(&tauri_plugin_holochain::dev_network_url!())
    } else {
        NetworkConfig::default()
    }
}

async fn open(handle: AppHandle) -> anyhow::Result<()> {
    let plugin = handle.holochain()?;

    // The app always starts one group nobody uses, because real groups are copies of it. A random
    // seed keeps it to this device, so that people who don't share a group never meet.
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed)?;
    let seed: String = seed.iter().map(|byte| format!("{byte:02x}")).collect();
    plugin
        .runtime()
        .install_app_if_missing(
            InstallAppPayload {
                source: AppBundleSource::Bytes(HAPP.to_vec().into()),
                agent_key: None,
                installed_app_id: Some(APP_ID.into()),
                network_seed: Some(seed),
                roles_settings: Some(HashMap::new()),
                ignore_genesis_failure: false,
                restore_from_dht: false,
            },
            true,
        )
        .await?;

    let options = WindowOptions { title: Some("Pass it on".into()), ..Default::default() };
    let window = plugin.main_window_builder("main", Some(APP_ID.into()), options).await?;
    #[cfg(desktop)]
    let window = window.inner_size(460.0, 820.0).min_inner_size(340.0, 480.0);
    window.build()?;
    Ok(())
}
