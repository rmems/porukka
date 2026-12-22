//! CLI adapter for installing and migrating Claude Code hooks.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use crate::write_json_line;

pub(super) fn run(
    settings: Option<PathBuf>,
    porukka_bin: Option<PathBuf>,
    previous_bin: Option<String>,
    json: bool,
    stdout: &mut impl Write,
) -> porukka_core::error::Result<ExitCode> {
    let settings = settings.unwrap_or_else(|| PathBuf::from(".claude/settings.json"));
    let command = porukka_command(porukka_bin);
    let result = porukka_core::install::install_settings_with_previous(
        &settings,
        porukka_core::install::PorukkaCommand(&command),
        previous_bin.as_deref(),
    )?;
    emit_install_output(json, stdout, &result, &command)?;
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

fn porukka_command(porukka_bin: Option<PathBuf>) -> String {
    if let Some(path) = porukka_bin {
        return path.to_string_lossy().into_owned();
    }
    if let Some(path) = porukka_core::setting("PORUKKA_BIN")
        && !path.is_empty()
    {
        return path.to_string_lossy().into_owned();
    }
    executable_name().to_owned()
}

pub(crate) fn executable_name() -> &'static str {
    // A source install can contain only the legacy entry point.
    if std::env::current_exe().is_ok_and(|path| path.file_stem().is_some_and(|name| name == "writ"))
    {
        return "writ";
    }
    "porukka"
}
