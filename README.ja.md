# ingridge-workbench (`v0.1.0-pre`) — 日本語補助ドキュメント

> **言語優先規定（Language Authority）:** 本ファイルは補助用の日本語版です。英語正本 [`README.md`](README.md)・[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)・[`docs/EVIDENCE_BOUNDARY.md`](docs/EVIDENCE_BOUNDARY.md) との間に差異がある場合は、**常に英語正本が優先**されます。

> **制御権限アンカー（Control Plane Authority）**
> `ingridge-workbench` は、`ingridge-gen-os` を唯一の正本制御権限としてアンカーされた決定論的実行境界ワークベンチです。自律プランニング、包括的なツール承認、暗黙の権限昇格は一切付与せず、`ingridge-gen-os` に結合されていないアクションはすべて fail-closed（`HOLD`）となります。

## 1. 概要

`ingridge-workbench` は、`ingridge-gen-os` 系統の実行系ツールおよび決定論的フランジ検証（`yr.flange.tensor.v1`）のリファレンス実装です。手数削減と実行項目制限（検疫・複合シェル AST 展開・閉語彙検証・fail-closed 遮断）を、外部依存ゼロの Rust 単一パイプラインと Python 標準ライブラリ版オラクルで扱います。

- すべてのフランジエンベロープ（`yr.flange.tensor.v1`）は `ingridge-gen-os` への結合（`board_epoch` / `policy_epoch` / `to_sha256`）を必須とします。
- 本プレリリースの単体実行モードは契約パリティ検証のみを行い、`ingridge-gen-os` 実クレートへの結合（`UNV-03`）が完了するまで `HOLD` を維持します。

## 2. 謝辞・ライセンス

- **ライセンス:** Apache-2.0（クリーンルーム `std` のみ、外部 Cargo 依存 0、GPL/AGPL 混入ゼロ）。全文は [`LICENSE`](LICENSE) を参照してください。
- **帰属・謝辞:** 着想元および静的監査対象である **NVIDIA/NOCA (`@ccf20b80`)** および **NVIDIA OpenShell (`v0.1.4`)**（いずれも Apache-2.0）へ敬意と謝辞を表します。詳細は [`NOTICE`](NOTICE) に記載しています。

## 3. 実機検証メトリクス（`E2E-INV-05`）

- **実測環境:** `Intel(R) Core(TM) i5-8250U`（第 8 世代オフィス PC 実機）
- **Phase 1 フランジゲート:** 中央値 **12 µs/vector**、ピーク RSS **4.53 MB**、パリティ **20/20 一致**（`PV-20` のみ `PASS_BOUND`）
- **Phase 2 (`EXP-01` + アダプタ):** 中央値 **8 µs/vector**、パリティ **15/15 一致**、`/bin/bash -n` 差分検証 **9/9**（fail-open 0 件）
- **構造圧縮比:** ゲート関連 AST 分岐 **7,557 → 134**（**56.40 倍**、**-98.23%**）

※ 上記はゲート単体の実測値であり、エフェクタ実行やネットワーク・LLM 推論を含むシステム全体の E2E 遅延へ過一般化しません（`E2E-INV-05`）。元 NOCA スタックとの比較は未実測の `modeled_delta` として [`evidence/per_point_latency_reduction_r001.json`](evidence/per_point_latency_reduction_r001.json) で厳格分離しています。

## 4. 未閉鎖境界（Open Boundaries）

- **`UNV-03-PRIVATE-CRATE-BINDING`:** 非公開の `ingridge-gen-os` / `yr-atg-circuit-breaker` 実クレートとのコンパイル時結合は、外部契約境界（`specs/ingridge_flange_mapping_v1.yaml`）として分離しています。

## 5. クイックスタート

```bash
cd crates/yr-flange-validator
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

cd ../..
python3 tests/run_parity_v1.py
python3 tests/run_phase2_parity.py
```
