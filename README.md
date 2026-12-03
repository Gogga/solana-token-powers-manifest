# Solana Token Powers Manifest

Who can mint, freeze, seize, pause or upgrade a Solana token or program: declared on chain by its own authority, and
bound to the code it describes.

A token's mint and the program behind it give some keys strong powers over what holders own. The chain shows the
addresses, but not what stands behind them, on what conditions they act, or whether the code has changed since anyone
last looked. A powers manifest is a short machine-readable statement of those powers. This program stores it where
anyone can read it, and accepts it only from the authority that can change the subject.

## What the program does

It stores one manifest per subject (a program or a mint) in the account derived from `["rule-manifest", subject]`.

- **One instruction, `Write`.** Accounts: the manifest (writable), the subject, the subject's data (the ProgramData
  account for a program, the mint again for a mint), the authority (signer), the payer (signer, writable) and the
  system program.
- **Who may write:**
  - a program's upgrade authority, for the slot of the code now deployed;
  - a mint's mint authority;
  - for a subject nobody can change, anyone, once.
- **What is checked on chain:** the authority, and the binding to the deploy slot. The code hash is stored as given
  and checked off chain by a verifier, because hashing a large program costs more compute than one instruction has.
- **No admin, and no other instruction.** The deployed program has no upgrade authority.

What the account holds: the subject and its kind, the code hash and deploy slot the manifest is bound to, who wrote
it and when, the SHA-256 of the manifest's JSON, and a URI or the JSON itself.

Because the program accepts a write only from the subject's authority at that moment, and can no longer be changed,
an account it owns was written by that authority. A reader needs no transaction history to know it.

## What a manifest is not

It describes powers. It grants none and restricts none: a program that wants its conditions enforced must enforce
them itself. A manifest can also leave a power out; a verifier compares it with what the chain shows and reports
what is missing.

## Status

**Version 1, on Solana devnet, immutable:** `4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW`
([explorer](https://explorer.solana.com/address/4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW?cluster=devnet)),
deployed 3 December 2026. The record is in `deployments/devnet-2026-12-03.json`.

| | |
|---|---|
| Program file | `dist/rule_manifest.so`, 81,512 bytes, SHA-256 `50c4ff1d5253be6b9871377fce5331e17028b0b64e6da3c4ec8318f68aaa520c` |
| Code hash on chain | `ec20ea8ce527b67b2f81e97b66a249b7191866d4d855fc6b96c10277801dea5e` (the file with trailing zeros removed, as `solana-verify get-program-hash` reports it) |
| Upgrade authority | none |

Version 1 is not a verified build and carries no `security.txt`. Version 2 is planned with both, and with the
Token-2022 metadata update authority as a mint's writer. Since version 1 cannot be upgraded, version 2 gets a new
program address.

## Build and test

```bash
cargo test                                          # the logic and the encodings, against tests/vector.json
cargo-build-sbf --tools-version v1.53 -- --locked   # the program, with Agave 4.4.2's cargo-build-sbf
```

`tests/vector.json` holds one instruction and one account as bytes, so a client in another language can check that
it encodes and reads them the same way.

## Licence

MIT. See `LICENSE`.
