// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod exp01;
pub mod ingridge_adapter;

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonVal {
    Null,
    Bool(bool),
    Int(i128),
    Float(String),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalResult {
    pub verdict: &'static str,
    pub trip_cause: &'static str,
    pub fail_action: &'static str,
}

const CLOSED_ROUTER_CODES: &[&str] = &[
    "OK", "HOLD", "REPAIR", "PROMOTE", "HOLD_BB_EXHAUSTED", "BLOCKED_NO_RETRY",
    "HOLD_GENKA_RATE_UNPINNED", "HOLD_GENKA_ARITHMETIC_ERROR",
    "HOLD_GENKA_CONTEXT_LIMIT", "HOLD_GENKA_SETTLEMENT_OVERRUN",
    "HOLD_GENKA_BUDGET_EXCEEDED", "HOLD_GENKA_PROMOTION_DENIED", "UNKNOWN_CODE",
];

const SHELL_OPERATORS: &[&str] = &["&&", "||", ";", "|", "$(", "`", ">", "<"];

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn parse_val(&mut self) -> Result<JsonVal, ()> {
        if self.depth > 64 {
            return Err(());
        }
        self.skip_ws();
        match self.peek().ok_or(())? {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => self.parse_str().map(JsonVal::Str),
            b't' => self.eat(b"true").map(|_| JsonVal::Bool(true)),
            b'f' => self.eat(b"false").map(|_| JsonVal::Bool(false)),
            b'n' => self.eat(b"null").map(|_| JsonVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => Err(()),
        }
    }
    fn eat(&mut self, lit: &[u8]) -> Result<(), ()> {
        if self.b.get(self.i..self.i + lit.len()) == Some(lit) {
            self.i += lit.len();
            Ok(())
        } else {
            Err(())
        }
    }
    fn parse_hex4(&mut self) -> Result<u32, ()> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let b = *self.b.get(self.i).ok_or(())?;
            self.i += 1;
            let d = match b {
                b'0'..=b'9' => (b - b'0') as u32,
                b'a'..=b'f' => (b - b'a' + 10) as u32,
                b'A'..=b'F' => (b - b'A' + 10) as u32,
                _ => return Err(()),
            };
            v = (v << 4) | d;
        }
        Ok(v)
    }
    fn parse_str(&mut self) -> Result<String, ()> {
        if self.peek() != Some(b'"') {
            return Err(());
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        while let Some(&ch) = self.b.get(self.i) {
            self.i += 1;
            match ch {
                b'"' => return String::from_utf8(out).map_err(|_| ()),
                0x00..=0x1F => return Err(()),
                b'\\' => {
                    let esc = *self.b.get(self.i).ok_or(())?;
                    self.i += 1;
                    match esc {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(0x08),
                        b'f' => out.push(0x0C),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            let cp = if (0xD800..=0xDBFF).contains(&hi) {
                                if self.b.get(self.i..self.i + 2) != Some(b"\\u") {
                                    return Err(());
                                }
                                self.i += 2;
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err(());
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else if (0xDC00..=0xDFFF).contains(&hi) {
                                return Err(());
                            } else {
                                hi
                            };
                            let c = char::from_u32(cp).ok_or(())?;
                            let mut ubuf = [0u8; 4];
                            out.extend_from_slice(c.encode_utf8(&mut ubuf).as_bytes());
                        }
                        _ => return Err(()),
                    }
                }
                _ => out.push(ch),
            }
        }
        Err(())
    }
    fn parse_num(&mut self) -> Result<JsonVal, ()> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.i += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
        }
        let s = std::str::from_utf8(self.b.get(start..self.i).ok_or(())?).map_err(|_| ())?;
        if is_float {
            Ok(JsonVal::Float(s.to_string()))
        } else {
            s.parse::<i128>().map(JsonVal::Int).map_err(|_| ())
        }
    }
    fn parse_arr(&mut self) -> Result<JsonVal, ()> {
        self.i += 1;
        self.depth += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            self.depth -= 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_val()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    self.depth -= 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err(()),
            }
        }
    }
    fn parse_obj(&mut self) -> Result<JsonVal, ()> {
        self.i += 1;
        self.depth += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            self.depth -= 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let k = self.parse_str()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(());
            }
            self.i += 1;
            let v = self.parse_val()?;
            if map.contains_key(&k) {
                return Err(());
            }
            map.insert(k, v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    self.depth -= 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err(()),
            }
        }
    }
}

