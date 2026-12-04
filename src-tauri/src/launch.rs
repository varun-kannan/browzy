use crate::browsers::{Engine, Installed};
use std::ffi::OsString;
use url::Url;

/// Refuses a profile or private window the browser can't do, before any
/// program is started.
pub fn check(browser: &Installed, profile: Option<&str>, private: bool) -> Result<(), String> {
    if private && !browser.supports_private {
        return Err(format!("{} has no private mode", browser.name));
    }
    if profile.is_some() && browser.engine == Engine::Plain {
        return Err(format!("{} has no profiles", browser.name));
    }
    if let Some(p) = profile {
        if !browser.profiles.iter().any(|known| known.id == p) {
            return Err(format!("{} has no profile \"{p}\"", browser.name));
        }
    }
    Ok(())
}

/// The browser's own flags for a profile and a private window.
fn browser_flags(browser: &Installed, profile: Option<&str>, private: bool) -> Vec<OsString> {
    let mut args: Vec<OsString> = Vec::new();
    match (browser.engine, profile) {
        (Engine::Chromium, Some(p)) => args.push(format!("--profile-directory={p}").into()),
        (Engine::Gecko, Some(p)) => args.extend(["-P".into(), p.into()]),
        _ => {}
    }
    if private {
        if let Some(flag) = &browser.private_flag {
            args.push(flag.into());
        }
    }
    args
}

/// macOS: arguments for `/usr/bin/open`. Built as a list and never joined
/// into a shell string, so nothing in a URL or profile name can become a
/// command.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn open_args(
    browser: &Installed,
    profile: Option<&str>,
    private: bool,
    url: &Url,
) -> Result<Vec<OsString>, String> {
    check(browser, profile, private)?;
    let mut args: Vec<OsString> = Vec::new();
    // Dia's profile is focused separately, so its link is handed over like
    // a plain browser's.
    if matches!(browser.engine, Engine::Plain | Engine::Dia) {
        args.extend(["-a".into(), browser.app_path.clone().into_os_string()]);
        args.push(url.as_str().into());
        return Ok(args);
    }

    // -n makes macOS start the app with these arguments even when it is
    // already running; the browser then hands the link to its open window.
    args.extend([
        "-n".into(),
        "-a".into(),
        browser.app_path.clone().into_os_string(),
        "--args".into(),
    ]);
    args.extend(browser_flags(browser, profile, private));
    args.push(url.as_str().into());
    Ok(args)
}

/// Windows and Linux: arguments for running the browser program itself.
/// A running browser passes them to its open window. Any arguments from a
/// Linux desktop entry come first.
#[cfg_attr(any(target_os = "macos", mobile), allow(dead_code))]
pub fn direct_args(
    browser: &Installed,
    profile: Option<&str>,
    private: bool,
    url: &Url,
) -> Result<Vec<OsString>, String> {
    check(browser, profile, private)?;
    let mut args: Vec<OsString> = browser.command.iter().map(OsString::from).collect();
    args.extend(browser_flags(browser, profile, private));
    args.push(url.as_str().into());
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browsers::Profile;
    use std::path::PathBuf;

    fn browser(engine: Engine, private_flag: Option<&str>) -> Installed {
        Installed::new(
            "b",
            "Browser",
            engine,
            private_flag,
            PathBuf::from("/Applications/Browser.app"),
            vec![Profile {
                id: "Profile 2".into(),
                name: "Work".into(),
            }],
        )
    }

    fn url() -> Url {
        Url::parse("https://example.com/a b?q=1").unwrap()
    }

    fn strings(args: Vec<OsString>) -> Vec<String> {
        args.into_iter()
            .map(|a| a.into_string().unwrap())
            .collect()
    }

    #[test]
    fn chromium_gets_profile_and_private_flags_before_the_url() {
        let args = open_args(
            &browser(Engine::Chromium, Some("--incognito")),
            Some("Profile 2"),
            true,
            &url(),
        )
        .unwrap();
        assert_eq!(
            strings(args),
            [
                "-n",
                "-a",
                "/Applications/Browser.app",
                "--args",
                "--profile-directory=Profile 2",
                "--incognito",
                "https://example.com/a%20b?q=1",
            ]
        );
    }

    #[test]
    fn gecko_gets_profile_name_as_its_own_argument() {
        let mut b = browser(Engine::Gecko, Some("-private-window"));
        b.profiles[0].id = "work".into();
        let args = strings(open_args(&b, Some("work"), false, &url()).unwrap());
        assert_eq!(&args[4..], ["-P", "work", "https://example.com/a%20b?q=1"]);
    }

    #[test]
    fn plain_browser_just_opens_the_url() {
        let args = strings(open_args(&browser(Engine::Plain, None), None, false, &url()).unwrap());
        assert_eq!(
            args,
            ["-a", "/Applications/Browser.app", "https://example.com/a%20b?q=1"]
        );
    }

    #[test]
    fn dia_gets_no_command_line_flags_even_with_a_profile() {
        let mut b = browser(Engine::Dia, None);
        b.profiles[0].id = "Trio".into();
        let args = strings(open_args(&b, Some("Trio"), false, &url()).unwrap());
        assert_eq!(
            args,
            ["-a", "/Applications/Browser.app", "https://example.com/a%20b?q=1"]
        );
    }

    #[test]
    fn url_is_always_the_last_argument() {
        let args = strings(
            open_args(&browser(Engine::Chromium, Some("--incognito")), None, true, &url()).unwrap(),
        );
        assert_eq!(args.last().unwrap(), "https://example.com/a%20b?q=1");
    }

    #[test]
    fn direct_launch_puts_desktop_entry_arguments_first() {
        let mut b = browser(Engine::Gecko, Some("-private-window"));
        b.app_path = PathBuf::from("/usr/bin/flatpak");
        b.command = vec!["run".into(), "org.mozilla.firefox".into()];
        let args = strings(direct_args(&b, None, true, &url()).unwrap());
        assert_eq!(
            args,
            ["run", "org.mozilla.firefox", "-private-window", "https://example.com/a%20b?q=1"]
        );
    }

    #[test]
    fn direct_launch_passes_the_chromium_profile() {
        let b = browser(Engine::Chromium, Some("--incognito"));
        let args = strings(direct_args(&b, Some("Profile 2"), false, &url()).unwrap());
        assert_eq!(args, ["--profile-directory=Profile 2", "https://example.com/a%20b?q=1"]);
    }

    #[test]
    fn refuses_private_mode_for_browser_without_one() {
        assert!(open_args(&browser(Engine::Plain, None), None, true, &url()).is_err());
    }

    #[test]
    fn refuses_profile_the_browser_does_not_have() {
        let b = browser(Engine::Chromium, Some("--incognito"));
        assert!(open_args(&b, Some("--incognito"), false, &url()).is_err());
        assert!(open_args(&b, Some("Profile 9"), false, &url()).is_err());
    }
}
