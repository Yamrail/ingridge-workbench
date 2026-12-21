# Dataset Card Supplement — Evidence Boundaries & Provenance (`ingridge-workbench`)

> **Governance Notice:** `verdict: HOLD` · `human_gate: HUMAN_ONLY` · `authority_effect: NONE` · `canonical_effect: NONE` · `license: Apache-2.0` · `ingridge-gen-os` remains the sole canonical control-plane authority.  
> **Language Policy:** English is primary/authoritative; Japanese follows as secondary.

## 1. Dataset Size & Counting Basis (A04)

- **Published index split (`data/results_index.jsonl`)**: **15 verified rows** (`size_categories: n<1K`), with **0 template rows**:
  - `MEASURED`: 11 rows (3 local `i5-8250U` runtime receipts, 2 static AST counts, 6 line-pinned static audit records)
  - `DERIVED`: 2 rows (AST compression ratios and normalized per-defect / per-branch latency)
  - `MODELED`: 2 rows (explicitly non-empirical baseline delta scenarios)
- **Nested test cases (counted separately, NOT counted as dataset rows)**: **44 total** (`20` in `tests/parity_vectors_v1.jsonl` + `15` in `tests/parity_vectors_v2_exp01.jsonl` + `9` `/bin/bash -n` differential checks).
- **Canonical source files**: 27 files pinned in `evidence/SHA256SUMS.txt` (unchanged from `Yamrail/ingridge-workbench@v0.1.0-pre`, commit `46c5a4b30cf44e75c7f8a367dad4a8ff937417fe`).

## 2. Claim Classification & Mandatory Boundaries (A07 / E2E-INV-05)

- **Measured (`MEASURED`)**: Only standalone `yr-flange-validator` binary latency (`12 µs/vector` Phase 1 median across 21 runs; `8 µs/vector` Phase 2 median) and peak RSS (`4.53 MB`, Win32 `psapi.dll GetProcessMemoryInfo PeakWorkingSetSize`) on `Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz`. Never generalized across CPU generations or full effector E2E latency.
- **Modeled (`MODELED` — `>10000x` claim boundary)**: Any ratio exceeding `10,000×` (such as `250,000 µs / 12 µs` under `MODELED_GUARDRAIL_CONTAINER_HOP`) is strictly **`MODELED`** (`modeled_delta`). The original NOCA Multipass/Docker/HTTP stack was **not** live-benchmarked on `i5-8250U`; claiming an empirical `>10,000×` speedup is **FORBIDDEN**.
- **File comparison basis (`474 vs 3`)**: From `evidence/branch_defect_count_r001.json`, `474` denotes non-test source files in `NVIDIA/NOCA@ccf20b80` (`254` Go files in `cmd/` + `internal/` and `220` Python files in `agent/src/noca_agent/` + `controllers/`), whereas `3` denotes standalone Rust production gate files (`lib.rs`, `exp01.rs`, `ingridge_adapter.rs`, excluding `#[cfg(test)]`). This is an asymmetric full-stack-vs-gate scope comparison and must not be interpreted as functional 1:1 feature parity.
- **R011 Statistical & Patch Boundary (`STAT_01`)**: Isolated `S1` single-vector timing (`2 µs`) is separated from `S1B` 100-vector batch timing; R011_P3_01 isolated patch promotion remains `HOLD` / `HUMAN_ONLY`.

## 3. Hash Manifest & Viewer Separation (A05 / A06)

- **Canonical manifest**: `evidence/SHA256SUMS.txt` is preserved **untouched** and governs the 27 canonical source files from `v0.1.0-pre`.
- **Derived presentation manifest**: `DERIVED_SHA256SUMS.txt` hashes only HF presentation artifacts (`canonical_authority: NONE`).
- **Viewer independence**: Hugging Face Dataset Viewer status (`preview=false, viewer=false` in R014 live check) is tracked separately from evidence verification and cannot promote or invalidate evidence verdicts.

---

## 日本語補遺（Secondary — 副次・非正本）

> 本節は英語版の副次要約です。英日間に齟齬がある場合は**英語（正本）が優先**されます。

- **ガバナンス・ライセンス**: `verdict: HOLD` · `human_gate: HUMAN_ONLY` · `authority_effect: NONE` · `canonical_effect: NONE` · **`Apache-2.0`**（唯一の正本統制権威は `ingridge-gen-os`）。
- **データセット件数基準（A04）**: 公開インデックス `data/results_index.jsonl` は検証済み **15 行**（`MEASURED`: 11 行、`DERIVED`: 2 行、`MODELED`: 2 行、テンプレート行 `0` 件、`size_categories: n<1K`）。ネストされたテストケース **44 件**（`20` + `15` + `9`）はデータセット行数とは別計上。正本ソース 27 ファイルは `Yamrail/ingridge-workbench@v0.1.0-pre`（`46c5a4b30cf44e75c7f8a367dad4a8ff937417fe`）の `evidence/SHA256SUMS.txt` で不変固定。
- **主張分類と必須境界（A07 / E2E-INV-05 / R011 `STAT_01`）**:
  - `MEASURED` は `i5-8250U` 上の単独 `yr-flange-validator` バイナリのみ（Phase 1 中央値 `12 µs/vector`、Phase 2 中央値 `8 µs/vector`、最大 RSS `4.53 MB`）。他世代 CPU や E2E 遅延への一般化は禁止。
  - `>10,000×`（例：`250,000 µs / 12 µs`）はすべて **`MODELED`（`modeled_delta`）** であり、実測高速化としての主張は禁止。`474 vs 3` はフルスタック対単独ゲートの非対称比較であり 1:1 機能同等性を意味しない。R011 `STAT_01` に従い `S1`（`2 µs`）と `S1B` 100 ベクトルバッチは分離する。
- **マニフェスト・Viewer 独立性（A05 / A06）**: 正本 `evidence/SHA256SUMS.txt` は未改変で保持し、HF Dataset Viewer の稼働状態（R014 ライブ確認：`preview=false, viewer=false`）は証跡検証判定から独立して管理する。
