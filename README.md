# proof-replay

[Source](https://github.com/SuperInstance/proof-replay) · [API docs](https://docs.rs/proof-replay) · [crates.io](https://crates.io/crates/proof-replay)

`proof-replay` reads a `prolog-hdl` proof sidecar and recomputes each SHA-256 step. A matching tip means the stored hashes agree with the recorded `previous_hash|step|rule|goal` text. A proof hash is a derivation record. It is not a safety certificate.

This crate does not compile Prolog, emit Verilog, run Icarus, or claim that a circuit is safe.

## Install

```sh
cargo add proof-replay
```

Library name: `proof_replay`.

## Level 1 — replay one proof

```rust
use proof_replay::replay;

let proof = "\
step 1 rule half_adder goal half_adder(a, b, sum, carry) hash a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb
";
match replay(proof) {
    Ok(tip) => println!("tip {tip}"),
    Err(reason) => println!("rejected: {reason}"),
}
```

`replay` returns the tip hash when every stored hash matches. The first stored hash that disagrees names that step.

## Level 2 — what is hashed

The chain starts at the seed `prolog-hdl`. Step 1 of the half adder hashes this exact text, with no spaces around the pipes:

```text
prolog-hdl|1|half_adder|half_adder(a, b, sum, carry)
```

Later steps hash the previous hex digest, the step number, the rule, and the ground goal, joined by `|`. The sidecar line itself is not the hash input. The guide in `prolog-hdl` writes the same fields with spaces for reading; those spaces are not in the digest.

The half-adder compile of `examples/half_adder.pl` ends at tip `52199d50d7b30e404e088c6c3de3270b26ae797d82830e28f2677bbb8ff5bb34`.

## Level 3 — what a caller still has to check

A replayed tip shows that this sidecar is internally consistent with the recorded steps. The caller still has to compile the Prolog source, simulate the Verilog, and decide whether those rules were the intended circuit. `prolog-hdl` `lift` drops the hash comments, so recovering hashes from Verilog is a different job.

## Level 4 — what a matching tip does not prove

A matching tip does not prove timing, safety, Icarus correctness, that flashed firmware matches the record, or that the original Prolog rules were the right circuit. An empty proof is rejected. A truncated last line is rejected. One flipped hash byte is rejected and names the step.

The battle tests replay the half-adder sidecar to the known tip, reject one flipped hash byte and name step 5, reject a truncated proof, and reject an empty proof.

## For agents

1. Call `replay`. Do not treat a returned tip as a safety certificate.
2. On error, keep the named step or the empty/truncated reason. Do not invent a tip.
3. Do not compile Prolog or emit Verilog from this crate.
4. Read [docs/guide.md](docs/guide.md) for the hash input and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`prolog-hdl`](https://crates.io/crates/prolog-hdl): writes the proof sidecar this crate replays
- [`comb-check`](https://crates.io/crates/comb-check): refuses a loop in a netlist

## License

MIT OR Apache-2.0.
