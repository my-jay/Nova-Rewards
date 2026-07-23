//! # Reward Pool Contract
//!
//! A shared liquidity pool for the Nova Rewards protocol.
//! Merchants deposit Nova tokens; the admin withdraws on behalf of users.
//! A configurable fee (in basis points) is deducted on every withdrawal
//! and forwarded to a treasury address.
//!
//! ## Fee calculation
//! ```text
//! fee = gross_amount * fee_bps / 10_000
//! net  = gross_amount - fee
//! ```
//! When `fee_bps = 0` the treasury transfer is skipped entirely.
//!
//! ## Events
//! | topics                          | data                           |
//! |---------------------------------|--------------------------------|
//! | `("rwd_pool", "deposited")`     | `(from, amount)`               |
//! | `("rwd_pool", "withdrawn")`     | `(to, net_amount)`             |
//! | `("rwd_pool", "fee_collected")` | `(gross, fee, net)`            |
//! | `("rwd_pool", "fee_updated")`   | `(old_bps, new_bps)`           |
//! | `("rwd_pool", "treas_updated")` | `(new_treasury)`               |
//! | `("rwd_pool", "limit_set")`     | `(new_limit)`                  |

#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, Address, Env, IntoVal,
    Symbol,
};

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum PoolError {
    AlreadyInitialized  = 1,
    Unauthorized        = 2,
    PoolLocked          = 3,
    InsufficientBalance = 4,
    InvalidAmount       = 5,
    InvalidFeeBps       = 6,
}

// ---------------------------------------------------------------------------
// Storage keys
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Address authorised to call admin functions.
    Admin,
    /// Address of the Nova token contract.
    NovaToken,
    /// Internal accounting: total tokens held by this contract.
    Balance,
    /// Per-wallet daily withdrawal usage. Value: DailyUsage struct.
    DailyUsage(Address),
    /// Per-wallet daily withdrawal cap (in token units).
    DailyLimit,
    /// Timestamp (unix seconds) before which withdrawals are blocked.
    LockedUntil,
    /// Fee in basis points (0–10 000). Default 0.
    FeeBps,
    /// Treasury address that receives fee tokens.
    Treasury,
    /// Guards against double-initialisation.
    Initialized,
}

// ---------------------------------------------------------------------------
// Daily usage tracker
// ---------------------------------------------------------------------------

#[contracttype]
#[derive(Clone, Default)]
pub struct DailyUsage {
    pub window_start: u64,
    pub amount: i128,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct RewardPoolContract;

#[contractimpl]
impl RewardPoolContract {
    // ── Initialisation ───────────────────────────────────────────────────────

    /// Initialises the pool. May only be called once.
    ///
    /// # Parameters
    /// - `admin`      – Address authorised to call admin functions.
    /// - `nova_token` – Address of the Nova token contract.
    pub fn initialize(env: Env, admin: Address, nova_token: Address) -> Result<(), PoolError> {
        if env.storage().instance().has(&DataKey::Initialized) {
            return Err(PoolError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Initialized, &true);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NovaToken, &nova_token);
        env.storage().instance().set(&DataKey::Balance, &0i128);
        env.storage().instance().set(&DataKey::DailyLimit, &i128::MAX);
        env.storage().instance().set(&DataKey::LockedUntil, &0u64);
        env.storage().instance().set(&DataKey::FeeBps, &0u32);
        Ok(())
    }

    // ── Admin: fee / treasury management ─────────────────────────────────────

    /// Updates the fee rate. Admin-only. `new_bps` must be ≤ 10 000.
    pub fn update_fee(env: Env, new_bps: u32) -> Result<(), PoolError> {
        Self::require_admin(&env)?;
        if new_bps > 10_000 {
            return Err(PoolError::InvalidFeeBps);
        }
        let old_bps: u32 = env.storage().instance().get(&DataKey::FeeBps).unwrap_or(0);
        env.storage().instance().set(&DataKey::FeeBps, &new_bps);
        env.events().publish(
            (symbol_short!("rwd_pool"), symbol_short!("fee_upd")),
            (old_bps, new_bps),
        );
        Ok(())
    }

