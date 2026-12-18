mod cli;
mod policy;
mod audit;
mod tui;
mod guard_x402;
mod stellar;

use clap::Parser;
use std::path::{Path, PathBuf};
use std::error::Error;
use crate::cli::{Cli, Commands, PolicyCommands};
use crate::policy::Policy;
use crate::audit::{AuditRecord, log_event, get_recent_logs, get_daily_spend};
use crate::tui::run_tui;
use crate::guard_x402::validate_x402;
use crate::stellar::execute_payment;
use chrono::Utc;
use serde::Serialize;
use url::Url;

#[derive(Serialize)]
struct PayOutput {
    status: String,
    tx_hash: Option<String>,
    simulated: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let policy_path = PathBuf::from(&cli.config);

    // Handle Init before loading policy
    if let Commands::Init = &cli.command {
        let default = Policy {
            network: "testnet".to_string(),
            agent_id: "agent-default".to_string(),
            limits: crate::policy::Limits { max_per_tx_xlm: 5.0, daily_cap_xlm: 25.0 },
            allowlist: crate::policy::Allowlist { destinations: vec![], x402_domains: vec![] },
            controls: crate::policy::Controls { require_dry_run_above_xlm: 2.0, revoked: false },
        };
        std::fs::write(&policy_path, toml::to_string(&default)?)?;
        println!("Created default policy.toml");
        return Ok(());
    }

