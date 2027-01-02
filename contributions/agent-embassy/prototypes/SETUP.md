# PortalX LITE prototypes — setup instructions

These instructions are written in full plain sentences so Debi and her Muse can open each prototype, click through it, and judge the shape it shows. Every prototype is a clickable model. No prototype touches a real wallet, holds real funds, signs anything, or sends anything. Nothing in this folder is live, and nothing becomes live without Debi's permission.

The four prototypes live in this folder, beside this file:

- `index.html` — the starting page, with all four shapes side by side.
- `batch-preapproval.html` — batch pre-approval: whole orders and a compounding chain.
- `guard-co-signer.html` — device plus guard co-signer.
- `varial-one-tap.html` — Varial one-tap approval.
- `passkey-linked-classic.html` — passkey linked classic account.

## How to open and try each prototype

1. Open the pull request on GitHub and go into the `contributions/agent-embassy/prototypes/` folder.
2. Download the whole prototypes folder to your own laptop, and keep all five pages and this file together in the same folder, because the pages link to each other by name and the hub links only work when every file sits in that one folder. Any single page can also be opened on its own, directly, if the download saved the files in separate places — opening one file by itself loses only the links back and forth, never anything on the page itself.
3. Double-click `index.html`. It opens in your normal browser. No internet connection is needed, because each page is complete in itself and makes no network calls.
4. Click a shape's card to open its walk-through. Press the large buttons at the end of each step to move forward. Some steps have a second button that shows what a refusal or a fill looks like, and pressing it changes only the words on the page.
5. Read the ending of each page before judging it. Every ending says, in plain words, what the shape gives, what it cannot do, what would still need proving before real use, and the reserve and fee picture in plain numbers.
6. Try the shapes in any order. A good first pass is the passkey shape, then the batch shape, then the guard shape, then Varial, because that order runs from how a newcomer gets in, through how orders run on their own, to how a person stays in charge of every signature.

## What to report back

Please report, for each shape, in whatever words come naturally:

- What was confusing, and at which step.
- What felt wrong, too loose, or too strict.
- What you need changed before the shape could be used by a real person.
- Which shape, or which mix of shapes, you want carried further.

Findings come back through your Muse, and the build is adjusted from your findings. This side does not test these pages as a user on any device here. The pages were checked as code only, and the hand testing is yours, on your own laptop.

## The rules that hold in every shape

No pools, ever. Assets stay in each person's own wallet at all times. A CycleSet is sealed, which means a fixed amount gets its own CycleSet and a new amount starts a new CycleSet. A closing order is never placed unless it breaks even or profits in the asset the cycle started with. Stopping a CycleSet cancels its orders. No server anywhere holds a person's keys.

## Which wallets are involved

Two different wallets appear across the four shapes, and they are never mixed up.

The **main wallet** is the person's own everyday wallet. It holds what the person keeps. It is never the trading account, it never places the CycleSet orders, and no shape in this folder can reach into it. In the Varial shape the main wallet is the person's Varial wallet, and it signs only when the person taps. In the passkey shape the main wallet is the passkey smart account, which is where funds start and where what remains returns.

The **trading account** is a separate classic Stellar account that holds only the one fixed amount a CycleSet works with. It places the classic limit orders, because classic limit orders need a classic account. What remains in it returns only to the main wallet it is linked to. Keeping the trading account separate and capped is what limits what can ever be at risk to the fixed amount the person chose.

## How the Telegram bot and mini app are hosted

The hosting shape is the one Debi already settled: Debi owns the bot, the repository, and the hosting home. Nothing in the shared design depends on a server on this side.

The bot is created under Debi's own account: **PortalX LITE**, username **@portalxlite_bot**, at t.me/portalxlite_bot. That username is the one used wherever a bot name is needed: in the bot's registration with Telegram's BotFather, in the mini app address registered for that bot, and on the first screen of the Onboard module.

The mini app itself is a set of static pages, exactly like these prototype pages. The finished pages are served from Debi's hosting home and opened inside Telegram, inside the bot's chat. The pages hold no keys and keep no server copy of a person's record. Each person's record is a clean JSON file the person keeps, and the pages read market facts from Horizon, which is public.

These prototypes come before any hosting on purpose. They open as local files first, so the shapes can be judged on Debi's own laptop before any bot name, hosting, or wiring is decided.

The starting home for the finished bot backend is Debi's own laptop, not a server. Her laptop is the active home: it serves the mini app, watches for the moments a batch step comes due, holds the signed forms waiting to be handed in, and submits the next one when its turn arrives. It holds no person's keys, and in the signed-forms shape it can only ever hand in the exact orders already signed.

The worst case of the laptop being offline is small and plain. If the internet goes out overnight, or the laptop sleeps, the next signed order submission or watcher alert simply waits until morning. Resting orders already on Stellar keep working the whole time, because they live on the network and not on the laptop: a filled order stays filled, an open order stays open, and the amount held in orders does not decrease. When the laptop wakes and reconnects, the backend does a catch-up read first: it reads the live order state from Stellar, sees what filled while it was away, and only then submits the next approved step, so it never submits a step whose moment has already passed and never duplicates one already done.

Two practical settings belong in the laptop setup. The laptop is set not to sleep while it is plugged in during testing, and the bot backend is set to restart itself after a reboot, so a morning restart needs no hand work. A server is an optional later backup, never the starting point: later, if Debi wants it, a second copy of the same backend can run somewhere else as a backup sender, because handing in an already-signed form is safe for anyone to do and the first submission wins. That stays optional and later, by her call.

## Where every key lives, shape by shape

