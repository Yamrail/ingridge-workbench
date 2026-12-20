# Architecture (`ingridge-workbench` v0.1.0-pre)

> **Language Authority:** English authoritative. Japanese translation in [`docs/ja/ARCHITECTURE.ja.md`](ja/ARCHITECTURE.ja.md) is secondary.

## Control Plane Anchor

`ingridge-gen-os` is the sole canonical control authority. `ingridge-workbench` implements a stateless, deterministic, panic-free validation pipeline that evaluates proposals and receipts against `yr.flange.tensor.v1` and fails closed (`HOLD`) on any schema omission, unknown enum, epoch mismatch, unbound transition hash, or unexpanded compound shell expression.

## Pipeline Modules

1. **Core Flange Validator (`crates/yr-flange-validator/src/lib.rs` | `ref_python/flange_validator.py`)**
   - Enforces all 5 mandatory flange dimensions (`D1..D5`), closed router vocabulary, monotonic `M1` latch, `u64`-strict budget fields (`D5`), 64-hex `transition_sha256`, and two-step human signoff for irreversible actions.
   - Zero external crates; `#![forbid(unsafe_code)]`; `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]`.

2. **EXP-01 Compound Shell Expander (`crates/yr-flange-validator/src/exp01.rs` | `ref_python/exp01_expander.py`)**
   - Deterministic finite-state lexical expander governed by `specs/exp01_grammar_v1.yaml`.
   - Rejects compound operators (`&&`, `||`, `;`, `|`, `&`), command/variable substitution (`$(`, `${`, backticks — including inside double quotes), redirects, subshells, nested shells (`bash -c`, `eval`, `exec`, `source`), NUL/newlines, and ambiguous/unclosed quotes with `HOLD_EXP01_AST_ORACLE_REQUIRED`.
   - Differential-tested against `/bin/bash -n` (0 fail-open cases across all 9 shell vectors).

3. **Ingridge / ATG Local Adapter (`crates/yr-flange-validator/src/ingridge_adapter.rs` | `ref_python/ingridge_adapter.py`)**
   - 1-to-1 contract adapter defined in `specs/ingridge_flange_mapping_v1.yaml`.
   - Verifies `board_epoch`, `policy_epoch`, `active_node_id`, `to_sha256`, `solo_two_step_status`, and closed-vocabulary circuit-breaker states (`CLOSED`, `TRIP`, `HALF_OPEN`), then delegates the mapped `yr.flange.tensor.v1` directly to `evaluate_input()` so all `TEST-01..TEST-05` invariants (`E2E-INV-01..07`) are preserved.
   - Private crate internals (`UNV-03`) remain strictly outside this repository.
