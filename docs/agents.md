# proof-replay agent contract

## Call

- `replay(proof_text) -> Result<String, String>`

On success the string is the tip hash. The seed is `prolog-hdl`. Each step hashes `previous_hash|step|rule|goal` with no spaces around the pipes.

## Success

The returned tip is the last recomputed SHA-256 hex digest. For the half-adder sidecar from `examples/half_adder.pl`, that tip is `52199d50d7b30e404e088c6c3de3270b26ae797d82830e28f2677bbb8ff5bb34`.

A matching tip means the stored hashes agree with the recorded steps. A proof hash is a derivation record.

## Failure

| Error text | Meaning |
|---|---|
| `empty proof` | the text is empty or only whitespace |
| `truncated proof: ...` | a step line stops before a 64-digit hash |
| `step N hash mismatch: ...` | the stored hash at step N disagrees with the recomputed digest |
| `malformed proof: ...` | a line is not a complete step record |

On any error, return no tip. Do not repair the sidecar and retry as if it had matched.

## Invariants

- Replay recomputes hashes. It does not trust the stored tip by itself.
- The first disagreeing stored hash names that step.
- An empty proof is rejected.
- A truncated proof is rejected.
- The crate does not compile Prolog, emit Verilog, run Icarus, or claim the circuit is safe.
- A matching tip does not prove timing, safety, Icarus correctness, that flashed firmware matches the record, or that the original Prolog rules were the right circuit.

## Does not prove

A matching tip does not prove timing, safety, Icarus correctness, that flashed firmware matches the record, or that the original Prolog rules were the right circuit.

## Out of scope

Prolog compilation, Verilog emission, Verilog lift, waveform facts, timing analysis, firmware comparison, and any claim that a matching tip is a safety certificate.
