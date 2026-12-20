// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use crate::{evaluate_input, EvalResult, JsonVal};

const VALID_CB_STATES: &[&str] = &["CLOSED", "TRIP", "HALF_OPEN"];
const VALID_CB_TRIP_CAUSES: &[&str] = &[
    "NONE",
    "TRIP_GEOMETRY_Q_CUBE",
    "TRIP_KDOP_ANISOTROPY",
    "TRIP_GATE_BUDGET_EXCEEDED",
    "TRIP_SEARCH_BUDGET_EXCEEDED",
    "TRIP_INVALID_INPUT",
];
const VALID_SOLO_TWO_STEP: &[&str] = &[
    "NOT_REQUIRED_REVERSIBLE",
    "PENDING_HUMAN_ONLY",
    "SIGNOFF_VERIFIED_TWO_STEP",
];

const fn hold(trip_cause: &'static str, fail_action: &'static str) -> EvalResult {
    EvalResult { verdict: "HOLD", trip_cause, fail_action }
}

fn get_str<'a>(m: &'a BTreeMap<String, JsonVal>, k: &str) -> Option<&'a str> {
    match m.get(k) { Some(JsonVal::Str(s)) => Some(s.as_str()), _ => None }
}

fn get_bool(m: &BTreeMap<String, JsonVal>, k: &str) -> Option<bool> {
    match m.get(k) { Some(JsonVal::Bool(b)) => Some(*b), _ => None }
}

fn get_u64(m: &BTreeMap<String, JsonVal>, k: &str) -> Option<u64> {
    match m.get(k) {
        Some(JsonVal::Int(n)) if *n >= 0 && *n <= u64::MAX as i128 => Some(*n as u64),
        _ => None,
    }
}

fn is_hex64(s: Option<&str>) -> bool {
    match s {
        Some(v) => v.len() == 64 && v.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        None => false,
    }
}

