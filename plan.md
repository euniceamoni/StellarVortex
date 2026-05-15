# StellarVortex — Wave Program Contributor Plan

The Wave Program rewards open-source contributors through Drips streams. Maintainers post scoped issues; contributors pick them up during sprint cycles and earn a share of the project's Drips funding.

---

## How the Wave Works

1. **Maintainer posts a scoped issue** — tagged `wave`, sized S/M/L, with a clear acceptance criterion.
2. **Contributor claims it** — comment on the issue to signal intent; one contributor per issue.
3. **Sprint window** — 2-week cycles. Unfinished work is unassigned at cycle end so others can pick it up.
4. **PR merged → reward flows** — merged PRs trigger a Drips split to the contributor's wallet.

---

## Open Wave Issues

### 🔴 High Priority

**[Wave #3] DEX Router Integration** `L` `core`
Wire the real Soroban DEX router call inside `execute_batch`. Replace the TODO stub with a call to the Stellar AMM or CLOB, passing `min_out` for slippage protection. Acceptance: `execute_batch` performs an actual token swap in a testnet integration test.

**[Wave #5] Slippage Tolerance Parameter** `M` `core`
Add a `min_out: i128` parameter to `execute_batch`. The batch should abort (not panic — return an error) if the DEX quote falls below `min_out`. Acceptance: unit test covering the abort path.

### 🟡 Medium Priority

**[Wave #7] Multi-Asset Output** `L` `feature`
Allow the pool to accept deposits toward multiple output assets simultaneously. Each depositor specifies their target asset at deposit time. Acceptance: two concurrent batches (XLM and BTC) settle independently in tests.

**[Wave #9] Keeper Incentive** `M` `feature`
Reward the address that calls `execute_batch` with a small fixed fee (e.g., 0.1% of pool) taken before pro-rata distribution. Acceptance: keeper fee is deducted and transferred before `BatchOutput` is recorded.

**[Wave #11] Event Emission** `S` `dx`
Emit Soroban events for `Deposited`, `BatchExecuted`, and `Claimed` so indexers can track activity without reading raw storage. Acceptance: events appear in testnet transaction metadata.

### 🟢 Good First Issues

**[Wave #13] Expand Test Coverage** `S` `testing`
Add tests for: deposit by multiple users, correct pro-rata split, claim-after-claim reverts, and batch interval enforcement. Target: ≥ 80% line coverage via `cargo tarpaulin`.

**[Wave #15] CLI Deploy Script** `S` `dx`
Write a `scripts/deploy.sh` that builds the WASM, deploys to testnet, and calls `initialize` in one command. Acceptance: runs end-to-end on a clean machine with `soroban-cli` installed.

**[Wave #17] Documentation Pass** `S` `docs`
Add inline `///` doc comments to every public function in `lib.rs`. Write a `ARCHITECTURE.md` explaining the storage layout and batch lifecycle with a sequence diagram. Acceptance: `cargo doc` builds without warnings.

---

## Types of Work We Post

| Category | Description | Typical Size |
|---|---|---|
| **Core bug fixes** | Incorrect pro-rata math, auth bypass, storage key collisions | S–M |
| **New features** | Slippage params, multi-asset, keeper incentives | M–L |
| **DEX integrations** | Wiring router calls, testing against forked state | L |
| **Testing** | Unit tests, integration tests, fuzz targets | S–M |
| **Documentation** | Inline docs, architecture guides, tutorials | S |
| **DevX / tooling** | Deploy scripts, CI workflows, local dev setup | S–M |

---

## Contribution Guidelines

- Fork the repo, branch off `main` with the pattern `wave/<issue-number>-short-desc`.
- Keep PRs focused — one Wave issue per PR.
- All new code must have at least one test.
- Run `cargo clippy -- -D warnings` and `cargo fmt` before opening a PR.
- Tag the issue number in your PR title: `[Wave #3] DEX router integration`.

---

## Reward Structure

Rewards are streamed via Drips proportional to issue size:

| Size | Drips Weight |
|---|---|
| S | 1× |
| M | 2× |
| L | 4× |

Weights are reviewed each sprint. Maintainers reserve the right to adjust sizing before a sprint opens.

---

## Contact

Open a GitHub Discussion or reach out in the Stellar Developer Discord `#stellar-vortex` channel.
