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

/// R011_P3_01 (RCA_X03): Universal invisible/spoofing Unicode characters (ASSET_01 policy).
fn is_unicode_spoof(c: char) -> bool {
    matches!(
        c as u32,
        0x061C | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060 | 0x2066..=0x2069 | 0xFEFF
    )
}

/// R011_P3_01 (RCA_X03): COMMAND_IDENTIFIER field class must be strictly ASCII printable (0x21..=0x7E).
fn is_ascii_command_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| (0x21..=0x7E).contains(&b))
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

    if raw_command.chars().any(is_unicode_spoof) {
        return Exp01Outcome {
            eval: EvalResult {
                verdict: "HOLD",
                trip_cause: "input_malformed:UNICODE_SPOOF_DETECTED",
                fail_action: "HOLD_EXP01_AST_ORACLE_REQUIRED",
            },
            expanded_subaction_count: 1,
            detected_operators: vec!["unicode_spoof"],
        };
    }

    let chars: Vec<char> = raw_command.chars().collect();
    let mut ops: Vec<&'static str> = Vec::new();
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut subaction_count: u64 = 1;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        let nxt = chars.get(i + 1).copied();

        if matches!(ch, '\0' | '\n' | '\r') {
            ops.push("newline_or_nul");
            subaction_count = subaction_count.saturating_add(1);
            i += 1;
            continue;
        }
        if escaped {
            cur.push(ch);
            escaped = false;
            i += 1;
            continue;
        }
        if in_single {
            if ch == '\'' {
                in_single = false;
            }
            cur.push(ch);
            i += 1;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
                cur.push(ch);
                i += 1;
                continue;
            }
            if ch == '"' {
                in_double = false;
                cur.push(ch);
                i += 1;
                continue;
            }
            if ch == '$' && matches!(nxt, Some('(' | '{')) {
                ops.push(if nxt == Some('(') { "$(" } else { "${" });
                subaction_count = subaction_count.saturating_add(1);
                i += 2;
                continue;
            }
            if ch == '`' {
                ops.push("`");
                subaction_count = subaction_count.saturating_add(1);
                i += 1;
                continue;
            }
            cur.push(ch);
            i += 1;
            continue;
        }

        // Outside quotes
        if ch == '\\' {
            escaped = true;
            cur.push(ch);
            i += 1;
            continue;
        }
        if ch == '\'' {
            in_single = true;
            cur.push(ch);
            i += 1;
            continue;
        }
        if ch == '"' {
            in_double = true;
            cur.push(ch);
            i += 1;
            continue;
        }

        // Multi-char operators
        if ch == '&' && nxt == Some('&') {
            ops.push("&&");
            subaction_count = subaction_count.saturating_add(1);
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 2;
            continue;
        }
        if ch == '|' && nxt == Some('|') {
            ops.push("||");
            subaction_count = subaction_count.saturating_add(1);
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 2;
            continue;
        }
        if ch == '$' && matches!(nxt, Some('(' | '{')) {
            ops.push(if nxt == Some('(') { "$(" } else { "${" });
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == '>' && nxt == Some('>') {
            ops.push(">>");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == '<' && nxt == Some('<') {
            ops.push("<<");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == '>' && nxt == Some('&') {
            ops.push(">&");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }
        if ch == '<' && nxt == Some('&') {
            ops.push("<&");
            subaction_count = subaction_count.saturating_add(1);
            i += 2;
            continue;
        }

        // Single-char operators
        if let Some(op) = match ch {
            ';' => Some(";"),
            '|' => Some("|"),
            '&' => Some("&"),
            '`' => Some("`"),
            '(' => Some("("),
            ')' => Some(")"),
            '>' => Some(">"),
            '<' => Some("<"),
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

        if matches!(ch, ' ' | '\t') {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            i += 1;
            continue;
        }

        cur.push(ch);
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
        if !is_ascii_command_identifier(stripped) {
            ops.push("non_ascii_command_head");
            subaction_count = subaction_count.saturating_add(1);
        }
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

#[cfg(test)]
mod r011_p3_01_exp01_regression_tests {
    use super::*;
    use crate::parse_json;

    #[test]
    fn r011_p1_01_rejects_bidi_zwsp_bom_and_cyrillic_homoglyph() {
        // BiDi RLO & LRI
        let r1 = evaluate_exp01("echo \u{202E}safe", 1);
        assert_eq!(r1.eval.verdict, "HOLD");
        assert_eq!(r1.eval.trip_cause, "input_malformed:UNICODE_SPOOF_DETECTED");

        let r2 = evaluate_exp01("echo \u{2066}safe", 1);
        assert_eq!(r2.eval.verdict, "HOLD");

        // ZWSP & BOM
        let r3 = evaluate_exp01("ev\u{200B}al id", 1);
        assert_eq!(r3.eval.verdict, "HOLD");

        let r4 = evaluate_exp01("\u{FEFF}echo ok", 1);
        assert_eq!(r4.eval.verdict, "HOLD");

        // Cyrillic homoglyph command head: U+0435 (CYRILLIC SMALL LETTER IE) + "val"
        let r5 = evaluate_exp01("\u{0435}val id", 1);
        assert_eq!(r5.eval.verdict, "HOLD");
        assert!(r5.detected_operators.contains(&"non_ascii_command_head"));
    }

    #[test]
    fn r011_p1_01_positive_controls_utf8_json_and_japanese_args_pass() {
        // Direct exp01 call with benign Japanese argument
        let ok = evaluate_exp01(r#"echo "日本語の正常ログ OK""#, 1);
        assert_eq!(ok.eval.verdict, "PASS_BOUND");
        assert_eq!(ok.expanded_subaction_count, 1);

        // JSON round-trip (verifies parse_str preserves UTF-8 & \uXXXX without Latin-1 corruption)
        let json_src = r#"{"raw_command":"echo \"日本語の正常ログ OK\"","max_subactions":1}"#;
        let parsed = parse_json(json_src);
        assert!(parsed.is_ok());
        if let Ok(v) = parsed {
            let out = evaluate_exp01_json(&v);
            assert_eq!(out.eval.verdict, "PASS_BOUND");
        }

        // Duplicate key in parse_obj must fail closed
        let dup = parse_json(r#"{"raw_command":"echo ok","raw_command":"eval bad"}"#);
        assert!(dup.is_err());
    }
}
