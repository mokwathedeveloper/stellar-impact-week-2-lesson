#![no_std]

use soroban_sdk::{contract, contractimpl, symbol_short, Env, Symbol};

// ─── What Is a Contract? ─────────────────────────────────────────────────────
//
// #[contract] marks a plain unit struct as a Soroban smart contract.
// A unit struct has no fields — it is just a named type used as a handle.
// Every public function inside its #[contractimpl] block becomes a callable
// entry point on-chain once the contract is deployed.
//
// Think of the struct as the "name plate" on the door, and #[contractimpl]
// as everything that happens inside the room.

#[contract]
pub struct CounterContract;

// ─── Storage Key ─────────────────────────────────────────────────────────────
//
// symbol_short! creates a compact on-chain key (up to 9 characters).
// Every value stored in Soroban lives at a key — just like a HashMap.
// Here our key is the symbol "COUNT" and the value stored there is a u32.

const COUNT: Symbol = symbol_short!("COUNT");

// ─── Contract Implementation ─────────────────────────────────────────────────
//
// #[contractimpl] is placed on the impl block — not on the struct.
// It tells the Soroban SDK to expose every pub fn here as a contract function.
// The first argument of every function MUST be `env: Env`.
// Env is the Soroban environment — your gateway to storage, events,
// ledger info, and everything the host provides.

#[contractimpl]
impl CounterContract {
    /// Increments the on-chain counter by 1 and returns the new value.
    ///
    /// Storage used: INSTANCE — tied to the contract's own lifetime.
    /// Best for contract-level state like configs and counters.
    ///
    /// How it works step by step:
    /// 1. Read the current count from instance storage (default 0 if not set).
    /// 2. Add 1 to get the new count.
    /// 3. Write the new count back to instance storage.
    /// 4. Return the new count.
    pub fn increment(env: Env) -> u32 {
        // Step 1: Read current count. unwrap_or(0) means "if nothing is stored
        // yet, treat it as zero" — safe default, no panic.
        let count: u32 = env.storage().instance().get(&COUNT).unwrap_or(0);

        // Step 2: Calculate the new value
        let new_count = count + 1;

        // Step 3: Persist the new value back to instance storage
        env.storage().instance().set(&COUNT, &new_count);

        // Step 4: Return the new count
        new_count
    }

    /// Returns the current counter value without changing it.
    pub fn get(env: Env) -> u32 {
        env.storage().instance().get(&COUNT).unwrap_or(0)
    }

    /// Resets the counter back to zero.
    pub fn reset(env: Env) {
        env.storage().instance().set(&COUNT, &0u32);
    }
}

// ─── Storage Types — Summary ─────────────────────────────────────────────────
//
// Soroban has THREE storage types. Choosing the right one matters:
//
// ┌───────────────┬──────────────────────────────┬──────────────────────────┐
// │ Storage Type  │ Lifetime                     │ Best Used For            │
// ├───────────────┼──────────────────────────────┼──────────────────────────┤
// │ persistent()  │ Indefinite (you pay rent)    │ User balances, ownership │
// │ instance()    │ Tied to contract lifetime    │ Configs, counters, admin │
// │ temporary()   │ Expires after TTL (cheapest) │ Nonces, caches           │
// └───────────────┴──────────────────────────────┴──────────────────────────┘
//
// In this contract we use instance() because the counter is contract-level
// state — it lives and dies with the contract itself.
//
// In the ChapChap Token (Module 7) we use persistent() for balances and
// allowances because those must survive indefinitely per user.
