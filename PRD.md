# PRD: `stellar-guard` — Policy-Gated CLI & Audit Tool for AI Agent Wallets (Stellar Testnet)

- **Event:** Stellar Hacks: Full Orbit (2026 Year in Review Hackathon)
- **Submission Window:** December 14 – December 29, 2026
- **Stack:** Rust (primary) or Go (fallback) — designed to be usable standalone and alongside/as a plugin for `stellar` CLI
- **Target Scope:** *Honest MVP* — live Stellar Testnet verification with explicit labels for any simulated/stubbed `x402` or `MPP` endpoints.

---

## 1. Problem & Value Proposition
Autonomous AI agents given wallet access risk overspending, paying unapproved merchants/endpoints, or leaking secret keys in logs when settling micropayments (`x402` / `MPP`).

**Solution:** `stellar-guard` sits between an AI agent and Stellar Testnet execution. It combines two Stellar 2026 tracks:
1. **Agent wallet with real limits** (per-tx cap, daily budget, approved destinations/domains, instant revoke).
2. **Checkout for the CLI** (structured CLI commands for paying/guarding `x402` and `MPP` endpoints from the terminal, returning machine-readable JSON and deterministic exit codes).

---

## 2. Core Features (In Scope)
- **CLI Subcommands (all support `--json` for agents):**
  - `stellar-guard init` — creates default `policy.toml` and local audit log path.
  - `stellar-guard policy check --to <addr_or_url> --amount <xlm> --rail <x402|mpp|direct>` — dry-run policy validation.
  - `stellar-guard pay --to <addr_or_url> --amount <xlm> --rail <x402|mpp|direct> [--dry-run] [--json]` — enforces policy, executes on Stellar Testnet (or clearly marked stub if endpoint unavailable), logs receipt.
  - `stellar-guard tail [--watch] [--limit <n>]` — displays audit log, daily spend, remaining budget, and blocked attempts (with a lightweight TUI watch mode).
  - `stellar-guard revoke` — immediately sets `revoked = true` in policy and appends a revocation event to the audit log.
- **Policy Engine (`policy.toml`):**
  - `max_per_tx_xlm`, `daily_cap_xlm`, `allowlist.destinations`, `allowlist.x402_domains`, `require_dry_run_above_xlm`, `revoked`.
- **Audit Log & Secret Redaction:**
  - Append-only JSONL log containing timestamp, agent_id, rail, destination, amount, decision (`ALLOWED`/`DENIED`), `tx_hash` (if executed), and `simulated: true|false`.
  - Automatic redaction of secret keys (`S...`), mnemonics, tokens, and env values before writing to disk or stdout.
- **Optional Bonus (Only after core CLI works):**
  - Minimal Soroban smart contract on Stellar Testnet storing `daily_budget` and `approved_merchants` for verifiable on-chain enforcement, outputting a real `contract_id`.
- **Hackathon Compliance Docs:**
  - `README.md` with clear **What it does**, **Who it's for**, **How to run** (one-command demo), Testnet `tx_hash`/`contract_id` references, and an honest **Known Limitations / Mocked Parts** section.
  - `AGENTS.md` describing how AI agents should invoke `stellar-guard` safely.

## 3. Out of Scope
- Mainnet production custody (HSM/MPC).
- Separate web dashboard.
- Claiming unverified/mocked `x402` or `MPP` flows as live mainnet integrations.

---

## 4. Deterministic Exit Codes
- `0` — `ALLOWED` (executed on Testnet or valid dry-run).
- `2` — `DENIED` by policy (limit exceeded, unapproved target, or revoked).
- `3` — Invalid input, malformed policy, or secret leakage detected.
- `4` — Network / RPC / `stellar` CLI execution failure.

---

## 5. Minimum `policy.toml` Schema
```toml
network = "testnet"
agent_id = "agent-default"

[limits]
max_per_tx_xlm = "5.0"
daily_cap_xlm = "25.0"

[allowlist]
destinations = []
x402_domains = []

[controls]
require_dry_run_above_xlm = "2.0"
revoked = false
