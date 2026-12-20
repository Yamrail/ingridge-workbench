#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""EXP-01 deterministic compound shell command expander (Phase 2, stdlib only)."""

from __future__ import annotations
from typing import Any

NESTED_SHELL_HEADS = ("bash", "sh", "zsh", "dash", "ksh", "eval", "exec", "source", ".")


def _is_u64(val: Any) -> bool:
    return isinstance(val, int) and not isinstance(val, bool) and 0 <= val <= (1 << 64) - 1


def _strip_quotes(tok: str) -> str:
    if len(tok) >= 2 and tok[0] == tok[-1] and tok[0] in ("'", '"'):
        return tok[1:-1]
    return tok


def evaluate_exp01(raw_command: Any, max_subactions: Any = 1) -> dict[str, Any]:
    if not _is_u64(max_subactions) or max_subactions == 0:
        return {
            "verdict": "HOLD",
            "trip_cause": "input_malformed:NON_U64_ARITHMETIC_ERROR",
            "fail_action": "HOLD_FLANGE_VIOLATION",
            "expanded_subaction_count": 0,
            "detected_operators": ["invalid_budget"],
        }

    if not isinstance(raw_command, str) or not raw_command.strip():
        return {
            "verdict": "HOLD",
            "trip_cause": "input_malformed:SCHEMA_MISSING_FIELD",
            "fail_action": "HOLD_FLANGE_VIOLATION",
            "expanded_subaction_count": 0,
            "detected_operators": ["empty_command"],
        }

    ops: list[str] = []
    tokens: list[str] = []
    cur: list[str] = []
    in_single = False
    in_double = False
    escaped = False
    subaction_count = 1
    i = 0
    n = len(raw_command)

    while i < n:
        ch = raw_command[i]
        nxt = raw_command[i + 1] if i + 1 < n else ""

        if ch in ("\x00", "\n", "\r"):
            ops.append("newline_or_nul")
            subaction_count += 1
            i += 1
            continue

        if escaped:
            cur.append(ch)
            escaped = False
            i += 1
            continue

        if in_single:
            if ch == "'":
                in_single = False
            cur.append(ch)
            i += 1
            continue

        if in_double:
            if ch == "\\":
                escaped = True
                cur.append(ch)
                i += 1
                continue
            if ch == '"':
                in_double = False
                cur.append(ch)
                i += 1
                continue
            if ch == "$" and nxt in ("(", "{"):
                ops.append("$(" if nxt == "(" else "${")
                subaction_count += 1
                i += 2
                continue
            if ch == "`":
                ops.append("`")
                subaction_count += 1
                i += 1
                continue
            cur.append(ch)
            i += 1
            continue

        # Outside quotes
        if ch == "\\":
            escaped = True
            cur.append(ch)
            i += 1
            continue
        if ch == "'":
            in_single = True
            cur.append(ch)
            i += 1
            continue
        if ch == '"':
            in_double = True
            cur.append(ch)
            i += 1
            continue

        # Multi-char operators
        if ch == "&" and nxt == "&":
            ops.append("&&")
            subaction_count += 1
            if cur:
                tokens.append("".join(cur))
                cur = []
            i += 2
            continue
        if ch == "|" and nxt == "|":
            ops.append("||")
            subaction_count += 1
            if cur:
                tokens.append("".join(cur))
                cur = []
            i += 2
            continue
        if ch == "$" and nxt in ("(", "{"):
            ops.append("$(" if nxt == "(" else "${")
            subaction_count += 1
            i += 2
            continue
        if ch in (">", "<") and nxt == ch:
            ops.append(ch + nxt)
            subaction_count += 1
            i += 2
            continue
        if ch in (">", "<") and nxt == "&":
            ops.append(ch + "&")
            subaction_count += 1
            i += 2
            continue

        # Single-char operators
        if ch in (";", "|", "&", "`", "(", ")", ">", "<"):
            ops.append(ch)
            subaction_count += 1
            if cur:
                tokens.append("".join(cur))
                cur = []
            i += 1
            continue

        if ch in (" ", "\t"):
            if cur:
                tokens.append("".join(cur))
                cur = []
            i += 1
            continue

        cur.append(ch)
        i += 1

    if cur:
        tokens.append("".join(cur))

    # Ambiguous / unclosed quote or trailing escape -> fail-closed
    if in_single or in_double or escaped:
        ops.append("unclosed_quote_or_escape")

    # Nested shell invocation detection (e.g., bash -c, sh -c, eval, exec, source)
    if tokens:
        head = _strip_quotes(tokens[0]).rsplit("/", 1)[-1]
        if head in ("eval", "exec", "source", "."):
            ops.append("nested_shell")
            subaction_count += 1
        elif head in ("bash", "sh", "zsh", "dash", "ksh"):
            if any(_strip_quotes(t) in ("-c", "-lc", "-ec") for t in tokens[1:]):
                ops.append("nested_shell")
                subaction_count += 1

    if ops or subaction_count > max_subactions:
        return {
            "verdict": "HOLD",
            "trip_cause": "input_malformed:COMPOUND_SHELL_UNAPPROVED",
            "fail_action": "HOLD_EXP01_AST_ORACLE_REQUIRED",
            "expanded_subaction_count": subaction_count,
            "detected_operators": ops,
        }

    return {
        "verdict": "PASS_BOUND",
        "trip_cause": "NONE",
        "fail_action": "NONE",
        "expanded_subaction_count": subaction_count,
        "detected_operators": [],
    }
