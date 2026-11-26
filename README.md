# tranche-lang

tranche-lang is a domain-specific language. It comes from lang-template with
the tcc-wasm host.

## When to use tranche-lang

The holdings and the transfer amounts are ciphertexts, a prover word
gives the proof of each withdrawal and each transfer, and a quorum opens
the sealed ballots. An operation that can fail gives an `Option` or an
`Except` value, and the checker refuses the other forms. Each "yes" row
has a graded example in `examples/skill/` (G1 to G5) and in the skill
`skills/tranche-lang/SKILL.md`. An agent reads `AGENTS.md` first.

| Task | tranche-lang? | Use instead |
| --- | --- | --- |
| A holder that gets its part of a rent inflow and withdraws it (G1) | yes | |
| A confidential transfer between two attested identities under a table of admitted class pairs (G2) | yes | |
| A distribution to many holders with a residual and a signed payment (G3) | yes | |
| An encrypted amendment vote on a new constitution (G4) | yes | |
| A treasury that keeps each inflow while no policy is in force, with a change of the amendment threshold, the issuers and the policy (G5) | yes | |
| A general contract | no | a smart contract language, for example Solidity |
| A token that is not a unit of a property | no | a token contract, for example an ERC-20 contract |
| A program that can stop with a runtime error (`REFUSE_PARTIAL`) | no | a general-purpose language, for example Rust |
| A wall-clock deadline or a block time (`REFUSE_TIME`: time is a count of operations) | no | a contract or a service that reads a clock |
| General recursion, or a loop with a trip count that exists only at run time (`REFUSE_REC`, `REFUSE_UNBOUNDED`) | no | a general-purpose language, for example Rust |
| A history that you edit or delete, or more than one state (`REFUSE_HISTORY_WRITE`, `REFUSE_STATE`) | no | a database |
| A compiled program that uses a secret key or a witness (`REFUSE_TARGET_SECRET`) | no | a wallet or a signer outside the chain (the targets get the public words only) |
| A proof that rests on an axiom (`REFUSE_AXIOM`) | no | a proof assistant, for example Lean 4 |

## Files

- `AGENTS.md`: the routing rule, the loop and the commands for an agent.
- `skills/tranche-lang/SKILL.md`: the skill, with the graded examples G1
  to G5.
- `examples/skill/`: the files of G1 to G5 and `kit.txt`, their kit list.
- `SPEC.md`: the specification. Fill each section.
- `design/DESIGN.md`: the domain design. It is the only source of the core
  types and the core operations.
- `formers/FORMERS.md`: the type formers. `formers/tcc-wasm.md` gives their
  status on the tcc-wasm host.
- `probe/CAPABILITY.md`: the host probe.
- `docs/STATUS.md` and `docs/VALIDATION.md`: the status and the gate results.
- `docs/TOKEN-BASELINE.md`: the token counts of G1 to G5 in tranche-lang,
  Python and Rust (S11). The counts are an estimate, ceil(bytes / 4);
  `make tokens` gives the API counts when a key is present.
- `docs/host/README.md`: how to build and test the host kit, and how to
  replace the sample domain in `domain/`.
