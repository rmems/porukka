//! Idempotent writer for the Claude Code hook block in `.claude/settings.json`.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::error::{Error, Result};

/// Stable argv for the hook dispatcher.
pub const HOOK_ARGS: [&str; 1] = ["hook"];

/// Path or name of the `porukka` executable written into hook settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PorukkaCommand<'a>(pub &'a str);

impl<'a> PorukkaCommand<'a> {
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

#[derive(Clone, Copy)]
struct HookEventName(&'static str);

impl HookEventName {
    const PRE_TOOL_USE: Self = Self("PreToolUse");
    const SUBAGENT_START: Self = Self("SubagentStart");
    const SUBAGENT_STOP: Self = Self("SubagentStop");

    const fn as_str(self) -> &'static str {
        self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct HookIf(&'static str);

impl HookIf {
    const BASH_GIT: Self = Self("Bash(git *)");
    const BASH_GH: Self = Self("Bash(gh *)");

    const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Result of an install pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallResult {
    pub path: std::path::PathBuf,
    pub changed: bool,
}

/// Merge the `porukka hook` block into `settings_path` without dropping other hooks.
pub fn install_settings(
    settings_path: &Path,
    porukka_command: PorukkaCommand<'_>,
) -> Result<InstallResult> {
    install_settings_with_previous(settings_path, porukka_command, None)
}

/// Also recognize the exact executable previously used for custom hook installs.
pub fn install_settings_with_previous(
    settings_path: &Path,
    porukka_command: PorukkaCommand<'_>,
    previous: Option<&str>,
) -> Result<InstallResult> {
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::Io {
            context: "create Claude Code settings directory",
            source: e,
        })?;
    }
    let _lock = SettingsLock::acquire(settings_path)?;
    let existing = read_settings_object(settings_path)?;
    let (merged, changed) = merge_hook_block(existing, porukka_command, previous);
    if changed {
        write_settings(settings_path, &merged)?;
    }

    Ok(InstallResult {
        path: settings_path.to_path_buf(),
        changed,
    })
}

/// Exclusive lock for the settings read/merge/write so concurrent installers
/// cannot clobber each other's hook blocks. `create_dir` is atomic; Drop
/// removes the lock directory. No `unsafe` flock.
struct SettingsLock {
    path: PathBuf,
}

impl SettingsLock {
    fn acquire(settings_path: &Path) -> Result<Self> {
        let path = settings_lock_path(settings_path);
        wait_for_lock_dir(&path)?;
        Ok(Self { path })
    }
}

impl Drop for SettingsLock {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.path);
    }
}

fn settings_lock_path(settings_path: &Path) -> PathBuf {
    let mut lock_name = settings_path
        .file_name()
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| OsString::from("settings.json"));
    lock_name.push(".lock");
    match settings_path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(lock_name),
        _ => PathBuf::from(lock_name),
    }
}

fn wait_for_lock_dir(path: &Path) -> Result<()> {
    for _ in 0..100 {
        match try_create_lock_dir(path) {
            Ok(true) => return Ok(()),
            Ok(false) => thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                return Err(Error::Io {
                    context: "lock Claude Code settings",
                    source: e,
                });
            }
        }
    }
    Err(Error::Io {
        context: "lock Claude Code settings",
        source: std::io::Error::new(
            ErrorKind::TimedOut,
            "settings lock held by another porukka install",
        ),
    })
}

