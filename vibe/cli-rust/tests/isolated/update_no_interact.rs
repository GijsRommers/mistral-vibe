//! The update CLI with closed stdin, captured output, and a fake uv install.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};

fn run_update(args: &[&str], upgrade: &str) -> Output {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let tool = root.join("mistral-vibe");
    let binary = env!("CARGO_BIN_EXE_vibe-rs");
    std::fs::create_dir(&tool).unwrap();
    std::fs::write(
        tool.join("uv-receipt.toml"),
        format!("[tool]\nentrypoints = [{{install-path = {binary:?}}}]\n"),
    )
    .unwrap();
    let uv = root.join("uv");
    std::fs::write(
        &uv,
        format!(
            "#!/bin/sh\ncase \"$*\" in\n\
             'tool dir') printf '%s\\n' \"$VIBE_HOME\" ;;\n\
             'tool list --outdated') echo 'mistral-vibe v1.0.0 [latest: v999.0.0]' ;;\n\
             'tool upgrade mistral-vibe') {upgrade} ;;\n\
             *) exit 2 ;;\n\
             esac\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&uv, std::fs::Permissions::from_mode(0o755)).unwrap();

    Command::new(binary)
        .args(args)
        .env_clear()
        .env("HOME", root)
        .env("VIBE_HOME", root)
        .env("PATH", format!("{}:/bin", root.display()))
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn update_installs_without_a_terminal() {
    let output = run_update(
        &["update", "--no-interact"],
        "echo 'Updated mistral-vibe v1.0.0 -> v999.0.0' >&2",
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    assert!(stdout.contains("to 999.0.0."), "{stdout}");
}

#[test]
fn check_upgrade_reports_an_install_failure_without_a_terminal() {
    let output = run_update(
        &["--check-upgrade", "--no-interact"],
        "echo 'package download failed' >&2; exit 1",
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        stdout.contains("Vibe was not updated: package download failed"),
        "{stdout}"
    );
}
