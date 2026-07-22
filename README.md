# PayLock Escrow

Instant, trustless escrow payments for freelancers, built on Stellar and Soroban.

## Problem

Ana, a freelance graphic designer in Quezon City, Philippines, works gigs for
overseas clients through platforms that hold her payment for 15–30 days and
take roughly a 20% cut. That delay and fee eat directly into rent money she
needs now, not a month from now.

## Solution

A client locks USDC into a Soroban escrow contract the moment they hire a
freelancer. Once the freelancer marks the work delivered, the client releases
funds on-chain in seconds. Stellar is essential here because settlement is
near-instant and fees are a fraction of a cent — the two things that make
platform-held escrow slow and costly in the first place.

## Timeline

- **Day 1:** Contract design, storage schema, core functions (`fund_escrow`,
  `mark_delivered`, `release_payment`, `get_escrow`)
- **Day 2:** Tests, local deployment to Futurenet/Testnet, CLI walkthrough
- **Day 3:** Polish, demo script, README, submission

## Stellar Features Used

- **USDC transfers** — the actual value moved between client and freelancer
- **Soroban smart contracts** — hold funds in escrow and enforce the release
  conditions programmatically
- **Trustlines** — required for both parties to hold and receive USDC on
  Stellar

## Vision and Purpose

Freelancers in emerging markets lose a meaningful share of their income to
payment friction: long holding periods, high platform fees, and opaque
dispute processes. PayLock Escrow demonstrates that a two-party escrow with
programmable release conditions can be built directly on Stellar, with the
freelancer paid the moment work is confirmed instead of weeks later. The
long-term vision extends this into multi-milestone contracts, dispute
arbitration, and direct off-ramping to local currency via Stellar anchors.

## Prerequisites

- Rust (stable toolchain, edition 2021)
- `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- Soroban CLI (`soroban-cli`) v21.x, matching `soroban-sdk = "21.7.0"`

## How to Build

```bash
soroban contract build
```

This compiles the contract to a `.wasm` file under
`target/wasm32-unknown-unknown/release/`.

## How to Test

```bash
cargo test
```

Runs the 5 tests in `test.rs`: the happy-path flow, an unauthorized-caller
rejection, a state-verification check, and two project-specific edge cases
(marking delivery before funding, and double-funding an escrow).

## How to Deploy to Testnet

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/paylock_escrow.wasm \
  --source <YOUR_IDENTITY> \
  --network testnet
```

This returns a contract ID (starting with `C...`) that you'll use for all
subsequent invocations.

## Sample CLI Invocation

Funding an escrow with dummy addresses and a token contract ID:

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_IDENTITY> \
  --network testnet \
  -- \
  fund_escrow \
  --client GABC...CLIENTADDR \
  --freelancer GDEF...FREELANCERADDR \
  --token CGHI...USDCTOKENADDR \
  --amount 500
```

Marking delivery and releasing payment follow the same pattern with
`mark_delivered` and `release_payment`.

Link

https://stellar.expert/explorer/testnet/tx/4a058a2373f17a6ef0b0a0242bbc184dbaa80cdc1239c1f7e935808bc438045e
https://stellar.expert/explorer/testnet/tx/4a058a2373f17a6ef0b0a0242bbc184dbaa80cdc1239c1f7e935808bc438045e

## License

MIT
