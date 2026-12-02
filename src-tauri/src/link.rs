use url::Url;

/// Links arrive from other apps and from the command line, so anything that
/// is not a plain web link is refused before it can reach a browser.
pub fn validate(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|_| "not a valid URL".to_string())?;
    match url.scheme() {
        "http" | "https" => {}
        _ => return Err("only http and https links are supported".to_string()),
    }
    if url.host_str().is_none_or(str::is_empty) {
        return Err("link has no host".to_string());
    }
    Ok(url)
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
