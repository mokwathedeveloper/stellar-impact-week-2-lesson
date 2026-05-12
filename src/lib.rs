#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Address, Env, String,
};

// ─── Allowance Value ─────────────────────────────────────────────────────────
// Stores both the approved amount and the ledger number at which it expires.
// This matches the SEP-41 standard: allowances are time-bounded by ledger.

#[contracttype]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

// ─── Storage Keys ────────────────────────────────────────────────────────────
// Each variant maps to a unique slot in the contract's persistent storage.

#[contracttype]
pub enum DataKey {
    Balance(Address),           // Stores the token balance of an address
    Allowance(Address, Address), // Stores the allowance: (owner, spender)
    Initialized,                // Flag to prevent re-initialization
}

// ─── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct ChapChapToken;

// ─── Internal Helpers ────────────────────────────────────────────────────────
// These are private functions used internally to keep the main logic clean.

/// Returns the balance of `addr`, defaulting to 0 if not set.
fn get_balance(env: &Env, addr: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Balance(addr.clone()))
        .unwrap_or(0)
}

/// Writes the balance of `addr` to persistent storage.
fn set_balance(env: &Env, addr: &Address, amount: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::Balance(addr.clone()), &amount);
}

/// Returns the allowance for (owner, spender).
/// Returns 0 if no allowance is set OR if the allowance has expired.
/// The expiration is checked against the current ledger sequence number.
fn get_allowance(env: &Env, owner: &Address, spender: &Address) -> i128 {
    let key = DataKey::Allowance(owner.clone(), spender.clone());
    match env.storage().persistent().get::<DataKey, AllowanceValue>(&key) {
        Some(allowance) => {
            // If the current ledger is past the expiration, the allowance is gone
            if env.ledger().sequence() > allowance.expiration_ledger {
                0
            } else {
                allowance.amount
            }
        }
        None => 0,
    }
}

/// Writes the allowance for (owner, spender) to persistent storage.
fn set_allowance(
    env: &Env,
    owner: &Address,
    spender: &Address,
    amount: i128,
    expiration_ledger: u32,
) {
    let key = DataKey::Allowance(owner.clone(), spender.clone());
    env.storage()
        .persistent()
        .set(&key, &AllowanceValue { amount, expiration_ledger });
}

/// Panics if `amount` is negative. All token amounts must be zero or positive.
fn require_non_negative(amount: i128) {
    if amount < 0 {
        panic!("amount must not be negative");
    }
}

/// Panics if the contract has not been initialized yet.
fn require_initialized(env: &Env) {
    if !env.storage().instance().has(&DataKey::Initialized) {
        panic!("contract not initialized");
    }
}

// ─── Contract Implementation ─────────────────────────────────────────────────

