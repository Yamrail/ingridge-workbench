#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Phase 2 parity harness (STAGE 2A EXP-01 + /bin/bash -n differential + STAGE 2B Ingridge adapter)."""

import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "ref_python"))

from exp01_expander import evaluate_exp01
from flange_validator import evaluate_input
from ingridge_adapter import evaluate_ingridge_adapter

VECTORS = ROOT / "tests/parity_vectors_v2_exp01.jsonl"
EXE_EXT = ".exe" if os.name == "nt" else ""
RS_BIN = [str(ROOT / f"crates/yr-flange-validator/target/release/yr-flange-validator{EXE_EXT}"), "--phase2", str(VECTORS)]


def run_bash_syntax_check(raw_cmd: str) -> str:
    bash = shutil.which("bash")
    if not bash:
        return "BASH_UNAVAILABLE"
    p = subprocess.run([bash, "-n", "-c", raw_cmd], capture_output=True, text=True)
    return "SYNTAX_OK" if p.returncode == 0 else "SYNTAX_ERROR"


def main() -> int:
    expected = [json.loads(l) for l in VECTORS.read_text(encoding="utf-8").strip().splitlines() if l.strip()]
    rs_proc = subprocess.run(RS_BIN, capture_output=True, text=True, check=True)
    rs_rows = [json.loads(l) for l in rs_proc.stdout.strip().splitlines()]

    mismatches = []
    bash_diff_checks = []
    for exp, rs in zip(expected, rs_rows):
        mode = exp["mode"]
        inp = exp["input"]
        if mode == "exp01":
            raw_out = evaluate_exp01(inp.get("raw_command"), inp.get("max_subactions", 1))
            py = {
                "vector_id": exp["vector_id"],
                "verdict": raw_out["verdict"],
                "trip_cause": raw_out["trip_cause"],
                "fail_action": raw_out["fail_action"],
            }
            bash_status = run_bash_syntax_check(inp.get("raw_command", ""))
            # Differential invariant: if bash -n reports SYNTAX_ERROR, EXP-01 MUST NOT pass
            fail_open = (bash_status == "SYNTAX_ERROR" and py["verdict"] == "PASS_BOUND")
            bash_diff_checks.append({
                "vector_id": exp["vector_id"],
                "bash_n": bash_status,
                "exp01_verdict": py["verdict"],
                "fail_open_detected": fail_open,
            })
            if fail_open:
                mismatches.append({"vector_id": exp["vector_id"], "error": "BASH_DIFFERENTIAL_FAIL_OPEN"})
        elif mode == "ingridge_adapter":
            out = evaluate_ingridge_adapter(inp)
            py = {"vector_id": exp["vector_id"], **out}
        else:
            out = evaluate_input(inp)
            py = {"vector_id": exp["vector_id"], **out}

        want = {
            "vector_id": exp["vector_id"],
            "verdict": exp["expected_verdict"],
            "trip_cause": exp["expected_trip_cause"],
            "fail_action": exp["expected_fail_action"],
        }
        if py != want or rs != want:
            mismatches.append({"vector_id": exp["vector_id"], "expected": want, "python": py, "rust": rs})

    report = {
        "spec_id": "YR_NOCA_INGRIDGE_PHASE1_CLOSURE_AND_PHASE2_R001",
        "total_vectors": len(expected),
        "matched": len(expected) - len(mismatches),
        "rust_stderr_metrics": rs_proc.stderr.strip(),
        "bash_differential_checks": bash_diff_checks,
        "verdict": "PHASE2_PARITY_PASS_PENDING_I5_CLOSURE" if not mismatches else "HOLD_PHASE2_MISMATCH",
        "mismatches": mismatches,
    }
    (ROOT / "evidence/phase2_parity_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2))
    return 0 if not mismatches else 1


if __name__ == "__main__":
    raise SystemExit(main())