    /// Updates the treasury address. Admin-only.
    pub fn update_treasury(env: Env, new_treasury: Address) -> Result<(), PoolError> {
        Self::require_admin(&env)?;
        env.storage().instance().set(&DataKey::Treasury, &new_treasury);
        env.events().publish(
            (symbol_short!("rwd_pool"), symbol_short!("treas_upd")),
            new_treasury,
        );
        Ok(())
    }

    /// Returns the balance held by the treasury address (live token balance).
    pub fn get_treasury_balance(env: Env) -> i128 {
        let treasury: Option<Address> = env.storage().instance().get(&DataKey::Treasury);
        let nova_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::NovaToken)
            .expect("nova token not set");
        match treasury {
            None => 0,
            Some(t) => env.invoke_contract::<i128>(
                &nova_token,
                &Symbol::new(&env, "balance"),
                soroban_sdk::vec![&env, t.into_val(&env)],
            ),
        }
    }

    // ── Admin: daily limit ────────────────────────────────────────────────────

    /// Sets the per-wallet daily withdrawal cap. Admin-only.
    pub fn set_daily_limit(env: Env, limit: i128) -> Result<(), PoolError> {
        Self::require_admin(&env)?;
        if limit <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        env.storage().instance().set(&DataKey::DailyLimit, &limit);
        env.events().publish(
            (symbol_short!("rwd_pool"), symbol_short!("limit_set")),
            limit,
        );
        Ok(())
    }

    // ── Deposit ───────────────────────────────────────────────────────────────