    match Policy::load(&policy_path) {
        Ok(policy) => {
            match &cli.command {
                Commands::Policy { command } => match command {
                    PolicyCommands::Check { to, amount, rail: _, dry_run: _ } => {
                        if !policy.is_destination_allowed(to) {
                            if cli.json {
                                println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":"Destination not allowed"}))?);
                            } else {
                                println!("Destination not allowed");
                            }
                            std::process::exit(2);
                        }

                        match policy.check_limits(*amount) {
                            Ok(()) => {}
                            Err(e) => {
                                if cli.json {
                                    println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":e}))?);
                                } else {
                                    println!("{}", e);
                                }
                                std::process::exit(2);
                            }
                        }

                        // Check daily cap for policy check too
                        let daily_spend = get_daily_spend(Path::new("audit.log"), &policy.agent_id);
                        match policy.check_daily_cap(daily_spend, *amount) {
                            Ok(()) => {}
                            Err(e) => {
                                if cli.json {
                                    println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":e}))?);
                                } else {
                                    println!("{}", e);
                                }
                                std::process::exit(2);
                            }
                        }

                        if cli.json {
                            println!("{}", serde_json::to_string(&serde_json::json!({"status":"ALLOWED"}))?);
                        } else {
                            println!("Policy check passed");
                        }
                        std::process::exit(0);
                    }
                },

                Commands::Pay { to, amount, rail, dry_run } => {
                    // Validate destination
                    if !policy.is_destination_allowed(to) {
                        let reason = format!("Destination '{}' not allowed", to);
                        log_audit(&policy, to, amount, rail, "DENIED", None, true, Some(reason.clone()))?;
                        if cli.json {
                            println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":reason}))?);
                        } else {
                            println!("{}", reason);
                        }
                        std::process::exit(2);
                    }

                    // Check per-tx limit
                    match policy.check_limits(*amount) {
                        Ok(()) => {}
                        Err(e) => {
                            let reason = e;
                            log_audit(&policy, to, amount, rail, "DENIED", None, true, Some(reason.clone()))?;
                            if cli.json {
                                println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":reason}))?);
                            } else {
                                println!("{}", reason);
                            }
                            std::process::exit(2);
                        }
                    }

                    // Check daily cap
                    let daily_spend = get_daily_spend(Path::new("audit.log"), &policy.agent_id);
                    match policy.check_daily_cap(daily_spend, *amount) {
                        Ok(()) => {}
                        Err(e) => {
                            let reason = e;
                            log_audit(&policy, to, amount, rail, "DENIED", None, true, Some(reason.clone()))?;
                            if cli.json {
                                println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":reason}))?);
                            } else {
                                println!("{}", reason);
                            }
                            std::process::exit(2);
                        }
                    }

                    // Check dry-run requirement
                    if policy.requires_dry_run(*amount) && !*dry_run {
                        let reason = format!(
                            "Amount {} requires dry-run (>= {} XLM). Use --dry-run flag.",
                            amount, policy.controls.require_dry_run_above_xlm
                        );
                        if cli.json {
                            println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":reason}))?);
                        } else {
                            println!("{}", reason);
                        }
                        std::process::exit(2);
                    }

                    // If dry-run flag is set, validate but do not execute
                    if *dry_run {
                        if cli.json {
                            println!("{}", serde_json::to_string(&serde_json::json!({
                                "status":"ALLOWED",
                                "tx_hash": null,
                                "simulated": true,
                                "reason": "dry-run validation only"
                            }))?);
                        } else {
                            println!("Dry-run validation passed for {} XLM to {}", amount, to);
                        }
                        std::process::exit(0);
                    }

                    // Validate x402 domain if needed
                    if rail == "x402" {
                        // Extract domain from URL/address for allowlist check
                        let domain = Url::parse(to).ok().and_then(|u| u.host_str().map(|h| h.to_string()));
                        if let Some(d) = domain {
                            if !policy.is_domain_allowed(&d) {
                                let reason = format!("x402 domain '{}' not allowed", d);
                                log_audit(&policy, to, amount, rail, "DENIED", None, true, Some(reason.clone()))?;
                                if cli.json {
                                    println!("{}", serde_json::to_string(&serde_json::json!({"status":"DENIED","reason":reason}))?);
                                } else {
                                    println!("{}", reason);
                                }
                                std::process::exit(2);
                            }
                        }
                        let _x402_result = validate_x402(to);
                    }

                    // Execute payment
                    let payment_result = execute_payment(to, *amount, &policy.network);

                    // Log the event
                    let decision = if payment_result.success { "ALLOWED" } else { "DENIED" };
                    log_audit(&policy, to, amount, rail, decision, payment_result.tx_hash.clone(), payment_result.simulated, payment_result.error.clone())?;

                    // Output result
                    let output = PayOutput {
                        status: decision.to_string(),
                        tx_hash: payment_result.tx_hash,
                        simulated: payment_result.simulated,
                    };
                    if cli.json {
                        println!("{}", serde_json::to_string(&output)?);
                    } else {
                        println!("Payment {}: {} (simulated: {})", decision, output.tx_hash.unwrap_or_else(|| "No tx hash".to_string()), output.simulated);
                    }
                },

                Commands::Tail { watch, limit } => {
                    if *watch {
                        run_tui(&policy_path, Path::new("audit.log"))?;
                    } else {
                        let logs = get_recent_logs(Path::new("audit.log"), *limit);
                        for log in logs {
                            println!("{}", serde_json::to_string(&log)?);
                        }
                    }
                },

                Commands::Revoke => {
                    // Update policy to revoked
                    let mut policy = Policy::load(&policy_path)?;
                    policy.controls.revoked = true;
                    let toml_content = toml::to_string(&policy)?;
                    std::fs::write(&policy_path, toml_content)?;

                    // Log revocation
                    let record = AuditRecord {
                        timestamp: Utc::now(),
                        agent_id: policy.agent_id.clone(),
                        rail: "admin".to_string(),
                        destination: "revoke".to_string(),
                        amount: 0.0,
                        decision: "REVOKED".to_string(),
                        tx_hash: None,
                        simulated: false,
                        reason: Some("Policy revoked by admin".to_string()),
                    };
                    log_event(Path::new("audit.log"), record)?;

                    println!("Policy revoked");
                }

                Commands::Init => unreachable!(),
            }
            Ok(())
        }
        Err(policy::PolicyError::Revoked) => {
            println!("Policy is revoked");
            std::process::exit(2);
        }
        Err(e) => {
            println!("{}", e);
            std::process::exit(3);
        }
    }
}

fn log_audit(policy: &Policy, destination: &str, amount: &f64, rail: &str, decision: &str, tx_hash: Option<String>, simulated: bool, reason: Option<String>) -> Result<(), Box<dyn Error>> {
    let record = AuditRecord {
        timestamp: Utc::now(),
        agent_id: policy.agent_id.clone(),
        rail: rail.to_string(),
        destination: destination.to_string(),
        amount: *amount,
        decision: decision.to_string(),
        tx_hash,
        simulated,
        reason,
    };
    log_event(Path::new("audit.log"), record)?;
    Ok(())
}
