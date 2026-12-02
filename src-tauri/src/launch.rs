use crate::browsers::{Engine, Installed};
use std::ffi::OsString;
use std::process::Command;
use url::Url;

/// Arguments for `/usr/bin/open`. Built as a list and never joined into a
/// shell string, so nothing in a URL or profile name can become a command.
pub fn open_args(
    browser: &Installed,
    profile: Option<&str>,
    private: bool,
    url: &Url,
) -> Result<Vec<OsString>, String> {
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

    let mut args: Vec<OsString> = Vec::new();
    // Dia's profile is focused separately (see `open`), so its link is
    // handed over like a plain browser's.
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
    args.push(url.as_str().into());
    Ok(args)
}

pub fn open(
    browser: &Installed,
    profile: Option<&str>,
    private: bool,
    url: &Url,
) -> Result<(), String> {
    let args = open_args(browser, profile, private, url)?;
    if let (Engine::Dia, Some(p)) = (browser.engine, profile) {
        crate::dia::focus_profile(p)?;
    }
    if browser.engine == Engine::Dia && private {
        return crate::dia::open_private(url.as_str());
    }
    let status = Command::new("/usr/bin/open")
        .args(&args)
        .status()
        .map_err(|e| format!("could not start {}: {e}", browser.name))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{} did not open the link", browser.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browsers::Profile;
    use std::path::PathBuf;

    fn browser(engine: Engine, private_flag: Option<&str>) -> Installed {
        Installed {
            id: "b".into(),
            name: "Browser".into(),
            app_path: PathBuf::from("/Applications/Browser.app"),
            engine,
            private_flag: private_flag.map(str::to_string),
            supports_private: private_flag.is_some(),
            profiles: vec![Profile {
                id: "Profile 2".into(),
                name: "Work".into(),
            }],
        }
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
