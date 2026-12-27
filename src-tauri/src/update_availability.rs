/// The checked-in release configuration must contain both a key and an endpoint.
pub(crate) fn updates_configured() -> bool {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).expect("valid Tauri config");
    let updater = &config["plugins"]["updater"];
    updater["pubkey"].as_str().is_some_and(|key| !key.trim().is_empty())
        && updater["endpoints"].as_array().is_some_and(|endpoints| {
            endpoints.iter().any(|endpoint| {
                endpoint.as_str().is_some_and(|url| !url.trim().is_empty())
            })
        })
}
