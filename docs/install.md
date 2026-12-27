# Install Porukka and its optional agent skill

For the Rust CLI, [build from source](../README.md#install). The following sections describe the **clone + symlink** install for the portable skill in [`SKILL.md`](../SKILL.md). One clone, many skill-root symlinks. It does not require Graphite; plain `git` is enough. `gh` is optional and unused by the installer.

This is **not** `porukka install`, the CLI command that writes the `porukka` hook block into `.claude/settings.json` (implemented; held back from shared settings pending the burn-in). Until hooks are registered, enforcement stays opt-in through `porukka git-safe` / `porukka gh-safe` / `porukka worktree` as described in the [CLI contract](cli-contract.md).

Second-platform smoke testing that consumes these paths was tracked in [#17](https://github.com/rmems/porukka/issues/17) and closed as not planned. The paths below remain the source of truth for a human or later checklist.

## Upgrading from Writ

The workspace packages are `porukka` and `porukka-core` (Rust import `porukka_core`). Update path dependencies to the matching directories in `crates/`. For a source install, use `cargo install --locked --path crates/porukka --bin porukka`. The release workflow packages this executable.

- **Old scripts.** The source package also builds a `writ` compatibility entry point backed by the same CLI. Install it with `cargo install --locked --path crates/porukka --bin writ` if the name is available. Check existing installations before replacing a command.
- **Configuration.** Prefer `PORUKKA_*`. When a key is absent its `WRIT_*` counterpart is still read. An empty lease, state or worktree path also falls back to the legacy key. Existing `WH_*` fallbacks for owners, watched state and worktree base remain. Use the same nonempty lease path for all workers during an upgrade.
- **State.** The default remains `writ/leases.db` under the platform data directory, with the existing `worktrees-hives` fallback. No database copy, reset or schema change is needed. Compare `porukka --json status` with your previous job list before continuing. Finish or hand off jobs under their original repository identity before changing a checkout remote.
- **Hooks.** Use Claude Code 2.1.139 or later before running `porukka install`. The installer writes the executable and `args` separately, including when migrating a literal `writ hook` command. Inspect your settings before opting in. `porukka install --settings PATH --porukka-bin porukka` recognizes existing Writ hook handlers. The old `--writ-bin` option remains an alias. For a custom executable, pass its exact former command alongside the new one, for example `porukka install --settings PATH --previous-bin /opt/bin/team-writ --porukka-bin porukka`. This matches structured handlers with a single `hook` argument. Check shell wrappers, duplicate entries and manually configured lifecycle hooks separately.
- **Skills.** Install the new `porukka` link using the instructions below. The selected clone must declare `name: porukka` in its skill front matter. Use `--clone-dir` to override a stale clone variable. Review older `writ` links separately. The installer leaves them in place.

## Runtime paths

The legacy state root resolves to `writ` under the platform data directory, or to the existing `worktrees-hives` directory if `writ` is absent. The resolver uses that directory in place.

- For the lease database, use the first nonempty value of `PORUKKA_LEASE_PATH` or `WRIT_LEASE_PATH`. The default is `leases.db` under that root.
- The legacy watched-state reader uses `watched.json` under that root. Overrides are consulted in this order: `PORUKKA_STATE_PATH`, `WRIT_STATE_PATH`, `WH_STATE_PATH`. Empty values are ignored.
- Deprecated managed worktrees use `worktrees/{owner}/{repo}/{job_id}` under that root. Base overrides are consulted in this order: `PORUKKA_WORKTREE_BASE`, `WRIT_WORKTREE_BASE`, `WH_WORKTREE_BASE`. Empty values are ignored. Register and supervise harness-owned checkouts at their existing paths.
- When opting in with `porukka install`, set `PORUKKA_BIN` to the executable path you want written into the hook settings. For a manual hook, use `porukka hook` if the executable is on the host’s `PATH`. Otherwise put its actual absolute path in the command, followed by `hook`. See the [manual hook example](hook-boundary.md#manual-end-to-end-burn-in-status-unverified).

## Recommended clone location

Clone once to a stable absolute path you will not move (relative symlinks break if the clone moves):

```bash
git clone https://github.com/rmems/porukka.git "$HOME/src/porukka"
cd "$HOME/src/porukka"
```

Keep the tree wherever you already work; `$HOME/src/porukka` is a suggestion, not a requirement. Override the installer with `--clone-dir` or `PORUKKA_CLONE` if the checkout is elsewhere.

## Quick install

From the clone:

```bash
./scripts/install-skill.sh
```

Default root is the shared agents hub: `~/.agents/skills/porukka`. Fan out to every well-known home root this project cares about:

```bash
./scripts/install-skill.sh --root all
```

## Manual install (docs minimum)

```bash
CLONE="$HOME/src/porukka"
git clone https://github.com/rmems/porukka.git "$CLONE"
mkdir -p "$HOME/.agents/skills" "$HOME/.grok/skills" "$HOME/.cline/skills"
ln -sfn "$CLONE" "$HOME/.agents/skills/porukka"
ln -sfn "$CLONE" "$HOME/.grok/skills/porukka"
test -f "$HOME/.agents/skills/porukka/SKILL.md" && echo OK
```

`ln -sfn` uses an **absolute** clone path so the link survives a later working-directory change. The link target is the **skill directory** (the clone), not a bare `SKILL.md` file. Agents that require the directory name to match frontmatter `name` look for `porukka`.

If `<root>/porukka` already exists as a **real directory**, GNU/BSD `ln -sfn "$CLONE" <root>/porukka` does not replace it — it creates `<root>/porukka/porukka`. Check with `ls -ld ~/.agents/skills/porukka` first, or use `scripts/install-skill.sh`, which refuses that conflict without `--force`.

## Cross-agent skill roots

| Root | Path | Script `--root` | Priority |
| --- | --- | --- | --- |
| Shared agents / skills CLI | `~/.agents/skills/porukka` | `agents` (default) | Primary shared hub |
| Cline | `~/.cline/skills/porukka` | `cline` | High |
| Grok user | `~/.grok/skills/porukka` | `grok` | High |
| Grok project | `<repo>/.grok/skills/porukka` | *(manual)* | Optional per-repo |
| Claude Code | `~/.claude/skills/porukka` | `claude` | Medium (also scanned by Grok) |
| Cursor | `~/.cursor/skills/porukka` | `cursor` | Medium |
| Codex | `~/.codex/skills/porukka` | `codex` | Optional |
| OpenCode, Gemini CLI, Kilo, … | host-specific `*/skills/porukka` | *(manual)* | Optional |

`--root all` links `agents`, `grok`, `cline`, `claude`, and `cursor`. Add `codex` explicitly if you want it. Per-repo Grok discovery (`<repo>/.grok/skills/porukka`) is a local overlay; create it from the target repository when you need it:

```bash
mkdir -p .grok/skills
ln -sfn "$HOME/src/porukka" "$PWD/.grok/skills/porukka"
```

Grok's usual search order is `./.grok/skills` → repo `.grok/skills` → `~/.grok/skills` → `~/.claude/skills`, plus any `[skills].paths` you configure.

Optional hosts (confirm the live path on that tool before linking): Codex `~/.codex/skills`, OpenCode often `~/.config/opencode/skills`, Gemini CLI `~/.gemini/skills`. Same rule: symlink the clone directory so `<root>/porukka/SKILL.md` exists.

## Installer behavior

`scripts/install-skill.sh`:

- Resolves the clone as `--clone-dir`, else `PORUKKA_CLONE`, else `WRIT_CLONE`, else legacy `WORKTREES_HIVES_CLONE`, else `git rev-parse --show-toplevel` from the script, else the parent of `scripts/`.
- Creates parent directories as needed.
- Symlinks the **directory** that contains `SKILL.md` into each selected root as `porukka`.
- Is idempotent: a symlink that already points at this clone is a no-op success.
- Refuses to replace a non-symlink or a symlink to a different path unless you pass `--force`.
- Prints verification commands and restart instructions.
- Never auto-updates other agents on the machine; you choose `--root`.

```text
Usage: install-skill.sh [--root agents|grok|cline|claude|cursor|codex|all] [--force] [--clone-dir PATH]
```

`--root` may be repeated or comma-separated (`--root grok --root cline` or `--root grok,cline`).

## Verify discovery

| Check | Command / action |
| --- | --- |
| File present | `test -f ~/.agents/skills/porukka/SKILL.md && echo OK` |
| Symlink healthy | `readlink -f ~/.agents/skills/porukka` points at the clone |
| Grok | `/skills porukka` or the skills list after a new session |
| Cline | skill picker / skills list |
| Claude | restart the session; confirm `porukka` is listed |
| Cursor | restart; confirm `~/.cursor/skills/porukka/SKILL.md` is listed |

`readlink -f` is GNU; on macOS `readlink` without `-f` prints the stored target, which should be the absolute clone path the installer wrote.

## Uninstall

Remove the symlink(s). Keep the clone if you still build or edit from it.

```bash
rm -f ~/.agents/skills/porukka ~/.grok/skills/porukka ~/.cline/skills/porukka
rm -f ~/.claude/skills/porukka ~/.cursor/skills/porukka ~/.codex/skills/porukka
```

Do not delete the clone unless you intend to. `--force` replaces a conflicting skill-root *entry* (file or foreign directory). It refuses when that path *is* this clone or *contains* this clone, so a nested checkout under `~/.agents/skills/porukka/` cannot be `rm -rf`'d by accident.

## Registry publish (optional, later)

Local symlink is enough for v1. If the skill is later published to a skills registry:

```bash
npx skills add rmems/porukka
```

Do not treat marketplace publication as required. Manual symlink remains the source of truth if the CLI and these docs ever drift.

## Platform notes

Linux and macOS are the supported install surfaces. On WSL, use the Linux `$HOME` (`~/.agents/skills/...`), not a Windows `%USERPROFILE%` path. Native Windows without WSL can copy the tree into a skill root instead of symlinking; discovery still needs `<root>/porukka/SKILL.md`.

## Binary vs skill vs hooks

| What | How | Status |
| --- | --- | --- |
| `porukka` binary | `cargo install --locked --path crates/porukka --bin porukka` (see README Build), or a GitHub Release artifact | Shipping |
| Agent skill | this document / `scripts/install-skill.sh` | Shipping |
| Claude Code hooks | `porukka install` writing `.claude/settings.json` | Implemented; burn-in outstanding |