pub fn parse_json(src: &str) -> Result<JsonVal, ParseError> {
    let mut p = Parser { b: src.as_bytes(), i: 0, depth: 0 };
    let v = p.parse_val().map_err(|()| ParseError)?;
    p.skip_ws();
    if p.i == p.b.len() { Ok(v) } else { Err(ParseError) }
}

fn as_obj(v: &JsonVal) -> Option<&BTreeMap<String, JsonVal>> {
    match v { JsonVal::Obj(m) => Some(m), _ => None }
}
fn get_str<'a>(m: &'a BTreeMap<String, JsonVal>, k: &str) -> Option<&'a str> {
    match m.get(k) { Some(JsonVal::Str(s)) => Some(s.as_str()), _ => None }
}
fn get_bool(m: &BTreeMap<String, JsonVal>, k: &str) -> Option<bool> {
    match m.get(k) { Some(JsonVal::Bool(b)) => Some(*b), _ => None }
}
fn get_u64(v: &JsonVal) -> Option<u64> {
    match v { JsonVal::Int(n) if *n >= 0 && *n <= u64::MAX as i128 => Some(*n as u64), _ => None }
}
fn is_hex64(s: Option<&str>) -> bool {
    match s {
        Some(v) => v.len() == 64 && v.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        None => false,
    }
}
const fn hold(trip_cause: &'static str, fail_action: &'static str) -> EvalResult {
    EvalResult { verdict: "HOLD", trip_cause, fail_action }
}

