//! Purpose: Compose background sessions with explicit system or isolated host capabilities.
use crate::{
    automation::options::Profile,
    models::{App, Panel, TerminalMode},
};
use std::{io, path::Path};

mod clipboard;

pub(crate) fn app(root: &Path, profile: Profile) -> io::Result<App> {
    let panel = Panel::new(root.to_owned())?;
    let mut app = App::with_panels(panel.clone(), panel);
    if profile == Profile::System {
        system_hosts(&mut app);
    }
    app.clipboard
        .install(Box::new(clipboard::SessionClipboard::for_profile(profile)));
    app.live.terminal_mode = TerminalMode::Headless;
    Ok(app)
}

fn system_hosts(app: &mut App) {
    super::load_persisted(app);
    crate::ops::menu::settings::load_default(app);
    app.live = super::live_input(&crate::recording::Input::Live(None));
    install_task_host(app, crate::process_table::system_host());
    crate::ops::network_drives::start();
}

pub(super) fn install_live(app: &mut App) {
    let setting = std::env::var("FFM_IMAGE_PROTOCOL").unwrap_or_default();
    crate::ui::image::set_mode(crate::image_render::Mode::from_setting(&setting));
    crate::ops::network_drives::start();
    crate::complete::execs::warm();
    crate::ops::holiday::init_live(app);
}

pub(super) fn install_task_host(
    app: &mut App,
    host: Option<std::sync::Arc<dyn crate::models::ProcessHost>>,
) {
    if let Some(host) = host {
        app.task_host.install(host);
    }
}

pub(crate) fn finish(app: &mut App, profile: Profile) {
    if profile == Profile::System {
        app.record_folder_visits();
        crate::ops::panel_session::flush(app);
        super::at_exit::persist_at_exit(app);
    }
    if app.clipboard.is_armed() {
        app.clipboard.disarm();
        if let Some(backend) = app.clipboard.backend_mut() {
            drop(crate::clipboard::clear(backend));
        }
    }
}

#[cfg(all(test, feature = "keepass"))]
mod tests;

#[cfg(test)]
mod tests_system;
