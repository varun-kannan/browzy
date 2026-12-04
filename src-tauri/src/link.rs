use url::Url;

/// Links arrive from other apps and from the command line, so anything that
/// is not a plain web link is refused before it can reach a browser. The one
/// exception is a local web page: as the default browser, Browzy is also
/// sent HTML files that are double-clicked.
pub fn validate(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|_| "not a valid URL".to_string())?;
    match url.scheme() {
        "http" | "https" => {}
        "file" if is_local_page(&url) => return Ok(url),
        _ => return Err("only web links and web pages are supported".to_string()),
    }
    if url.host_str().is_none_or(str::is_empty) {
        return Err("link has no host".to_string());
    }
    Ok(url)
}

fn is_local_page(url: &Url) -> bool {
    let local = url.host_str().is_none_or(|h| h.is_empty() || h == "localhost");
    let path = url.path().to_ascii_lowercase();
    local && [".html", ".htm", ".xhtml"].iter().any(|ext| path.ends_with(ext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert!(validate("https://example.com/a?b=1").is_ok());
        assert!(validate("http://example.com").is_ok());
    }

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(
            validate("  https://example.com/  ").unwrap().as_str(),
            "https://example.com/"
        );
    }

    #[test]
    fn rejects_other_schemes() {
        for raw in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ftp://example.com",
            "data:text/html,hi",
        ] {
            assert!(validate(raw).is_err(), "{raw} should be rejected");
        }
    }

    #[test]
    fn accepts_local_web_pages_only() {
        assert!(validate("file:///Users/a/My%20Page.html").is_ok());
        assert!(validate("file:///Users/a/report.HTM").is_ok());
        assert!(validate("file://server/share/page.html").is_err());
        assert!(validate("file:///Users/a/notes.txt").is_err());
    }

    #[test]
    fn rejects_text_that_could_become_a_browser_flag() {
        assert!(validate("--incognito").is_err());
        assert!(validate("-P work").is_err());
    }

    #[test]
    fn rejects_empty_and_hostless_input() {
        assert!(validate("").is_err());
        assert!(validate("https://").is_err());
    }
}
