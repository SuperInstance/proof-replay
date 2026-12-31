# proof-replay guide

## Why replay is a separate crate

`prolog-hdl` writes the SHA-256 chain it also trusts. `lift` discards the hash comments. A proof hash is a derivation record, so an independent replay is the audit. Folding the replay into `compile` would let the same process certify itself.

`proof-replay` reads the sidecar text. It does not compile Prolog, does not emit Verilog, and does not decide that a circuit is safe.

## Exact hash input

The seed is the string `prolog-hdl`. Each step hashes:

```text
previous_hash|step|rule|goal
```

There are no spaces around the pipes. The sidecar line is a different text:

```text
step 1 rule half_adder goal half_adder(a, b, sum, carry) hash a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb
```

Step 1 of the half adder hashes:

```text
prolog-hdl|1|half_adder|half_adder(a, b, sum, carry)
```

which is SHA-256 `a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb`. Step 2 then hashes:

```text
a3171fe04118517baddaaab0913662fc2728c73e256fc2f97a248cfa07dc18eb|2|port_in|port_in(a)
```

The last half-adder step hashes the previous digest with `11|gate|gate(and, a, b, carry)` and yields tip `52199d50d7b30e404e088c6c3de3270b26ae797d82830e28f2677bbb8ff5bb34`.

The `prolog-hdl` guide writes `previous_hash | step | rule | goal` with spaces so a reader can see the fields. Those spaces are not hashed.

## What `replay` returns

`replay(proof_text)` walks the sidecar in order. Each line must be `step N rule NAME goal GOAL hash HEX`. The goal may contain spaces and commas. The stored hash must be 64 lowercase hex digits.

On a matching chain, the return value is the last recomputed hash. On the first stored hash that disagrees, the error names that step.

An empty proof is `empty proof`. A last line that starts a step and stops before a 64-digit hash is `truncated proof`. A blank line or a line that is not a step record is malformed.

## What a pass leaves unproved

A matching tip shows that the stored hashes recompute from the recorded steps. It does not show that the Verilog meets a timing limit, that Icarus is correct, that flashed firmware matches the record, or that the original Prolog rules were the right circuit. A legal netlist is not a timing proof. A matching derivation record is not a safety certificate.
