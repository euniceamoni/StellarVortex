# 🌪️ StellarVortex

> Privacy-lite batch trading for the Stellar DEX. Hide your individual moves in a collective storm.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Built on Stellar](https://img.shields.io/badge/Built%20on-Stellar-blueviolet)](https://stellar.org)
[![Soroban](https://img.shields.io/badge/Smart%20Contract-Soroban-orange)](https://soroban.stellar.org)

---

## The Problem

On a transparent blockchain, every trade is public. A whale placing a 500,000 USDC buy order telegraphs their intent to the entire market — front-runners and sandwich bots extract value before the trade even settles. Retail traders face the same exposure at smaller scale.

StellarVortex solves this by pooling orders together and executing them as a single aggregated swap, making individual trade sizes invisible on-chain.

---

## How It Works

```
  User A ──┐
  User B ──┼──► [ Vortex Pool ] ──► [ Single DEX Swap ] ──► [ Pro-rata Claim ]
  User C ──┘         ▲
                every 100 ledgers
```

1. **Deposit** — Users deposit USDC into the Vortex Pool at any time before the next batch window closes.
2. **The Vortex** — Every 100 ledgers (~8 minutes), any keeper calls `execute_batch`. The contract aggregates all deposits and fires a single high-volume swap on the Stellar DEX.
3. **Claim** — After the batch settles, each user calls `claim` to receive their pro-rata share of the output tokens.

Because the on-chain record shows one large swap rather than many small ones, individual order sizes are hidden in the collective volume.

---

## Architecture

```
contracts/stellar_vortex/
└── src/
    ├── lib.rs       # Contract entry points: initialize, deposit, execute_batch, claim
    └── test.rs      # Unit tests (soroban testutils)
Cargo.toml           # Workspace root
contracts/stellar_vortex/Cargo.toml  # Contract crate (cdylib)
```

### Storage Layout

| Key | Type | Description |
|---|---|---|
| `Admin` | `Address` | Contract owner |
| `Token` | `Address` | Input token (USDC) |
| `BuyPool` | `i128` | Total USDC in current batch |
| `LastBatch` | `u32` | Ledger sequence of last execution |
| `Deposits` | `Map<Address, i128>` | Per-user deposit amounts |
| `BatchOutput` | `i128` | Output tokens received from last swap |
| `Claimable` | `bool` | Whether a settled batch is ready to claim |

---

## Code Walkthrough

### 1. Deposit

Users transfer USDC to the contract. Their contribution is recorded in the `Deposits` map.

```rust
pub fn deposit(env: Env, user: Address, amount: i128) {
    user.require_auth();
    assert!(amount > 0, "amount must be positive");

    let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    token::Client::new(&env, &token)
        .transfer(&user, &env.current_contract_address(), &amount);

    let pool: i128 = env.storage().instance().get(&DataKey::BuyPool).unwrap_or(0);
    env.storage().instance().set(&DataKey::BuyPool, &(pool + amount));

    // Record per-user share
    let mut deposits: Map<Address, i128> = env.storage().instance()
        .get(&DataKey::Deposits).unwrap_or(Map::new(&env));
    let prev = deposits.get(user.clone()).unwrap_or(0);
    deposits.set(user, prev + amount);
    env.storage().instance().set(&DataKey::Deposits, &deposits);
}
```

### 2. Batch Execution

The core privacy mechanism. One call, one swap, all depositors hidden inside it.

```rust
pub fn execute_batch(env: Env, dex_contract: Address, asset_out: Address) {
    let last: u32 = env.storage().instance().get(&DataKey::LastBatch).unwrap();
    assert!(env.ledger().sequence() >= last + BATCH_INTERVAL, "interval not reached");

    let total_buy: i128 = env.storage().instance().get(&DataKey::BuyPool).unwrap_or(0);
    assert!(total_buy > 0, "empty pool");

    // Snapshot output balance before swap
    let out_client = token::Client::new(&env, &asset_out);
    let before = out_client.balance(&env.current_contract_address());

    // ── Single aggregated swap prevents sandwich attacks ──────────────────
    // TODO (Wave issue #3): dex_router::swap(&env, &token_in, &asset_out, total_buy, min_out);

    let received = out_client.balance(&env.current_contract_address()) - before;

    env.storage().instance().set(&DataKey::BatchOutput, &received);
    env.storage().instance().set(&DataKey::BuyPool, &0_i128);
    env.storage().instance().set(&DataKey::LastBatch, &env.ledger().sequence());
    env.storage().instance().set(&DataKey::Claimable, &true);
}
```

### 3. Pro-rata Claim

Each user's payout is proportional to their share of the total pool.

```rust
pub fn claim(env: Env, user: Address, asset_out: Address) -> i128 {
    user.require_auth();
    // user_payout = (user_deposit / total_deposited) * batch_output
    let payout = (user_deposit * batch_output) / total_deposited;
    token::Client::new(&env, &asset_out)
        .transfer(&env.current_contract_address(), &user, &payout);
    payout
}
```

---

## Security Properties

- **No admin withdrawal** — the admin cannot pull user funds; only depositors can claim.
- **Auth-gated mutations** — `deposit` and `claim` require `require_auth()` from the caller.
- **Double-claim prevention** — user deposit is zeroed on claim before the transfer executes.
- **Batch gate** — `execute_batch` enforces the ledger interval; it cannot be spammed.
- **Sandwich resistance** — aggregated volume makes per-user order size unobservable.

---

## Getting Started

**Prerequisites:** Rust `1.74+`, `soroban-cli 21.x`

```bash
# Build
cargo build --release --target wasm32-unknown-unknown

# Run tests
cargo test

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/stellar_vortex.wasm \
  --network testnet

# Initialize
soroban contract invoke --id <CONTRACT_ID> --network testnet \
  -- initialize --admin <ADMIN_ADDR> --token <USDC_ADDR>
```

---

## Roadmap

| Status | Feature |
|---|---|
| ✅ | Deposit, batch execution skeleton, pro-rata claim |
| ✅ | Auth guards, double-claim prevention |
| 🔧 | DEX router integration (Wave issue #3) |
| 📋 | Slippage tolerance parameter |
| 📋 | Multi-asset output support |
| 📋 | Frontend UI |

---

## Contributing

See [plan.md](plan.md) for the Wave Program contributor guide — open issues, sprint cycles, and how to get rewarded for your work.

---

## License

MIT
