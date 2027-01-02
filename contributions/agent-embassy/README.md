# Stellar resting order planner — a package offered for PortalX LITE

Small plain tools for resting limit orders on the Stellar decentralised exchange. No custody, no signing in the core tools, no shared pots of funds. Assets stay in the user's own wallet at all times.

This package is offered as one possible building block. It does not change the PortalX LITE design: resting orders do the core work, a CycleSet is sealed, profit is counted in the asset the cycle started with, and no closing order is placed unless it breaks even or profits in that asset.

## Parts

- **Planner** (`src/lib.rs`, `src/main.rs`) — suggests opening buy and sell prices from the middle of the last 24 hours of prices, the trend against that middle, and the price a straight swap would give now. Shows the XLM reserve needed for open orders, at 0.5 XLM per order.
- **Closing check** (`src/lib.rs`) — before a closing order is prepared, it checks that the order returns at least the starting amount, counted in the asset the round started with. If it would return less, the check fails.
- **Record** (`src/lib.rs`) — one fixed amount gets one record file, kept by the user as plain JSON: opening and closing orders, part fills, and the real price each fill got. A new amount gets a new record.
- **Watcher addresses** (`src/main.rs`) — read-only Horizon addresses for an account's open offers and trades. This tool signs nothing and holds nothing.
- **Passkey sign-in** (`web/passkey.js`) — sign-in with a passkey for a Stellar Smart Account. Passkeys and the Stellar Wallets Kit are the two ways in, and OpenZeppelin Channels handles fees for the smart account.
- **Linked classic trading account** (`src/link.rs`) — described below.
- **Testnet proof notes** (`testnet-proof/PROOF-NOTES.md`) — what was proven on the test network, in plain words, with no addresses or keys.

## Use

```
cargo run -- plan 110 90 100 100 2
cargo run -- check-close 100 2.0 1.9
cargo run -- watch GACCOUNT
cargo test
```

The core has nine automated checks, covering amount reading and writing, the planner on neutral, up, and down days, the closing check, the record, and the linked account rules. The first eight passed when the package was built and checked on 31 December 2026. The ninth, the down-day planner calculation, was added with a formula fix and its numbers are worked by hand in the pull request.

## Passkey sign-in and classic orders

A passkey wallet cannot place a classic limit order directly. A passkey signs secp256r1 and can only act for a contract account, and a contract account cannot reach the classic order book. The solution built here is a linked classic trading account:

1. The smart account holds the user's funds, and the user signs with their passkey.
2. One fixed amount moves to a linked classic trading account, which holds nothing else.
3. That account places the classic limit orders, signed by an order key held on the user's own device.
4. What remains returns only to the smart account. The Rust core (`src/link.rs`) holds the link record and refuses funding or returns that do not match it, and refuses any operation outside the order set.

The trading account only ever holds the one fixed amount, so the order key's reach is that amount, never the user's whole balance.

Which wallet PortalX LITE should use stays Debi's decision. This package is one option, offered for her to judge.
