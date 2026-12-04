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
it and when, the SHA-256 of the manifest's JSON, and a URI or the JSON itself. In practice it is the URI: one
transaction has room for about 800 bytes of URI and JSON together, and a real manifest is larger.

Because the program accepts a write only from the subject's authority at that moment, and can no longer be changed,
an account it owns was written by that authority. A reader needs no transaction history to know it.

## What a manifest is not

It describes powers. It grants none and restricts none: a program that wants its conditions enforced must enforce
them itself. A manifest can also leave a power out; a verifier compares it with what the chain shows and reports
what is missing.

## Status

**Version 2 is on Solana devnet, immutable:** `PfCN13LS2JqJN8bqCUmfx2wsJaSo2RboWv6LZnhpJAs`
([explorer](https://explorer.solana.com/address/PfCN13LS2JqJN8bqCUmfx2wsJaSo2RboWv6LZnhpJAs?cluster=devnet)),
deployed 3 December 2026 at slot 529,140,282. The record is in `deployments/devnet-2026-12-03-v2.json`.

| Version 2 | |
|---|---|
| Program file | `dist/powers_manifest.so`, 82,760 bytes, SHA-256 `9df62061c2f1f1272f0720eb01aa1dde42157b68972242758b0c85a72020aacb` |
| Code hash on chain | `07d4b3b5e659cf6191263f36b0068ac9e22c109ac7f398183ff6e8e4630f9ebe`, as `solana-verify get-program-hash` reports it |
| Build | `solana-verify build --arch v3` at commit `29c55cd`: the same hash |
| Upgrade authority | none |
| `security.txt` | in the program |

Version 2 adds the metadata authority as a mint's writer, the stricter mint check and the `security.txt`. It has
its own seed and account discriminator (`PWRMANIF`, version byte 2), so the two versions never read each other's
accounts. Its first manifest on devnet is for a test mint whose metadata update authority wrote it while another
key held the mint authority.

Anyone can check the build: build as under "Build and test" and compare the hash with the chain. On 4 December
2026 a fresh clone of this public repository at commit `29c55cd` was built in the pinned image and gave the same
file (SHA-256 `9df62061…aacb`) and the same code hash as the program on devnet.

**Verified build.** On 4 December 2026 the remote verification service for devnet (`verify-devnet.osec.io`) built
this repository at commit `29c55cd` itself and got the hash of the program on chain
(`07d4b3b5…9ebe`): job `0fd96abf-2709-47f2-836d-3bcf24ffd12f`, status at
<https://verify-devnet.osec.io/status/PfCN13LS2JqJN8bqCUmfx2wsJaSo2RboWv6LZnhpJAs>. The build parameters are
written on devnet (repository, commit, library `powers_manifest`, `--arch v3`, the build image), uploaded by
`95oDJmaMp93qYVjBFXd5guyNo1AmU7KJmG2yVn8T2ntg`, the key that deployed the program: the program has no upgrade
authority left to upload them, and the service accepts the uploader for a frozen program. The image had to be
named, since the service had none for Solana 4.3.0 by default; `deployments/devnet-2026-12-03-v2.json` has the
transactions and the jobs, the two that failed included. Whether an explorer shows its mark for a devnet program
is the explorer's choice and is not checked here.

**Version 1 is on Solana devnet, immutable:** `4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW`
([explorer](https://explorer.solana.com/address/4yX13qvsNvEu7SWKi1J3AFM1TDpW25kWVtezZKYawZaW?cluster=devnet)),
deployed 3 December 2026. Its source is commit `a3d0628`; the record is in `deployments/devnet-2026-12-03.json`.

| Version 1 | |
|---|---|
| Program file | `dist/rule_manifest.so`, 81,512 bytes, SHA-256 `50c4ff1d5253be6b9871377fce5331e17028b0b64e6da3c4ec8318f68aaa520c` |
| Code hash on chain | `ec20ea8ce527b67b2f81e97b66a249b7191866d4d855fc6b96c10277801dea5e` (the file with trailing zeros removed, as `solana-verify get-program-hash` reports it) |
| Upgrade authority | none |

Version 1 is not a verified build and carries no `security.txt`.

## Examples

`examples/` has two worked manifests on devnet, one for a mint whose authorities are held directly and one for a
mint whose authorities are held by a program, with the addresses to read them from.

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
