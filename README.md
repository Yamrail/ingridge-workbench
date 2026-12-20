# ingridge-workbench (`v0.1.0-pre`)

> **Control Plane Authority Notice**
> ingridge-workbench is a deterministic execution-boundary workbench anchored to `ingridge-gen-os` as the sole canonical control authority. It never grants autonomous planning, blanket tool approval, or implicit authority promotion; any action unbound to `ingridge-gen-os` fails closed (`HOLD`).

> **Language Authority:** This English `README.md` (along with `docs/ARCHITECTURE.md` and `docs/EVIDENCE_BOUNDARY.md`) is authoritative. Japanese companion documents (`README.ja.md`, `docs/ja/ARCHITECTURE.ja.md`) are provided for convenience; English prevails on any discrepancy.

- **Release Type:** Open Reference Implementation / Pre-release (`v0.1.0-pre`)
- **Governance Verdict:** `HOLD` (Reference Gate Verified; Private Crate Binding Pending — `HUMAN_ONLY`)
- **Authority / Canonical Effect:** `NONE` / `NONE`
- **License:** Apache-2.0 (clean-room `std`-only; zero external Cargo crates)

---

## 1. Overview

`ingridge-workbench` is a clean-room reference workbench for deterministic execution-boundary validation and flange verification (`yr.flange.tensor.v1`) in the `ingridge-gen-os` ecosystem. It consolidates step-count reduction and strict execution gating (quarantine, compound-shell AST expansion, closed-vocabulary validation, and fail-closed `HOLD` enforcement) into a single zero-dependency Rust pipeline with a Python standard-library reference oracle.

- All flange envelopes (`yr.flange.tensor.v1`) require `ingridge-gen-os` binding (`board_epoch`, `policy_epoch`, and 64-hex `to_sha256`).
- Standalone pre-release mode validates contract parity only and remains `HOLD` until bound to `ingridge-gen-os` (`UNV-03`).

## 2. Acknowledgments & License

Licensed under the **Apache License, Version 2.0** (full text in [`LICENSE`](LICENSE); zero external Cargo dependencies; zero GPL/AGPL crate dependencies).

This clean-room implementation respectfully acknowledges architectural inspiration and static-audit reference targets from:
- **NVIDIA-Labs Open Computer Agent (`NVIDIA/NOCA@ccf20b80`)** — Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES (Apache-2.0)
- **NVIDIA OpenShell (`ai-openshell/openshell@v0.1.4`)** — Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES (Apache-2.0)

See [`NOTICE`](NOTICE) for full attribution details.

## 3. Verified Metrics (`E2E-INV-05`)

All figures below under **Measured** were collected locally on target office-PC hardware (`Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz`) with zero extrapolation:

| Metric | Measured Result (`i5-8250U`) | Evidence Artifact |
| :--- | :--- | :--- |
| **Phase 1 Flange Gate (`yr.flange.tensor.v1`)** | **12 µs/vector** median, **4.53 MB** peak RSS, **20/20** parity (`PV-20` only `PASS_BOUND`) | `evidence/phase1_i5_benchmark_receipt.json` |
| **Phase 2 (`EXP-01` + Ingridge Adapter)** | **8 µs/vector** median, **15/15** parity, **9/9** `/bin/bash -n` differential checks (0 fail-open) | `evidence/phase2_parity_report.json` |
| **Structural AST Compression** | **7,557 → 134** gate-related AST branches (**56.40×**, **-98.23%**) across 474 NOCA non-test files vs 3 Rust gate files | `evidence/branch_defect_count_r001.json` |
| **Rust Safety Lints** | `#![forbid(unsafe_code)]`, `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`, `clippy -D warnings`: 0 warnings, `cargo test`: 5/5 | `crates/yr-flange-validator/` |

> **Explicit Boundary Disclaimer (`E2E-INV-05`):** The latency and RSS figures above measure the standalone deterministic gate binary only and MUST NOT be over-generalized to full end-to-end system latency including effector execution, network I/O, or LLM inference. Any comparison against the original NOCA Multipass/Docker/HTTP stack is strictly separated as unmeasured `modeled_delta` in [`evidence/per_point_latency_reduction_r001.json`](evidence/per_point_latency_reduction_r001.json) and [`docs/EVIDENCE_BOUNDARY.md`](docs/EVIDENCE_BOUNDARY.md).

## 4. Open Boundaries

- **`UNV-03-PRIVATE-CRATE-BINDING`:** Compile-time binding to the private `ingridge-gen-os` and `yr-atg-circuit-breaker` internal Rust crates is intentionally separated at the adapter contract boundary (`specs/ingridge_flange_mapping_v1.yaml`). No private crate internals are included in this repository.

## 5. Quick Start

```bash
# 1. Lint, test, and build the zero-dependency Rust gate
cd crates/yr-flange-validator
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# 2. Run Phase 1 canonical parity (20/20 vectors)
cd ../..
python3 tests/run_parity_v1.py

# 3. Run Phase 2 EXP-01 + Ingridge adapter parity (15/15 vectors + bash -n diff)
python3 tests/run_phase2_parity.py
```

## Documentation Index

- English (Authoritative): [`README.md`](README.md) · [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) · [`docs/EVIDENCE_BOUNDARY.md`](docs/EVIDENCE_BOUNDARY.md)
- Japanese (Secondary): [`README.ja.md`](README.ja.md) · [`docs/ja/ARCHITECTURE.ja.md`](docs/ja/ARCHITECTURE.ja.md)
