//! Dia allows only one running copy, so profile flags on its command line
//! end in an "already open" alert. Its AppleScript can list and focus
//! profiles instead; a link handed over normally then lands in that profile.

use crate::browsers::Profile;
use std::process::Command;

const BUNDLE_ID: &str = "company.thebrowser.dia";

fn osascript(lines: &[&str], args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("/usr/bin/osascript");
    for line in lines {
        command.arg("-e").arg(line);
    }
    // Values travel as script arguments, never pasted into the script text.
    let output = command
        .args(args)
        .output()
        .map_err(|e| format!("could not run osascript: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err("Dia did not accept the request; check Browzy is allowed under Accessibility and Automation in System Settings > Privacy & Security".to_string())
    }
}

/// Checking "is running" does not launch Dia; asking it for profiles would.
pub fn is_running() -> bool {
    osascript(&[&format!("application id \"{BUNDLE_ID}\" is running")], &[])
        .is_ok_and(|out| out == "true")
}

pub fn profiles() -> Vec<Profile> {
    if !is_running() {
        return Vec::new();
    }
    let script = [
        &format!("tell application id \"{BUNDLE_ID}\"") as &str,
        "with timeout of 5 seconds",
        "set out to \"\"",
        "repeat with p in profiles of window 1",
        "set out to out & (name of p) & linefeed",
        "end repeat",
        "end timeout",
        "return out",
        "end tell",
    ];
    osascript(&script, &[])
        .map(|out| parse_profile_names(&out))
        .unwrap_or_default()
}

pub fn parse_profile_names(output: &str) -> Vec<Profile> {
    output
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| Profile {
            id: name.to_string(),
            name: name.to_string(),
        })
        .collect()
}

pub fn focus_profile(name: &str) -> Result<(), String> {
    let script = [
        "on run argv",
        &format!("tell application id \"{BUNDLE_ID}\"") as &str,
        "with timeout of 5 seconds",
        "focus (first profile of window 1 whose name is (item 1 of argv))",
        "end timeout",
        "end tell",
        "end run",
    ];
    osascript(&script, &[name]).map(|_| ())
}

/// Dia's AppleScript has no private option and a second copy of Dia is
/// refused, so this clicks its "New Incognito Window" menu item through
/// UI scripting (needs Accessibility) and types the link into that window.
/// The link has passed `link::validate`, so it is a plain http(s) URL.
pub fn open_private(url: &str) -> Result<(), String> {
    let script = [
        "on run argv",
        "set targetUrl to item 1 of argv",
        &format!("tell application id \"{BUNDLE_ID}\" to activate") as &str,
        "with timeout of 10 seconds",
        "tell application \"System Events\"",
        &format!("tell (first process whose bundle identifier is \"{BUNDLE_ID}\")") as &str,
        "set frontmost to true",
        "set found to false",
        "repeat with barItem in menu bar items of menu bar 1",
        "try",
        "click menu item \"New Incognito Window\" of menu 1 of barItem",
        "set found to true",
        "exit repeat",
        "end try",
        "end repeat",
        "if not found then error \"Dia has no New Incognito Window menu item\"",
        "delay 0.8",
        "keystroke \"l\" using command down",
        "delay 0.2",
        "keystroke targetUrl",
        "key code 36",
        "end tell",
        "end tell",
        "end timeout",
        "end run",
    ];
    osascript(&script, &[url]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_one_profile_per_line_and_skips_blanks() {
        let names: Vec<_> = parse_profile_names("Varun\nTrio, Work\n\n")
            .into_iter()
            .map(|p| p.name)
            .collect();
        assert_eq!(names, ["Varun", "Trio, Work"]);
    }

    #[test]
    fn empty_output_means_no_profiles() {
        assert!(parse_profile_names("").is_empty());
    }
}
