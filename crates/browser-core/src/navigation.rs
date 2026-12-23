use url::Url;

/// Resolve free-form address-bar input to a navigable URL.
///
/// Rules (tested): explicit schemes pass through (http is upgraded later by
/// the privacy layer, not here); host-like input (`example.com`,
/// `localhost:8080/path`, `127.0.0.1/x`) gets `https://` (or `http://` for
/// obvious loopback); everything else is treated as a search query using
/// the configured search template containing `{}`.
pub fn resolve_navigation_input(input: &str, search_template: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(url) = Url::parse(trimmed) {
        match url.scheme() {
            "http" | "https" | "about" | "data" => return trimmed.to_string(),
            _ => {}
        }
    }
    if is_host_like(trimmed) {
        if let Ok(url) = Url::parse(&format!("https://{trimmed}")) {
            if url.host_str().is_some() {
                let is_loopback = is_loopback_host(url.host_str().unwrap_or_default());
                if is_loopback && url.scheme() == "https" {
                    return Url::parse(&format!("http://{trimmed}"))
                        .map(|u| u.to_string())
                        .unwrap_or_else(|_| trimmed.to_string());
                }
                return url.to_string();
            }
        }
        return format!("https://{trimmed}");
    }
    // Search query.
    let encoded = percent_encode_query(trimmed);
    if search_template.contains("{}") {
        search_template.replace("{}", &encoded)
    } else {
        format!("https://duckduckgo.com/?q={encoded}")
    }
}

/// Final scheme guard for anything about to be navigated to or stored as
/// a bookmark (hardening F4). Only web-safe schemes may reach the engine:
/// a stored `javascript:`/`data:`/custom-scheme URL must never become a
/// clickable navigation.
pub fn is_allowed_navigation_url(url: &str) -> bool {
    match Url::parse(url) {
        Ok(parsed) => matches!(parsed.scheme(), "http" | "https" | "about"),
        Err(_) => false,
    }
}

fn is_loopback_host(host: &str) -> bool {
    host == "localhost" || host == "::1" || host.starts_with("127.")
}

fn is_host_like(input: &str) -> bool {
    if input.contains(' ') || input.contains('\t') {
        return false;
    }
    let authority = input.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority
        .rsplit('@')
        .next()
        .unwrap_or_default()
        .trim_start_matches('[');
    let host = host
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches(']');
    if host.is_empty() {
        return false;
    }
    if is_loopback_host(host) {
        return true;
    }
    // host:port forms and dotted hosts count as host-like; bare single
    // words are searches ("rust" is a query, not a hostname).
    if authority.contains(':')
        && authority
            .rsplit(':')
            .next()
            .is_some_and(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    {
        return true;
    }
    host.contains('.')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'))
}

fn percent_encode_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len());
    for b in q.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DDG: &str = "https://duckduckgo.com/?q={}";

    #[test]
    fn explicit_urls_pass_through() {
        assert_eq!(
            resolve_navigation_input("https://example.com/a", DDG),
            "https://example.com/a"
        );
        assert_eq!(
            resolve_navigation_input("http://example.com", DDG),
            "http://example.com"
        );
        assert_eq!(resolve_navigation_input("about:blank", DDG), "about:blank");
    }

    #[test]
    fn host_like_gets_https() {
        assert_eq!(
            resolve_navigation_input("example.com/path", DDG),
            "https://example.com/path"
        );
        assert_eq!(
            resolve_navigation_input("sub.example.co.uk", DDG),
            "https://sub.example.co.uk/"
        );
    }

    #[test]
    fn loopback_stays_http() {
        assert_eq!(
            resolve_navigation_input("localhost:5173/dev", DDG),
            "http://localhost:5173/dev"
        );
        assert_eq!(
            resolve_navigation_input("127.0.0.1:8080", DDG),
            "http://127.0.0.1:8080/"
        );
    }

    #[test]
    fn bare_words_are_searches() {
        assert_eq!(
            resolve_navigation_input("rust async traits", DDG),
            "https://duckduckgo.com/?q=rust+async+traits"
        );
        assert_eq!(
            resolve_navigation_input("rust", DDG),
            "https://duckduckgo.com/?q=rust"
        );
    }

    #[test]
    fn allowed_scheme_guard() {
        assert!(is_allowed_navigation_url("https://example.com"));
        assert!(is_allowed_navigation_url("http://127.0.0.1:8765/"));
        assert!(is_allowed_navigation_url("about:blank"));
        assert!(!is_allowed_navigation_url("javascript:alert(1)"));
        assert!(!is_allowed_navigation_url(
            "data:text/html,<script>1</script>"
        ));
        assert!(!is_allowed_navigation_url("file:///etc/passwd"));
        assert!(!is_allowed_navigation_url("not a url"));
    }

    #[test]
    fn custom_search_template_is_used() {
        let tpl = "https://search.brave.com/search?q={}";
        assert_eq!(
            resolve_navigation_input("hello world", tpl),
            "https://search.brave.com/search?q=hello+world"
        );
    }
}
