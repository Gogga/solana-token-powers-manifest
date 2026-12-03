# Solana Token Powers Manifest

Who can mint, freeze, seize, pause or upgrade a Solana token or program: declared on chain by its own authority, and
bound to the code it describes.

A token's mint and the program behind it give some keys strong powers over what holders own. The chain shows the
addresses, but not what stands behind them, on what conditions they act, or whether the code has changed since anyone
last looked. A powers manifest is a short machine-readable statement of those powers. This program stores it where
anyone can read it, and accepts it only from the authority that can change the subject.

## What the program does

It stores one manifest per subject (a program or a mint) in the account derived from `["powers-manifest", subject]`
(version 2; version 1 uses `["rule-manifest", subject]`).

- **One instruction, `Write`.** Accounts: the manifest (writable), the subject, the subject's data (the ProgramData
  account for a program, the mint again for a mint), the authority (signer), the payer (signer, writable) and the
  system program.
- **Who may write:**
  - a program's upgrade authority, for the slot of the code now deployed;
  - for a mint, the first of these that exists: the update authority of the Token-2022 metadata held in the mint,
    the authority of its metadata pointer, its mint authority. The metadata authority already says what the token is
    called and where its documents are, and it stays when the supply is fixed and the mint authority is removed.
    (Version 1: the mint authority only.)
  - for a subject nobody can change, anyone, once.
- **What is checked on chain:** the authority, the binding to the deploy slot, and that a mint is a mint (a token
  account or a multisig of either token program is refused). The code hash is stored as given and checked off chain
  by a verifier, because hashing a large program costs more compute than one instruction has.
- **No admin, and no other instruction.** A deployed program has no upgrade authority.

What the account holds: the subject and its kind, the code hash and deploy slot the manifest is bound to, who wrote
it and when, the SHA-256 of the manifest's JSON, and a URI or the JSON itself.

Because the program accepts a write only from the subject's authority at that moment, and can no longer be changed,
an account it owns was written by that authority. A reader needs no transaction history to know it.

## What a manifest is not

It describes powers. It grants none and restricts none: a program that wants its conditions enforced must enforce
them itself. A manifest can also leave a power out; a verifier compares it with what the chain shows and reports
what is missing.

## Status

**Version 2 is the source on `main`. It is not deployed yet.** It adds the metadata authority as a mint's writer,
the stricter mint check and a `security.txt` in the program. It will be deployed from a verifiable build
(`solana-verify build`), so that the explorer can show the program as verified against this repository, and then
made immutable. Version 2 gets a new program address, a new seed and a new account discriminator (`PWRMANIF`,
version byte 2), so the two versions never read each other's accounts.

**Version 1 is on Solana devnet, immutable:** `4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW`
([explorer](https://explorer.solana.com/address/4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW?cluster=devnet)),
deployed 3 December 2026. Its source is commit `a3d0628`; the record is in `deployments/devnet-2026-12-03.json`.

| Version 1 | |
|---|---|
| Program file | `dist/rule_manifest.so`, 81,512 bytes, SHA-256 `50c4ff1d5253be6b9871377fce5331e17028b0b64e6da3c4ec8318f68aaa520c` |
| Code hash on chain | `ec20ea8ce527b67b2f81e97b66a249b7191866d4d855fc6b96c10277801dea5e` (the file with trailing zeros removed, as `solana-verify get-program-hash` reports it) |
| Upgrade authority | none |

Version 1 is not a verified build and carries no `security.txt`.

## Build and test

```bash
cargo test                                          # the logic and the encodings, against tests/vector.json
cargo-build-sbf --tools-version v1.53 -- --locked   # the program, with Agave 4.4.2's cargo-build-sbf
```

To reproduce the build a deployment is verified against (it builds in a pinned Docker image, chosen from
`[workspace.metadata.cli]` in `Cargo.toml`):

```bash
solana-verify build --arch v3
solana-verify get-executable-hash target/deploy/powers_manifest.so
```

`tests/vector.json` holds one instruction and one account as bytes, so a client in another language can check that
it encodes and reads them the same way.

## Security

See `SECURITY.md`.

## Licence

MIT. See `LICENSE`.
