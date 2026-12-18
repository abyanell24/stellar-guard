use std::process::Command;
use std::fs;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_stellar-guard")
}

fn clean_files() {
    let _ = fs::remove_file("policy.toml");
    let _ = fs::remove_file("audit.log");
}

fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(bin()).args(args).output().unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn test_init_creates_policy() {
    clean_files();
    let (code, stdout, _stderr) = run(&["init"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("Created default policy.toml"));
    assert!(std::path::Path::new("policy.toml").exists());
}

#[test]
fn test_policy_check_allowed() {
    clean_files();
    run(&["init"]);
    let (code, stdout, _stderr) = run(&[
        "--json", "policy", "check",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "1",
        "--rail", "direct",
    ]);
    assert_eq!(code, 0);
    assert!(stdout.contains("\"status\":\"ALLOWED\""));
}

#[test]
fn test_policy_check_denied_over_limit() {
    clean_files();
    run(&["init"]);
    let (code, stdout, _stderr) = run(&[
        "--json", "policy", "check",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "10",
        "--rail", "direct",
    ]);
    assert_eq!(code, 2);
    assert!(stdout.contains("\"status\":\"DENIED\""));
}

#[test]
fn test_pay_stub_mode() {
    clean_files();
    run(&["init"]);
    let (code, stdout, _stderr) = run(&[
        "--json", "pay",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "1",
        "--rail", "direct",
    ]);
    assert_eq!(code, 0);
    assert!(stdout.contains("\"status\":\"ALLOWED\""));
    assert!(stdout.contains("\"simulated\":true"));
}

#[test]
fn test_pay_requires_dry_run() {
    clean_files();
    run(&["init"]);
    // Amount 3.0 >= require_dry_run_above_xlm (2.0), so --dry-run required
    let (code, stdout, _stderr) = run(&[
        "--json", "pay",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "3",
        "--rail", "direct",
    ]);
    assert_eq!(code, 2);
    assert!(stdout.contains("requires dry-run"));

    // With --dry-run flag, should succeed
    let (code, stdout, _stderr) = run(&[
        "--json", "pay",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "3",
        "--rail", "direct",
        "--dry-run",
    ]);
    assert_eq!(code, 0);
    assert!(stdout.contains("\"status\":\"ALLOWED\""));
}

#[test]
fn test_revoke_then_denied() {
    clean_files();
    run(&["init"]);
    run(&["revoke"]);
    let (code, stdout, _stderr) = run(&[
        "--json", "pay",
        "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO",
        "--amount", "1",
        "--rail", "direct",
    ]);
    assert_eq!(code, 2);
    assert!(stdout.contains("Policy is revoked"));
}

#[test]
fn test_tail_returns_jsonl() {
    clean_files();
    run(&["init"]);
    run(&["--json", "pay", "--to", "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO", "--amount", "1", "--rail", "direct"]);
    let (code, stdout, _stderr) = run(&["--json", "tail", "--limit", "5"]);
    assert_eq!(code, 0);
    // Each line should be valid JSON
    for line in stdout.lines() {
        let line = line.trim();
        if !line.is_empty() {
            serde_json::from_str::<serde_json::Value>(line).unwrap();
        }
    }
}

#[test]
fn test_secret_redaction_in_audit() {
    clean_files();
    run(&["init"]);
    // Use a destination that looks like a secret key (56 chars starting with S)
    let secret_like = "SAKJF67SFS87F6S8F76S8F76S8F76S8F76S8F76S8F76S8F76S8F76S8";
    let (code, _stdout, _stderr) = run(&[
        "--json", "pay",
        "--to", secret_like,
        "--amount", "1",
        "--rail", "direct",
    ]);
    assert_eq!(code, 0);
    // The audit log should not contain the secret
    let log_content = fs::read_to_string("audit.log").unwrap();
    assert!(!log_content.contains(secret_like));
    assert!(log_content.contains("[REDACTED_SECRET]"));
}
