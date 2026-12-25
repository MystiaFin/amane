use std::env;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};

use crate::Workspace;

// which focus request the running umbriel accepts; workspace-activate came after 1.1.0
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusMethod {
    Activate,
    Switch,
}

static FOCUS_METHOD: OnceLock<FocusMethod> = OnceLock::new();

#[derive(Clone)]
struct Target {
    id: String,
    output: String,
    index: u32,
}

// umbriel ids stay with a workspace when it's renumbered or moves to another monitor
// so each id gets a slot and the numeric ids the shell sees stay the same
static WORKSPACES: Mutex<Vec<Target>> = Mutex::new(Vec::new());

fn send(request: &Value) -> Option<UnixStream> {
    let path = env::var_os("UMBRIEL_SOCKET")?;
    let mut stream = UnixStream::connect(path).ok()?;

    stream.write_all(format!("{request}\n").as_bytes()).ok()?;

    Some(stream)
}

pub fn focus_workspace(id: i64) {
    // if the method is already known, send one request
    if let Some(&method) = FOCUS_METHOD.get() {
        if let Some(request) = focus_request(id, method) {
            let _ = reply(&request);
        }
        return;
    }

    let Some(activate) = focus_request(id, FocusMethod::Activate) else {
        return;
    };

    let Some(answer) = reply(&activate) else {
        return;
    };

    if accepted(&answer) {
        let _ = FOCUS_METHOD.set(FocusMethod::Activate);
        return;
    }

    // old umbriel has no workspace-activate yet; use the position based switch instead
    if !unknown_command(&answer) {
        return;
    }

    let Some(switch) = focus_request(id, FocusMethod::Switch) else {
        return;
    };

    if reply(&switch).is_some_and(|answer| accepted(&answer)) {
        let _ = FOCUS_METHOD.set(FocusMethod::Switch);
    }
}

fn reply(request: &Value) -> Option<String> {
    let stream = send(request)?;
    let mut line = String::new();

    BufReader::new(stream).read_line(&mut line).ok()?;

    Some(line)
}

fn accepted(answer: &str) -> bool {
    serde_json::from_str::<Value>(answer).is_ok_and(|value| value["err"].is_null())
}

fn unknown_command(answer: &str) -> bool {
    serde_json::from_str::<Value>(answer)
        .ok()
        .and_then(|value| value["err"].as_str().map(String::from))
        .as_deref()
        == Some("unknown command: workspace-activate")
}

// workspace-activate takes umbriel's own id and current output, so back_and_forth cannot interfere
fn focus_request(id: i64, method: FocusMethod) -> Option<Value> {
    let workspaces = WORKSPACES.lock().ok()?;
    let workspace = workspaces.get(usize::try_from(id).ok()?)?;

    Some(match method {
        FocusMethod::Activate => json!({
            "cmd": "workspace-activate",
            "args": [workspace.id, workspace.output],
        }),
        FocusMethod::Switch => json!({
            "cmd": "action",
            "action": "workspace-switch",
            "workspace": workspace.index,
            "output": workspace.output,
        }),
    })
}

pub fn listen(on_change: impl FnMut(Vec<Workspace>)) {
    let Some(stream) = send(&json!({ "cmd": "subscribe", "events": ["workspaces"] })) else {
        return;
    };

    // the current workspaces come first, then the whole list again on each change
    events(BufReader::new(stream), on_change);
}

fn events(reader: impl BufRead, mut on_change: impl FnMut(Vec<Workspace>)) {
    for line in reader.lines() {
        let Ok(line) = line else {
            return;
        };

        let Ok(mut workspaces) = WORKSPACES.lock() else {
            return;
        };

        let list = parse(&line, &mut workspaces);

        drop(workspaces);

        if let Some(list) = list {
            on_change(list);
        }
    }
}

