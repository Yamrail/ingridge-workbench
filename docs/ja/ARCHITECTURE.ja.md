# アーキテクチャ（`ingridge-workbench` v0.1.0-pre — 日本語補助版）

> **言語優先規定:** 英語正本 [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) が優先されます。

## 制御プレーン基準点

`ingridge-gen-os` が唯一の正本制御権限です。`ingridge-workbench` はステートレスかつ決定論的・パニックゼロの検証パイプラインとして動作し、スキーマ欠落・未知 enum・エポック不一致・未結合ハッシュ・未展開複合シェルをすべて fail-closed（`HOLD`）で遮断します。

## モジュール構成

1. **コアフランジバリデータ（`src/lib.rs` / `ref_python/flange_validator.py`）**: 5 次元（`D1..D5`）の完全性、閉語彙コード、単調ラッチ `M1`、`u64` 厳密予算、64 桁 hex `transition_sha256`、不可逆操作の 2 段階人間承認を検証。
2. **EXP-01 複合コマンド展開（`src/exp01.rs` / `ref_python/exp01_expander.py`）**: `specs/exp01_grammar_v1.yaml` に基づく決定論的字句展開。複合演算子・置換・リダイレクト・サブシェル・ネストシェル・未閉じクォートを `HOLD_EXP01_AST_ORACLE_REQUIRED` へ遮断。
3. **Ingridge / ATG ローカルアダプタ（`src/ingridge_adapter.rs` / `ref_python/ingridge_adapter.py`）**: `specs/ingridge_flange_mapping_v1.yaml` の 1 対 1 写像を実行し、生成した `yr.flange.tensor.v1` を直接 `evaluate_input()` へ委譲することで `TEST-01..TEST-05`（`E2E-INV-01..07`）を保存。
