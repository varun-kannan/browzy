//! Reads the parts of a freedesktop `.desktop` file Browzy needs: the
//! program to run, its arguments and the icon.

#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    pub program: String,
    pub args: Vec<String>,
    pub icon: Option<String>,
}

/// The `[Desktop Entry]` group's Exec and Icon. Field codes such as `%u`
/// are dropped, because Browzy appends the link itself. Entries that are hidden
/// or have no Exec give None.
pub fn parse(text: &str) -> Option<Entry> {
    let mut in_main = false;
    let mut exec = None;
    let mut icon = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "Exec" => exec = Some(value.trim().to_string()),
            "Icon" => icon = Some(value.trim().to_string()).filter(|v| !v.is_empty()),
            "Hidden" if value.trim() == "true" => return None,
            _ => {}
        }
    }
    // Flatpak wraps the field code in @@u ... @@ markers; they go too.
    let mut words = split_exec(&exec?)
        .into_iter()
        .filter(|w| !(w.len() == 2 && w.starts_with('%')) && !w.starts_with("@@"));
    let program = words.next()?;
    Some(Entry {
        program,
        args: words.collect(),
        icon,
    })
}

/// Splits an Exec value into words. The spec allows double quotes with
/// backslash escapes inside them; nothing here is ever passed to a shell.
fn split_exec(exec: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut started = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            '\\' if quoted => {
                if let Some(next) = chars.next() {
                    word.push(next);
                }
            }
            ' ' | '\t' if !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            _ => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_program_arguments_and_icon_without_field_codes() {
        let text = "[Desktop Entry]\nName=Firefox\nExec=/usr/bin/flatpak run --branch=stable org.mozilla.firefox @@u %u @@\nIcon=org.mozilla.firefox\n";
        let entry = parse(text).unwrap();
        assert_eq!(entry.program, "/usr/bin/flatpak");
        assert_eq!(entry.args, ["run", "--branch=stable", "org.mozilla.firefox"]);
        assert_eq!(entry.icon.as_deref(), Some("org.mozilla.firefox"));
    }

    #[test]
    fn keeps_quoted_words_together() {
        let text = "[Desktop Entry]\nExec=\"/opt/My Browser/browser\" --flag=\"a b\" %U\n";
        let entry = parse(text).unwrap();
        assert_eq!(entry.program, "/opt/My Browser/browser");
        assert_eq!(entry.args, ["--flag=a b"]);
    }

    #[test]
    fn ignores_exec_lines_in_action_groups() {
        let text = "[Desktop Entry]\nExec=chromium %U\n[Desktop Action new-private-window]\nExec=chromium --incognito\n";
        let entry = parse(text).unwrap();
        assert_eq!(entry.program, "chromium");
        assert!(entry.args.is_empty());
    }

    #[test]
    fn hidden_or_empty_entries_are_skipped() {
        assert_eq!(parse("[Desktop Entry]\nExec=chromium\nHidden=true\n"), None);
        assert_eq!(parse("[Desktop Entry]\nName=Nothing\n"), None);
    }
}
