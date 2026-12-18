# AGENTS.md — How AI agents should safely invoke `stellar-guard`

This document describes how autonomous AI agents should call the `stellar-guard` CLI to enforce spending limits, approve destinations, and produce auditable records on Stellar Testnet.

## Invocation pattern

All subcommands return deterministic exit codes. Agents should **always** check the exit code and parse `--json` output when available.

```bash
stellar-guard <command> [--json] [--config policy.toml]
```

## Subcommands for agents

### `policy check` — Dry-run validation

Use before attempting any payment to verify the policy would allow it.

```bash
stellar-guard --json policy check \
  --to "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO" \
  --amount 1.5 \
  --rail direct
```

- Exit `0`: payment would be allowed.
- Exit `2`: payment would be denied by policy.
- Exit `3`: invalid input or malformed policy.

### `pay` — Enforce policy and execute

```bash
stellar-guard --json pay \
  --to "GABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGHIJKLMNO" \
  --amount 1.5 \
  --rail direct
```

- Exit `0`: payment allowed and logged (may be `"simulated": true` if no live Testnet key).
- Exit `2`: denied by policy (limit exceeded, unapproved target, or revoked).
- Exit `4`: network/RPC failure.

### `tail` — Inspect audit history

```bash
stellar-guard --json tail --limit 20
```

Use to check daily spend, remaining budget, and recent blocked attempts.

### `revoke` — Emergency stop

```bash
stellar-guard revoke
```

Immediately sets `revoked = true` in `policy.toml` and appends a revocation event to the audit log. All subsequent `pay` / `policy check` calls return exit `2`.

## Safety rules for agents

1. **Always use `--json`** — Parse structured output instead of human-readable text.
2. **Check exit codes first** — Never proceed if exit code is non-zero.
3. **Respect `simulated: true`** — When `STELLAR_SECRET_KEY` is not set, `pay` runs in stub mode. Do not treat a stubbed `tx_hash` as a real Testnet transaction.
4. **Never embed secrets in commands** — `stellar-guard` redacts `S...` secret keys, mnemonics, and tokens before writing to the audit log or stdout. Never pass a secret key as `--to` or `--amount`.
5. **Check daily spend before large payments** — Use `tail` to verify remaining daily budget against `daily_cap_xlm` in `policy.toml`.

## Example agent flow

```
1. stellar-guard policy check --to <merchant> --amount <xlm> --rail direct
   → exit 0? proceed
   → exit 2? abort, log denial reason
   
2. stellar-guard --json pay --to <merchant> --amount <xlm> --rail direct
   → exit 0 + simulated:true? record as testnet stub, not final settlement
   → exit 0 + simulated:false? real Testnet tx executed
   → exit 2? abort, payment denied by policy
   
3. stellar-guard --json tail --limit 5
   → verify audit log reflects the payment
```

## Configuration

Edit `policy.toml` to set:
- `max_per_tx_xlm` — per-transaction cap
- `daily_cap_xlm` — daily budget
- `allowlist.destinations` — approved Stellar addresses
- `allowlist.x402_domains` — approved x402 domains
- `require_dry_run_above_xlm` — amounts requiring dry-run first
- `revoked` — set to `true` to instantly block all payments
