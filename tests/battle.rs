use proof_replay::replay;

const HALF: &str = include_str!("fixtures/half_adder.proof");
const TRUNCATED: &str = include_str!("fixtures/half_adder.truncated.proof");
const TIP: &str = "52199d50d7b30e404e088c6c3de3270b26ae797d82830e28f2677bbb8ff5bb34";

#[test]
fn half_adder_proof_replays_to_the_known_tip() {
    let tip = replay(HALF).expect("half-adder proof should replay");
    assert_eq!(tip, TIP);
}

#[test]
fn one_flipped_hash_byte_is_rejected_and_names_the_step() {
    let original = "94cfb9add8f0a84c136cb87fa06570c89c170da11f187a1d3224670979d5e4f0";
    let flipped = "84cfb9add8f0a84c136cb87fa06570c89c170da11f187a1d3224670979d5e4f0";
    assert!(HALF.contains(original));
    let bad = HALF.replacen(original, flipped, 1);
    let err = replay(&bad).expect_err("flipped hash should be rejected");
    assert!(
        err.contains("step 5"),
        "mismatch should name step 5, got {err}"
    );
    assert!(err.contains("hash mismatch"), "{err}");
}

#[test]
fn truncated_proof_is_rejected() {
    let err = replay(TRUNCATED).expect_err("truncated proof should be rejected");
    assert!(
        err.starts_with("truncated proof:"),
        "expected truncated proof, got {err}"
    );
}

#[test]
fn empty_proof_is_rejected() {
    let err = replay("").expect_err("empty proof should be rejected");
    assert_eq!(err, "empty proof");
}