#[contractimpl]
impl ChapChapToken {
    /// Initializes the ChapChap Token contract.
    ///
    /// Mints the entire `total_supply` to the `admin` address.
    /// This function can only be called once. Calling it again will panic.
    ///
    /// # Arguments
    /// - `admin`        — The address that receives the initial total supply.
    /// - `total_supply` — The total number of tokens to mint (in smallest units).
    pub fn initialize(env: Env, admin: Address, total_supply: i128) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("contract already initialized");
        }
        require_non_negative(total_supply);

        // Mark the contract as initialized so this function cannot run again
        env.storage().instance().set(&DataKey::Initialized, &true);

        // Credit the full supply to the admin address
        set_balance(&env, &admin, total_supply);

        // Emit a mint event so indexers and explorers can track the initial supply
        env.events().publish(
            (symbol_short!("mint"), admin.clone()),
            total_supply,
        );
    }

    /// Returns the token balance of the given address.
    ///
    /// # Arguments
    /// - `addr` — The address to query.
    pub fn balance(env: Env, addr: Address) -> i128 {
        require_initialized(&env);
        get_balance(&env, &addr)
    }

    /// Transfers `amount` tokens from `from` to `to`.
    ///
    /// Requires `from` to authorize this call.
    /// Panics if `from` has insufficient balance or `amount` is negative.
    ///
    /// # Arguments
    /// - `from`   — The sender's address.
    /// - `to`     — The recipient's address.
    /// - `amount` — The number of tokens to transfer.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        require_initialized(&env);
        from.require_auth();
        require_non_negative(amount);

        let from_balance = get_balance(&env, &from);
        if from_balance < amount {
            panic!("insufficient balance");
        }

        set_balance(&env, &from, from_balance - amount);
        set_balance(&env, &to, get_balance(&env, &to) + amount);

        // Emit a transfer event for on-chain tracking
        env.events().publish(
            (symbol_short!("transfer"), from.clone(), to.clone()),
            amount,
        );
    }

    /// Approves `spender` to spend up to `amount` tokens on behalf of `from`.
    ///
    /// This OVERWRITES any existing allowance. See the README for the safe
    /// pattern to update an allowance without a race condition.
    ///
    /// Requires `from` to authorize this call.
    ///
    /// # Arguments
    /// - `from`               — The token owner granting the allowance.
    /// - `spender`            — The address being granted spending rights.
    /// - `amount`             — The maximum number of tokens `spender` may spend.
    /// - `expiration_ledger`  — The ledger number at which this allowance expires.
    ///                          Must be >= current ledger, unless `amount` is 0.
    pub fn approve(
        env: Env,
        from: Address,
        spender: Address,
        amount: i128,
        expiration_ledger: u32,
    ) {
        require_initialized(&env);
        from.require_auth();
        require_non_negative(amount);

        // Per SEP-41: expiration_ledger cannot be in the past unless amount is 0
        if amount > 0 && expiration_ledger < env.ledger().sequence() {
            panic!("expiration_ledger must not be in the past");
        }

        set_allowance(&env, &from, &spender, amount, expiration_ledger);

        // Emit an approve event so the spender and indexers are notified
        env.events().publish(
            (symbol_short!("approve"), from.clone(), spender.clone()),
            (amount, expiration_ledger),
        );
    }

    /// Returns the remaining allowance that `spender` can use on behalf of `owner`.
    /// Returns 0 if no allowance exists or if the allowance has expired.
    ///
    /// # Arguments
    /// - `owner`   — The address that granted the allowance.
    /// - `spender` — The address that was granted spending rights.
    pub fn allowance(env: Env, owner: Address, spender: Address) -> i128 {
        require_initialized(&env);
        get_allowance(&env, &owner, &spender)
    }

    /// Transfers `amount` tokens from `from` to `to` using `spender`'s allowance.
    ///
    /// Requires `spender` to authorize this call.
    /// Panics if the allowance or balance is insufficient, or `amount` is negative.
    ///
    /// # Arguments
    /// - `spender` — The address spending the allowance.
    /// - `from`    — The token owner whose balance is debited.
    /// - `to`      — The recipient's address.
    /// - `amount`  — The number of tokens to transfer.
    pub fn transfer_from(
        env: Env,
        spender: Address,
        from: Address,
        to: Address,
        amount: i128,
    ) {
        require_initialized(&env);
        spender.require_auth();
        require_non_negative(amount);

        let current_allowance = get_allowance(&env, &from, &spender);
        if current_allowance < amount {
            panic!("insufficient allowance");
        }

        let from_balance = get_balance(&env, &from);
        if from_balance < amount {
            panic!("insufficient balance");
        }

        // Deduct from allowance and balance, then credit the recipient
        // Preserve the existing expiration_ledger when reducing the allowance
        let expiration_ledger = env
            .storage()
            .persistent()
            .get::<DataKey, AllowanceValue>(&DataKey::Allowance(from.clone(), spender.clone()))
            .map(|a| a.expiration_ledger)
            .unwrap_or(0);
        set_allowance(&env, &from, &spender, current_allowance - amount, expiration_ledger);
        set_balance(&env, &from, from_balance - amount);
        set_balance(&env, &to, get_balance(&env, &to) + amount);

        // Emit a transfer event for on-chain tracking
        env.events().publish(
            (symbol_short!("transfer"), from.clone(), to.clone()),
            amount,
        );
    }

    /// Burns (permanently destroys) `amount` tokens from `from`'s balance.
    ///
    /// Requires `from` to authorize this call.
    /// Panics if `from` has insufficient balance or `amount` is negative.
    ///
    /// # Arguments
    /// - `from`   — The address whose tokens are burned.
    /// - `amount` — The number of tokens to destroy.
    pub fn burn(env: Env, from: Address, amount: i128) {
        require_initialized(&env);
        from.require_auth();
        require_non_negative(amount);

        let from_balance = get_balance(&env, &from);
        if from_balance < amount {
            panic!("insufficient balance");
        }

        set_balance(&env, &from, from_balance - amount);

        // Emit a burn event to record the supply reduction
        env.events().publish(
            (symbol_short!("burn"), from.clone()),
            amount,
        );
    }

    /// Burns `amount` tokens from `from`'s balance using `spender`'s allowance.
    ///
    /// Requires `spender` to authorize this call.
    /// Panics if the allowance or balance is insufficient, or `amount` is negative.
    ///
    /// # Arguments
    /// - `spender` — The address spending the allowance to burn tokens.
    /// - `from`    — The token owner whose balance is burned.
    /// - `amount`  — The number of tokens to destroy.
    pub fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        require_initialized(&env);
        spender.require_auth();
        require_non_negative(amount);

        let current_allowance = get_allowance(&env, &from, &spender);
        if current_allowance < amount {
            panic!("insufficient allowance");
        }

        let from_balance = get_balance(&env, &from);
        if from_balance < amount {
            panic!("insufficient balance");
        }

        // Deduct from both allowance and balance — tokens are destroyed
        // Preserve the existing expiration_ledger when reducing the allowance
        let expiration_ledger = env
            .storage()
            .persistent()
            .get::<DataKey, AllowanceValue>(&DataKey::Allowance(from.clone(), spender.clone()))
            .map(|a| a.expiration_ledger)
            .unwrap_or(0);
        set_allowance(&env, &from, &spender, current_allowance - amount, expiration_ledger);
        set_balance(&env, &from, from_balance - amount);

        // Emit a burn event to record the supply reduction
        env.events().publish(
            (symbol_short!("burn"), from.clone()),
            amount,
        );
    }

    /// Returns the number of decimal places used by this token.
    /// ChapChap Token uses 7 decimals, matching Stellar's native precision.
    pub fn decimals(_env: Env) -> u32 {
        7
    }

    /// Returns the full name of the token: "ChapChap Token".
    pub fn name(env: Env) -> String {
        String::from_str(&env, "ChapChap Token")
    }

    /// Returns the ticker symbol of the token: "CCT".
    pub fn symbol(env: Env) -> String {
        String::from_str(&env, "CCT")
    }
}