pub fn evaluate_ingridge_adapter(payload: &JsonVal) -> EvalResult {
    let JsonVal::Obj(root) = payload else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };
    let (Some(JsonVal::Obj(os_state)), Some(JsonVal::Obj(cb_state)), Some(JsonVal::Obj(evidence)), Some(JsonVal::Obj(budget))) = (
        root.get("ingridge_os"),
        root.get("circuit_breaker"),
        root.get("evidence"),
        root.get("budget"),
    ) else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };

    let (Some(be), Some(ebe), Some(pe), Some(epe)) = (
        get_u64(os_state, "board_epoch"),
        get_u64(os_state, "expected_board_epoch"),
        get_u64(os_state, "policy_epoch"),
        get_u64(os_state, "expected_policy_epoch"),
    ) else {
        return hold("input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION");
    };
    if be != ebe || pe != epe {
        return hold("geometry_violation:EPOCH_MISMATCH", "HOLD_FLANGE_VIOLATION");
    }

    if get_str(os_state, "active_node_id").map(|s| s.trim().is_empty()).unwrap_or(true) {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    }

    let to_sha = get_str(os_state, "to_sha256");
    if !is_hex64(to_sha) {
        return hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION");
    }
    let to_sha_str = to_sha.unwrap_or("");

    let Some(signoff) = get_str(os_state, "solo_two_step_status") else {
        return hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION");
    };
    if !VALID_SOLO_TWO_STEP.contains(&signoff) {
        return hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION");
    }
    let Some(irreversible) = get_bool(os_state, "irreversible_flag") else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };

    let (Some(state), Some(cb_cause)) = (get_str(cb_state, "state"), get_str(cb_state, "trip_cause")) else {
        return hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION");
    };
    if !VALID_CB_STATES.contains(&state) || !VALID_CB_TRIP_CAUSES.contains(&cb_cause) {
        return hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION");
    }
    let Some(latched) = get_bool(cb_state, "m1_monotonic_latched") else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };

    let m1_latched = latched || state != "CLOSED";
    let geom_viol = if matches!(cb_cause, "TRIP_GEOMETRY_Q_CUBE" | "TRIP_KDOP_ANISOTROPY") { cb_cause } else { "NONE" };
    let res_viol = if matches!(cb_cause, "TRIP_GATE_BUDGET_EXCEEDED" | "TRIP_SEARCH_BUDGET_EXCEEDED") { cb_cause } else { "NONE" };
    let in_malf = if cb_cause == "TRIP_INVALID_INPUT" { cb_cause } else { "NONE" };
    let router_code = if state == "CLOSED" && cb_cause == "NONE" { "OK" } else { "HOLD" };

    // Build canonical yr.flange.tensor.v1
    let mut d1 = BTreeMap::new();
    d1.insert(String::from("bandog_verdict"), JsonVal::Str(String::from(if state == "CLOSED" { "ALLOW" } else { "HOLD" })));
    d1.insert(String::from("m1_monotonic_latched"), JsonVal::Bool(m1_latched));

    let mut ea = BTreeMap::new();
    ea.insert(String::from("bound_transition_sha256"), JsonVal::Str(String::from(to_sha_str)));
    ea.insert(String::from("bare_bool_rejected"), JsonVal::Bool(true));

    let mut ta = BTreeMap::new();
    ta.insert(String::from("irreversible_flag"), JsonVal::Bool(irreversible));
    ta.insert(String::from("human_signoff_status"), JsonVal::Str(String::from(signoff)));

    let mut d2 = BTreeMap::new();
    let ca = get_str(os_state, "crypto_authenticity").unwrap_or("VERIFIED_DIGEST_AND_TLOG");
    d2.insert(String::from("crypto_authenticity"), JsonVal::Str(String::from(ca)));
    d2.insert(String::from("execution_authority"), JsonVal::Obj(ea));
    d2.insert(String::from("target_approval"), JsonVal::Obj(ta));

    let mut d3 = BTreeMap::new();
    if let Some(v) = evidence.get("inspection_tier") {
        d3.insert(String::from("inspection_tier"), v.clone());
    }
    if let Some(v) = evidence.get("receipt_sha256") {
        d3.insert(String::from("receipt_sha256"), v.clone());
    }
    if let Some(v) = evidence.get("uncovered_blind_spots") {
        d3.insert(String::from("uncovered_blind_spots"), v.clone());
    } else {
        d3.insert(String::from("uncovered_blind_spots"), JsonVal::Arr(Vec::new()));
    }

    let mut d4 = BTreeMap::new();
    d4.insert(String::from("geometry_violation"), JsonVal::Str(String::from(geom_viol)));
    d4.insert(String::from("resource_limit_violation"), JsonVal::Str(String::from(res_viol)));
    d4.insert(String::from("input_malformed"), JsonVal::Str(String::from(in_malf)));
    d4.insert(String::from("measurement_uncertainty"), JsonVal::Str(String::from("NONE")));
    d4.insert(String::from("verification_insufficient"), JsonVal::Str(String::from("NONE")));
    d4.insert(String::from("router_closed_code"), JsonVal::Str(String::from(router_code)));

    let mut flange = BTreeMap::new();
    flange.insert(String::from("schema_version"), JsonVal::Str(String::from("yr.flange.tensor.v1")));
    flange.insert(String::from("policy_epoch"), JsonVal::Int(i128::from(pe)));
    flange.insert(String::from("transition_sha256"), JsonVal::Str(String::from(to_sha_str)));
    flange.insert(String::from("D1"), JsonVal::Obj(d1));
    flange.insert(String::from("D2"), JsonVal::Obj(d2));
    flange.insert(String::from("D3"), JsonVal::Obj(d3));
    flange.insert(String::from("D4"), JsonVal::Obj(d4));
    flange.insert(String::from("D5"), JsonVal::Obj(budget.clone()));

    let mut wrapper = BTreeMap::new();
    wrapper.insert(String::from("flange"), JsonVal::Obj(flange));
    evaluate_input(&JsonVal::Obj(wrapper))
}
