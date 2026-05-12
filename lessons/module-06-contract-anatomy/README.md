# Module 06 — Contract Anatomy

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Stellar](https://img.shields.io/badge/Stellar-7D00FF?style=for-the-badge&logo=stellar&logoColor=white)
![Soroban](https://img.shields.io/badge/Soroban-FF6B35?style=for-the-badge&logo=stellar&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white)

A beginner-friendly counter contract that teaches the core anatomy of every
Soroban smart contract — macros, the Env, storage types, and how public
functions become on-chain entry points.

---

## What You Will Learn

- What `#[contract]` does and why the struct has no fields
- What `#[contractimpl]` does and how it differs from a normal Rust `impl`
- Why every Soroban function takes `env: Env` as its first argument
- What `symbol_short!` is and how key-value storage works
- The difference between `persistent`, `instance`, and `temporary` storage
- How `unwrap_or` gives safe defaults without panicking

---

## The Three Key Macros

### `#[contract]`

Marks a plain unit struct as a Soroban smart contract.

```rust
#[contract]
pub struct CounterContract;
```

A **unit struct** has no fields — it is just a named type that acts as a
handle. The `#[contract]` macro registers it with the Soroban SDK so the
runtime knows this is a deployable contract.

---

### `#[contractimpl]`

Placed on the `impl` block — not on the struct. It tells the Soroban SDK
to expose every `pub fn` inside as a callable on-chain function.

```rust
#[contractimpl]
impl CounterContract {
    pub fn increment(env: Env) -> u32 { ... }
}
```

This is the same as a normal Rust `impl` block — the only difference is
the macro on top. Once deployed, every `pub fn` here becomes an entry point
that anyone can call using the Stellar CLI or an SDK.

---

### `symbol_short!`

Creates a compact on-chain storage key (up to 9 characters).

```rust
const COUNT: Symbol = symbol_short!("COUNT");
```

Soroban storage works like a HashMap — every value lives at a key.
`symbol_short!` is the standard way to define those keys for simple values.

---

## The Env

Every public function in a Soroban contract **must** take `env: Env` as its
first argument.

```rust
pub fn increment(env: Env) -> u32 { ... }
```

`Env` is your gateway to everything the Soroban host provides:

| `env.*`              | What it gives you                        |
|----------------------|------------------------------------------|
| `env.storage()`      | Read and write on-chain state            |
| `env.events()`       | Emit on-chain events                     |
| `env.ledger()`       | Current ledger number, timestamp         |
| `env.current_contract_address()` | The contract's own address |

---

## Storage Types

Soroban has three storage types. Choosing the right one matters for both
correctness and cost.

| Storage Type    | Lifetime                      | Best Used For                  |
|-----------------|-------------------------------|--------------------------------|
| `persistent()`  | Indefinite (you pay rent)     | User balances, token ownership |
| `instance()`    | Tied to contract lifetime     | Configs, counters, admin keys  |
| `temporary()`   | Expires after TTL (cheapest)  | Nonces, caches                 |

### persistent()
Data lives on-chain indefinitely. You pay ledger rent for every entry.
Use this for anything that must survive long-term — like token balances.

```rust
env.storage().persistent().set(&key, &value);
env.storage().persistent().get(&key).unwrap_or(default);
```

### instance()
Data is tied to the contract's own lifetime. No per-entry rent — the
contract itself pays. Use this for contract-level state like a counter,
an admin address, or an initialized flag.

```rust
env.storage().instance().set(&key, &value);
env.storage().instance().get(&key).unwrap_or(default);
```

### temporary()
The cheapest option. Data expires after a TTL (time-to-live) measured in
ledgers. Use this for nonces and short-lived caches.

```rust
env.storage().temporary().set(&key, &value);
env.storage().temporary().get(&key).unwrap_or(default);
```

---

## The Counter Contract — Step by Step

This contract stores a single `u32` counter on-chain and exposes three
functions: `increment`, `get`, and `reset`.

### How `increment` works

```rust
pub fn increment(env: Env) -> u32 {
    // 1. Read current count — default to 0 if nothing is stored yet
    let count: u32 = env.storage().instance().get(&COUNT).unwrap_or(0);

    // 2. Add 1
    let new_count = count + 1;

    // 3. Write the new value back to storage
    env.storage().instance().set(&COUNT, &new_count);

    // 4. Return it
    new_count
}
```

Call 1 → returns `1`
Call 2 → returns `2`
Call 3 → returns `3`
...and so on, persisted between transactions.

---

## Project Structure

```
lessons/module-06-contract-anatomy/
├── Cargo.toml    # Rust project manifest
├── README.md     # This file
└── src/
    └── lib.rs    # Counter contract implementation
```

---

## Build

```bash
cd lessons/module-06-contract-anatomy
stellar contract build
```

Output:

```
target/wasm32-unknown-unknown/release/contract_anatomy.wasm
```

---

## Deploy (Testnet)

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/contract_anatomy.wasm \
  --source <your-account-alias> \
  --network testnet
```

Save the returned `CONTRACT_ID`.

---

## Example Usage

### Increment the counter

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- increment
```

### Read the current value

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get
```

### Reset to zero

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- reset
```

---

## Connection to Module 07

In Module 07 (ChapChap Token) you will see these same concepts applied at
scale:

| Module 06 (Counter)         | Module 07 (ChapChap Token)                    |
|-----------------------------|-----------------------------------------------|
| `#[contract]`               | `#[contract]`                                 |
| `#[contractimpl]`           | `#[contractimpl]`                             |
| `env: Env`                  | `env: Env`                                    |
| `instance()` for counter    | `persistent()` for balances and allowances    |
| `symbol_short!` for key     | `#[contracttype]` enum for typed keys         |
| Single function             | 11 SEP-41 token functions                     |

The anatomy is identical — Module 07 just builds on top of it.

---

## Learning Summary

By building this counter contract you have learned:

- `#[contract]` marks a unit struct as a deployable Soroban contract
- `#[contractimpl]` exposes `pub fn` functions as on-chain entry points
- Every Soroban function takes `env: Env` as its first argument
- `Env` gives you access to storage, events, ledger info, and more
- `symbol_short!` creates compact key-value storage keys
- `unwrap_or(default)` gives safe defaults without panicking
- `instance()` storage is best for contract-level state
- `persistent()` storage is best for user-level data (balances)
- `temporary()` storage is cheapest and expires after a TTL

---

## Resources

- [Soroban Storage Docs](https://developers.stellar.org/docs/build/smart-contracts/storage)
- [Soroban SDK Docs](https://docs.rs/soroban-sdk/latest/soroban_sdk/)
- [Stellar CLI Docs](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org)
