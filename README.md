# 🗺️ TourTipGuide — Soroban Smart Contract

> **Instant, trustless tipping on Stellar — right when the tour ends.**

---

## 📖 Project Description

**TourTipGuide** is a Soroban smart contract deployed on the Stellar blockchain that enables passengers to tip their tour guide directly on-chain the moment a tour is marked complete. No apps, no payment processors, no middlemen — just a signed blockchain transaction that moves funds peer-to-peer in seconds.

Tourism is a trust economy. Guides invest hours of effort, local knowledge, and personality into every experience, yet tipping is often awkward, forgotten, or lost in cash-handling chaos. TourTipGuide solves this with a clean, programmable flow: the guide opens a tour session, leads the experience, marks it done, and passengers can tip instantly from any Stellar-compatible wallet.

Every tip, every tour, every payout — permanently recorded on an immutable public ledger.

---

## ⚙️ What It Does

The contract manages a lifecycle with three roles and four key actions:

```
Guide creates tour  →  Tour runs  →  Guide completes tour  →  Passengers tip
```

### Step-by-Step Flow

| Step | Who | Action | Contract Call |
|------|-----|--------|---------------|
| 1 | Guide | Registers the tour session before departure | `create_tour()` |
| 2 | Guide | Leads the physical tour (off-chain) | — |
| 3 | Guide | Marks the tour complete | `complete_tour()` |
| 4 | Passenger | Sends a tip in XLM (or any SEP-41 token) | `tip()` |

- The contract enforces that **tips can only flow after a tour is marked completed** — preventing premature payments.
- Token transfers are executed on-chain via the **SEP-41 token interface**, meaning funds move directly from the passenger's wallet to the guide's wallet — the contract holds nothing.
- All tips are recorded with the passenger address, amount, and ledger sequence number for full auditability.

---

## ✨ Features

### 🔐 Auth-Gated Actions
Every sensitive call (`create_tour`, `complete_tour`, `cancel_tour`, `tip`) requires a cryptographic signature from the relevant party via `require_auth()`. No one can act on behalf of another address.

### 💸 Direct Peer-to-Peer Settlement
Tips transfer directly from the passenger's account to the guide's account using the native SEP-41 token client. **The contract never custodies funds.** Zero counterparty risk.

### 🎟️ Tour Lifecycle Management
Tours progress through a clear state machine:
```
Active  →  Completed   (tips now accepted)
Active  →  Cancelled   (no tips, tour aborted)
```
Tipping into an `Active` or `Cancelled` tour panics immediately — passengers are protected from pre-tour charges.

### 📊 Aggregated On-Chain Stats
Each tour stores:
- `total_tips` — cumulative tip amount received
- `passenger_count` — number of unique tip transactions
- Full `TipRecord` list with per-passenger breakdowns

Useful for guide reputation systems, leaderboards, or earnings dashboards built on top.

### 🪙 Multi-Token Support
The guide specifies the accepted token at tour creation time — native XLM or any SEP-41 compliant asset (USDC, custom travel tokens, etc.). The contract is token-agnostic.

### 📡 Event Emission
Key state changes emit Soroban events:
- `tour_new` — a tour was created
- `tour_done` — a tour was completed
- `tip_sent` — a tip was recorded

Indexers and front-end apps can subscribe to these for real-time UX without polling.

### 🧪 Test Suite Included
Ships with unit tests covering:
- Full happy-path tip flow
- Guard against tipping an active (not-yet-completed) tour

---

## 🏗️ Project Structure

```
tour-tip-guide/
├── Cargo.toml          # Rust workspace + Soroban SDK dependencies
└── src/
    └── lib.rs          # Full contract: data types, logic, tests
```

---

## 🚀 Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) + `wasm32-unknown-unknown` target
- [Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli) (`stellar`)

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked stellar-cli --features opt
```

### Build

```bash
cargo build --release --target wasm32-unknown-unknown
```

### Run Tests

```bash
cargo test
```

### Deploy to Testnet

```bash
# Generate a keypair
stellar keys generate --global guide-wallet --network testnet

# Fund it
stellar keys fund guide-wallet --network testnet

# Deploy
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/tour_tip_guide.wasm \
  --source guide-wallet \
  --network testnet
```

### Initialize the Contract

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source guide-wallet \
  --network testnet \
  -- initialize \
  --admin <GUIDE_ADDRESS>
```

---

## 🔮 Roadmap Ideas

- [ ] **Rating alongside tip** — passengers submit a 1–5 star score with their tip
- [ ] **Group tours** — whitelist passenger addresses before tour starts
- [ ] **Platform fee** — optional basis-point cut routed to a DAO treasury
- [ ] **NFT receipt** — mint a Stellar NFT to the passenger as a tour memento
- [ ] **Frontend dApp** — React + Freighter wallet integration for non-technical passengers

---

wallet address:GBHUAVSZBU3HLFZFVDZHIIKYL2MGRWHPNW2D6NWI7AFF3NLIJJXHSN5T

contect address:CDPHALLF4E2JDFZWAOA3XXCZSCOV3SGKAX3BMKRAIT7N4MOSF2DPKTD3

https://stellar.expert/explorer/testnet/contract/CDPHALLF4E2JDFZWAOA3XXCZSCOV3SGKAX3BMKRAIT7N4MOSF2DPKTD3

<img width="1289" height="786" alt="Screenshot 2026-04-24 at 11 46 54" src="https://github.com/user-attachments/assets/da290f96-aa44-4d00-b1eb-3b0576976567" />
