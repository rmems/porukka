use std::process::Command;

#[test]
fn supervisor_uses_first_nonempty_timeout_and_validates_it() {
    let binary = env!("CARGO_BIN_EXE_porukka");
    for (current, legacy, expected) in [
        ("", "", 0),
        ("", "5", 0),
        ("0", "invalid", 0),
        ("invalid", "5", 2),
        ("", "invalid", 2),
    ] {
        let output = Command::new(binary)
            .env("PORUKKA_SUPERVISOR_TIMEOUT_SECS", current)
            .env("WRIT_SUPERVISOR_TIMEOUT_SECS", legacy)
            .args(["supervisor", "run", "--", binary, "--version"])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{current:?} {legacy:?} {output:?}"
        );
    }
}
