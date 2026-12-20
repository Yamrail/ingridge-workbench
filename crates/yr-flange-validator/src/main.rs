// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;
use yr_flange_validator::exp01::evaluate_exp01_json;
use yr_flange_validator::ingridge_adapter::evaluate_ingridge_adapter;
use yr_flange_validator::{evaluate_input, parse_json, JsonVal};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let (phase2_mode, path) = match args.get(1).map(String::as_str) {
        Some("--phase2") => match args.get(2) {
            Some(p) => (true, p.as_str()),
            None => {
                eprintln!("usage: yr-flange-validator [--phase2] <vectors.jsonl>");
                return ExitCode::from(2);
            }
        },
        Some(p) => (false, p),
        None => {
            eprintln!("usage: yr-flange-validator [--phase2] <vectors.jsonl>");
            return ExitCode::from(2);
        }
    };

    let Ok(content) = fs::read_to_string(path) else {
        eprintln!("HOLD: cannot read vector file");
        return ExitCode::from(1);
    };

    let mut timings_us: Vec<u128> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let t0 = Instant::now();
        let (vid, res) = match parse_json(trimmed) {
            Ok(JsonVal::Obj(map)) => {
                let id = match map.get("vector_id") {
                    Some(JsonVal::Str(s)) => s.clone(),
                    _ => String::from("UNKNOWN"),
                };
                let ev = if phase2_mode {
                    let mode = match map.get("mode") {
                        Some(JsonVal::Str(s)) => s.as_str(),
                        _ => "flange",
                    };
                    let inp = map.get("input").unwrap_or(&JsonVal::Null);
                    match mode {
                        "exp01" => evaluate_exp01_json(inp).eval,
                        "ingridge_adapter" => evaluate_ingridge_adapter(inp),
                        _ => evaluate_input(inp),
                    }
                } else {
                    match map.get("input") {
                        Some(inp) => evaluate_input(inp),
                        None => evaluate_input(&JsonVal::Null),
                    }
                };
                (id, ev)
            }
            _ => (String::from("MALFORMED"), evaluate_input(&JsonVal::Null)),
        };
        timings_us.push(t0.elapsed().as_micros());
        println!(
            "{{\"vector_id\":\"{}\",\"verdict\":\"{}\",\"trip_cause\":\"{}\",\"fail_action\":\"{}\"}}",
            vid, res.verdict, res.trip_cause, res.fail_action
        );
    }

    if !timings_us.is_empty() {
        timings_us.sort_unstable();
        let median = timings_us[timings_us.len() / 2];
        eprintln!("metrics: count={} median_us={}", timings_us.len(), median);
    }
    ExitCode::SUCCESS
}