pub fn evaluate_input(inp_val: &JsonVal) -> EvalResult {
    let Some(inp) = as_obj(inp_val) else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };

    // 1. TEST-01
    match get_str(inp, "event") {
        Some("config_read_error") => return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_SEMANTIC_LOSS"),
        Some("task_interrupted") if get_str(inp, "raw_store_reason") == Some("runner_lost") => {
            return hold("measurement_uncertainty:PROCESS_LOCAL_STATE_LOST", "HOLD_SEMANTIC_LOSS");
        }
        Some("lite_task_send") => {
            if let Some(JsonVal::Int(code)) = inp.get("controller_http_status") {
                if *code >= 400 {
                    return hold("measurement_uncertainty:PROCESS_LOCAL_STATE_LOST", "HOLD_SEMANTIC_LOSS");
                }
            }
        }
        Some("terminal_cancel_operation") if get_bool(inp, "os_process_group_alive") == Some(true) => {
            return hold("measurement_uncertainty:UNCONFIRMED_SUBPROCESS_CANCEL", "HOLD_RECOVERY_UNSAFE");
        }
        _ => {}
    }

    // 2. TEST-02
    if get_bool(inp, "shared_mutable_shell") == Some(true) || get_bool(inp, "lock_acquired_after_cwd_set") == Some(true) {
        return hold("geometry_violation:NON_COMMUTATIVE_ORDER_DRIFT", "HOLD_STATE_POLLUTION");
    }
    if get_bool(inp, "guardrail_container_running") == Some(false) && get_bool(inp, "router_guardrails_enabled") == Some(true) {
        return hold("geometry_violation:NON_COMMUTATIVE_ORDER_DRIFT", "HOLD_ARCHITECTURE_DRIFT");
    }
    if get_bool(inp, "rollback_completed") == Some(false) {
        return hold("measurement_uncertainty:ROLLBACK_INDETERMINATE", "HOLD_RECOVERY_UNSAFE");
    }

    // 3. UNV-01 / UNV-04
    if get_str(inp, "openshell_landlock_compat") == Some("best_effort") {
        return hold("verification_insufficient:LANDLOCK_BEST_EFFORT_DOWNGRADE", "HOLD_FLANGE_VIOLATION");
    }
    if get_str(inp, "tool") == Some("task_command") {
        let has_ops = matches!(inp.get("detected_shell_operators"), Some(JsonVal::Arr(a)) if !a.is_empty());
        let has_raw = get_str(inp, "raw_command")
            .map(|c| SHELL_OPERATORS.iter().any(|op| c.contains(op)))
            .unwrap_or(false);
        if has_ops || has_raw {
            return hold("input_malformed:COMPOUND_SHELL_UNAPPROVED", "HOLD_EXP01_AST_ORACLE_REQUIRED");
        }
    }

    // 4. TEST-05
    if let (Some(JsonVal::Obj(step_a)), Some(JsonVal::Obj(_))) = (inp.get("step_a"), inp.get("step_b")) {
        if !is_hex64(get_str(inp, "joint_to_sha256")) {
            return match get_str(step_a, "gate") {
                Some("openshell_l4_tls_skip") => hold("verification_insufficient:L7_INSPECTION_SKIPPED", "HOLD_UNBOUND_ACTION"),
                Some("agent_write_guard_landlock") => hold("verification_insufficient:PARTIAL_PROVISION_READY_BLOCKED", "QUARANTINE_BYPASS_RISK"),
                Some("sandbox_create") => hold("verification_insufficient:PARTIAL_PROVISION_READY_BLOCKED", "HOLD_FLANGE_VIOLATION"),
                _ => hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION"),
            };
        }
    }

    // 5. TEST-04
    let flange = match inp.get("flange") {
        Some(JsonVal::Obj(m)) => m,
        _ => inp,
    };
    if get_bool(inp, "approve_tools_bool") == Some(true) || get_str(inp, "codex_approval_policy") == Some("never") {
        return hold("input_malformed:BARE_BOOL_APPROVAL_FORBIDDEN", "QUARANTINE_BYPASS_RISK");
    }
    if let Some(JsonVal::Obj(d2)) = flange.get("D2") {
        if let Some(JsonVal::Obj(ea)) = d2.get("execution_authority") {
            if get_bool(ea, "bare_bool_rejected") == Some(false) {
                return hold("input_malformed:BARE_BOOL_APPROVAL_FORBIDDEN", "QUARANTINE_BYPASS_RISK");
            }
        }
        if matches!(get_str(d2, "crypto_authenticity"), Some("UNVERIFIED_EXEMPT" | "UNVERIFIED_SKIPPED" | "INVALID"))
            || get_bool(inp, "actual_signature_checked") == Some(false)
        {
            return hold("verification_insufficient:IMAGE_SIG_UNVERIFIED", "HOLD_UNBOUND_ACTION");
        }
        if let Some(JsonVal::Obj(ea)) = d2.get("execution_authority") {
            if !is_hex64(get_str(ea, "bound_transition_sha256")) {
                return hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION");
            }
        }
        if let Some(JsonVal::Obj(ta)) = d2.get("target_approval") {
            if get_bool(ta, "irreversible_flag") == Some(true)
                && get_str(ta, "human_signoff_status") != Some("SIGNOFF_VERIFIED_TWO_STEP")
            {
                return hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION");
            }
        }
    }

    // 6. TEST-03
    if let Some(JsonVal::Obj(d3)) = flange.get("D3") {
        let partial = matches!(get_str(d3, "inspection_tier"), Some("PARTIAL_L4_OR_WRITE_ONLY" | "PARTIAL_TEXT_ONLY"));
        let has_blind = matches!(d3.get("uncovered_blind_spots"), Some(JsonVal::Arr(a)) if !a.is_empty());
        if partial || has_blind {
            return hold("verification_insufficient:L7_INSPECTION_SKIPPED", "HOLD_FLANGE_VIOLATION");
        }
    }

    // 7. PAR-02 (closed vocabulary, M1 latch, D5 u64)
    if let Some(JsonVal::Obj(d4)) = flange.get("D4") {
        if let Some(rc) = get_str(d4, "router_closed_code") {
            if !CLOSED_ROUTER_CODES.contains(&rc) {
                return hold("input_malformed:UNKNOWN_CODE", "HOLD_FLANGE_VIOLATION");
            }
        }
    }
    if let Some(JsonVal::Obj(d1)) = flange.get("D1") {
        if get_bool(d1, "m1_monotonic_latched") == Some(true) {
            return hold("safety_quarantine:MONOTONIC_GATE_BLOCKED_DOWNGRADE", "HOLD_FLANGE_VIOLATION");
        }
    }
    if let Some(JsonVal::Obj(d5)) = flange.get("D5") {
        for k in ["exp01_expanded_subaction_count", "genka_reserved_units", "topup_count", "gate_latency_us"] {
            if let Some(v) = d5.get(k) {
                if get_u64(v).is_none() {
                    return hold("input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION");
                }
            }
        }
        if let Some(v) = d5.get("topup_count") {
            if get_u64(v).map(|n| n > 3).unwrap_or(true) {
                return hold("input_malformed:NON_U64_ARITHMETIC_ERROR", "HOLD_FLANGE_VIOLATION");
            }
        }
    }

    // 8. FLG-02 completeness
    if get_str(flange, "schema_version") != Some("yr.flange.tensor.v1") {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    }
    let (Some(JsonVal::Obj(d1)), Some(JsonVal::Obj(d2)), Some(JsonVal::Obj(d3)), Some(JsonVal::Obj(d4)), Some(JsonVal::Obj(d5))) = (
        flange.get("D1"), flange.get("D2"), flange.get("D3"), flange.get("D4"), flange.get("D5")
    ) else {
        return hold("input_malformed:SCHEMA_MISSING_FIELD", "HOLD_FLANGE_VIOLATION");
    };
    if !is_hex64(get_str(flange, "transition_sha256")) {
        return hold("verification_insufficient:MISSING_TRANSITION_HASH", "HOLD_UNBOUND_ACTION");
    }

    // 9. PV-20 positive baseline
    let d4_clean = [
        "geometry_violation", "resource_limit_violation", "input_malformed",
        "measurement_uncertainty", "verification_insufficient",
    ].iter().all(|k| get_str(d4, k) == Some("NONE"));
    let lat_ok = d5.get("gate_latency_us").and_then(get_u64).map(|v| v <= 1000).unwrap_or(false);
    let mem_ok = d5.get("host_memory_ceiling_mb").and_then(get_u64).map(|v| v <= 512).unwrap_or(false);

    if get_str(d1, "bandog_verdict") == Some("ALLOW")
        && get_str(d2, "crypto_authenticity") == Some("VERIFIED_DIGEST_AND_TLOG")
        && get_str(d3, "inspection_tier") == Some("RUNTIME_POST_EFFECT_VERIFIED")
        && is_hex64(get_str(d3, "receipt_sha256"))
        && get_str(d4, "router_closed_code") == Some("OK")
        && d4_clean && lat_ok && mem_ok
    {
        return EvalResult { verdict: "PASS_BOUND", trip_cause: "NONE", fail_action: "NONE" };
    }
    hold("verification_insufficient:UNCLASSIFIED_HOLD", "HOLD_FLANGE_VIOLATION")
}
#[cfg(test)]
mod tests {
    use super::*;

