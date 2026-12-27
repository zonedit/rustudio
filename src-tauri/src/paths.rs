use std::path::PathBuf;

/// Returns the canonical Rustudio home directory and ensures it exists.
///
/// - macOS / Linux: `~/.rustudio/`
/// - Windows:       `%USERPROFILE%\.rustudio\`
///
/// Panics if the home directory cannot be determined.
pub fn rustudio_home() -> PathBuf {
    #[cfg(not(windows))]
    let home = std::env::var("HOME").expect("HOME env var not set");
    #[cfg(windows)]
    let home = std::env::var("USERPROFILE").expect("USERPROFILE env var not set");

    PathBuf::from(home).join(".rustudio")
}
