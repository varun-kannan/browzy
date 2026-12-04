use crate::browsers::Installed;
use serde::{Deserialize, Serialize};
use std::path::Path;
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub browser: String,
    pub profile: Option<String>,
    pub private: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// A bare host such as `github.com`; it also covers every subdomain.
    pub domain: String,
    pub target: Target,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Browser ids in the order the user arranged them. Browsers not listed
    /// follow in catalog order.
    #[serde(default)]
    pub order: Vec<String>,
    /// Browser ids the picker leaves out.
    #[serde(default)]
    pub hidden: Vec<String>,
}

impl Config {
    /// A missing or unreadable file means no rules yet, never a crash.
    pub fn load(path: &Path) -> Config {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Write then rename so a crash mid-write never leaves half a file.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    /// The first rule whose domain covers the link's host wins.
    pub fn find(&self, url: &Url) -> Option<&Target> {
        let host = url.host_str()?;
        self.rules
            .iter()
            .find(|rule| covers(&rule.domain, host))
            .map(|rule| &rule.target)
    }

    /// Replaces any existing rule for the same domain.
    pub fn remember(&mut self, domain: String, target: Target) {
        self.rules.retain(|rule| rule.domain != domain);
        self.rules.push(Rule { domain, target });
    }
}

impl Config {
    /// Puts browsers in the user's order and marks the hidden ones. The
    /// picker passes `with_hidden: false` to leave those out.
    pub fn arrange(&self, mut browsers: Vec<Installed>, with_hidden: bool) -> Vec<Installed> {
        let rank = |id: &str| self.order.iter().position(|o| o == id).unwrap_or(usize::MAX);
        // A stable sort keeps catalog order for browsers the user never moved.
        browsers.sort_by_key(|b| rank(&b.id));
        for b in &mut browsers {
            b.hidden = self.hidden.contains(&b.id);
        }
        if !with_hidden {
            browsers.retain(|b| !b.hidden);
        }
        browsers
    }
}

/// Turns what someone typed into a rule's domain: a bare host, or the host
/// of a pasted link, lower case and without a leading `www.`.
pub fn normalize_domain(input: &str) -> Result<String, String> {
    let input = input.trim();
    let invalid = || format!("\"{input}\" is not a domain");
    if input.is_empty() || input.contains(char::is_whitespace) {
        return Err(invalid());
    }
    let with_scheme = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };
    let url = Url::parse(&with_scheme).map_err(|_| invalid())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(invalid());
    }
    let host = url.host_str().ok_or_else(invalid)?.trim_end_matches('.');
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty() || !(host.contains('.') || host == "localhost") {
        return Err(invalid());
    }
    Ok(host.to_string())
}

fn covers(domain: &str, host: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}

/// The domain a "remember" choice is stored under: the link's host without a
/// leading `www.`, so the rule also covers the bare domain.
pub fn domain_for(url: &Url) -> Option<String> {
    let host = url.host_str()?;
    Some(host.strip_prefix("www.").unwrap_or(host).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(browser: &str) -> Target {
        Target {
            browser: browser.into(),
            profile: None,
            private: false,
        }
    }

    fn config(domains: &[(&str, &str)]) -> Config {
        Config {
            order: Vec::new(),
            hidden: Vec::new(),
            rules: domains
                .iter()
                .map(|(d, b)| Rule {
                    domain: (*d).into(),
                    target: target(b),
                })
                .collect(),
        }
    }

    fn url(raw: &str) -> Url {
        Url::parse(raw).unwrap()
    }

    #[test]
    fn rule_covers_its_domain_and_subdomains() {
        let c = config(&[("github.com", "chrome")]);
        assert_eq!(c.find(&url("https://github.com/x")).unwrap().browser, "chrome");
        assert_eq!(c.find(&url("https://gist.github.com/")).unwrap().browser, "chrome");
    }

    #[test]
    fn rule_does_not_cover_lookalike_hosts() {
        let c = config(&[("github.com", "chrome")]);
        assert!(c.find(&url("https://notgithub.com/")).is_none());
        assert!(c.find(&url("https://github.com.evil.io/")).is_none());
    }

    #[test]
    fn host_matching_ignores_case() {
        let c = config(&[("github.com", "chrome")]);
        assert!(c.find(&url("https://GitHub.COM/")).is_some());
    }

    #[test]
    fn first_matching_rule_wins() {
        let c = config(&[("docs.example.com", "brave"), ("example.com", "chrome")]);
        assert_eq!(c.find(&url("https://docs.example.com/")).unwrap().browser, "brave");
        assert_eq!(c.find(&url("https://example.com/")).unwrap().browser, "chrome");
    }

    #[test]
    fn remember_replaces_the_old_rule_for_a_domain() {
        let mut c = config(&[("example.com", "chrome")]);
        c.remember("example.com".into(), target("brave"));
        assert_eq!(c.rules.len(), 1);
        assert_eq!(c.rules[0].target.browser, "brave");
    }

    #[test]
    fn domain_for_drops_leading_www_only() {
        assert_eq!(domain_for(&url("https://www.example.com/")).unwrap(), "example.com");
        assert_eq!(domain_for(&url("https://wwwx.example.com/")).unwrap(), "wwwx.example.com");
    }

    #[test]
    fn missing_or_broken_file_loads_as_no_rules() {
        let dir = std::env::temp_dir().join(format!("browzy-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        assert!(Config::load(&path).rules.is_empty());
        std::fs::write(&path, "{ not json").unwrap();
        assert!(Config::load(&path).rules.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn saved_rules_load_back_unchanged() {
        let dir = std::env::temp_dir().join(format!("browzy-roundtrip-{}", std::process::id()));
        let path = dir.join("config.json");
        let c = config(&[("example.com", "chrome")]);
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path).rules, c.rules);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn normalizes_typed_domains_and_pasted_links() {
        assert_eq!(normalize_domain(" GitHub.com ").unwrap(), "github.com");
        assert_eq!(normalize_domain("www.example.com").unwrap(), "example.com");
        assert_eq!(normalize_domain("https://docs.rs/url/latest?x=1").unwrap(), "docs.rs");
        assert_eq!(normalize_domain("localhost:3000").unwrap(), "localhost");
    }

    #[test]
    fn refuses_things_that_are_not_domains() {
        for bad in ["", "not a domain", "intranet", "ftp://example.com", "javascript:alert(1)", "*"] {
            assert!(normalize_domain(bad).is_err(), "{bad} should be refused");
        }
    }

    fn installed(id: &str) -> Installed {
        Installed::new(id, id, crate::browsers::Engine::Plain, None, std::path::PathBuf::new(), Vec::new())
    }

    #[test]
    fn arranges_browsers_in_the_saved_order_then_catalog_order() {
        let mut c = config(&[]);
        c.order = vec!["firefox".into(), "safari".into()];
        let ids: Vec<String> = c
            .arrange(vec![installed("chrome"), installed("safari"), installed("edge"), installed("firefox")], true)
            .into_iter()
            .map(|b| b.id)
            .collect();
        assert_eq!(ids, ["firefox", "safari", "chrome", "edge"]);
    }

    #[test]
    fn hidden_browsers_are_marked_or_left_out() {
        let mut c = config(&[]);
        c.hidden = vec!["edge".into()];
        let all = c.arrange(vec![installed("chrome"), installed("edge")], true);
        assert!(all[1].hidden && !all[0].hidden);
        let shown = c.arrange(vec![installed("chrome"), installed("edge")], false);
        assert_eq!(shown.len(), 1);
    }
}