    /// Deposits Nova tokens from `from` into the pool.
    ///
    /// # Events
    /// Emits `("rwd_pool", "deposited")` with data `(from, amount)`.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), PoolError> {
        from.require_auth();
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let nova_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::NovaToken)
            .expect("nova token not set");

        let _: () = env.invoke_contract(
            &nova_token,
            &Symbol::new(&env, "transfer"),
            soroban_sdk::vec![
                &env,
                from.clone().into_val(&env),
                env.current_contract_address().into_val(&env),
                amount.into_val(&env),
            ],
        );

        let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        env.storage().instance().set(&DataKey::Balance, &(balance + amount));

        env.events().publish(
            (symbol_short!("rwd_pool"), symbol_short!("deposited")),
            (from, amount),
        );
        Ok(())
    }

    // ── Withdraw ──────────────────────────────────────────────────────────────

    /// Withdraws `gross_amount` tokens to `to`. Admin-only.
    ///
    /// Fee is computed as `gross * fee_bps / 10_000` and sent to the treasury.
    /// The net amount (`gross - fee`) is sent to `to`.
    ///
    /// # Events
    /// - `("rwd_pool", "fee_collected")` with `(gross, fee, net)` — only when fee > 0.
    /// - `("rwd_pool", "withdrawn")` with `(to, net)`.
    pub fn withdraw(env: Env, to: Address, gross_amount: i128) -> Result<(), PoolError> {
        Self::require_admin(&env)?;
        if gross_amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }

        // Lock check
        let locked_until: u64 = env.storage().instance().get(&DataKey::LockedUntil).unwrap_or(0);
        if env.ledger().timestamp() < locked_until {
            return Err(PoolError::PoolLocked);
        }

        // Balance check
        let balance: i128 = env.storage().instance().get(&DataKey::Balance).unwrap_or(0);
        if balance < gross_amount {
            return Err(PoolError::InsufficientBalance);
        }

        // Fee calculation
        let fee_bps: u32 = env.storage().instance().get(&DataKey::FeeBps).unwrap_or(0);
        let fee: i128 = if fee_bps > 0 {
            (gross_amount * fee_bps as i128) / 10_000
        } else {
            0
        };
        let net: i128 = gross_amount - fee;

        let nova_token: Address = env
            .storage()
            .instance()
            .get(&DataKey::NovaToken)
            .expect("nova token not set");

        // Transfer net to recipient
        let _: () = env.invoke_contract(
            &nova_token,
            &Symbol::new(&env, "transfer"),
            soroban_sdk::vec![
                &env,
                env.current_contract_address().into_val(&env),
                to.clone().into_val(&env),
                net.into_val(&env),
            ],
        );

        // Transfer fee to treasury (if any)
        if fee > 0 {
            let treasury: Address = env
                .storage()
                .instance()
                .get(&DataKey::Treasury)
                .expect("treasury not set");
            let _: () = env.invoke_contract(
                &nova_token,
                &Symbol::new(&env, "transfer"),
                soroban_sdk::vec![
                    &env,
                    env.current_contract_address().into_val(&env),
                    treasury.into_val(&env),
                    fee.into_val(&env),
                ],
            );
            env.events().publish(
                (symbol_short!("rwd_pool"), symbol_short!("fee_coll")),
                (gross_amount, fee, net),
            );
        }

        // Update internal balance
        env.storage().instance().set(&DataKey::Balance, &(balance - gross_amount));

        env.events().publish(
            (symbol_short!("rwd_pool"), symbol_short!("withdrawn")),
            (to, net),
        );
        Ok(())
    }

    // ── View functions ────────────────────────────────────────────────────────

    pub fn get_balance(env: Env) -> i128 {
        env.storage().instance().get(&DataKey::Balance).unwrap_or(0)
    }

    pub fn get_locked_until(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::LockedUntil).unwrap_or(0)
    }

    pub fn get_fee_bps(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::FeeBps).unwrap_or(0)
    }

    // ── Private helpers ───────────────────────────────────────────────────────

    fn require_admin(env: &Env) -> Result<(), PoolError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(PoolError::Unauthorized)?;
        admin.require_auth();
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup() -> (Env, Address, Address, soroban_sdk::Address, RewardPoolContractClient<'static>) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let token = Address::generate(&env);
        let id = env.register(RewardPoolContract, ());
        let client = RewardPoolContractClient::new(&env, &id);
        client.initialize(&admin, &token);
        (env, admin, token, id, client)
    }

    #[test]
    fn test_initialize() {
        let (_env, _admin, _token, _id, client) = setup();
        assert_eq!(client.get_locked_until(), 0);
        assert_eq!(client.get_fee_bps(), 0);
        assert_eq!(client.get_balance(), 0);
    }

    #[test]
    fn test_double_initialize_blocked() {
        let (env, admin, token, id, _) = setup();
        let client = RewardPoolContractClient::new(&env, &id);
        let result = client.try_initialize(&admin, &token);
        assert_eq!(result, Err(Ok(PoolError::AlreadyInitialized)));
    }

    #[test]
    fn test_update_fee_valid() {
        let (_env, _admin, _token, _id, client) = setup();
        client.update_fee(&500u32); // 5%
        assert_eq!(client.get_fee_bps(), 500);
    }

    #[test]
    fn test_update_fee_rejects_over_10000() {
        let (_env, _admin, _token, _id, client) = setup();
        let result = client.try_update_fee(&10_001u32);
        assert_eq!(result, Err(Ok(PoolError::InvalidFeeBps)));
    }

    #[test]
    fn test_update_fee_allows_zero() {
        let (_env, _admin, _token, _id, client) = setup();
        client.update_fee(&0u32);
        assert_eq!(client.get_fee_bps(), 0);
    }

    #[test]
    fn test_update_fee_allows_10000() {
        let (_env, _admin, _token, _id, client) = setup();
        client.update_fee(&10_000u32); // 100% fee
        assert_eq!(client.get_fee_bps(), 10_000);
    }

    #[test]
    fn test_deposit_invalid_amount() {
        let (env, _admin, token, id, client) = setup();
        let depositor = Address::generate(&env);
        let result = client.try_deposit(&depositor, &0i128);
        assert_eq!(result, Err(Ok(PoolError::InvalidAmount)));
    }

    #[test]
    fn test_withdraw_insufficient_balance() {
        let (_env, _admin, _token, _id, client) = setup();
        // Pool balance is 0 → should fail
        let recipient = Address::generate(&_env);
        let result = client.try_withdraw(&recipient, &100i128);
        assert_eq!(result, Err(Ok(PoolError::InsufficientBalance)));
    }

    #[test]
    fn test_set_daily_limit() {
        let (_env, _admin, _token, _id, client) = setup();
        client.set_daily_limit(&1_000i128);
        // No public getter for daily limit, but it shouldn't panic
    }
}
