# Worked examples on devnet

Two test mints on Solana devnet, one for each common token design, each with a powers manifest written through
version 2 of the program (`PfCN13LS2JqJN8bqCUmfx2wsJaSo2RboWv6LZnhpJAs`). The mints have no value and no holders,
and every condition and clause in the manifests is an example (`example-terms.md`). `record.json` has the
addresses and the transactions.

| | Design 1: authorities held directly | Design 2: authorities held by a program |
|---|---|---|
| Mint | `6ZKNPxydiUGbMGaWrEYgBv4bza7HbqvGYMNWgigeeo7c` | `DpxWGUthgK7jB48yNJ1TJcfFJ8wNy2WJhyEJxLWL7BYM` |
| What the chain shows | mint, freeze, permanent delegate, pause and metadata, all with one key | mint, freeze and permanent delegate with an account a program owns; the program can be upgraded by one key; metadata with a key |
| Manifest | `design-1-direct.manifest.json` | `design-2-program.manifest.json` |
| Manifest account | `Ah7gBnq8QfvMmkT6PLHGC9522oCPjjnGvJ4ZsJmhVfAJ` | `FKkg6fTsxq3BdHhPhZGuXG5KTRtGFuv1i5aHkbG62nDQ` (for the mint), `6bwNthrQQMK2JhmWiuurFHREdBqgSJzMPRgsyaLxSbfb` (for the program) |
| Written by | the mint's metadata update authority | the mint's metadata update authority; for the program, its upgrade authority, bound to its code hash and deploy slot |

How each was made: the mint was read from the chain, a manifest was drafted from what the chain shows (every
authority, and who stands behind it), the conditions and the clause for each power were filled in, the manifest was
checked against the chain with a reference verifier (no omission, no mismatch), and then written and read back.

Three things the examples show:

- **The chain holds the hash and a URI, not the JSON.** A manifest of this size (about 3,000 bytes) does not fit
  in one Solana transaction, so `inline` is only for very small manifests. A reader fetches the JSON from the URI
  and checks it against `content_hash` (SHA-256 of the JSON in canonical form: keys sorted, no whitespace).
- **A program has its own manifest account.** In design 2 the same statement is stored twice: for the mint, and for
  the program that holds the mint's authorities. The second is bound to the program's code hash and deploy slot,
  so an upgrade makes it stale until the upgrade authority writes again.
- **The manifest states powers; it does not limit them.** In design 1 one key holds every power. The manifest says
  so, and says on what conditions the issuer undertakes to use each.

The program of design 2 (`2Ss3Zxz3xkvB14Jnw9Qi2ymphgEGEgU57RUkveuLP5uy`) is a stand-in: a second, upgradeable copy
of the manifest program's own code. It can exercise none of the powers it holds. It is there so that the chain
shows an authority held by a program that can be upgraded.
