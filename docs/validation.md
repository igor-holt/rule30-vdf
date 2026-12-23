# Verification record

**19 December 2026** · Local candidate 0.2.0 · [Base commit a0c36a7](https://github.com/igor-holt/rule30-vdf/commit/a0c36a7a0675434bb66af6ca209215a8abdf9466)

**Result** All 19 Rust tests and 10 signed-receipt tests passed locally. The result supports functional interoperability on this build. It provides no independent security assessment, NIST algorithm certificate or FIPS module validation.

| Check | Observed result |
| --- | --- |
| Baseline | 7 unit and 5 proof tests passed on the upstream archive. The SHA-256 digests of all 45 downloaded dependencies matched the original lockfile. |
| Rust candidate | 7 unit and 12 integration tests passed. Formatting and Clippy with warnings denied passed. |
| Proof compatibility | An authentic legacy proof for an eight-cell, 16-row zero trace verified with 0.1.0. The v2 verifier refused its legacy metadata. The suite also checks other parameters, missing tags, malformed inputs, changed challenges and unexpected lengths. |
| Signed receipts | 10 tests passed, including both directions of OpenSSL signature interoperability, encrypted key import, independent seed and final-state computation, wrong key, altered context, corrupted proof with valid signature, trailing data, replay and concurrent consumption. |
| CLI | The unsigned 64-cell, 1,024-row demo verified. A separate 1,024-row receipt signed with a temporary encrypted OpenSSL key passed across processes. A second submission failed. The CLI refused invalid configuration values. |
| Benchmark | All four sizes completed. [Raw samples](../artifacts/benchmark.csv) and [settings](../artifacts/benchmark.md) describe the unsigned run. |

## Reproduce

The test host used Linux x86-64, Rust 1.100.1, Winterfell 0.13.1, Python 3.12.16, cryptography 50.0.0 with its OpenSSL 4.0.1 backend, and the separate OpenSSL 3.5.10 CLI. Both signature paths use OpenSSL technology. The cross-check covers two versions and interfaces, with no claim of independent implementation diversity.

Run from the project root in a Python virtual environment with OpenSSL 3.5+ on the executable path.

```bash
set -eu
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release
cargo run --locked --release
cargo build --locked --release --example receipt
python -m pip install --only-binary=:all: -r tools/requirements.txt
RULE30_OPENSSL_TEST=1 python tools/test_receipt.py -v
```

Set `RULE30_ENGINE` to the absolute helper path when using a custom Cargo target directory. The OpenSSL switch enables two interoperability tests that otherwise skip. For the manual CLI steps see the [signed receipt guide](post-quantum.md#run-a-signed-receipt). The one-off legacy proof was generated with the base commit and is excluded from the package.

`cargo bench --locked --bench readme_table` regenerates and overwrites both benchmark artifacts. The four measurements reflect one host and one execution. The full test suite ran locally. Hosted CI, the OCI container runtime, other platforms, the minimum Rust version and production key management were outside this run.
