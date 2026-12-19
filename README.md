# Rule 30 VDF

> **Experimental Rule 30 trace proofs with optional ML-DSA-65 signatures**

**Author:** Igor Holt, Founder of Kovach Enterprises LLC (2015)  
**Organization:** Kovach Enterprises LLC  
**Location:** Pasadena, Maryland, USA  
**Date:** March 2026 (Updated December 2026)<br>
**Status:** Unaudited research prototype • v0.2.0 breaks proof compatibility

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![STARKs](https://img.shields.io/badge/STARKs-Winterfell-6E44FF?style=for-the-badge)](https://github.com/winterfell)
[![License](https://img.shields.io/badge/License-MIT%2FApache-blue?style=for-the-badge)](LICENSE)

## What a verifier learns

The Rust verifier checks a Winterfell STARK for a periodic Rule 30 ring. It checks both endpoint states, the ring width and the requested number of rows. A trace of T rows has T − 1 transitions. The optional [signed receipt](docs/post-quantum.md#run-a-signed-receipt) binds that computation to a verifier challenge and an ML-DSA-65 key.

**Post-quantum security of the VDF remains unestablished.** The proof uses SHA3-256. ML-DSA-65 authenticates the receipt. Neither establishes a minimum elapsed time, sequentiality against a quantum adversary or a NIST security category for the complete protocol. The default CLI and container demonstrate unsigned traces. See the [standards assessment and migration guide](docs/post-quantum.md).

## Research applications

The project explores verification for delay functions, sequencing and randomness research. Do not use this prototype as a production time lock, timestamp or randomness beacon. This independent project has no Ethereum Foundation funding or endorsement.

### For Mathematics
Rule 30 is the subject of **three open $10,000 prizes** from the Wolfram Foundation. Our algebraic decomposition framework opens new research avenues toward resolving these long-standing questions.

---

## 📊 Measured Performance

One release-mode run on the default 64-cell ring with the center bit set. The prover used Winterfell 0.13.1, SHA3-256, 96 queries, blowup 16 and a quadratic extension. Each row reports one trace build, one proof and the median of 19 verifications after warmup. These figures exclude signing.

| Delay steps (trace rows) | Work time | Proof generation | Verify time (median) | Proof size |
|--------------------------|-----------|------------------|----------------------|------------|
| 1,024 | 3.46 ms | 510.59 ms | 7.63 ms | 304.3 KiB |
| 4,096 | 19.93 ms | 3.094 s | 9.89 ms | 345.4 KiB |
| 16,384 | 70.75 ms | 11.716 s | 10.83 ms | 381.5 KiB |
| 65,536 | 326.29 ms | 48.758 s | 15.24 ms | 434.8 KiB |

Verification cost more than rebuilding the shortest trace in this run. At 65,536 rows it took about 15 ms against 326 ms for the trace. The single-threaded run used Rust 1.100.1 on a 9-vCPU Intel Xeon Platinum 8573C guest with 9.7 GiB RAM. Results vary by machine. See the [samples](artifacts/benchmark.csv) and [run settings](artifacts/benchmark.md).

---

## 💰 Revenue Opportunities

This project is designed as a **foundational revenue stream** within a diversified financial infrastructure:

1. **Independent security audit funding** — to be determined (no Ethereum Foundation funding sought or received; funds audit + hardening)
2. **Wolfram Foundation Rule 30 Prizes** — Up to $30K (longer-term research leverage)
3. **Enterprise Licensing** — Research prototypes for sequencing and verification
4. **Future Integration** — Sovereign AI orchestration platforms, randomness beacon research, and hybrid human-AI trust primitives

**Strategic Fit:** Directly advances 13 independent revenue streams target by providing a high-value, defensible cryptographic primitive with clear grant and licensing pathways.

---

## 🛠 Technical Summary

- **Language:** Rust
- **Language requirement:** Rust 1.87+ (Winterfell 0.13.1)
- **Proof System:** STARKs via open-source Winterfell 0.13
- **Field:** 128-bit prime field
- **Constraint System:** For the default ring of 64 cells, 257 constraints across 129 trace columns. 256 of the constraints are degree ≤ 2 and encode Rule 30 on 128 registers. One degree-1 constraint checks a row-index column, which keeps proof generation working when the Rule 30 state is constant.
- **Proof policy.** The verifier enforces one v2 profile and Winterfell’s `MinProvenSecurity(128)` check. This library threshold is specific to its proof model. It supplies no quantum bit rating.
- **Deployment:** Containerized with Podman (OCI-compliant, no Docker dependency)
- **Status:** Builds on Rust 1.87+ • Generates proofs • Verifies proofs • Cross-checked against a bitwise Rule 30 simulation • Benchmark harness included

---

## Security assumptions & limitations

The Rule 30 transition constraints and the separate delay conjecture require independent review. A valid trace does not measure time, establish real-world provenance or show that anyone followed a particular computation path. The public demo seed is fixed. The signed example adds challenge binding and one-time acceptance within the verifier’s local database. Protect that state and trust the signing key independently.

Version 0.2.0 requires new proofs. Callers must set `trace_rows` from their own request and pass the expected `challenge` in `Rule30PublicInputs`. Use `None` only for the unchallenged demo. No legacy verification fallback is provided. The complete [profile and limitations](docs/post-quantum.md) cover hash selection, signatures, deployment evidence and testing.

## 🗺️ Roadmap & Next Steps

1. **Security Audit** — Engage Trail of Bits, OtterSec, or equivalent for formal cryptographic review
2. **Cairo / Starknet verifier** — Implement this AIR in Cairo so a Starknet contract can verify the proof on-chain. This is the verifier path for a Starknet Seed Grant.
3. **Solidity Verifier** — On-chain verification contract for Ethereum mainnet
4. **Performance Optimization** — GPU acceleration + AVX-512 intrinsics to push prover to hardware limits
5. **Grant submissions** — Starknet Seed Grant package with working prover, tests, and benchmark harness (no ESP submission pending)
6. **Mainnet Integration** — Deploy as infrastructure for randomness beacons and decentralized sequencer initiatives
7. **Cross-Chain Expansion** — Solana, Base, and sovereign AI orchestration layers (Kovach Enterprises LLC)

---

## 📦 Repository Contents

- `src/` — Rust prover, verifier, AIR, and execution trace
- `tests/` — STARK proof tests (valid proofs, rejected tampering, naive cross-check)
- `benches/readme_table.rs` — Benchmark harness that regenerates the performance table
- `Containerfile` — Podman/OCI image (Rust 1.91 builder; Winterfell 0.13 needs Rust 1.87+)
- `examples/receipt.rs` and `tools/receipt.py` — Signed receipt example and tests
- `docs/` — Standards assessment and binary-tower AIR note (specification only; the shipped prover is the Winterfell prime-field AIR)
- `artifacts/` — CSV and Markdown written by the benchmark harness

**Build, test, and benchmark** (Rust 1.87+):

```bash
cargo test --locked --release
cargo run --locked --release
cargo bench --locked --bench readme_table
```

`RULE30_CELLS` (1–126, default 64) and `RULE30_STEPS` (trace rows, power of two from 8 through 2^27, default 1024) configure the CLI. `RULE30_BENCH_STEPS` overrides the benchmark delay list.

---

## 🤝 For Investors, Partners & Stakeholders

This VDF is a working research prototype: it builds, proves, and verifies. The next steps for a grant are an independent audit and an on-chain verifier, starting with Cairo for Starknet.

**Contact:**  
Igor Holt  
Founder, Kovach Enterprises LLC  
igor@kovachenterprises.com  
Pasadena, Maryland, USA

**Alignment:**  
- Sovereign AI orchestration & multi-agent systems  
- Research on ML-DSA-signed computation receipts
- Thermodynamic-aware & physics-informed computing  
- Decentralized AI economies & verifiable computation primitives  
- Hybridization of human and artificial intelligence through trustless coordination

---

## 📜 License

Dual-licensed under MIT OR Apache-2.0. See [LICENSE](LICENSE), [LICENSE-MIT](LICENSE-MIT), and [LICENSE-APACHE](LICENSE-APACHE).
