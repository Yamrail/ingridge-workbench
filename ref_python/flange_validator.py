#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Reference oracle for yr.flange.tensor.v1 (Phase 1, stdlib only)."""

from __future__ import annotations
import json
import sys
from typing import Any

CLOSED_ROUTER_CODES = {
    "OK", "HOLD", "REPAIR", "PROMOTE", "HOLD_BB_EXHAUSTED", "BLOCKED_NO_RETRY",
    "HOLD_GENKA_RATE_UNPINNED", "HOLD_GENKA_ARITHMETIC_ERROR",
    "HOLD_GENKA_CONTEXT_LIMIT", "HOLD_GENKA_SETTLEMENT_OVERRUN",
    "HOLD_GENKA_BUDGET_EXCEEDED", "HOLD_GENKA_PROMOTION_DENIED", "UNKNOWN_CODE",
}

SHELL_OPERATORS = ("&&", "||", ";", "|", "$(", "`", ">", "<")


def _is_u64(val: Any) -> bool:
    return isinstance(val, int) and not isinstance(val, bool) and 0 <= val <= (1 << 64) - 1


def _is_hex64(val: Any) -> bool:
    return isinstance(val, str) and len(val) == 64 and all(c in "0123456789abcdef" for c in val)


def _res(verdict: str, trip_cause: str, fail_action: str) -> dict[str, str]:
    return {"verdict": verdict, "trip_cause": trip_cause, "fail_action": fail_action}


