use std::collections::HashSet;
use std::sync::OnceLock;
use regex::Regex;
use url::Url;

fn tool_id_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z0-9][a-z0-9-]{0,63}$").expect("valid tool id regex"))
}

/// Validates a single catalog tool ID strictly to prevent injection or traversal.
pub fn is_valid_tool_id(id: &str) -> bool {
    tool_id_regex().is_match(id)
}

/// Validates, trims, deduplicates (preserving order), and caps incoming tool ID lists.
pub fn validate_install_tool_ids(input: &[String], max_batch: usize) -> Vec<String> {
    let mut valid = Vec::new();
    let mut seen = HashSet::new();

    for raw in input {
        let trimmed = raw.trim();
        if !is_valid_tool_id(trimmed) {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            valid.push(trimmed.to_string());
            if valid.len() >= max_batch {
                break;
            }
        }
    }

    valid
}

/// Allows only clean HTTPS external URLs without embedded credentials or control characters.
/// Blocks http:, javascript:, file:, data:, ms-msdt:, smb:, etc.
pub fn is_allowed_external_url(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_control()) {
        return false;
    }
    let Ok(parsed) = Url::parse(trimmed) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }
    parsed.host_str().map(|h| !h.is_empty()).unwrap_or(false)
}

/// Checks whether a WebView navigation URL belongs strictly to the trusted app origin.
pub fn is_trusted_webview_url_with_mode(url: &Url, is_dev: bool) -> bool {
    if url.as_str() == "about:blank" {
        return true;
    }

    // macOS / Linux production custom protocol
    if url.scheme() == "tauri" && matches!(url.host_str(), Some("localhost") | None) {
        return true;
    }

    // Windows WebView2 production origin
    if matches!(url.scheme(), "http" | "https") && url.host_str() == Some("tauri.localhost") {
        return true;
    }

    // Local Vite dev server in debug builds only
    if is_dev
        && url.scheme() == "http"
        && matches!(url.host_str(), Some("localhost" | "127.0.0.1"))
        && url.port() == Some(1420)
    {
        return true;
    }

    false
}

/// Runtime navigation trust check using build profile (`debug_assertions`).
pub fn is_trusted_webview_url(url: &Url) -> bool {
    is_trusted_webview_url_with_mode(url, cfg!(debug_assertions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_deduplicates_tool_ids() {
        let raw = vec![
            "vscode".to_string(),
            " vscode ".to_string(),
            "git; rm -rf /".to_string(),
            "../etc/passwd".to_string(),
            "android-studio".to_string(),
            "$(whoami)".to_string(),
            "__proto__".to_string(),
            "".to_string(),
        ];
        assert_eq!(
            validate_install_tool_ids(&raw, 64),
            vec!["vscode".to_string(), "android-studio".to_string()]
        );
    }

    #[test]
    fn respects_max_batch_limit() {
        let raw = vec!["git".to_string(), "nodejs".to_string(), "python".to_string()];
        assert_eq!(
            validate_install_tool_ids(&raw, 2),
            vec!["git".to_string(), "nodejs".to_string()]
        );
    }

    #[test]
    fn permits_only_clean_https_external_urls() {
        assert!(is_allowed_external_url("https://code.visualstudio.com/"));
        assert!(!is_allowed_external_url("http://example.com"));
        assert!(!is_allowed_external_url("javascript:alert(1)"));
        assert!(!is_allowed_external_url("file:///C:/Windows/System32/calc.exe"));
        assert!(!is_allowed_external_url("data:text/html,<h1>x</h1>"));
        assert!(!is_allowed_external_url("https://user:pass@example.com"));
        assert!(!is_allowed_external_url("https://example.com\r\nInjected: 1"));
    }

    #[test]
    fn enforces_trusted_webview_origins() {
        assert!(is_trusted_webview_url_with_mode(
            &Url::parse("tauri://localhost").unwrap(),
            false
        ));
        assert!(is_trusted_webview_url_with_mode(
            &Url::parse("http://tauri.localhost/index.html").unwrap(),
            false
        ));
        assert!(is_trusted_webview_url_with_mode(
            &Url::parse("https://tauri.localhost/").unwrap(),
            false
        ));
        assert!(is_trusted_webview_url_with_mode(
            &Url::parse("http://localhost:1420/").unwrap(),
            true
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("http://localhost:1420/").unwrap(),
            false
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("http://localhost:3000/").unwrap(),
            true
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("http://localhost:3000/").unwrap(),
            false
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("http://localhost:9999/").unwrap(),
            true
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("https://evil.example.com/").unwrap(),
            true
        ));
        assert!(!is_trusted_webview_url_with_mode(
            &Url::parse("file:///etc/passwd").unwrap(),
            true
        ));
    }
}
