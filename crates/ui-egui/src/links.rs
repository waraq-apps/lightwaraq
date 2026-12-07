//! Product and project links (Help menu, About dialog).

/// The app's id.
pub const APP: &str = "lightwaraq";
/// The Waraq website.
pub const WEBSITE: &str = "https://waraqapps.com";
/// This app's source repository.
pub const GITHUB: &str = "https://github.com/waraq-apps/lightwaraq";
/// Help.
pub const HELP: &str = WEBSITE;
/// Where feedback and bug reports go.
pub const FEEDBACK: &str = "https://github.com/waraq-apps/lightwaraq/issues/new";

/// (UI command id, menu label, URL) for each link, in Help-menu order.
pub const LINKS: &[(&str, &str, &str)] = &[
    ("app.help", "LightWaraq Help", HELP),
    ("app.website", "Waraq Website", WEBSITE),
    ("app.github", "LightWaraq on GitHub", GITHUB),
    ("app.feedback", "Send Feedback…", FEEDBACK),
];

/// The URL behind a link command id.
pub fn url_of(cmd: &str) -> Option<&'static str> {
    LINKS.iter().find(|(id, _, _)| *id == cmd).map(|(_, _, u)| *u)
}

/// Open `url` in the user's browser (through the host's `open_url` service).
pub fn open(app: &mut crate::LightcraftApp, url: &str) -> Result<serde_json::Value, String> {
    let open = app.services.open_url.as_mut().ok_or("can't open links here")?;
    open(url)?;
    Ok(serde_json::json!({ "url": url }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_https_and_name_this_app() {
        for (id, label, url) in LINKS {
            assert!(url.starts_with("https://"), "{id}");
            assert!(!label.is_empty());
            assert_eq!(url_of(id), Some(*url));
        }
        assert!(GITHUB.ends_with(&format!("/waraq-apps/{APP}")));
    }
}
