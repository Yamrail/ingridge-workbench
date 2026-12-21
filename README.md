# ingridge-workbench (`v0.1.0-pre`)

> **Control Plane Authority Notice**
> ingridge-workbench is a deterministic execution-boundary workbench anchored to `ingridge-gen-os` as the sole canonical control authority. It never grants autonomous planning, blanket tool approval, or implicit authority promotion; any action unbound to `ingridge-gen-os` fails closed (`HOLD`).

> **Language Authority:** This English `README.md` (along with `docs/ARCHITECTURE.md` and `docs/EVIDENCE_BOUNDARY.md`) is primary/authoritative. The Japanese secondary summary below (and companion files `README.ja.md`, `docs/ja/ARCHITECTURE.ja.md`) is provided for convenience; English prevails on any discrepancy.

- **Release Type:** Open Reference Implementation / Pre-release (`v0.1.0-pre`)
- **Canonical Upstream Commit:** `Yamrail/ingridge-workbench` @ `46c5a4b30cf44e75c7f8a367dad4a8ff937417fe` (`v0.1.0-pre`)
- **Governance Verdict:** `HOLD` (Reference Gate Verified; Private Crate Binding & R011 Patch Promotion Pending — `HUMAN_ONLY`)
- **Authority / Canonical Effect:** `NONE` / `NONE`
- **License:** `Apache-2.0` (clean-room `std`-only; zero external Cargo crates; zero GPL/AGPL linkage)

---

## 1. Overview

`ingridge-workbench` is a clean-room reference workbench for deterministic execution-boundary validation and flange verification (`yr.flange.tensor.v1`) in the `ingridge-gen-os` ecosystem. It consolidates step-count reduction and strict execution gating (quarantine, compound-shell AST expansion, closed-vocabulary validation, and fail-closed `HOLD` enforcement) into a single zero-dependency Rust pipeline with a Python standard-library reference oracle.

- All flange envelopes (`yr.flange.tensor.v1`) require `ingridge-gen-os` binding (`board_epoch`, `policy_epoch`, and 64-hex `to_sha256`).
- Standalone pre-release mode validates contract parity only and remains `HOLD` until bound to `ingridge-gen-os` (`UNV-03`).

## 2. Acknowledgments & License

Licensed under the **Apache License, Version 2.0 (`Apache-2.0`)** (full text in [`LICENSE`](LICENSE); zero external Cargo dependencies; zero GPL/AGPL crate dependencies).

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

> **Explicit Boundary Disclaimer (`E2E-INV-05` & R010/R011 Caveats):**
> - The latency and RSS figures above measure the standalone deterministic gate binary only and MUST NOT be over-generalized to full end-to-end system latency including effector execution, network I/O, or LLM inference.
> - Any comparison against the original NOCA Multipass/Docker/HTTP stack (`>10,000×`) is strictly separated as unmeasured `MODELED` (`modeled_delta`) in [`evidence/per_point_latency_reduction_r001.json`](evidence/per_point_latency_reduction_r001.json) and [`docs/EVIDENCE_BOUNDARY.md`](docs/EVIDENCE_BOUNDARY.md).
> - Under R011 (`STAT_01` & `R011_P3_01`), single-vector `S1` latency (`2 µs` isolated) is strictly separated from `S1B` 100-vector batch timing, and the isolated Unicode/parser remediation patch (`SHA-256 dc271626675fa880213ac48ec3c8d774a552bb2b5e015c06f4dc26c1bf858b0e`) remains staged pending `HUMAN_ONLY` canonical promotion.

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

---

## 日本語要約（Secondary — 副次・非正本）

> 本節は英語版の副次要約です。英日間に齟齬がある場合は**英語（正本）が優先**されます。

- **概要・統治境界**: `ingridge-workbench`（`v0.1.0-pre`、正本コミット `Yamrail/ingridge-workbench` @ `46c5a4b30cf44e75c7f8a367dad4a8ff937417fe`）は、`ingridge-gen-os` を唯一の正本統制権威とする決定論的実行境界・フランジ検証（`yr.flange.tensor.v1`）のリファレンス実装です。`ingridge-gen-os` に未結合な操作はすべて Fail-Closed（`HOLD`）となります。
- **ガバナンス判定**: `verdict: HOLD` | `human_gate: HUMAN_ONLY` | `authority_effect: NONE` | `canonical_effect: NONE`（リファレンスゲート検証済み、非公開クレート結合 `UNV-03-PRIVATE-CRATE-BINDING` および R011 隔離パッチ昇格は `HUMAN_ONLY` 承認待ち）。
- **ライセンス**: **`Apache-2.0`**（ゼロ外部 Cargo 依存・Rust `std` のみ・Python 標準ライブラリのみ、GPL/AGPL とのクロスリンクなし）。
- **実測値と厳格な境界注記（`E2E-INV-05` / R010・R011 留保事項）**:
  - `Intel(R) Core(TM) i5-8250U` 上の単独ゲート実測値：Phase 1 中央値 `12 µs/vector`・最大 RSS `4.53 MB`・`20/20` パリティ、Phase 2 中央値 `8 µs/vector`・`15/15` パリティ・`9/9` `/bin/bash -n` 差分検査（Fail-Open 0 件）、構造 AST 分岐 `7,557 → 134`（`56.40×`, `-98.23%`、NOCA 非テスト 474 ファイル vs Rust ゲート 3 ファイルの非対称比較）。
  - これらの数値は**単独ゲートバイナリのみの実測値**であり、エフェクタ実行・ネットワーク I/O・LLM 推論を含む E2E 遅延へ一般化してはなりません。NOCA Multipass/Docker/HTTP スタック比 `>10,000×` は未実測の **`MODELED`（`modeled_delta`）** であり、実測高速化として主張することは禁止されています。
  - R011（`STAT_01`・`R011_P3_01`）により、単発 `S1`（`2 µs`）と `S1B` 100 ベクトルバッチ計測は明確に分離されており、Unicode/パーサ隔離パッチ（`SHA-256 dc271626675fa880213ac48ec3c8d774a552bb2b5e015c06f4dc26c1bf858b0e`）の正本昇格は `HUMAN_ONLY` 承認待ちです。
