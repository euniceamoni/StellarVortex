#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Map,
};

// ── Storage Keys ────────────────────────────────────────────────────────────

#[contracttype]
pub enum DataKey {
    Admin,
    Token,          // USDC token contract address
    BuyPool,        // total USDC deposited this batch
    LastBatch,      // ledger number of last execution
    Deposits,       // Map<Address, i128>
    BatchOutput,    // total tokens received from last swap
    Claimable,      // bool — batch settled, claims open
}

const BATCH_INTERVAL: u32 = 100; // ledgers between executions

// ── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct StellarVortex;

#[contractimpl]
impl StellarVortex {
    // ── Admin: initialise once ───────────────────────────────────────────

    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialised");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::BuyPool, &0_i128);
        env.storage().instance().set(&DataKey::LastBatch, &env.ledger().sequence());
        env.storage().instance().set(&DataKey::Claimable, &false);
        env.storage().instance().set(&DataKey::Deposits, &Map::<Address, i128>::new(&env));
    }

    // ── User: deposit USDC into the current batch ────────────────────────

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth();
        assert!(amount > 0, "amount must be positive");

        // Transfer USDC from user → contract
        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let client = token::Client::new(&env, &token);
        client.transfer(&user, &env.current_contract_address(), &amount);

        // Update pool total
        let pool: i128 = env.storage().instance().get(&DataKey::BuyPool).unwrap_or(0);
        env.storage().instance().set(&DataKey::BuyPool, &(pool + amount));

        // Record individual deposit
        let mut deposits: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&DataKey::Deposits)
            .unwrap_or(Map::new(&env));
        let prev = deposits.get(user.clone()).unwrap_or(0);
        deposits.set(user, prev + amount);
        env.storage().instance().set(&DataKey::Deposits, &deposits);
    }

    // ── Keeper / anyone: execute batch every BATCH_INTERVAL ledgers ──────

    pub fn execute_batch(env: Env, dex_contract: Address, asset_out: Address) {
        let last: u32 = env.storage().instance().get(&DataKey::LastBatch).unwrap();
        let now = env.ledger().sequence();
        assert!(now >= last + BATCH_INTERVAL, "batch interval not reached");

        let total_buy: i128 = env.storage().instance().get(&DataKey::BuyPool).unwrap_or(0);
        assert!(total_buy > 0, "empty pool");

        // Record pre-swap balance of output asset
        let out_client = token::Client::new(&env, &asset_out);
        let before = out_client.balance(&env.current_contract_address());

        // ── Single aggregated swap on the Stellar DEX ────────────────────
        // One large swap hides individual order sizes → privacy-lite
        // and reduces per-trade slippage for all depositors.
        let token: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let dex = token::Client::new(&env, &dex_contract); // placeholder; real impl calls DEX router
        let _ = (dex, token); // suppress unused warnings until DEX client is wired

        // TODO (Wave issue #3): integrate soroban-dex-router call here
        // dex_router::swap(&env, &token_in, &asset_out, total_buy, min_out);

        let after = out_client.balance(&env.current_contract_address());
        let received = after - before;

        // Settle state
        env.storage().instance().set(&DataKey::BatchOutput, &received);
        env.storage().instance().set(&DataKey::BuyPool, &0_i128);
        env.storage().instance().set(&DataKey::LastBatch, &now);
        env.storage().instance().set(&DataKey::Claimable, &true);
    }

    // ── User: claim pro-rata share of batch output ───────────────────────

    pub fn claim(env: Env, user: Address, asset_out: Address) -> i128 {
        user.require_auth();
        let claimable: bool = env.storage().instance().get(&DataKey::Claimable).unwrap_or(false);
        assert!(claimable, "no settled batch to claim");

        let deposits: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&DataKey::Deposits)
            .unwrap_or(Map::new(&env));

        let user_deposit = deposits.get(user.clone()).unwrap_or(0);
        assert!(user_deposit > 0, "nothing to claim");

        // Pro-rata: user_share = (user_deposit / total_deposited) * batch_output
        let total_deposited: i128 = deposits.values().iter().fold(0, |acc, v| acc + v);
        let batch_output: i128 = env.storage().instance().get(&DataKey::BatchOutput).unwrap_or(0);
        let payout = (user_deposit * batch_output) / total_deposited;

        // Zero out user deposit so they can't double-claim
        let mut deposits_mut = deposits;
        deposits_mut.set(user.clone(), 0);
        env.storage().instance().set(&DataKey::Deposits, &deposits_mut);

        // Transfer output tokens to user
        let out_client = token::Client::new(&env, &asset_out);
        out_client.transfer(&env.current_contract_address(), &user, &payout);

        payout
    }

    // ── View helpers ─────────────────────────────────────────────────────

    pub fn pool_size(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::BuyPool).unwrap_or(0)
    }

    pub fn next_batch_at(env: Env) -> u32 {
        let last: u32 = env.storage().instance().get(&DataKey::LastBatch).unwrap_or(0);
        last + BATCH_INTERVAL
    }

    pub fn user_deposit(env: Env, user: Address) -> i128 {
        let deposits: Map<Address, i128> = env
            .storage()
            .instance()
            .get(&DataKey::Deposits)
            .unwrap_or(Map::new(&env));
        deposits.get(user).unwrap_or(0)
    }
}
