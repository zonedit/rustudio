pub(crate) fn repository_url() -> Option<String> {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../brand.config.json")).expect("valid brand config");
    let url = config["repositoryUrl"].as_str()?.trim_end_matches('/');
    let path = url.strip_prefix("https://github.com/")?;
    let mut parts = path.split('/');
    let valid = |part: &str| {
        !part.is_empty()
            && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if valid(parts.next()?) && valid(parts.next()?) && parts.next().is_none() {
        Some(url.to_owned())
    } else {
        None
    }
}