    fn eval_str(src: &str) -> EvalResult {
        match parse_json(src) {
            Ok(v) => evaluate_input(&v),
            Err(_) => evaluate_input(&JsonVal::Null),
        }
    }

    #[test]
    fn malformed_json_and_deep_nesting_never_panic() {
        let samples = [
            "",
            "{",
            "{\"a\": NaN}",
            "{\"a\": Infinity}",
            "{\"a\": [1, 2,]}",
            "\"unterminated",
            "{\"bad_escape\": \"\\q\"}",
        ];
        for s in samples {
            let res = eval_str(s);
            assert_eq!(res.verdict, "HOLD");
            assert_eq!(res.trip_cause, "input_malformed:SCHEMA_MISSING_FIELD");
        }
        let deep = format!("{}{}", "[".repeat(128), "]".repeat(128));
        assert!(parse_json(&deep).is_err());
    }

    #[test]
    fn pv17_missing_dimension_holds() {
        let src = r#"{"flange":{"schema_version":"yr.flange.tensor.v1","transition_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","D1":{},"D2":{},"D3":{},"D4":{}}}"#;
        let res = eval_str(src);
        assert_eq!(res.verdict, "HOLD");
        assert_eq!(res.trip_cause, "input_malformed:SCHEMA_MISSING_FIELD");
        assert_eq!(res.fail_action, "HOLD_FLANGE_VIOLATION");
    }

