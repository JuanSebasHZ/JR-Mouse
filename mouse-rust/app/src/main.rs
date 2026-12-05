//! JR Mouse — modern replacement for the JR CTMGJR-017 RGB mouse software.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod app_icon;
mod connection;
mod i18n;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod tray;
mod ui;

use app::JrMouseApp;
use eframe::egui;

#[derive(Debug, PartialEq, Eq)]
enum LaunchMode {
    TrayOnly,
    OpenEditor,
    Editor,
}

fn launch_mode(arg: Option<&str>) -> LaunchMode {
    match arg {
        Some("--startup") => LaunchMode::TrayOnly,
        Some("--editor") => LaunchMode::Editor,
        _ => LaunchMode::OpenEditor,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = launch_mode(std::env::args().nth(1).as_deref());
    #[cfg(windows)]
    if !(cfg!(debug_assertions) && std::env::var_os("JRMOUSE_REVIEW_PAGE").is_some()) {
        return match mode {
            LaunchMode::Editor => {
                if let Some(_guard) = tray::editor_guard()? {
                    run_editor()?;
                }
                Ok(())
            }
            mode => {
                tray::run(mode == LaunchMode::OpenEditor)?;
                Ok(())
            }
        };
    }
    #[cfg(not(windows))]
    let _ = mode;
    Ok(run_editor()?)
}

fn run_editor() -> eframe::Result<()> {
    let size = review_size().unwrap_or([960.0, 800.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([760.0, 600.0])
            .with_icon(egui::IconData {
                rgba: app_icon::rgba().to_vec(),
                width: app_icon::SIDE as u32,
                height: app_icon::SIDE as u32,
            })
            .with_title("JR Mouse"),
        ..Default::default()
    };
    eframe::run_native(
        "JR Mouse",
        options,
        Box::new(|cc| Ok(Box::new(JrMouseApp::new(cc)))),
    )
}

fn review_size() -> Option<[f32; 2]> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let value = std::env::var("JRMOUSE_REVIEW_SIZE").ok()?;
    let (width, height) = value.split_once('x')?;
    Some([width.parse().ok()?, height.parse().ok()?])
}

#[cfg(test)]
mod tests {
    #[test]
    fn sign_in_launch_does_not_request_the_editor() {
        assert_eq!(
            super::launch_mode(Some("--startup")),
            super::LaunchMode::TrayOnly
        );
        assert_eq!(super::launch_mode(None), super::LaunchMode::OpenEditor);
    }
}
