//! CLI adapter for installing and migrating Claude Code hooks.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::write_json_line;

#[derive(Debug, clap::Args)]
pub(super) struct InstallArgs {
    /// Settings file to update (default: `.claude/settings.json` in the current directory).
    #[arg(long)]
    settings: Option<PathBuf>,
    /// Executable the hook should invoke (default: `PORUKKA_BIN`, then the invoked command on `PATH`).
    #[arg(long, alias = "writ-bin")]
    porukka_bin: Option<PathBuf>,
    /// Exact prior executable to migrate when it had a custom name.
    #[arg(long)]
    previous_bin: Option<String>,
}

pub(super) fn run(
    args: InstallArgs,
    output: crate::OutputOptions,
    stdout: &mut impl Write,
) -> porukka_core::error::Result<ExitCode> {
    let settings = args
        .settings
        .unwrap_or_else(|| PathBuf::from(".claude/settings.json"));
    let command = porukka_command(args.porukka_bin, output.executable);
    let result = porukka_core::install::install_settings_with_previous(
        &settings,
        porukka_core::install::PorukkaCommand(&command),
        args.previous_bin.as_deref(),
    )?;
    emit_install_output(output.json, stdout, &result, &command)?;
    Ok(ExitCode::SUCCESS)
}

fn emit_install_output(
    json: bool,
    stdout: &mut impl Write,
    result: &porukka_core::install::InstallResult,
    command: &str,
) -> io::Result<()> {
    if json {
        let response = porukka_core::contract::Response::success(
            "cli.install",
            serde_json::json!({
                "path": result.path,
                "changed": result.changed,
                "command": command,
            }),
        );
        return write_json_line(stdout, &response);
    }
    writeln!(
        stdout,
        "install {} settings {}",
        if result.changed {
            "updated"
        } else {
            "unchanged"
        },
        result.path.display()
    )
}

fn porukka_command(porukka_bin: Option<PathBuf>, executable: &str) -> String {
    porukka_bin
        .or_else(|| porukka_core::path_setting("PORUKKA_BIN").map(PathBuf::from))
        .map_or_else(
            || executable.to_owned(),
            |path| path.to_string_lossy().into_owned(),
        )
}