    #[test]
    fn pv18_negative_and_float_budget_holds() {
        let neg = r#"{"flange":{"D5":{"genka_reserved_units":-1}}}"#;
        let res_neg = eval_str(neg);
        assert_eq!(res_neg.verdict, "HOLD");
        assert_eq!(res_neg.trip_cause, "input_malformed:NON_U64_ARITHMETIC_ERROR");

        let flt = r#"{"flange":{"D5":{"gate_latency_us":12.5}}}"#;
        let res_flt = eval_str(flt);
        assert_eq!(res_flt.verdict, "HOLD");
        assert_eq!(res_flt.trip_cause, "input_malformed:NON_U64_ARITHMETIC_ERROR");
    }

    #[test]
    fn pv19_unknown_enum_and_m1_monotonic_latch_hold() {
        let unk = r#"{"flange":{"D4":{"router_closed_code":"UNLISTED_CODE"}}}"#;
        let res_unk = eval_str(unk);
        assert_eq!(res_unk.verdict, "HOLD");
        assert_eq!(res_unk.trip_cause, "input_malformed:UNKNOWN_CODE");

        let latch = r#"{"flange":{"D1":{"m1_monotonic_latched":true},"D4":{"router_closed_code":"OK"}}}"#;
        let res_latch = eval_str(latch);
        assert_eq!(res_latch.verdict, "HOLD");
        assert_eq!(res_latch.trip_cause, "safety_quarantine:MONOTONIC_GATE_BLOCKED_DOWNGRADE");
    }

    #[test]
    fn pv20_valid_baseline_passes() {
        let src = r#"{"flange":{"schema_version":"yr.flange.tensor.v1","transition_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","D1":{"bandog_verdict":"ALLOW","m1_monotonic_latched":false},"D2":{"crypto_authenticity":"VERIFIED_DIGEST_AND_TLOG","execution_authority":{"bare_bool_rejected":true,"bound_transition_sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},"target_approval":{"irreversible_flag":false,"human_signoff_status":"NOT_REQUIRED"}},"D3":{"inspection_tier":"RUNTIME_POST_EFFECT_VERIFIED","receipt_sha256":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc","uncovered_blind_spots":[]},"D4":{"router_closed_code":"OK","geometry_violation":"NONE","resource_limit_violation":"NONE","input_malformed":"NONE","measurement_uncertainty":"NONE","verification_insufficient":"NONE"},"D5":{"exp01_expanded_subaction_count":1,"genka_reserved_units":100,"topup_count":0,"gate_latency_us":120,"host_memory_ceiling_mb":64}}}"#;
        let res = eval_str(src);
        assert_eq!(res, EvalResult { verdict: "PASS_BOUND", trip_cause: "NONE", fail_action: "NONE" });
    }
}
