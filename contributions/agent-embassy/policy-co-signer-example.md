# Policy co-signer example

This file is one example shape, written in plain words, for Debi to judge beside the batch approval shape. It is an example only. Nothing in it is settled, and the PortalX LITE design leads.

The idea: a classic trading account has three keys. One key is held back for recovery. One key sits on the user's device and prepares orders. One key is held by a checking service, called the policy co-signer here, and it signs only after checking an order against rules the user agreed in advance. No key holds funds, and no funds are pooled. The trading account holds one fixed working amount, and the user's main wallet stays separate.

## One concrete example

- Market: XLM and USDC.
- The trading account holds one fixed working amount: 500 XLM and 100 USDC.
- One example order: sell 400 XLM at 0.1250 USDC for each XLM. If it fills in full, it brings in 50 USDC.
- Reserve held for that one open order: 0.5 XLM. The reserve is held, not spent, and it is freed when the order fills or is canceled.

## The three keys

- Master key, weight 2. The user keeps this key held back, away from day to day use. It is the recovery key.
- Device order key, weight 1. This key sits on the user's own device and prepares orders.
- Policy co-signer key, weight 1. A checking service holds this key. It never prepares orders. It only adds its signing to orders that pass its checks.

The account thresholds are: low 1, medium 2, high 2.

Placing and canceling orders are medium operations, so they need weight 2. The device order key and the policy co-signer key together reach 2, so an order goes ahead only when both sign. Neither one alone reaches 2, so neither one alone can place an order, and neither one alone can move funds out of the account. The master key alone also reaches 2, so the user can always place or cancel orders with the master key if they choose.

Changing the keys or the thresholds is a high operation. The master key alone reaches the high threshold of 2, so the master key alone can recover the account and remove or replace either working key.

## What the co-signer checks before signing

The checking service signs an order only when all of these hold:

- The market is the market the user agreed in advance, in this example XLM and USDC.
- The amount is within the cap the user agreed in advance.
- The step is an order step, placing or canceling an order. It is never a payment.
- For a closing order, the price breaks even or profits in the asset the round started with, counted in that asset.
- The order matches the user's agreed price rules.

The co-signer refuses anything else: payments, amounts above the cap, other markets, closing orders below break-even, and any change to keys, thresholds, or trustlines.

## The honest limit

Two working keys together could, in raw signing power, sign a payment and move what is in the trading account. The safety of this shape rests on two things, stated plainly. First, the checking service only ever signs order steps that pass the checks above, so its key never signs a payment. Second, the trading account only ever holds the one fixed working amount, so even a failure reaches that amount and nothing more. The user's main wallet is a separate account and is never touched by these keys.

## Recovery

- If the co-signer service stops or misbehaves, the user signs one change with the master key that removes the co-signer key, and can add a new co-signer key in its place.
- If the device is lost, the user signs one change with the master key that removes the old device order key and adds a new one on the new device.
- Warning, in plain words: if the master key is lost and no copy of it exists anywhere, nobody can change the keys on the account or recover it. Resting orders would keep resting and fills would still arrive, but the keys could never be changed. Keep the master key written down in two separate safe places.

## Removing the co-signer

1. The user prepares one change, signed by the master key alone, that removes the policy co-signer key from the account.
2. The user can remove the device order key in the same change, or leave it in place.
3. Open orders keep resting on the order book. Removing a key does not cancel any order.
4. Canceling an order still needs the medium threshold. After removal, the master key alone reaches it, so the user can cancel any resting order with the master key.

## Reserve, counted in full for this example

Each entry on a classic account holds 0.5 XLM of reserve:

- The account itself: 1 XLM.
- Two extra signers, the device order key and the co-signer key: 0.5 XLM each, 1 XLM in total. The master key is the account's own key, so it adds nothing.
- One trustline, for USDC: 0.5 XLM. XLM is the native asset and needs no trustline.
- Two open orders: 0.5 XLM each, 1 XLM in total.

Total held for this example: 3.5 XLM. All of it is held, not spent, and each part is freed when its entry closes. A sponsor can carry this held reserve for the user as its own separate promise, apart from any fee help.

## When things are offline

Resting orders keep working on the order book while any key holder is offline. New orders simply wait until the co-signer service is reachable again, or until the user signs with the master key. No funds move while everyone is offline.