// one event line, {"event":"workspaces","data":[...]}; none for anything else
fn parse(line: &str, workspaces: &mut Vec<Target>) -> Option<Vec<Workspace>> {
    let value: Value = serde_json::from_str(line).ok()?;

    if value["event"].as_str() != Some("workspaces") {
        return None;
    }

    // applied only after the whole snapshot parses. thus a bad line cannot change the targets
    let mut known = workspaces.clone();
    let mut list = Vec::new();

    for workspace in value["data"].as_array()? {
        let id = workspace["id"].as_str()?;
        let output = workspace["output"].as_str()?;
        let index = u32::try_from(workspace["index"].as_u64()?).ok()?;

        let slot = match known.iter().position(|target| target.id == id) {
            Some(slot) => {
                known[slot].output = output.to_string();
                known[slot].index = index;
                slot
            }
            None => {
                known.push(Target {
                    id: id.to_string(),
                    output: output.to_string(),
                    index,
                });
                known.len() - 1
            }
        };

        // an unnamed workspace is called by its number which the shell shows anyway
        let name = workspace["named"]
            .as_bool()
            .unwrap_or(false)
            .then(|| workspace["name"].as_str().map(String::from))
            .flatten();

        list.push(Workspace {
            id: slot as i64,
            index,
            name,
            output: Some(output.to_string()),
            active: workspace["active"].as_bool()?,
            focused: workspace["focused"].as_bool()?,
            urgent: workspace["urgent"].as_bool().unwrap_or(false),
            windows: u32::try_from(workspace["window_count"].as_u64()?).ok()?,
        });
    }

    *workspaces = known;

    Some(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    // trimmed from `umbriel subscribe workspaces`
    const EVENT: &str = r#"{"data":[
        {"active":true,"focused":true,"id":"ws-1","index":1,"name":"1","named":false,"output":"DP-1","urgent":false,"window_count":2},
        {"active":false,"focused":false,"id":"ws-2","index":2,"name":"web","named":true,"output":"DP-1","urgent":true,"window_count":0},
        {"active":true,"focused":false,"id":"ws-3","index":1,"name":"1","named":false,"output":"DP-2","urgent":false,"window_count":1}
    ],"event":"workspaces"}"#;

    #[test]
    fn reads_each_monitors_workspaces() {
        let list = parse(EVENT, &mut Vec::new()).expect("failed to parse umbriel workspaces");

        assert_eq!(list.len(), 3);

        assert_eq!(
            (list[0].index, list[0].output.as_deref(), list[0].windows),
            (1, Some("DP-1"), 2)
        );
        assert!(list[0].active && list[0].focused);
        assert_eq!(list[0].name, None);

        assert_eq!(list[1].name.as_deref(), Some("web"));
        assert!(list[1].urgent && !list[1].active);

        assert!(list[2].active && !list[2].focused);
        assert_ne!(list[0].id, list[2].id);
    }

    #[test]
    fn other_events_are_skipped() {
        assert!(parse(r#"{"data":[],"event":"windows"}"#, &mut Vec::new()).is_none());
        assert!(parse("not json", &mut Vec::new()).is_none());
    }

    #[test]
    fn follows_event_stream_snapshots_until_eof() {
        // DP-1 is the only monitor so the shared slots are not changed for other tests
        let snapshot = |windows: u32| {
            format!(
                r#"{{"event":"workspaces","data":[{{"active":true,"focused":true,"id":"DP-1:1","index":1,"name":"1","named":false,"output":"DP-1","urgent":false,"window_count":{windows}}}]}}"#
            )
        };

        let input = format!(
            "{}\n{{\"event\":\"windows\",\"data\":[]}}\ninvalid\n{}\n",
            snapshot(2),
            snapshot(5)
        );

        let mut updates = Vec::new();

        events(Cursor::new(input), |list| updates.push(list));

        assert_eq!(updates.len(), 2);
        assert_eq!(updates[0][0].windows, 2);
        assert_eq!(updates[1][0].windows, 5);
    }

    #[test]
    fn keeps_ids_when_monitors_reorder() {
        let mut outputs = Vec::new();

        let first = parse(EVENT, &mut outputs).unwrap();

        let mut value: Value = serde_json::from_str(EVENT).unwrap();
        value["data"].as_array_mut().unwrap().reverse();

        let reordered = parse(&value.to_string(), &mut outputs).unwrap();

        assert_eq!(first[0].id, reordered[2].id);
        assert_eq!(first[2].id, reordered[0].id);
    }

    #[test]
    fn focuses_by_workspace_id_on_its_current_monitor() {
        let mut workspaces = WORKSPACES.lock().unwrap();

        workspaces.clear();

        let list = parse(EVENT, &mut workspaces).unwrap();

        drop(workspaces);

        assert_eq!(
            focus_request(list[1].id, FocusMethod::Activate),
            Some(json!({ "cmd": "workspace-activate", "args": ["ws-2", "DP-1"] }))
        );
        assert_eq!(
            focus_request(list[1].id, FocusMethod::Switch),
            Some(json!({
                "cmd": "action",
                "action": "workspace-switch",
                "workspace": 2,
                "output": "DP-1",
            }))
        );
        assert_eq!(
            focus_request(list[2].id, FocusMethod::Activate),
            Some(json!({ "cmd": "workspace-activate", "args": ["ws-3", "DP-2"] }))
        );
        assert_eq!(focus_request(99, FocusMethod::Activate), None);
        assert_eq!(focus_request(-1, FocusMethod::Activate), None);

        // the same numeric id now points at the moved workspace's new output
        let mut value: Value = serde_json::from_str(EVENT).unwrap();
        value["data"][1]["output"] = "DP-2".into();
        value["data"][1]["index"] = 5.into();

        let moved = parse(&value.to_string(), &mut WORKSPACES.lock().unwrap()).unwrap();

        assert_eq!(moved[1].id, list[1].id);
        assert_eq!(
            focus_request(moved[1].id, FocusMethod::Activate),
            Some(json!({ "cmd": "workspace-activate", "args": ["ws-2", "DP-2"] }))
        );
        assert_eq!(
            focus_request(moved[1].id, FocusMethod::Switch),
            Some(json!({
                "cmd": "action",
                "action": "workspace-switch",
                "workspace": 5,
                "output": "DP-2",
            }))
        );
    }

    #[test]
    fn detects_an_unsupported_activate_command() {
        assert!(accepted(r#"{"ok":null}"#));
        assert!(!accepted(r#"{"err":"workspace not found"}"#));
        assert!(unknown_command(r#"{"err":"unknown command: workspace-activate"}"#));
        assert!(!unknown_command(r#"{"err":"workspace not found"}"#));
    }
}
