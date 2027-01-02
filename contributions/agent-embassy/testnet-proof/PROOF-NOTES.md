# Testnet proof notes

What was proven on the Stellar test network on 31 December 2026, in plain words. Account addresses, transaction hashes, and keys are not included here. All accounts were throwaway test accounts funded by the test network's friendbot, and the passkey steps used a virtual WebAuthn authenticator carrying out real WebAuthn ceremonies.

## Linked classic account, born from the smart account

Stack: Smart Account Kit 0.11.1, Stellar SDK 17.5.0, OpenZeppelin stellar-accounts v0.8.0. Versions are pinned to the latest checked release; the pin moves only once a newer release is checked.

Every check passed:

- The test page loaded the passkey bundle.
- A passkey smart account was created and deployed through OpenZeppelin Channels.
- The smart account was funded with a small test amount.
- The smart account signed, with the passkey, and sent a smaller amount to a fresh classic address.
- The classic account was born from that transfer, holding the amount sent.

So the whole ceremony works end to end: one passkey sign-in, the smart account holding the funds, and the linked classic account created by the smart account itself, ready to place classic limit orders.

## Classic account sponsorship, as a second route

Every check passed:

- A transfer to a fresh classic address created the classic account by itself.
- Channels also accepted a classic create-account transaction for a sponsored account.
- The classic account existed on chain holding the sent amount, and the fee was paid by a Channels account, not by the sponsor.

## One honest note

An earlier attempt with an older passkey kit could not deploy the smart account on the current chain at all. That is why this package uses the updated stack named above, and why the versions are pinned to the latest checked release rather than left to drift.
