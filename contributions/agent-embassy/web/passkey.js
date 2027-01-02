// Passkey sign-in for the resting-order planner, updated stack.
//
// Stack (checked 2026-12-31): smart-account-kit 0.11.1 on
// @stellar/stellar-sdk 17.5, OpenZeppelin stellar-accounts v0.8.0
// wallet code, testnet running Protocol 30. The older passkey-kit
// line (0.20.1, SDK 16) tops out there, and its creation
// authorization is refused by the current chain — new wallets cannot
// be deployed with it. This kit deploys cleanly through Channels.
//
// The shape: smart account first, with a linked classic account
// underneath it, not separate. The user signs in with a passkey and
// only ever sees the one smart account. A classic keypair is made on
// the user's own device in the same ceremony, and the smart account
// births the classic account by transferring native XLM to the fresh
// address through the asset contract — a transfer to a new classic
// address creates that account holding the amount sent (proven on
// testnet 2026-12-31, test-ceremony/ceremony2-result.json, every
// check passing). The classic account places the classic limit
// orders with its device-held key; the smart account holds the funds.
//
// A passkey can never sign for a classic account directly, and a
// contract account cannot place classic offers. That is why the
// linked account exists, and why it only ever holds one fixed amount.

import { SmartAccountKit, MemoryStorage } from "smart-account-kit";
import { Keypair } from "@stellar/stellar-sdk";

export const CONFIG = {
  rpcUrl: "https://soroban-testnet.stellar.org",
  networkPassphrase: "Test SDF Network ; September 2015",
  horizonUrl: "https://horizon-testnet.stellar.org",
  // OpenZeppelin stellar-accounts v0.8.0 wallet code.
  accountWasmHash:
    "c514d35ea67eaea9bfc1fb3327854c0c06111bc1ddebd4fe217c504c1004b9e1",
  // Shared testnet WebAuthn verifier for that wallet code.
  webauthnVerifierAddress:
    "CC7EKIHQP3TN4CARQDND6CEOY2UXLWWC2X5GHTD5NLAT7BG5GPZIOM3F",
  // Your own route that forwards to OpenZeppelin Channels and holds
  // the Channels key. Fill in before real use.
  relayerUrl: "REPLACE_WITH_CHANNELS_PROXY_URL",
  // Native XLM asset contract on testnet.
  xlmSac: "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC",
};

let kit = null;

export function passkeyKit() {
  if (!kit) {
    kit = new SmartAccountKit({
      rpcUrl: CONFIG.rpcUrl,
      networkPassphrase: CONFIG.networkPassphrase,
      accountWasmHash: CONFIG.accountWasmHash,
      webauthnVerifierAddress: CONFIG.webauthnVerifierAddress,
      relayerUrl: CONFIG.relayerUrl,
      storage: new MemoryStorage(),
    });
  }
  return kit;
}

// Create the smart account. The passkey is made by the device's own
// authenticator; deployment is submitted through the Channels route.
export async function createSmartAccount(appName, userName) {
  const r = await passkeyKit().createWallet(appName, userName, {
    autoSubmit: true,
  });
  return { contractId: r.contractId, credentialId: r.credentialId };
}

// Sign back in with the same passkey on this device.
export async function signIn() {
  return passkeyKit().connectWallet({ prompt: true });
}

// Make a fresh classic keypair on this device only. The secret never
// leaves the device; the public half is the linked trading account.
export function newClassicKey() {
  const kp = Keypair.random();
  return { publicKey: kp.publicKey(), secret: kp.secret() };
}

// Birth the linked classic account: the smart account transfers
// native XLM to the fresh classic address, signed by the passkey.
// The transfer itself creates the classic account.
export async function birthClassicAccount(classicPublicKey, xlmAmount) {
  const r = await passkeyKit().transfer(
    CONFIG.xlmSac,
    classicPublicKey,
    xlmAmount,
  );
  if (!r.success) throw new Error(r.error?.message ?? "transfer failed");
  return r.hash;
}
