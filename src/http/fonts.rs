use std::fs;

use laravel::config::app::App;
use laravel::view::minijinja::Value;
use serde_json::Value as Json;

/// The tags for the fonts `vite.config.ts` names: preloads, then the styles inline. The fonts are
/// served by the app, so a page never waits for another site. Empty until the assets are built.
pub fn font_tags(app: &App) -> Value {
    let hot = app.public_path("hot").exists();
    let manifest = app.public_path(if hot {
        "fonts-manifest.dev.json"
    } else {
        "build/fonts-manifest.json"
    });
    let tags = fs::read_to_string(manifest)
        .ok()
        .and_then(|manifest| serde_json::from_str::<Json>(&manifest).ok())
        .map(|manifest| tags(&manifest))
        .unwrap_or_default();
    Value::from_safe_string(tags)
}

fn tags(manifest: &Json) -> String {
    let mut tags = String::new();
    for preload in manifest["preloads"].as_array().into_iter().flatten() {
        let url = match (preload["url"].as_str(), preload["file"].as_str()) {
            (Some(url), _) => url.to_string(),
            (None, Some(file)) => format!("/build/{file}"),
            (None, None) => continue,
        };
        tags += &format!(r#"<link rel="preload" as="font" type="font/woff2" href="{url}" crossorigin>"#);
    }
    let styles = manifest["style"]["familyStyles"].as_object().into_iter().flatten();
    let styles: Vec<&str> = styles.filter_map(|(_, css)| css.as_str()).collect();
    if !styles.is_empty() {
        tags += &format!("<style>{}</style>", styles.join("\n"));
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_built_font_is_preloaded_from_the_app_and_styled_inline() {
        let manifest = json!({
            "preloads": [{ "file": "assets/sans.woff2" }],
            "style": { "familyStyles": { "sans": "@font-face {}" } },
        });

        assert_eq!(
            tags(&manifest),
            r#"<link rel="preload" as="font" type="font/woff2" href="/build/assets/sans.woff2" crossorigin><style>@font-face {}</style>"#
        );
    }

    #[test]
    fn a_dev_font_comes_from_the_vite_server() {
        let manifest = json!({ "preloads": [{ "url": "http://localhost:5173/sans.woff2" }] });

        assert!(tags(&manifest).contains(r#"href="http://localhost:5173/sans.woff2""#));
    }
}
