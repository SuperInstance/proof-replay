//! Recompute a `prolog-hdl` SHA-256 derivation chain from proof text.
//!
//! Each sidecar line records a step, a rule, a ground goal, and a stored
//! hash. This crate rebuilds `previous_hash|step|rule|goal` and checks the
//! stored hash. A matching tip is a derivation record. It is not a safety
//! certificate, a timing proof, or a claim that the circuit is the intended
//! design.
//!
//! ```
//! use proof_replay::replay;
//!
//! let proof = "\
//! step 1 rule half_adder goal half_adder(a, b, sum, carry) hash a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb
//! ";
//! let tip = replay(proof).expect("one matching step");
//! assert_eq!(
//!     tip,
//!     "a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb"
//! );
//! ```

#![forbid(unsafe_code)]

mod sha256;

use sha256::hex_digest;

/// Seed string that starts a `prolog-hdl` chain.
pub const SEED: &str = "prolog-hdl";

/// Recompute every step in `proof_text`.
///
/// On a matching chain, return the tip hash. On the first stored hash that
/// disagrees with the recomputed digest, name that step. An empty or
/// truncated proof is an error.
pub fn replay(proof_text: &str) -> Result<String, String> {
    if proof_text.trim().is_empty() {
        return Err("empty proof".into());
    }

    let mut previous = SEED.to_string();
    let mut tip = None;
    let mut expected_step = 1u32;
    let ends_with_newline = proof_text.ends_with('\n');

    let lines: Vec<&str> = proof_text.lines().collect();
    if lines.is_empty() {
        return Err("empty proof".into());
    }

    for (index, raw) in lines.iter().enumerate() {
        let line_no = index + 1;
        let line = raw.trim_end_matches('\r');
        let last = index + 1 == lines.len();
        if line.is_empty() {
            return Err(format!("malformed proof: blank line {line_no}"));
        }
        if last && !ends_with_newline && incomplete_step_line(line) {
            return Err(format!("truncated proof: incomplete line {line_no}"));
        }
        let step = parse_step_line(line).map_err(|err| {
            if incomplete_step_line(line) {
                format!("truncated proof: {err}")
            } else {
                format!("malformed proof: line {line_no}: {err}")
            }
        })?;
        if step.step != expected_step {
            return Err(format!(
                "malformed proof: expected step {expected_step}, found step {}",
                step.step
            ));
        }
        let input = format!("{previous}|{}|{}|{}", step.step, step.rule, step.goal);
        let recomputed = hex_digest(input.as_bytes());
        if recomputed != step.hash {
            return Err(format!(
                "step {} hash mismatch: stored {}, recomputed {}",
                step.step, step.hash, recomputed
            ));
        }
        previous = recomputed;
        tip = Some(previous.clone());
        expected_step = expected_step.saturating_add(1);
    }

    tip.ok_or_else(|| "empty proof".into())
}

struct Step {
    step: u32,
    rule: String,
    goal: String,
    hash: String,
}

fn parse_step_line(line: &str) -> Result<Step, String> {
    let rest = line
        .strip_prefix("step ")
        .ok_or_else(|| format!("expected a step line, found {line}"))?;
    let (step_text, rest) = rest
        .split_once(" rule ")
        .ok_or_else(|| "missing rule field".to_string())?;
    let step: u32 = step_text
        .parse()
        .map_err(|_| format!("step number {step_text} is not an integer"))?;
    if step == 0 {
        return Err("step number is 0".into());
    }
    let (rule, rest) = rest
        .split_once(" goal ")
        .ok_or_else(|| "missing goal field".to_string())?;
    if rule.is_empty() || rule.contains(' ') {
        return Err("rule name is empty or contains a space".into());
    }
    let (goal, hash) = rest
        .rsplit_once(" hash ")
        .ok_or_else(|| "missing hash field".to_string())?;
    if goal.is_empty() {
        return Err("goal is empty".into());
    }
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(format!("hash {hash} is not 64 lowercase hex digits"));
    }
    Ok(Step {
        step,
        rule: rule.to_string(),
        goal: goal.to_string(),
        hash: hash.to_string(),
    })
}

fn incomplete_step_line(line: &str) -> bool {
    if !line.starts_with("step ") {
        return false;
    }
    match line.rsplit_once(" hash ") {
        None => true,
        Some((_, hash)) => hash.len() < 64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP1: &str = "step 1 rule half_adder goal half_adder(a, b, sum, carry) hash a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb\n";

    #[test]
    fn one_matching_step_returns_its_hash() {
        let tip = replay(STEP1).expect("replay");
        assert_eq!(
            tip,
            "a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb"
        );
    }

    #[test]
    fn empty_proof_is_rejected() {
        assert_eq!(replay("").unwrap_err(), "empty proof");
        assert_eq!(replay("   \n").unwrap_err(), "empty proof");
    }

    #[test]
    fn truncated_last_line_is_rejected() {
        let cut = "step 1 rule half_adder goal half_adder(a, b, sum, carry) hash a3171fe0";
        let err = replay(cut).unwrap_err();
        assert!(err.starts_with("truncated proof:"), "{err}");
    }

    #[test]
    fn flipped_hash_names_the_step() {
        let bad = STEP1.replace(
            "a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb",
            "b3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb",
        );
        let err = replay(&bad).unwrap_err();
        assert!(err.contains("step 1"), "{err}");
        assert!(err.contains("hash mismatch"), "{err}");
    }
}
