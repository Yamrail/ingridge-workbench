#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Phase 1 parity runner with --measure-i5 local hardware benchmark receipt support."""

import hashlib
import json
import os
import pathlib
import platform
import statistics
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
VECTORS = ROOT / "tests/parity_vectors_v1.jsonl"
CANONICAL_SHA256 = "8fc52028faea7368bcef1a4704919bffbaeb44c480eaad7037dd02e00bf458dd"

EXE_EXT = ".exe" if os.name == "nt" else ""
PY_BIN = [sys.executable, str(ROOT / "ref_python/flange_validator.py"), str(VECTORS)]
RS_BIN = [str(ROOT / f"crates/yr-flange-validator/target/release/yr-flange-validator{EXE_EXT}"), str(VECTORS)]


def detect_cpu_name() -> str:
    if os.name == "nt":
        try:
            out = subprocess.check_output(
                ["powershell", "-NoProfile", "-Command", "(Get-CimInstance Win32_Processor).Name"],
                text=True,
                stderr=subprocess.DEVNULL,
            ).strip()
            if out:
                return out.splitlines()[0].strip()
        except Exception:
            pass
    else:
        try:
            for line in pathlib.Path("/proc/cpuinfo").read_text(encoding="utf-8", errors="ignore").splitlines():
                if line.startswith("model name"):
                    return line.split(":", 1)[1].strip()
        except Exception:
            pass
    return platform.processor() or platform.machine()


def main() -> int:
    measure_i5 = "--measure-i5" in sys.argv[1:]
    vec_sha = hashlib.sha256(VECTORS.read_bytes()).hexdigest()

    py_proc = subprocess.run(PY_BIN, capture_output=True, text=True, check=True)
    rs_proc = subprocess.run(RS_BIN, capture_output=True, text=True, check=True)

    py_rows = [json.loads(l) for l in py_proc.stdout.strip().splitlines()]
    rs_rows = [json.loads(l) for l in rs_proc.stdout.strip().splitlines()]
    expected = [json.loads(l) for l in VECTORS.read_text(encoding="utf-8").strip().splitlines()]

    mismatches = []
    pass_bound_ids = []
    for exp, py, rs in zip(expected, py_rows, rs_rows):
        want = {
            "vector_id": exp["vector_id"],
            "verdict": exp["expected_verdict"],
            "trip_cause": exp["expected_trip_cause"],
            "fail_action": exp["expected_fail_action"],
        }
        if rs.get("verdict") == "PASS_BOUND":
            pass_bound_ids.append(exp["vector_id"])
        if py != want or rs != want:
            mismatches.append({"vector_id": exp["vector_id"], "expected": want, "python": py, "rust": rs})

    report = {
        "spec_id": "YR_FLANGE_VALIDATOR_PHASE1_IMPL_R001",
        "parity_vectors_sha256": vec_sha,
        "canonical_sha256_match": vec_sha == CANONICAL_SHA256,
        "total_vectors": len(expected),
        "matched": len(expected) - len(mismatches),
        "pass_bound_vector_ids": pass_bound_ids,
        "rust_stderr_metrics": rs_proc.stderr.strip(),
        "verdict": (
            "PARITY_PASS"
            if not mismatches and len(expected) == 20 and pass_bound_ids == ["PV-20"] and vec_sha == CANONICAL_SHA256
            else "HOLD_PARITY_MISMATCH"
        ),
        "mismatches": mismatches,
    }
    (ROOT / "evidence").mkdir(exist_ok=True)
    (ROOT / "evidence/parity_report_v1.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2))

    if measure_i5:
        wall_us = []
        per_vec_us = []
        for _ in range(21):
            t0 = time.perf_counter_ns()
            p = subprocess.run(RS_BIN, capture_output=True, text=True, check=True)
            wall_us.append((time.perf_counter_ns() - t0) / 1000.0)
            for tok in p.stderr.strip().split():
                if tok.startswith("median_us="):
                    per_vec_us.append(int(tok.split("=", 1)[1]))
        peak_rss_mb = None
        if os.name != "nt":
            import resource
            peak_rss_mb = round(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024.0, 2)
        cpu_name = detect_cpu_name()
        is_i5_8xxx = "i5-8" in cpu_name.lower()
        receipt = {
            "spec_id": "YR_NOCA_INGRIDGE_PHASE1_CLOSURE_AND_PHASE2_R001",
            "step_id": "P1-CLOSE-02",
            "measured_cpu": cpu_name,
            "is_target_i5_8xxx": is_i5_8xxx,
            "e2e_inv_05_note": "Recorded strictly on local measured_cpu; never generalized across CPU generations.",
            "parity_vectors_sha256": vec_sha,
            "canonical_sha256_match": vec_sha == CANONICAL_SHA256,
            "runs": 21,
            "total_20vec_wall_median_us": round(statistics.median(wall_us), 2),
            "per_vector_median_us": statistics.median(per_vec_us) if per_vec_us else None,
            "peak_rss_mb": peak_rss_mb,
            "verdict": "PASS_LOCAL_BENCHMARK" if (report["verdict"] == "PARITY_PASS" and is_i5_8xxx and statistics.median(per_vec_us) < 1000) else "HOLD_NON_TARGET_CPU_OR_PENDING",
        }
        (ROOT / "evidence/phase1_i5_benchmark_receipt.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(receipt, indent=2))

    return 0 if report["verdict"] == "PARITY_PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
