#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod windows_ui;

#[cfg(windows)]
fn main() {
    windows_ui::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The native chat prototype currently targets Windows.");
}
