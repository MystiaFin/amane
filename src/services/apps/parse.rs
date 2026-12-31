use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::{DesktopAction, DesktopApp, exec, icons};

// the desktop file id: its path inside applications/, with / turned into -
pub fn id(applications: &Path, path: &Path) -> Option<String> {
    if path.extension()? != "desktop" {
        return None;
    }

    let relative = path.strip_prefix(applications).ok()?;

    let id = relative.to_str()?.replace('/', "-");

    Some(id)
}

// none for files that are not programs, or that ask not to be shown in menus
pub fn read(path: &Path, icon_folders: &[Vec<PathBuf>]) -> Option<DesktopApp> {
    let text = fs::read_to_string(path).ok()?;

    let fields = section(&text, "Desktop Entry");

    if fields.get("Type").copied() != Some("Application") {
        return None;
    }

    if is_true(fields.get("NoDisplay")) || is_true(fields.get("Hidden")) {
        return None;
    }

    let name = fields.get("Name")?.to_string();
    let exec = exec::strip_field_codes(fields.get("Exec")?);

    let icon = fields.get("Icon").map(|icon| icon.to_string());

    let icon_path = icon.as_deref().and_then(|icon| find_icon(icon, icon_folders));

    let description = fields
        .get("Comment")
        .or(fields.get("GenericName"))
        .map(|description| description.to_string());

    let actions = actions(&text, fields.get("Actions").copied().unwrap_or_default());

    Some(DesktopApp {
        name,
        exec,
        icon,
        icon_path,
        description,
        actions,
    })
}

// ids is the entry's Actions list, like "new-window;new-private-window;"
fn actions(text: &str, ids: &str) -> Vec<DesktopAction> {
    let mut actions = Vec::new();

    for id in ids.split(';') {
        let fields = section(text, &format!("Desktop Action {}", id.trim()));

        // one without a command is meant to be started over d-bus
        let (Some(name), Some(exec)) = (fields.get("Name"), fields.get("Exec")) else {
            continue;
        };

        actions.push(DesktopAction {
            name: name.to_string(),
            exec: exec::strip_field_codes(exec),
        });
    }

    actions
}

// the keys under one [title], where a translation like Name[de] is a key of its own
fn section<'a>(text: &'a str, title: &str) -> HashMap<&'a str, &'a str> {
    let mut fields = HashMap::new();

    let mut inside = false;

    for line in text.lines() {
        let line = line.trim();

        if let Some(header) = line.strip_prefix('[') {
            inside = header.strip_suffix(']') == Some(title);

            continue;
        }

        if !inside {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        fields.insert(key.trim(), value.trim());
    }

    fields
}

fn is_true(value: Option<&&str>) -> bool {
    value.copied() == Some("true")
}

// an icon can be a full path instead of a name from the theme
fn find_icon(icon: &str, icon_folders: &[Vec<PathBuf>]) -> Option<PathBuf> {
    let path = Path::new(icon);

    if path.is_absolute() {
        return Some(path.to_path_buf());
    }

    icons::look_up_icon_file(icon, icon_folders)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: &str = "\
[Desktop Entry]
Name=Firefox
Exec=firefox %u
Actions=new-private-window;new-window;missing;

[Desktop Action new-window]
Name=New Window
Name[de]=Neues Fenster
Exec=firefox --new-window %u

[Desktop Action new-private-window]
Name=New Private Window
Exec=firefox --private-window %u

[Desktop Action unlisted]
Name=Unlisted
Exec=firefox --unlisted
";

    #[test]
    fn actions_do_not_leak_into_the_entry() {
        let fields = section(ENTRY, "Desktop Entry");

        assert_eq!(fields.get("Name"), Some(&"Firefox"));
        assert_eq!(fields.get("Exec"), Some(&"firefox %u"));
    }

    #[test]
    fn reads_listed_actions_in_their_order() {
        let actions = actions(ENTRY, "new-private-window;new-window;missing;");

        let found: Vec<_> = actions
            .iter()
            .map(|action| (action.name(), action.exec()))
            .collect();

        assert_eq!(
            found,
            [
                ("New Private Window", "firefox --private-window"),
                ("New Window", "firefox --new-window"),
            ]
        );
    }

    #[test]
    fn an_entry_without_actions_has_none() {
        assert!(actions(ENTRY, "").is_empty());
    }
}
