#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""STAGE 2B: 1-to-1 local adapter mapping ingridge-gen-os & yr-atg-circuit-breaker -> yr.flange.tensor.v1."""

from __future__ import annotations
from typing import Any
from flange_validator import evaluate_input, _is_hex64, _is_u64

VALID_CB_STATES = {"CLOSED", "TRIP", "HALF_OPEN"}
VALID_CB_TRIP_CAUSES = {
    "NONE",
    "TRIP_GEOMETRY_Q_CUBE",
    "TRIP_KDOP_ANISOTROPY",
    "TRIP_GATE_BUDGET_EXCEEDED",
    "TRIP_SEARCH_BUDGET_EXCEEDED",
    "TRIP_INVALID_INPUT",
}
VALID_SOLO_TWO_STEP = {
    "NOT_REQUIRED_REVERSIBLE",
    "PENDING_HUMAN_ONLY",
    "SIGNOFF_VERIFIED_TWO_STEP",
}


def _hold(trip_cause: str, fail_action: str) -> dict[str, str]:
    return {"verdict": "HOLD", "trip_cause": trip_cause, "fail_action": fail_action}


def evaluate_ingridge_adapter(payload: Any) -> dict[str, str]:
    if not isinstance(payload, dict):
        return _hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    os_state = payload.get("ingridge_os")
    cb_state = payload.get("circuit_breaker")
    evidence = payload.get("evidence")
    budget = payload.get("budget")

    if not all(isinstance(x, dict) for x in (os_state, cb_state, evidence, budget)):
        return _hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    # 1. Epoch & node binding (ingridge-gen-os)
    be = os_state.get("board_epoch")
    ebe = os_state.get("expected_board_epoch")
    pe = os_state.get("policy_epoch")
    epe = os_state.get("expected_policy_epoch")
    if not all(_is_u64(v) for v in (be, ebe, pe, epe)):
        return _hold("input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION")
    if be != ebe or pe != epe:
        return _hold("geometry_violation:EPOCH_MISMATCH", "HOLD_FLANGE_VIOLATION")

    node_id = os_state.get("active_node_id")
    if not isinstance(node_id, str) or not node_id.strip():
        return _hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    to_sha = os_state.get("to_sha256")
    if not _is_hex64(to_sha):
        return _hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION")

    signoff = os_state.get("solo_two_step_status")
    if signoff not in VALID_SOLO_TWO_STEP:
        return _hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION")

    irreversible = os_state.get("irreversible_flag")
    if not isinstance(irreversible, bool):
        return _hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    # 2. Circuit breaker closed-vocabulary mapping (yr-atg-circuit-breaker)
    state = cb_state.get("state")
    cb_cause = cb_state.get("trip_cause")
    if state not in VALID_CB_STATES or cb_cause not in VALID_CB_TRIP_CAUSES:
        return _hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION")

    latched = cb_state.get("m1_monotonic_latched")
    if not isinstance(latched, bool):
        return _hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION")

    m1_latched = latched or (state != "CLOSED")
    geom_viol = cb_cause if cb_cause in ("TRIP_GEOMETRY_Q_CUBE", "TRIP_KDOP_ANISOTROPY") else "NONE"
    res_viol = cb_cause if cb_cause in ("TRIP_GATE_BUDGET_EXCEEDED", "TRIP_SEARCH_BUDGET_EXCEEDED") else "NONE"
    in_malf = cb_cause if cb_cause == "TRIP_INVALID_INPUT" else "NONE"
    router_code = "OK" if (state == "CLOSED" and cb_cause == "NONE") else "HOLD"

    # 3. Construct canonical yr.flange.tensor.v1 and delegate to Phase 1 gate
    flange = {
        "schema_version": "yr.flange.tensor.v1",
        "policy_epoch": pe,
        "transition_sha256": to_sha,
        "D1": {
            "bandog_verdict": "ALLOW" if state == "CLOSED" else "HOLD",
            "m1_monotonic_latched": m1_latched,
        },
        "D2": {
            "crypto_authenticity": os_state.get("crypto_authenticity", "VERIFIED_DIGEST_AND_TLOG"),
            "execution_authority": {
                "bound_transition_sha256": to_sha,
                "bare_bool_rejected": True,
            },
            "target_approval": {
                "irreversible_flag": irreversible,
                "human_signoff_status": signoff,
            },
        },
        "D3": {
            "inspection_tier": evidence.get("inspection_tier"),
            "receipt_sha256": evidence.get("receipt_sha256"),
            "uncovered_blind_spots": evidence.get("uncovered_blind_spots", []),
        },
        "D4": {
            "geometry_violation": geom_viol,
            "resource_limit_violation": res_viol,
            "input_malformed": in_malf,
            "measurement_uncertainty": "NONE",
            "verification_insufficient": "NONE",
            "router_closed_code": router_code,
        },
        "D5": budget,
    }
    return evaluate_input({"flange": flange})
