# Post-quantum scope and migration guide

**Assessment date** 19 December 2026 · **Candidate** 0.2.0 · **Status** Research only

The [upstream snapshot](https://github.com/igor-holt/rule30-vdf/tree/a0c36a7a0675434bb66af6ca209215a8abdf9466) used BLAKE3-256 and a 96-bit minimum under Winterfell’s conjectured estimator. Its default estimate of 98 bits lacked a quantum interpretation. Version 0.2.0 changes the proof profile and adds a separate authenticated receipt example.

**Do not describe the VDF as NIST-approved, FIPS-validated or quantum secure.** The supported claim is that the experimental proof uses SHA3-256 and the optional receipt uses ML-DSA-65. A verifier learns that the signed bytes came from the holder of a pinned key and that the trace passed the specified proof check. The construction has no independent cryptographic audit.

## Scope of the standards

| Function | Candidate implementation | Applicable evidence and limits |
| --- | --- | --- |
| Proof commitments and Fiat–Shamir coin | Winterfell 0.13.1 `Sha3_256` and `DefaultRandomCoin` | [FIPS 202](https://csrc.nist.gov/pubs/fips/202/final) specifies SHA3-256. The [NIST hash list](https://csrc.nist.gov/projects/hash-functions) does not include BLAKE3. Winterfell still depends on the BLAKE3 crate. This project selects SHA3-256 for the active proof path. |
| Signature over a receipt | Pure ML-DSA-65, context `rule30-vdf/receipt/v1`, via Python cryptography | [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) specifies the signature algorithm. The trusted public key must come from the verifier. The packet cannot supply a replacement key or algorithm. |
| Key establishment and confidentiality | No key exchange, transport or encryption of the receipt | [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) covers ML-KEM. A network deployment needs a separate transport review. [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) describes an alternative signing family, SLH-DSA. |
| Trace proof and delay | Fixed SHA3-256 proof profile with a library policy check | The [NIST PQC standards](https://csrc.nist.gov/projects/post-quantum-cryptography) do not specify this STARK or the Rule 30 delay. A valid proof establishes the relation under the proof assumptions. It cannot establish a wall-clock delay or prove that sequential execution was necessary. |
| Module assurance | No module certificate or approved operating configuration established | [FIPS 140-3](https://csrc.nist.gov/pubs/fips/140-3/final) and [CMVP](https://csrc.nist.gov/projects/cryptographic-module-validation-program) concern cryptographic modules. Using a standard algorithm and passing local tests confer no validation. |

## Migrating from 0.1.0

1. Upgrade the prover and verifier together. Regenerate old proofs. The byte tag `rule30-vdf/winterfell/sha3-256/v2` is mandatory in trace metadata and enters the Winterfell public coin. Keep archival proofs separate. There is no automatic fallback.
2. Supply the expected width, endpoint vectors, `trace_rows` and `challenge` to `Rule30PublicInputs`. Derive expectations from the job. A proof cannot choose its own delay. Row zero holds the initial state. The caller requests one more row than the number of transitions.
3. Use `Rule30Prover::prove_trace` and `verify_proof`. Direct Winterfell calls can bypass application checks. The verifier checks the trace layout, profile tag, binary endpoints, modulus, constraint count, proof options and Winterfell’s `MinProvenSecurity(128)` policy. Its threshold is an engineering choice in Winterfell’s proof model. It is neither a 128-bit quantum guarantee nor a NIST category.
4. Keep unsigned research traces separate from signed jobs. The standard CLI and container are unsigned. Require `tools/receipt.py verify` when signer authentication is part of the acceptance decision. A signer cannot vouch for the truth or time of an external event through this receipt.

The profile uses 96 queries, blowup 16, zero grinding, a quadratic extension over f128, FRI folding factor 8, remainder degree 31 and linear batching in both steps. Ring size is 1–126 cells to keep serialized width below Winterfell’s 255-column decoding limit. Rows must be a power of two between 8 and 2^27 inclusive to fit Winterfell’s domain. These are format limits. Estimate memory and set resource limits before accepting jobs.

## Run a signed receipt

This local demo uses a fixed 64-cell ring and 8–65,536 rows. Use Python 3.12 and OpenSSL 3.5 or newer with ML-DSA-65 support. Run from the repository root on a trusted machine. Use a private directory outside the repository and a temporary test key. The seed-only option selects the encrypted PKCS#8 representation supported by the pinned [Python library](https://cryptography.io/en/latest/hazmat/primitives/asymmetric/mldsa/). The [OpenSSL key format guide](https://docs.openssl.org/3.5/man7/EVP_PKEY-ML-DSA/) describes the encodings.

```bash
set -eu
umask 077
demo="$(mktemp -d)"
cargo build --locked --release --example receipt
python3 -m venv "$demo/venv"
py="$demo/venv/bin/python"
"$py" -m pip install --only-binary=:all: -r tools/requirements.txt
openssl genpkey -algorithm ML-DSA-65 -provparam ml-dsa.output_formats=seed-only \
  -aes-256-cbc -out "$demo/signer.pem"
openssl pkey -in "$demo/signer.pem" -pubout -out "$demo/trusted.pem"

# Verifier registers a unique job against a previously trusted public key.
token=$("$py" tools/receipt.py request --public "$demo/trusted.pem" \
  --db "$demo/pending.sqlite" --rows 1024)

# Signer receives the public token, checks the requested workload and signs.
"$py" tools/receipt.py sign --private "$demo/signer.pem" --token "$token" \
  --out "$demo/result.r30"

# Verifier uses the original token, local state and trusted public key.
"$py" tools/receipt.py verify --public "$demo/trusted.pem" \
  --db "$demo/pending.sqlite" --token "$token" --packet "$demo/result.r30"
```

The CLI prompts for passphrases. Keep the private key on the signing host. Remove the demo directory after testing. For a nondefault Cargo target directory, pass `--engine /absolute/path/to/release/examples/receipt` before the subcommand. Only use a trusted build. The Rust helper alone never verifies signatures.

### Receipt encoding and trust

- The token is lowercase hexadecimal of a four-byte big-endian row count and a fresh 32-byte random challenge. The verifier stores that token with the public key in local SQLite.
- The ring seed is the first 64 bits of SHA3-256 over `rule30/seed/v1`, a zero byte and the challenge, most significant bit first. The public inputs bind all 32 challenge bytes separately. The seed has only 64 bits, and this example makes no randomness or delay guarantee.
- The packet contains a 3,309-byte ML-DSA-65 signature followed by its exact signed payload. The payload contains the ASCII tag `rule30/receipt/v1` and a zero byte, the proof profile tag and a zero byte, the decoded 36-byte token, 64 initial cells, 64 final cells and the canonical Winterfell proof. Each cell is one byte, 0 or 1. The payload limit is 1 MiB.
- Verification checks the pending job and key, verifies the signature before passing bytes to Rust, reconstructs the expected prefix, checks canonical proof serialization and verifies the STARK. Successful verification consumes the job atomically. Reuse fails within that database. A copy, rollback or independent verifier database can invalidate this replay protection. Jobs have no automatic expiry. This is a single-host demonstration.
- Treat the helper as an isolated input parser. Apply memory and execution limits for deployment. A byte limit and timeout alone do not bound all internal allocations.

## Acceptance before production use

- Specify the actual use case and threat model. Obtain independent review of the finite-ring delay assumption, proof system, exact parameters and quantum security arguments. Avoid using this prototype where a time guarantee is required.
- Define trusted key distribution, revocation, rotation, secure storage, job expiry, consistent replay state across verifiers and secure transport. Minimize access to the signing host and its execution path.
- Where validated operation is required, map every service to the exact CMVP certificate, version, environment, approved mode and security policy. Validate scope with the responsible assessor. The current Rust and Python builds have no such evidence.
- Rerun the [test record](validation.md) on the target build and platform. A passing test suite cannot establish cryptographic approval.
