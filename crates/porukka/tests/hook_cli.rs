use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("porukka-hook-cli-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn porukka_hook(
    root: &std::path::Path,
    payload: &str,
    allowed_owners: Option<&str>,
) -> std::process::Output {
    let worktree_base = root.join("worktrees");
    let lease_path = root.join("leases.db");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_porukka"));
    cmd.env("PORUKKA_WORKTREE_BASE", &worktree_base)
        .env("PORUKKA_LEASE_PATH", &lease_path)
        .env_remove("PORUKKA_ALLOWED_OWNERS")
        .env_remove("WRIT_ALLOWED_OWNERS")
        .env_remove("WH_ALLOWED_OWNERS");
    if let Some(owners) = allowed_owners {
        cmd.args(["--allowed-owners", owners]);
    }
    let mut child = cmd
        .args(["hook"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn assert_hook_rejects(payload: &str, allowed_owners: Option<&str>, needle: &str) {
    let root = TestDir::new();
    let output = porukka_hook(&root.0, payload, allowed_owners);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(needle), "stderr={stderr}");
}

#[test]
fn hook_blocks_git_force_push_with_exit_2() {
    assert_hook_rejects(
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git push --force origin main"}}"#,
        None,
        "BARE_FORCE_PUSH",
    );
}

#[test]
fn hook_blocks_quoted_force_push_and_config_injection() {
    let root = TestDir::new();
    let quoted = porukka_hook(
        &root.0,
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git push \"--force\""}}"#,
        None,
    );
    assert_eq!(quoted.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&quoted.stderr);
    assert!(stderr.contains("BARE_FORCE_PUSH"), "stderr={stderr}");

    let config = porukka_hook(
        &root.0,
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git -c alias.status='!git push --force' status"}}"#,
        None,
    );
    assert_eq!(config.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&config.stderr);
    assert!(stderr.contains("SUBCOMMAND_NOT_ALLOWED"), "stderr={stderr}");
}

#[test]
fn hook_worktree_create_is_coordination_only() {
    let root = TestDir::new();
    // No existing checkout named: allow native creation untouched.
    let output = porukka_hook(
        &root.0,
        r#"{"hook_event_name":"WorktreeCreate","worktree_path":"/nonexistent/wt","name":"wt"}"#,
        None,
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty(), "no path may be claimed");
}

#[test]
fn hook_worktree_events_register_and_release_without_deleting() {
    let root = TestDir::new();
    let repo = root.0.join("repo");
    fs::create_dir_all(&repo).unwrap();
    let git = |dir: &PathBuf, args: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}");
    };
    git(&repo, &["init", "--quiet", "-b", "main"]);
    git(&repo, &["config", "user.email", "t@e.com"]);
    git(&repo, &["config", "user.name", "t"]);
    fs::write(repo.join("f"), "x\n").unwrap();
    git(&repo, &["add", "f"]);
    git(&repo, &["commit", "--quiet", "-m", "init"]);

    let create = porukka_hook(
        &root.0,
        &serde_json::json!({
            "hook_event_name": "WorktreeCreate",
            "worktree_path": repo,
            "worktree_name": "job-1",
        })
        .to_string(),
        None,
    );
    assert_eq!(create.status.code(), Some(0));
    assert!(!create.stdout.is_empty(), "existing checkout registered");

    let remove = porukka_hook(
        &root.0,
        &serde_json::json!({
            "hook_event_name": "WorktreeRemove",
            "worktree_path": repo,
        })
        .to_string(),
        None,
    );
    assert_eq!(remove.status.code(), Some(0));
    assert!(
        repo.join(".git").exists(),
        "WorktreeRemove must never delete a harness-owned checkout"
    );
}

#[test]
fn hook_allows_git_status() {
    let root = TestDir::new();
    let output = porukka_hook(
        &root.0,
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git status"}}"#,
        None,
    );
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn install_uses_first_nonempty_binary_setting() {
    for (current, legacy, expected) in [
        ("", "/opt/team/writ", "/opt/team/writ"),
        ("/opt/team/porukka", "/opt/team/writ", "/opt/team/porukka"),
        ("", "", "porukka"),
    ] {
        let root = TestDir::new();
        let settings = root.0.join("settings.json");
        let output = Command::new(env!("CARGO_BIN_EXE_porukka"))
            .env("PORUKKA_BIN", current)
            .env("WRIT_BIN", legacy)
            .args(["install", "--settings"])
            .arg(&settings)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
        for event in ["PreToolUse", "SubagentStart", "SubagentStop"] {
            let handlers = value["hooks"][event][0]["hooks"].as_array().unwrap();
            assert!(!handlers.is_empty());
            for handler in handlers {
                assert_eq!(handler["command"], expected);
            }
        }
    }
}

#[test]
fn install_uses_available_entry_point_and_migrates_once() {
    let root = TestDir::new();
    let settings = root.0.join("settings.json");
    for (binary, expected) in [
        (env!("CARGO_BIN_EXE_writ"), "writ"),
        (env!("CARGO_BIN_EXE_porukka"), "porukka"),
    ] {
        let output = Command::new(binary)
            .env_remove("PORUKKA_BIN")
            .env_remove("WRIT_BIN")
            .args(["install", "--settings"])
            .arg(&settings)
            .output()
            .unwrap();
        assert!(output.status.success());
        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(&settings).unwrap()).unwrap();
        for event in ["SubagentStart", "SubagentStop", "PreToolUse"] {
            let groups = value["hooks"][event].as_array().unwrap();
            assert_eq!(groups.len(), 1);
            assert_eq!(groups[0]["hooks"][0]["command"], expected);
        }
    }
}

