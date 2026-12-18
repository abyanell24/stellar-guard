use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PolicyError {
    #[error("Failed to read policy file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Failed to parse policy TOML: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("Policy is revoked")]
    Revoked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub network: String,
    pub agent_id: String,
    pub limits: Limits,
    pub allowlist: Allowlist,
    pub controls: Controls,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Limits {
    pub max_per_tx_xlm: f64,
    pub daily_cap_xlm: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Allowlist {
    #[serde(default)]
    pub destinations: Vec<String>,
    #[serde(default)]
    pub x402_domains: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Controls {
    pub require_dry_run_above_xlm: f64,
    pub revoked: bool,
}

impl Policy {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, PolicyError> {
        let content = std::fs::read_to_string(path)?;
        let policy: Self = toml::from_str(&content)?;
        if policy.controls.revoked {
            return Err(PolicyError::Revoked);
        }
        Ok(policy)
    }

    pub fn check_limits(&self, amount: f64) -> Result<(), String> {
        if amount > self.limits.max_per_tx_xlm {
            return Err(format!(
                "Amount {} exceeds max_per_tx_xlm ({})",
                amount, self.limits.max_per_tx_xlm
            ));
        }
        Ok(())
    }

    pub fn check_daily_cap(&self, daily_spend: f64, amount: f64) -> Result<(), String> {
        if daily_spend + amount > self.limits.daily_cap_xlm {
            return Err(format!(
                "Amount {} would exceed daily cap {} (already spent {})",
                amount, self.limits.daily_cap_xlm, daily_spend
            ));
        }
        Ok(())
    }

    pub fn requires_dry_run(&self, amount: f64) -> bool {
        amount >= self.controls.require_dry_run_above_xlm
    }

    pub fn is_destination_allowed(&self, addr: &str) -> bool {
        if self.allowlist.destinations.is_empty() {
            return true;
        }
        self.allowlist.destinations.contains(&addr.to_string())
    }

    #[allow(dead_code)]
    pub fn is_domain_allowed(&self, domain: &str) -> bool {
        if self.allowlist.x402_domains.is_empty() {
            return true;
        }
        self.allowlist.x402_domains.contains(&domain.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_limits() {
        let policy = Policy {
            network: "testnet".to_string(),
            agent_id: "test".to_string(),
            limits: Limits { max_per_tx_xlm: 10.0, daily_cap_xlm: 50.0 },
            allowlist: Allowlist { destinations: vec![], x402_domains: vec![] },
            controls: Controls { require_dry_run_above_xlm: 5.0, revoked: false },
        };
        assert!(policy.check_limits(5.0).is_ok());
        assert!(policy.check_limits(15.0).is_err());
    }

    #[test]
    fn test_check_daily_cap() {
        let policy = Policy {
            network: "testnet".to_string(),
            agent_id: "test".to_string(),
            limits: Limits { max_per_tx_xlm: 10.0, daily_cap_xlm: 25.0 },
            allowlist: Allowlist { destinations: vec![], x402_domains: vec![] },
            controls: Controls { require_dry_run_above_xlm: 5.0, revoked: false },
        };
        assert!(policy.check_daily_cap(10.0, 5.0).is_ok());
        assert!(policy.check_daily_cap(20.0, 10.0).is_err());
    }

    #[test]
    fn test_requires_dry_run() {
        let policy = Policy {
            network: "testnet".to_string(),
            agent_id: "test".to_string(),
            limits: Limits { max_per_tx_xlm: 10.0, daily_cap_xlm: 50.0 },
            allowlist: Allowlist { destinations: vec![], x402_domains: vec![] },
            controls: Controls { require_dry_run_above_xlm: 2.0, revoked: false },
        };
        assert!(policy.requires_dry_run(2.0));
        assert!(!policy.requires_dry_run(1.9));
    }

    #[test]
    fn test_revoked() {
        let toml_content = r#"
            network = "testnet"
            agent_id = "test"
            [limits]
            max_per_tx_xlm = 10.0
            daily_cap_xlm = 50.0
            [allowlist]
            destinations = []
            x402_domains = []
            [controls]
            require_dry_run_above_xlm = 5.0
            revoked = true
        "#;
        let policy: Result<Policy, _> = toml::from_str(toml_content);
        assert!(policy.is_ok());
        let p = policy.unwrap();
        assert!(p.controls.revoked);
    }
}