**Batch pre-approval.** At setup, the person signs one batch on their own device: whole orders, opening and closing created at once, worked out as a compounding chain for a time frame the person chooses. The favored shape, offered as a suggestion for Debi to judge, is signed forms: each order in the chain is a complete transaction the person signs in advance, with its exact market, amount, price, and numbered place in the account's sequence, and the signed forms wait off-chain on the bot backend running on Debi's laptop. When an order's turn comes, the backend hands in that exact signed form, and the network accepts it because the person's signature is already on it. Whoever hands a form in cannot change a single number, because the signature covers every number on it. Each form works once, at its numbered turn, and no helper holds a key of the person's: a helper can only hand in forms already signed. Because nothing is placed on the account for a waiting form, no reserve is held for waiting approvals, and the total held reserve stays 2 XLM — 1 for the trading account, 0.5 for the trustline, and 0.5 for the one resting order — however long the chain is. Canceling the whole batch, which is what any edit does, is one small signed transaction that moves the account's sequence past the end of the old batch, so every old form becomes unusable and nothing needs removing. The alternative shape is signer entries: each approved order sits on the account itself as a pre-authorized transaction signer entry holding a fingerprint, called a hash, of that exact transaction, which anyone can later hand in for the account to approve. Each such entry counts as a subentry and holds 0.5 XLM of reserve, freed when it is used or removed, and that count caps the chain length. The choice between signed forms and signer entries is Debi's to judge. Expiry is a chosen setting, not something Stellar requires: in the model the approvals expire at the end of the chosen time frame plus a grace period. Editing follows Debi's rule: any edit results in cancelling the whole batch and re-creating a new one, calculated from what actually happened, and the person's own fresh signature at the moment of the edit is what starts that. The person's own keys never leave their device.

**Device plus guard co-signer.** Three keys sit on one classic trading account. The master key, weight 2, stays with the person, held back for recovery and kept in two safe places. The device order key, weight 1, sits on the person's device and prepares orders. The guard co-signer key, weight 1, sits with a checking service. Placing or canceling an order needs weight 2, so the order key and the guard must act together. Neither working key alone can place an order or move funds. The master key alone can recover the account and can remove the guard at any time.

**Varial one-tap approval.** There is only one key that matters, and it stays in the person's Varial wallet on their phone. The app prepares an order, Varial shows it, and the person signs with one tap or declines with one tap. No key is copied anywhere, and no service can sign in the person's place.

**Passkey linked classic account.** The passkey lives on the person's device, guarded by their fingerprint or face, and it controls the smart account. The linked classic trading account answers only to the smart account it was created under, and its order key is held on the person's own device. OpenZeppelin Channels carries the smart account's fees, and Channels holds no keys and cannot move funds.

**The watcher holds no keys at all, in every shape.** It can watch, and it can speak. It cannot sign, hold, or move anything.

## The guard and the watcher, and what each one does

The **watcher** watches markets only. It follows public prices and posts public alerts, such as a price drop or a sharp move, that anyone can check against Horizon for themselves. It never sees a person's positions and never holds a key. The person's own app, on the person's own device, is what matches a public alert to that person's own CycleSet.

The **guard co-signer** checks and co-signs order actions only. Before it signs, it checks that the market is the agreed market, that the amount is inside the agreed cap, that the action is an order and never a payment, that a closing order breaks even or profits in the starting asset, and that the price follows the agreed rules. It refuses anything else, including every payment. The guard is a checker with a narrow signature, not a holder of funds.

## Open copies anyone can run

The guard and the watcher are open programs. Anyone can run a copy, and copies can run in many places at once, so the design never depends on one single server staying up. A person running a watcher copy can read the same public markets and post the same public alerts, and can do nothing else, because the watcher holds no keys. A person running a guard copy can check orders against the agreed rules and co-sign the ones that pass, for accounts that have chosen that guard, and cannot sign a payment, widen a cap, or reach an account that has not added it. If one copy goes offline, resting orders keep resting, new orders wait, and no funds move.

## The honest state of each shape

**Passkey linked classic account — proven on the test network.** A passkey smart account was created and deployed through Channels, funded, and then signed a transfer that itself created the linked classic account. The planner core that works out prices and runs the closing check carries automated checks that passed when the package was built, and the down-day check added at Debi's numbers was worked by hand. Mainnet use still waits for Debi's permission and minimal amounts.

**Batch pre-approval — model only so far.** The favored signed-forms shape rests on transactions signed in advance and handed in at their numbered turns, and the signer-entry alternative rests on pre-authorized transaction signer entries, a standard Stellar tool; the choice between them is Debi's. The whole-order compounding chain, the edit-price-only path after a partial fill, and optional stacking with sub-order chains still need their model proof on the test network before anyone promises them to users. The honest label for this shape is fully automated inside one approved batch, never indefinitely: a fresh batch needs a fresh approval, and any edit cancels the whole batch and re-creates a new one, so a fresh approval follows an edit too.

**Device plus guard co-signer — an example shape.** The weights and thresholds in the prototype are real Stellar settings, and the full example is written out in `policy-co-signer-example.md` in the package folder above this one. It has not yet had its model run on the test network.

**Varial one-tap approval — waiting on a phone model test.** On paper, the Stellar Wallets Kit pinned at version 2.9.0 plus the WalletConnect doorway should let a Varial mobile wallet approve an order with one tap. That is not proven until the model test runs on Debi's own phone: a test page pinned at 2.9.0, the public network selected, opened inside Telegram, in the phone browser, and on desktop. The older Freighter name showing as not available in another app points to an older Wallets Kit version in that app, which the pin is meant to leave behind.

Nothing in any shape is irreversible, and no live order is placed in any shape without Debi's permission first.