fn try_create_lock_dir(path: &Path) -> std::io::Result<bool> {
    match fs::create_dir(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

fn read_settings_object(settings_path: &Path) -> Result<Value> {
    if !settings_path.exists() {
        return Ok(json!({}));
    }
    let text = fs::read_to_string(settings_path).map_err(|e| Error::Io {
        context: "read Claude Code settings",
        source: e,
    })?;
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(&text).map_err(|e| Error::Io {
        context: "parse Claude Code settings",
        source: std::io::Error::new(std::io::ErrorKind::InvalidData, e),
    })
}

fn write_settings(settings_path: &Path, merged: &Value) -> Result<()> {
    let body = format!(
        "{}\n",
        serde_json::to_string_pretty(merged).map_err(|e| {
            Error::Io {
                context: "serialize Claude Code settings",
                source: std::io::Error::other(e),
            }
        })?
    );
    fs::write(settings_path, body).map_err(|e| Error::Io {
        context: "write Claude Code settings",
        source: e,
    })
}

fn merge_hook_block(
    mut root: Value,
    porukka_command: PorukkaCommand<'_>,
    previous: Option<&str>,
) -> (Value, bool) {
    // Harnesses own worktree creation/removal; porukka must not install
    // WorktreeCreate/WorktreeRemove handlers that would replace that path.
    // Existing porukka handlers for those events in an older settings file are
    // left in place here rather than silently stripped — `porukka hook` treats
    // them as coordination-only.
    let hooks = hooks_object(&mut root);
    let mut changed = ensure_pre_tool_use(hooks, porukka_command, previous);
    for event in [HookEventName::SUBAGENT_START, HookEventName::SUBAGENT_STOP] {
        changed |= ensure_unmatched_event(hooks, event, porukka_command, previous);
    }
    (root, changed)
}

fn hooks_object(root: &mut Value) -> &mut Value {
    coerce_object(root);
    let hooks = root
        .as_object_mut()
        .expect("root object")
        .entry("hooks")
        .or_insert_with(|| json!({}));
    coerce_object(hooks);
    hooks
}

fn coerce_object(value: &mut Value) {
    if !value.is_object() {
        *value = json!({});
    }
}

fn ensure_pre_tool_use(
    hooks: &mut Value,
    porukka_command: PorukkaCommand<'_>,
    previous: Option<&str>,
) -> bool {
    let groups = event_groups(hooks, HookEventName::PRE_TOOL_USE);
    let Some(first_bash) = groups.iter().position(matcher_is_bash) else {
        groups.push(json!({
            "matcher": "Bash",
            "hooks": [
                hook_handler(porukka_command, Some(HookIf::BASH_GIT)),
                hook_handler(porukka_command, Some(HookIf::BASH_GH)),
            ]
        }));
        return true;
    };
    let mut changed = false;
    for condition in [HookIf::BASH_GIT, HookIf::BASH_GH] {
        let existing = groups
            .iter_mut()
            .filter(|group| matcher_is_bash(group))
            .flat_map(existing_handlers)
            .filter(|h| handler_if(h) == Some(condition.as_str()));
        if let Some(updated) = update_matching_handlers(existing, porukka_command, previous) {
            changed |= updated;
        } else {
            hook_list(&mut groups[first_bash]).push(hook_handler(porukka_command, Some(condition)));
            changed = true;
        }
    }
    changed
}

fn ensure_unmatched_event(
    hooks: &mut Value,
    event: HookEventName,
    porukka_command: PorukkaCommand<'_>,
    previous: Option<&str>,
) -> bool {
    let groups = event_groups(hooks, event);
    let handlers = groups.iter_mut().flat_map(existing_handlers);
    if let Some(updated) = update_matching_handlers(handlers, porukka_command, previous) {
        return updated;
    }
    groups.push(json!({
        "hooks": [hook_handler(porukka_command, None)]
    }));
    true
}

// None means this event needs a new handler. Update every existing match
// so an already-current handler cannot hide an older executable.
fn update_matching_handlers<'a>(
    handlers: impl Iterator<Item = &'a mut Value>,
    command: PorukkaCommand<'_>,
    previous: Option<&str>,
) -> Option<bool> {
    let mut changed = None;
    for handler in handlers.filter(|h| is_porukka_hook(h, command, previous)) {
        *changed.get_or_insert(false) |= update_handler_command(handler, command);
    }
    changed
}

fn event_groups(hooks: &mut Value, event: HookEventName) -> &mut Vec<Value> {
    ensure_array(hooks, JsonField(event.as_str()))
}

fn existing_handlers(group: &mut Value) -> impl Iterator<Item = &mut Value> {
    group
        .get_mut("hooks")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
}

fn hook_list(group: &mut Value) -> &mut Vec<Value> {
    ensure_array(group, JsonField("hooks"))
}

#[derive(Clone, Copy)]
struct JsonField(&'static str);

fn ensure_array(parent: &mut Value, key: JsonField) -> &mut Vec<Value> {
    coerce_object(parent);
    let entry = parent
        .as_object_mut()
        .expect("json object")
        .entry(key.0)
        .or_insert_with(|| json!([]));
    if !entry.is_array() {
        *entry = json!([]);
    }
    entry.as_array_mut().expect("json array")
}

fn matcher_is_bash(group: &Value) -> bool {
    group.get("matcher").and_then(Value::as_str) == Some("Bash")
}

fn handler_if(handler: &Value) -> Option<&str> {
    handler.get("if").and_then(Value::as_str)
}

fn is_porukka_hook(handler: &Value, requested: PorukkaCommand<'_>, previous: Option<&str>) -> bool {
    if handler.get("type").and_then(Value::as_str) != Some("command") {
        return false;
    }
    let Some(cmd) = handler.get("command").and_then(Value::as_str) else {
        return false;
    };
    if handler.get("args").is_none() {
        return matches!(cmd, "writ hook" | "porukka hook");
    }
    let args_ok = handler
        .get("args")
        .and_then(Value::as_array)
        .is_some_and(|args| args.len() == 1 && args[0] == "hook");
    args_ok
        && (cmd == requested.as_str() || Some(cmd) == previous || command_looks_like_porukka(cmd))
}

fn command_looks_like_porukka(command: &str) -> bool {
    let name = command.rsplit(['/', '\\']).next().unwrap_or(command);
    #[cfg(windows)]
    let lower = name.to_ascii_lowercase();
    #[cfg(windows)]
    let name = lower.as_str();
    matches!(
        name.strip_suffix(".exe").unwrap_or(name),
        "porukka" | "writ"
    )
}

fn update_handler_command(handler: &mut Value, porukka_command: PorukkaCommand<'_>) -> bool {
    let mut changed = false;
    if handler.get("type").and_then(Value::as_str) != Some("command") {
        handler["type"] = json!("command");
        changed = true;
    }
    if handler.get("command").and_then(Value::as_str) != Some(porukka_command.as_str()) {
        handler["command"] = json!(porukka_command.as_str());
        changed = true;
    }
    let expected_args = json!(HOOK_ARGS);
    if handler.get("args") != Some(&expected_args) {
        handler["args"] = expected_args;
        changed = true;
    }
    changed
}

fn hook_handler(porukka_command: PorukkaCommand<'_>, condition: Option<HookIf>) -> Value {
    let mut handler = json!({
        "type": "command",
        "command": porukka_command.as_str(),
        "args": HOOK_ARGS,
    });
    if let Some(condition) = condition {
        handler["if"] = json!(condition.as_str());
    }
    handler
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn repository_settings_do_not_require_startup_helpers() {
        let settings: Value =
            serde_json::from_str(include_str!("../../../.claude/settings.json")).unwrap();
        let commands: Vec<&str> = settings["hooks"]
            .as_object()
            .into_iter()
            .flat_map(|events| events.values())
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(|group| group["hooks"].as_array())
            .flatten()
            .filter_map(|handler| handler["command"].as_str())
            .collect();
        assert!(
            commands.is_empty(),
            "checkout must not start mandatory helpers: {commands:?}"
        );
    }

    #[test]
    fn migration_preserves_other_bash_handlers_with_matching_conditions() {
        let other = json!({"type":"command","command":"audit","args":["hook"],"if":"Bash(git *)"});
        let existing = json!({"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[other.clone()]}]}});
        let (merged, _) = merge_hook_block(existing, PorukkaCommand("porukka"), None);
        assert_eq!(merged["hooks"]["PreToolUse"][0]["hooks"][0], other);
        assert!(!merge_hook_block(merged, PorukkaCommand("porukka"), None).1);
    }

    #[test]
    fn migration_preserves_unrelated_event_groups() {
        let (mut settings, _) = merge_hook_block(json!({}), PorukkaCommand("writ"), None);
        let groups = settings["hooks"]["SubagentStart"].as_array_mut().unwrap();
        let unrelated = [json!({"matcher":"other"}), json!({"hooks":"custom"})];
        groups.extend(unrelated.clone());
        let (merged, _) = merge_hook_block(settings, PorukkaCommand("porukka"), None);
        assert_eq!(
            &merged["hooks"]["SubagentStart"].as_array().unwrap()[1..],
            &unrelated
        );
    }

    #[test]
    fn migration_respects_platform_executable_case() {
        let old = PorukkaCommand(r"C:\Tools\WRIT.EXE");
        let (settings, _) = merge_hook_block(json!({}), old, None);
        let (merged, _) = merge_hook_block(settings, PorukkaCommand("porukka"), None);
        let handlers = merged["hooks"]["PreToolUse"][0]["hooks"]
            .as_array()
            .unwrap();
        assert_eq!(handlers.len(), if cfg!(windows) { 2 } else { 4 });
        assert_eq!(
            handlers[0]["command"],
            if cfg!(windows) {
                "porukka"
            } else {
                old.as_str()
            }
        );
    }

    #[test]
    fn install_is_idempotent_and_preserves_existing_hooks() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join(".claude/settings.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{
  "hooks": {
    "SessionStart": [
      { "matcher": "", "hooks": [{ "type": "command", "command": "printf session-ready" }] }
    ]
  }
}
"#,
        )
        .unwrap();

        install_settings(&path, PorukkaCommand("/opt/writ.exe")).unwrap();
        let first = install_settings(&path, PorukkaCommand("/opt/porukka")).unwrap();
        let settings = fs::read_to_string(&path).unwrap();
        assert!(!settings.contains("writ.exe"));
        assert_eq!(settings.matches("/opt/porukka").count(), 4);
        assert!(first.changed);
        let second = install_settings(&path, PorukkaCommand("/opt/porukka")).unwrap();
        assert!(!second.changed);

        let parsed: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert!(
            parsed["hooks"]["SessionStart"][0]["hooks"][0]["command"]
                .as_str()
                .unwrap()
                .contains("printf session-ready")
        );
        assert_eq!(
            parsed["hooks"]["PreToolUse"][0]["hooks"][0]["if"],
            "Bash(git *)"
        );
        assert_eq!(
            parsed["hooks"]["PreToolUse"][0]["hooks"][1]["if"],
            "Bash(gh *)"
        );
        assert!(
            parsed["hooks"].get("WorktreeCreate").is_none(),
            "install must not claim harness-owned worktree creation"
        );
        assert!(
            parsed["hooks"].get("WorktreeRemove").is_none(),
            "install must not claim harness-owned worktree removal"
        );
        assert_eq!(
            parsed["hooks"]["SubagentStart"][0]["hooks"][0]["args"],
            json!(["hook"])
        );
    }

    #[test]
    fn settings_lock_sits_beside_settings() {
        assert_eq!(
            settings_lock_path(Path::new(".claude/settings.json")),
            PathBuf::from(".claude/settings.json.lock")
        );
    }
}
