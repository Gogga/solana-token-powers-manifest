# Security

To report a vulnerability in the program, use the contact at https://vitnigateway.com/ and write "Powers Manifest
security" in the subject. Please do not open a public issue for a vulnerability.

What helps: the program address and cluster, the transaction or the account bytes that show the problem, and what
you expected instead.

A deployed program has no upgrade authority, so a fault cannot be patched in place. A fix is a new version at a new
address; this file and the README will say which versions are affected, and verifiers will be told to stop trusting
them.

In scope: a manifest written by someone other than the subject's authority, a manifest bound to code other than
the code deployed at the slot it names, a second manifest for a subject nobody can change, and any way to change or
close a manifest account other than `Write`.

Not in scope: what a manifest says. The program checks who writes, never whether the statement is true or complete;
that is for a verifier to compare with the chain.
