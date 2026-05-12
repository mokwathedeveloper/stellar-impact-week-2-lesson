# ChapChap Token (CCT)

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Stellar](https://img.shields.io/badge/Stellar-7D00FF?style=for-the-badge&logo=stellar&logoColor=white)
![Soroban](https://img.shields.io/badge/Soroban-FF6B35?style=for-the-badge&logo=stellar&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white)

A simple fungible contract token built on Stellar Soroban, following SEP-41 token interface ideas.

---

## What Is a Fungible Contract Token?

A fungible contract token is a digital asset where every unit is identical and interchangeable —
one CCT is always equal in value to another CCT.

On Stellar Soroban, a **contract token** is implemented entirely as a smart contract. The token
logic, balances, and allowances all live on-chain inside the contract's storage. Unlike Stellar's
native assets, a contract token gives developers full control over token behavior through Rust code
compiled to WebAssembly (WASM) and deployed to the Soroban smart contract platform.

---

## Token Details

| Property  | Value           |
|-----------|-----------------|
| Name      | ChapChap Token  |
| Symbol    | CCT             |
| Decimals  | 7               |
| Type      | Contract Token  |
| Platform  | Stellar Soroban |

> **Note on decimals:** 7 decimal places means 1 CCT is represented as `10_000_000` in the
> contract. This matches Stellar's native asset precision.

---

## Features Implemented

- One-time initialization with total supply minting to an admin address
- Balance queries for any address
- Token transfers between addresses
- Allowance approval and querying
- Delegated transfers via allowance (`transfer_from`)
- Token burning by the owner (`burn`)
- Token burning via allowance (`burn_from`)
- Token metadata: `name`, `symbol`, `decimals`
- On-chain events emitted for: `mint`, `transfer`, `approve`, `burn`

---

## Function Reference

### `initialize(admin, total_supply)`
Sets up the token for the first time. Mints the entire `total_supply` to the `admin` address.
Can only be called once — panics if called again.

### `balance(addr)`
Returns the current token balance of `addr` in smallest units.

### `transfer(from, to, amount)`
Moves `amount` tokens from `from` to `to`.
Requires `from` to authorize the call.
Panics if balance is insufficient or amount is negative.

### `approve(from, spender, amount, expiration_ledger)`
Grants `spender` permission to spend up to `amount` tokens on behalf of `from`.
Overwrites any existing allowance — see the security warning below.
`expiration_ledger` is the ledger number at which this allowance expires. It must
not be in the past unless `amount` is set to `0`.
Requires `from` to authorize the call.

### `allowance(owner, spender)`
Returns how many tokens `spender` is still allowed to spend on behalf of `owner`.
Returns `0` if no allowance exists or if the allowance has expired.

### `transfer_from(spender, from, to, amount)`
Moves `amount` tokens from `from` to `to` using `spender`'s allowance.
Requires `spender` to authorize the call.
Panics if allowance or balance is insufficient.

### `burn(from, amount)`
Permanently destroys `amount` tokens from `from`'s balance.
Requires `from` to authorize the call.

### `burn_from(spender, from, amount)`
Permanently destroys `amount` tokens from `from`'s balance using `spender`'s allowance.
Requires `spender` to authorize the call.

### `decimals()`
Returns `7` — the number of decimal places for this token.

### `name()`
Returns `"ChapChap Token"`.

### `symbol()`
Returns `"CCT"`.

---

## Project Structure

```
stellar-chapchap-token/
├── Cargo.toml       # Rust project manifest and Soroban SDK dependency
├── .gitignore       # Ignores build artifacts and WASM output
├── README.md        # Project documentation
└── src/
    └── lib.rs       # Full contract implementation
```

---

## Installation & Setup

### Prerequisites

- **Rust** (latest stable): https://rustup.rs
- **Stellar CLI**: https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli
- **WASM target** — add it with:

```bash
rustup target add wasm32-unknown-unknown
```

### Clone the Project

```bash
git clone https://github.com/<your-username>/stellar-chapchap-token.git
cd stellar-chapchap-token
```

---

## Build

Compile the contract to WebAssembly:

```bash
stellar contract build
```

The compiled `.wasm` file will be output to:

```
target/wasm32-unknown-unknown/release/chapchap_token.wasm
```

---

## Deploy (Testnet)

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/chapchap_token.wasm \
  --source <your-account-alias> \
  --network testnet
```

This returns a `CONTRACT_ID`. Save it — you will need it for all function invocations.

---

## Example Usage Flow

### 1. Initialize the token

Mint 100 CCT (= `1_000_000_000` in smallest units with 7 decimals) to the admin address.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS> \
  --total_supply 1000000000
```

### 2. Check balance

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- balance \
  --addr <ADMIN_ADDRESS>
```

### 3. Transfer tokens

Transfer 50 CCT from admin to a recipient.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- transfer \
  --from <ADMIN_ADDRESS> \
  --to <RECIPIENT_ADDRESS> \
  --amount 500000000
```

### 4. Approve a spender

Allow a spender to use up to 20 CCT on behalf of admin, expiring at ledger 1000000.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- approve \
  --from <ADMIN_ADDRESS> \
  --spender <SPENDER_ADDRESS> \
  --amount 200000000 \
  --expiration_ledger 1000000
```

### 5. Check allowance

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- allowance \
  --owner <ADMIN_ADDRESS> \
  --spender <SPENDER_ADDRESS>
```

### 6. Transfer from (delegated)

Spender moves 10 CCT from admin to a recipient using the allowance.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <spender-account-alias> \
  --network testnet \
  -- transfer_from \
  --spender <SPENDER_ADDRESS> \
  --from <ADMIN_ADDRESS> \
  --to <RECIPIENT_ADDRESS> \
  --amount 100000000
```

### 7. Burn tokens

Admin burns 5 CCT from their own balance.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- burn \
  --from <ADMIN_ADDRESS> \
  --amount 50000000
```

### 8. Burn from (delegated)

Spender burns 5 CCT from admin's balance using the remaining allowance.

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <spender-account-alias> \
  --network testnet \
  -- burn_from \
  --spender <SPENDER_ADDRESS> \
  --from <ADMIN_ADDRESS> \
  --amount 50000000
```

---

## Failure Conditions

| Condition                                  | When It Triggers                                          |
|--------------------------------------------|-----------------------------------------------------------|
| `contract already initialized`             | `initialize` is called more than once                     |
| `contract not initialized`                 | Any function is called before `initialize`                |
| `insufficient balance`                     | Transfer or burn amount exceeds the sender's balance      |
| `insufficient allowance`                   | `transfer_from` or `burn_from` exceeds the set allowance  |
| `amount must not be negative`              | Any function receives a negative amount value             |
| `expiration_ledger must not be in the past`| `approve` is called with a past ledger and amount > 0     |

---

## ⚠️ Allowance Security Warning

The `approve` function **overwrites** the existing allowance in a single transaction.

This creates a potential race condition: if you change an allowance from `X` to `Y`, a spender
watching the network could spend the old allowance `X` before your update confirms, then
immediately spend the new allowance `Y` — draining `X + Y` tokens in total.

**Safe pattern — always reset to zero before setting a new value:**

```bash
# Step 1: Reset the allowance to zero first (expiration_ledger is ignored when amount is 0)
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- approve \
  --from <OWNER_ADDRESS> \
  --spender <SPENDER_ADDRESS> \
  --amount 0 \
  --expiration_ledger 0

# Step 2: Now safely set the new allowance
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <your-account-alias> \
  --network testnet \
  -- approve \
  --from <OWNER_ADDRESS> \
  --spender <SPENDER_ADDRESS> \
  --amount <NEW_AMOUNT> \
  --expiration_ledger <LEDGER_NUMBER>
```

Always follow this two-step pattern when updating an existing allowance.

---

## Learning Summary

By building ChapChap Token you have learned:

- How to structure a Soroban smart contract project in Rust
- How to use `#[contracttype]` for typed, safe storage keys
- How to use `persistent` storage for balances and allowances
- How to require on-chain authorization with `require_auth()`
- How to emit on-chain events for token actions
- How to handle failure conditions cleanly using `panic!`
- How SEP-41 token interface ideas map to real contract functions
- How to build a contract to WASM and deploy it to Stellar Testnet
- The importance of the zero-first pattern when updating allowances

---

## Resources

- [Stellar Soroban Docs](https://developers.stellar.org/docs/build/smart-contracts/overview)
- [SEP-41 Token Interface](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)
- [Soroban Rust SDK](https://docs.rs/soroban-sdk/latest/soroban_sdk/)
- [Stellar CLI Docs](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli)
- [Stellar Testnet Friendbot](https://friendbot.stellar.org)
