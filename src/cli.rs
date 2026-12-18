use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "stellar-guard")]
#[command(about = "Policy-Gated CLI & Audit Tool for AI Agent Wallets", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, default_value = "policy.toml")]
    pub config: String,

    #[arg(long)]
    pub json: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize default policy and audit log
    Init,

    /// Dry-run policy validation
    Policy {
        #[command(subcommand)]
        command: PolicyCommands,
    },

    /// Execute a payment on Stellar Testnet
    Pay {
        #[arg(long)]
        to: String,
        #[arg(long)]
        amount: f64,
        #[arg(long, default_value = "direct")]
        rail: String,
        #[arg(long)]
        dry_run: bool,
    },

    /// Display audit logs and spend stats
    Tail {
        #[arg(long)]
        watch: bool,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },

    /// Immediately revoke the policy
    Revoke,
}

#[derive(Subcommand)]
pub enum PolicyCommands {
    /// Check if a transaction would be allowed
    Check {
        #[arg(long)]
        to: String,
        #[arg(long)]
        amount: f64,
        #[arg(long, default_value = "direct")]
        rail: String,
        #[arg(long)]
        dry_run: bool,
    },
}
