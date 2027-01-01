//! The deprecated flag must not change the result stream used by scripts.

use std::process::Command;

fn gsheet() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gsheet"));
    cmd.env_clear();
    cmd
}

#[test]
fn no_cache_is_hidden_from_help() {
    for args in [vec!["--help"], vec!["range", "get", "--help"]] {
        let output = gsheet().args(args).output().unwrap();
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("--no-cache"));
    }
}

#[test]
fn no_cache_warns_once_on_stderr_and_preserves_json() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("missing.toml");
    let run = |args: &[&str]| {
        gsheet()
            .arg("--config")
            .arg(&config)
            .args(["-o", "json", "config", "show"])
            .args(args)
            .output()
            .unwrap()
    };
    let plain = run(&[]);
    let flagged = run(&["--no-cache"]);
    assert!(plain.status.success() && flagged.status.success());
    assert!(plain.stderr.is_empty());
    assert_eq!(plain.stdout, flagged.stdout);
    serde_json::from_slice::<serde_json::Value>(&flagged.stdout).unwrap();
    let warning = String::from_utf8(flagged.stderr).unwrap();
    assert_eq!(warning.lines().count(), 1);
    assert!(warning.contains("--no-cache") && warning.contains("deprecated"));
}

#[test]
fn no_cache_before_range_get_is_still_accepted() {
    // Stop before authentication or network access.
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("invalid.toml");
    std::fs::write(&config, "[").unwrap();
    let output = gsheet()
        .arg("--config")
        .arg(config)
        .args(["--no-cache", "range", "get", "A1:D10"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("--no-cache is deprecated"), "{stderr}");
}
