use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRecord {
    pub timestamp: DateTime<Utc>,
    pub agent_id: String,
    pub rail: String,
    pub destination: String,
    pub amount: f64,
    pub decision: String,
    pub tx_hash: Option<String>,
    pub simulated: bool,
    pub reason: Option<String>,
}

pub fn redact_secrets(input: &str) -> String {
    // Redact Stellar Secret Keys: S followed by 55 alphanumeric characters
    let mut redacted = input.to_string();
    // A very simple heuristic: look for 56-char alphanumeric strings starting with S
    // In a real app, we'd use a regex or a proper parser.
    let words: Vec<&str> = input.split(|c: char| !c.is_alphanumeric()).collect();
    for word in words {
        if word.len() == 56 && word.starts_with('S') {
            redacted = redacted.replace(word, "[REDACTED_SECRET]");
        }
    }
    redacted
}

pub fn log_event(log_path: &Path, mut record: AuditRecord) -> Result<(), std::io::Error> {
    record.destination = redact_secrets(&record.destination);
    if let Some(reason) = record.reason.as_mut() {
        *reason = redact_secrets(reason);
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;

    let json = serde_json::to_string(&record).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    writeln!(file, "{}", json)?;
    Ok(())
}

pub fn get_daily_spend(log_path: &Path, agent_id: &str) -> f64 {
    let content = match std::fs::read_to_string(log_path) {
        Ok(c) => c,
        Err(_) => return 0.0,
    };

    let today = Utc::now().date_naive();
    content.lines()
        .filter_map(|l| serde_json::from_str::<AuditRecord>(l).ok())
        .filter(|r| r.agent_id == agent_id && r.timestamp.date_naive() == today && r.decision == "ALLOWED")
        .map(|r| r.amount)
        .sum()
}

pub fn get_recent_logs(log_path: &Path, limit: usize) -> Vec<AuditRecord> {
    let content = match std::fs::read_to_string(log_path) {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    content.lines()
        .filter_map(|l| serde_json::from_str::<AuditRecord>(l).ok())
        .rev()
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redaction() {
        let secret = "SAKJF67SFS87F6S8F76S8F76S8F76S8F76S8F76S8F76S8F76S8F76S8"; // 56 chars
        let input = format!("Sending to {} with key {}", "GABC", secret);
        let redacted = redact_secrets(&input);
        assert!(redacted.contains("[REDACTED_SECRET]"));
        assert!(!redacted.contains(secret));
    }
}
