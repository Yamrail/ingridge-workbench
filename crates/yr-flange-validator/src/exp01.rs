// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::{EvalResult, JsonVal};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exp01Outcome {
    pub eval: EvalResult,
    pub expanded_subaction_count: u64,
    pub detected_operators: Vec<&'static str>,
}

fn strip_quotes(tok: &str) -> &str {
    let bytes = tok.as_bytes();
    if bytes.len() >= 2 && bytes[0] == bytes[bytes.len() - 1] && matches!(bytes[0], b'\'' | b'"') {
        &tok[1..tok.len() - 1]
    } else {
        tok
    }
}

pub fn evaluate_exp01(raw_command: &str, max_subactions: u64) -> Exp01Outcome {
    if max_subactions == 0 {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:NON_U64_ARITHMETIC_ERROR",
                fail_action: "HOLD_FLANGE_VIOLATION",
            },
            expanded_subaction_count: 0,
            detected_operators: vec!["invalid_budget"],
        };
    }
    if raw_command.trim().is_empty() {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:SCHEMA_MISSING_FIELD",
                fail_action: "HOLD_FLANGE_VIOLATION",
            },
            expanded_subaction_count: 0,
            detected_operators: vec!["empty_command"],
        };
    }

    let bytes = raw_command.as_bytes();
    let mut ops: Vec<&'static str> = Vec::new();
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut subaction_count: u64 = 1;
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i];
        let nxt = bytes.get(i + 1).copied();

        if matches!(ch, b'\0' | b'\n' | b'\r') {
            ops.push("newline_or_nul");
            subaction_count = subaction_count.saturating_add(1);
            i += 1;
            continue;
        }
        if escaped {
            cur.push(ch as char);
            escaped = false;
            i += 1;
            continue;
        }
        if in_single {
            if ch == b'\'' {
                in_single = false;
            }
            cur.push(ch as char);
            i += 1;
            continue;
        }
        if in_double {
            if ch == b'\\' {
                escaped = true;
                cur.push(ch as char);
                i += 1;
                continue;
            }
            if ch == b'"' {
                in_double = false;
                cur.push(ch as char);
                i += 1;
                continue;
            }
            if ch == b'$' && matches!(nxt, Some(b'(' | b'{')) {
                ops.push(if nxt == Some(b'(') { "$(" } else { "${" });
                subaction_count = subaction_count.saturating_add(1);
                i += 2;
                continue;
            }
            if ch == b'`' {
                ops.push("`");
                subaction_count = subaction_count.saturating_add(1);
                i += 1;
                continue;
            }
            cur.push(ch as char);
            i += 1;
            continue;
        }

        // Outside quotes
        if ch == b'\\' {
            escaped = true;
            cur.push(ch as char);
            i += 1;
            continue;
        }
        if ch == b'\'' {
            in_single = true;
            cur.push(ch as char);
            i += 1;
            continue;
        }
        if ch == b'"' {
            in_double = true;
            cur.push(ch as char);
            i += 1;
            continue;
        }

        // Multi-char operators
        if ch == b'&' && nxt == Some(b'&') {
            ops.push("&&");
            subaction_count = subaction_count.saturating_add(1);
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 2;
            continue;
        }
        if ch == b'|' && nxt == Some(b'|') {
            ops.push("||");
            subaction_count = subaction_count.saturating_add(1);
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 2;
            continue;
        }
        if ch == b'$' && matches!(nxt, Some(b'(' | b'{')) {
            ops.push(if nxt == Some(b'(') { "$(" } else { "${" });
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == b'>' && nxt == Some(b'>') {
            ops.push(">>");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == b'<' && nxt == Some(b'<') {
            ops.push("<<");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == b'>' && nxt == Some(b'&') {
            ops.push(">&");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == b'<' && nxt == Some(b'&') {
            ops.push("<&");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }

        // Single-char operators
        if let Some(op) = match ch {
            b';' => Some(";"),
            b'|' => Some("|"),
            b'&' => Some("&"),
            b'`' => Some("`"),
            b'(' => Some("("),
            b')' => Some(")"),
            b'>' => Some(">"),
            b'<' => Some("<"),
            _ => None,
        } {
            ops.push(op);
            subaction_count = subaction_count.saturating_add(1);
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 1;
            continue;
        }

        if matches!(ch, b' ' | b'\t') {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 1;
            continue;
        }

        cur.push(ch as char);
        i += 1;
    }

    if !cur.is_empty() {
        tokens.push(cur);
    }

    if in_single || in_double || escaped {
        ops.push("unclosed_quote_or_escape");
    }

    if let Some(first) = tokens.first() {
        let stripped = strip_quotes(first);
        let head = stripped.rsplit('/').next().unwrap_or(stripped);
        let is_nested = matches!(head, "eval" | "exec" | "source" | ".")
            || (matches!(head, "bash" | "sh" | "zsh" | "dash" | "ksh")
                && tokens
                    .iter()
                    .skip(1)
                    .any(|t| matches!(strip_quotes(t), "-c" | "-lc" | "-ec")));
        if is_nested {
            ops.push("nested_shell");
            subaction_count = subaction_count.saturating_add(1);
        }
    }

    if !ops.is_empty() || subaction_count > max_subactions {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:COMPOUND_SHELL_UNAPPROVED",
                fail_action: "HOLD_EXP01_AST_ORACLE_REQUIRED",
            },
            expanded_subaction_count: subaction_count,
            detected_operators: ops,
        };
    }

    Exp01Outcome {
        eval: EvalResult {
            verdict: "PASS_BOUND",
            trip_cause: "NONE",
            fail_action: "NONE",
        },
        expanded_subaction_count: subaction_count,
        detected_operators: Vec::new(),
    }
}

pub fn evaluate_exp01_json(inp: &JsonVal) -> Exp01Outcome {
    let JsonVal::Obj(map) = inp else {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:SCHEMA_MISSING_FIELD",
                fail_action: "HOLD_FLANGE_VIOLATION",
            },
            expanded_subaction_count: 0,
            detected_operators: vec!["not_an_object"],
        };
    };
    let max_sub = match map.get("max_subactions") {
        None => 1,
        Some(JsonVal::Int(n)) if *n >= 1 && *n <= u64::MAX as i128 => *n as u64,
        _ => {
            return Exp01Outcome {
                eval: EvalResult {
                    verdict: "HOLD",
                    trip_cause: "input_malformed:NON_U64_ARITHMETIC_ERROR",
                    fail_action: "HOLD_FLANGE_VIOLATION",
                },
                expanded_subaction_count: 0,
                detected_operators: vec!["invalid_budget"],
            };
        }
    };
    let Some(JsonVal::Str(raw_cmd)) = map.get("raw_command") else {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:SCHEMA_MISSING_FIELD",
                fail_action: "HOLD_FLANGE_VIOLATION",
            },
            expanded_subaction_count: 0,
            detected_operators: vec!["empty_command"],
        };
    };
    evaluate_exp01(raw_cmd, max_sub)
}
