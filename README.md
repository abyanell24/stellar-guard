# stellar-guard

Policy-Gated CLI & Audit Tool for AI Agent Wallets on Stellar Testnet.

Built for **Stellar Hacks: Full Orbit** (Dec 14 – Dec 29, 2026).

## What it does

`stellar-guard` sits between an AI agent and Stellar Testnet execution. It combines:

1. **Agent wallet with real limits** — per-transaction cap, daily budget, approved destinations/domains, and instant revoke via `policy.toml`.
2. **Checkout for the CLI** — structured CLI commands for paying/guarding `x402` and `MPP` endpoints from the terminal, returning machine-readable JSON and deterministic exit codes.

## Who it's for

- AI agent developers who need to enforce spending limits on autonomous wallets.
- Teams building x42 / MPP micropayment flows on Stellar Testnet who want policy gating before execution.
- Anyone who needs an append-only, secret-redacted audit log of agent wallet activity.

## How to run

**One-command demo:**

```bash
# 1. Initialize default policy
cargo run -- init

# 2. Check if a payment would be allowed (dry-run)
cargo run -- --json policy check --to "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO" --amount 1 --rail direct

# 3. Execute a payment (runs in stub mode unless STELLAR_SECRET_KEY is set)
cargo run -- --json pay --to "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO" --amount 1 --rail direct

# 4. View audit log
cargo run -- --json tail --limit 5

# 5. Revoke the policy immediately
cargo run -- revoke
```

## CLI Reference

| Command | Description | Exit Codes |
|---------|-------------|------------|
| `init` | Create default `policy.toml` | 0 |
| `policy check --to <addr> --amount <xlm> --rail <direct\|x402\|mpp>` | Dry-run policy validation | 0 allowed, 2 denied, 3 invalid |
| `pay --to <addr> --amount <xlm> --rail <direct\|x402\|mpp> [--dry-run]` | Enforce policy + execute | 0 allowed, 2 denied, 3 invalid, 4 network |
| `tail [--watch] [--limit <n>]` | View audit log / spend stats | 0 |
| `revoke` | Immediately set `revoked = true` | 0 |

All commands support `--json` for machine-readable output.

## policy.toml Schema

```toml
network = "testnet"
agent_id = "agent-default"

[limits]
max_per_tx_xlm = 5.0
daily_cap_xlm = 25.0

[allowlist]
destinations = []
x402_domains = []

[controls]
require_dry_run_above_xlm = 2.0
revoked = false
```

## Deterministic Exit Codes

| Code | Meaning |
|------|---------|
| 0 | `ALLOWED` (executed on Testnet or valid dry-run) |
| 2 | `DENIED` by policy (limit exceeded, unapproved target, or revoked) |
| 3 | Invalid input, malformed policy, or secret leakage detected |
| 4 | Network / RPC / `stellar` CLI execution failure |

## Known Limitations / Mocked Parts

- **No live Testnet execution yet**: When `STELLAR_SECRET_KEY` is not set, `pay` runs in **explicit stub mode** with `"simulated": true`. No fake `tx_hash` or `contract_id` is ever produced.
- **x402 / MPP endpoints are stubbed**: `validate_x402` returns `approved: true, simulated: true` until real endpoints are available.
- **Daily cap is computed from the local audit log**, not enforced on-chain.
- **Soroban smart contract** (on-chain budget enforcement) is listed as optional bonus in the PRD and not yet implemented.
- **TUI watch mode** (`tail --watch`) compiles but requires a terminal; headless CI runs will skip it.

## License

MIT — see LICENSE (if added).