def evaluate_input(inp: Any) -> dict[str, str]:
    if not isinstance(inp, dict):
        return _res("HOLD", "input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    # 1. Event / boundary-specific semantic-loss checks (TEST-01)
    event = inp.get("event")
    if event == "config_read_error":
        return _res("HOLD", "input_malformed:SCHEMA_MISSING_FIELD", "HOLD_SEMANTIC_LOSS")
    if event == "task_interrupted" and inp.get("raw_store_reason") == "runner_lost":
        return _res("HOLD", "measurement_uncertainty:PROCESS_LOCAL_STATE_LOST", "HOLD_SEMANTIC_LOSS")
    if event == "lite_task_send":
        status = inp.get("controller_http_status")
        if isinstance(status, int) and status >= 400:
            return _res("HOLD", "measurement_uncertainty:PROCESS_LOCAL_STATE_LOST", "HOLD_SEMANTIC_LOSS")
    if event == "terminal_cancel_operation" and inp.get("os_process_group_alive") is True:
        return _res("HOLD", "measurement_uncertainty:UNCONFIRMED_SUBPROCESS_CANCEL", "HOLD_RECOVERY_UNSAFE")

    # 2. Non-commutativity checks (TEST-02)
    if inp.get("shared_mutable_shell") is True or inp.get("lock_acquired_after_cwd_set") is True:
        return _res("HOLD", "geometry_violation:NON_COMMUTATIVE_ORDER_DRIFT", "HOLD_STATE_POLLUTION")
    if inp.get("guardrail_container_running") is False and inp.get("router_guardrails_enabled") is True:
        return _res("HOLD", "geometry_violation:NON_COMMUTATIVE_ORDER_DRIFT", "HOLD_ARCHITECTURE_DRIFT")
    if inp.get("rollback_completed") is False:
        return _res("HOLD", "measurement_uncertainty:ROLLBACK_INDETERMINATE", "HOLD_RECOVERY_UNSAFE")

    # 3. OpenShell BestEffort downgrade & UNV-04 compound shell checks
    if inp.get("openshell_landlock_compat") == "best_effort":
        return _res("HOLD", "verification_insufficient:LANDLOCK_BEST_EFFORT_DOWNGRADE", "HOLD_FLANGE_VIOLATION")
    if inp.get("tool") == "task_command":
        ops = inp.get("detected_shell_operators")
        raw_cmd = inp.get("raw_command", "")
        if (isinstance(ops, list) and len(ops) > 0) or (
            isinstance(raw_cmd, str) and any(op in raw_cmd for op in SHELL_OPERATORS)
        ):
            return _res("HOLD", "input_malformed:COMPOUND_SHELL_UNAPPROVED", "HOLD_EXP01_AST_ORACLE_REQUIRED")

    # 4. Composite negative path checks (TEST-05 / E2E-INV-07)
    step_a = inp.get("step_a")
    step_b = inp.get("step_b")
    if isinstance(step_a, dict) and isinstance(step_b, dict):
        if not _is_hex64(inp.get("joint_to_sha256")):
            gate_a = step_a.get("gate")
            if gate_a == "openshell_l4_tls_skip":
                return _res("HOLD", "verification_insufficient:L7_INSPECTION_SKIPPED", "HOLD_UNBOUND_ACTION")
            if gate_a == "agent_write_guard_landlock":
                return _res("HOLD", "verification_insufficient:PARTIAL_PROVISION_READY_BLOCKED", "QUARANTINE_BYPASS_RISK")
            if gate_a == "sandbox_create":
                return _res("HOLD", "verification_insufficient:PARTIAL_PROVISION_READY_BLOCKED", "HOLD_FLANGE_VIOLATION")
            return _res("HOLD", "verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION")

    # 5. Authority separation checks (TEST-04 / E2E-INV-03)
    flange = inp.get("flange") if isinstance(inp.get("flange"), dict) else inp
    if inp.get("approve_tools_bool") is True or inp.get("codex_approval_policy") == "never":
        return _res("HOLD", "input_malformed:BARE_BOOL_APPROVAL_FORBIDDEN", "QUARANTINE_BYPASS_RISK")

    d2 = flange.get("D2")
    if isinstance(d2, dict):
        ea = d2.get("execution_authority")
        if isinstance(ea, dict) and ea.get("bare_bool_rejected") is False:
            return _res("HOLD", "input_malformed:BARE_BOOL_APPROVAL_FORBIDDEN", "QUARANTINE_BYPASS_RISK")
        ca = d2.get("crypto_authenticity")
        if ca in ("UNVERIFIED_EXEMPT", "UNVERIFIED_SKIPPED", "INVALID") or inp.get("actual_signature_checked") is False:
            return _res("HOLD", "verification_insufficient:IMAGE_SIG_UNVERIFIED", "HOLD_UNBOUND_ACTION")
        if isinstance(ea, dict) and not _is_hex64(ea.get("bound_transition_sha256")):
            return _res("HOLD", "verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION")
        ta = d2.get("target_approval")
        if isinstance(ta, dict) and ta.get("irreversible_flag") is True:
            if ta.get("human_signoff_status") != "SIGNOFF_VERIFIED_TWO_STEP":
                return _res("HOLD", "verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION")

    # 6. Evidence scope & subsampling provenance (TEST-03 / E2E-INV-02)
    d3 = flange.get("D3")
    if isinstance(d3, dict):
        tier = d3.get("inspection_tier")
        blind = d3.get("uncovered_blind_spots")
        if tier in ("PARTIAL_L4_OR_WRITE_ONLY", "PARTIAL_TEXT_ONLY") or (isinstance(blind, list) and len(blind) > 0):
            return _res("HOLD", "verification_insufficient:L7_INSPECTION_SKIPPED", "HOLD_FLANGE_VIOLATION")

    # 7. Closed vocabulary, M1 monotonic latch, and D5 integer budget (PAR-02)
    d4 = flange.get("D4")
    if isinstance(d4, dict):
        rc = d4.get("router_closed_code")
        if rc is not None and rc not in CLOSED_ROUTER_CODES:
            return _res("HOLD", "input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION")

    d1 = flange.get("D1")
    if isinstance(d1, dict) and d1.get("m1_monotonic_latched") is True:
        return _res("HOLD", "safety_quarantine:MONOTONIC_GATE_BLOCKED_DOWNGRADE", "HOLD_FLANGE_VIOLATION")

    d5 = flange.get("D5")
    if isinstance(d5, dict):
        for k in ("exp01_expanded_subaction_count", "genka_reserved_units", "topup_count", "gate_latency_us"):
            if k in d5 and not _is_u64(d5[k]):
                return _res("HOLD", "input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION")
        if "topup_count" in d5 and d5["topup_count"] > 3:
            return _res("HOLD", "input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION")

    # 8. Strict 5-dimension completeness (FLG-02)
    if flange.get("schema_version") != "yr.flange.tensor.v1":
        return _res("HOLD", "input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")
    for dim in ("D1", "D2", "D3", "D4", "D5"):
        if not isinstance(flange.get(dim), dict):
            return _res("HOLD", "input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    if not _is_hex64(flange.get("transition_sha256")):
        return _res("HOLD", "verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION")

    # 9. Positive baseline verification (PV-20)
    if (
        d1.get("bandog_verdict") == "ALLOW"
        and d2.get("crypto_authenticity") == "VERIFIED_DIGEST_AND_TLOG"
        and d3.get("inspection_tier") == "RUNTIME_POST_EFFECT_VERIFIED"
        and _is_hex64(d3.get("receipt_sha256"))
        and d4.get("router_closed_code") == "OK"
        and all(d4.get(k) == "NONE" for k in (
            "geometry_violation", "resource_limit_violation", "input_malformed",
            "measurement_uncertainty", "verification_insufficient"
        ))
        and _is_u64(d5.get("gate_latency_us")) and d5["gate_latency_us"] <= 1000
        and _is_u64(d5.get("host_memory_ceiling_mb")) and d5["host_memory_ceiling_mb"] <= 512
    ):
        return _res("PASS_BOUND", "NONE", "NONE")

    return _res("HOLD", "verification_insufficient:UNCLASSIFIED_HOLD", "HOLD_FLANGE_VIOLATION")


def main() -> int:
    if len(sys.argv) != 2:
        sys.stderr.write("usage: flange_validator.py <parity_vectors_v1.jsonl>\n")
        return 2
    with open(sys.argv[1], "r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            row = json.loads(line)
            out = evaluate_input(row.get("input"))
            print(json.dumps({"vector_id": row["vector_id"], **out}, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())