#[test]
fn migrate_custom_binary_and_literal_hook_once() {
    let root = TestDir::new();
    let settings = root.0.join("settings.json");
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_porukka"))
            .args(["install", "--settings"])
            .arg(&settings)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice::<serde_json::Value>(&fs::read(&settings).unwrap()).unwrap()
    };
    let mut old = run(&["--writ-bin", "/opt/team-writ"]);
    old["hooks"]["SubagentStop"][0]["hooks"][0] =
        serde_json::json!({"type":"command","command":"writ hook"});
    let other =
        serde_json::json!({"type":"command","command":"audit","args":["hook"],"if":"Bash(git *)"});
    old["hooks"]["PreToolUse"].as_array_mut().unwrap().insert(
        0,
        serde_json::json!({"matcher":"Bash","hooks":[other.clone()]}),
    );
    let current = serde_json::json!({
        "type": "command",
        "command": "porukka",
        "args": ["hook"],
        "if": "Bash(git *)"
    });
    old["hooks"]["PreToolUse"][0]["hooks"]
        .as_array_mut()
        .unwrap()
        .push(current.clone());
    fs::write(&settings, old.to_string()).unwrap();
    let args = [
        "--previous-bin",
        "/opt/team-writ",
        "--porukka-bin",
        "porukka",
    ];
    let result = run(&args);
    assert_eq!(result, run(&args));
    assert_eq!(
        result["hooks"]["PreToolUse"][0]["hooks"],
        serde_json::json!([other, current])
    );
    for (event, offset) in [("PreToolUse", 1), ("SubagentStart", 0), ("SubagentStop", 0)] {
        let groups = result["hooks"][event].as_array().unwrap();
        assert_eq!(groups.len(), 1 + offset);
        let handlers = groups[offset]["hooks"].as_array().unwrap();
        assert_eq!(handlers.len(), 1 + offset);
        for handler in handlers {
            assert_eq!(handler["command"], "porukka");
            assert_eq!(handler["args"], serde_json::json!(["hook"]));
        }
    }
}

#[test]
fn install_is_idempotent() {
    let root = TestDir::new();
    let settings = root.0.join(".claude/settings.json");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_porukka"))
            .args([
                "--json",
                "install",
                "--settings",
                settings.to_str().unwrap(),
                "--writ-bin",
                env!("CARGO_BIN_EXE_porukka"),
            ])
            .output()
            .unwrap()
    };
    let first = run();
    assert!(
        first.status.success(),
        "stderr={:?}",
        String::from_utf8_lossy(&first.stderr)
    );
    let first_json: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(first_json["data"]["changed"], true);

    let second = run();
    assert!(second.status.success());
    let second_json: serde_json::Value = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(second_json["data"]["changed"], false);

    let parsed: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(
        parsed["hooks"]["PreToolUse"][0]["hooks"][0]["if"],
        "Bash(git *)"
    );
}

#[test]
fn hook_boundary_fail_closed_cases() {
    let root = TestDir::new();
    for (payload, exit, needle) in [
        ("{", 2, "IO_ERROR"),
        (
            r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh pr merge 1"}}"#,
            0,
            "",
        ),
        (
            r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh pr checkout 1"}}"#,
            2,
            "MERGE_BLOCKED",
        ),
        (
            r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git push --force-with-lease origin HEAD"}}"#,
            0,
            "",
        ),
        (r#"{"hook_event_name":"SessionStart"}"#, 0, ""),
    ] {
        let output = porukka_hook(&root.0, payload, None);
        assert_eq!(output.status.code(), Some(exit), "payload={payload}");
        if !needle.is_empty() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains(needle), "needle={needle} stderr={stderr}");
        }
    }
}

#[test]
fn hook_global_allowed_owners_flag_enforces_gh_repo_targets() {
    assert_hook_rejects(
        r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh repo delete other/project --yes"}}"#,
        Some("acme"),
        "OWNER_NOT_ALLOWED",
    );
}

#[test]
fn blank_owner_setting_prefers_writ_over_wh() {
    for blank in ["", "   "] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_porukka"))
            .env("PORUKKA_ALLOWED_OWNERS", blank)
            .env("WRIT_ALLOWED_OWNERS", "acme")
            .env("WH_ALLOWED_OWNERS", "other")
            .arg("hook")
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(
            br#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh pr view 1 -R acme/project"}}"#
        ).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

#[test]
fn hook_allowed_owners_cli_overrides_env_for_gh_checks() {
    let root = TestDir::new();
    let worktree_base = root.0.join("worktrees");
    let lease_path = root.0.join("leases.db");
    let mut child = Command::new(env!("CARGO_BIN_EXE_porukka"))
        .env("PORUKKA_WORKTREE_BASE", &worktree_base)
        .env("PORUKKA_LEASE_PATH", &lease_path)
        .env("PORUKKA_ALLOWED_OWNERS", "acme")
        .args(["--allowed-owners", "other-org", "hook"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // CLI `other-org` wins over env `acme`; acme target must be rejected.
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(
            br#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"gh repo delete acme/project --yes"}}"#,
        )
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("OWNER_NOT_ALLOWED"), "stderr={stderr}");
}
