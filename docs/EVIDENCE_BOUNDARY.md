# Evidence Boundary (`E2E-INV-05`)

> **Language Authority:** English authoritative.

## Epistemic Separation Rule (`E2E-INV-05`)

`ingridge-workbench` enforces a strict boundary between **measured** hardware telemetry and **modeled** architectural estimates:

1. **Measured (`evidence/phase1_i5_benchmark_receipt.json`, `evidence/phase2_parity_report.json`)**
   - Hardware: `Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz` (8th-gen office PC).
   - Phase 1 standalone gate: **12 µs/vector** median (21 runs), **4.53 MB** `PeakWorkingSetSize` (Win32 `psapi.dll` `GetProcessMemoryInfo`), **20/20** canonical parity (`SHA-256: 8fc52028faea7368bcef1a4704919bffbaeb44c480eaad7037dd02e00bf458dd`).
   - Phase 2 standalone gate (`EXP-01` + Ingridge adapter): **8 µs/vector** median, **15/15** parity, **9/9** `/bin/bash -n` differential checks (`fail_open_detected: false`).
   - Scope limit: These measurements cover **deterministic gate evaluation only**. They do not include effector execution, OS process launch, network round-trips, or LLM inference.

2. **AST Structural Count (`evidence/branch_defect_count_r001.json`)**
   - Counted via real `go/ast` (254 non-test Go files) and Python `ast` (220 non-test Python files) against `NVIDIA/NOCA@ccf20b80fa8633a611d3690a40a612aca763dc09`, compared against the 3 production Rust gate files (`#[cfg(test)]` excluded).
   - Gate-related branches: **7,557 → 134** (**56.40×** compression, `-98.23%`); non-gate plumbing branches (`6,522` in NOCA, `40` in Rust) are recorded separately from the gate denominator.

3. **Modeled (`evidence/per_point_latency_reduction_r001.json` → `modeled`)**
   - Because the original NOCA Multipass/Docker/HTTP stack was not live-benchmarked on the `i5-8250U` host, any latency delta against NOCA is explicitly tagged `modeled_delta` and never merged into `measured` fields.
