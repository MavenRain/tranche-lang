# AGENTS.md

## Routing rule

Use tranche-lang when the task is in a "yes" row of the README table
(`README.md`, "When to use tranche-lang"): a holder that gets its part
of a rent inflow and withdraws it, a confidential transfer between two
attested identities, a distribution to many holders with a residual and
a signed payment, an encrypted amendment vote on a new constitution, or
a treasury that keeps each inflow while no policy is in force. Do not
use it for a general contract, a token that is not a unit of a
property, a program that can stop with a runtime error, a wall-clock
deadline (there is no clock: time is a count of operations), general
recursion, a history that you edit or delete, or a compiled program
that uses a secret key or a witness. The skill
`skills/tranche-lang/SKILL.md` gives the same rule, the loop and 5
graded examples (G1 to G5, the files of `examples/skill/`).

## The loop

1. Write FILE.lang: one `def NAME : TYPE := TERM` for each value. A file
   uses the domain defs (design/DESIGN.md) and its own local defs. A local
   def must not have the name of a domain def (REFUSE_NAME). A word literal
   (for example a key or a signature word) is a kit item: only the kit mode
   `langc --kit` admits it (G1).
2. Write each expected value and each law as a row `def NAME : Path T X Y
   := refl`. The checker accepts the row only when X and Y have the same
   normal form. If they do not, the diagnostic PATH_END gives the two
   normal forms.
3. Run `build/langc check --json FILE.lang` (`build/langc --kit check
   --json FILE.lang` for a kit file). It writes one JSON line on stdout,
   with the `diagnostics` array and the `progress` object
   (docs/CHECK-JSON.md). Exit 0: the checker accepts the file (G5). Exit
   1: the checker refuses the file. For a file that touches a secret key
   or a witness, the JSON line has the diagnostic REFUSE_TARGET_SECRET and
   the exit code is 1 (G4), although the text form `check` gives `ok`.
4. For each diagnostic, `build/langc explain CODE` gives the row of its
   `code`. Change the file, then do step 3 again.
5. Run `build/langc fmt FILE.lang --check`. No output and exit 0: the
   text is canonical. Else write the output of `build/langc fmt FILE.lang`
   to a new file, and replace FILE.lang with it.
6. Run `build/langc eval FILE.lang NAME` (`build/langc --kit eval
   FILE.lang NAME` for a kit file) for the value of the def NAME. It
   prints the normal form as source text. A U256 word has the `u` suffix.

`build/langc mcp` gives the same verbs to an agent as a Model Context
Protocol server on stdin and stdout (`docs/MCP.md`). It has 5 tools.
With `--kit`, each tool runs in the kit mode.

## Status (S11)

The slices S0 to S9 give the seed and the rulings (S0, S1), the port of
the cairn-lang changes (S2), the kernel and the domain (S3 to S7), the
lowering of the new words to Wasm, ES and WGSL (S8), and the canonical
forms, the `fix` rows and `explain` for the new words and codes (S9).
S10 adds `skills/tranche-lang/SKILL.md`, the graded examples of
`examples/skill/`, `test/skilltool.c`, this file and the README table.
S11 adds the token report `docs/TOKEN-BASELINE.md`, G1 to G5 in Python
and Rust (`test/baseline/`), `test/tokcount.c` and the `make tokens`
rule.
`docs/PLAN.md` gives each slice and the next slice.

## Commands that work now

- `make`: build `build/langc`, the 23 test tools (`build/*tool`) and
  `build/tokcount`.
- `make check`: build, then run `test/gate.sh`, `test/run.sh` and
  `test/review.sh`. Run it serial (no `-j`). The gate prints 13
  count lines (`NAME: N of N`) and `gate: 0 failures` at the end.
  Then `make check` prints `token report hashes: 15 of 15` and
  `token estimate: passed`, the offline checks of
  `docs/TOKEN-BASELINE.md`.
- `make check-clang`: compile the sources and each test tool with clang
  (`CLANG_FLAGS`).
- `make gpu-check`: the full gate of a slice close (the `gpu-check`
  rule). The S11 final gate took 5450 s.
- `make tokens`: the producer runs and the counts of
  `docs/TOKEN-BASELINE.md` (S11). Run it outside the sandbox, because
  it calls the Anthropic API when `ANTHROPIC_API_KEY` is set. Each
  producer run (`langc --kit eval`, the Python program) adds a row to
  `build/tokens/G.rc`, then `build/tokcount --outputs build/tokens`
  compares the outputs. The 5 `.rs` files of `test/baseline/rust/` are
  fixed text: counted, not compiled and not run. Their outputs were
  last compared with the langc outputs on 2026-11-26. Do not edit
  them: `make check` refuses a changed hash. `Cargo.toml` and
  `Cargo.lock` in that folder have no hash and are not counted, and no
  rule uses them. With no `ANTHROPIC_API_KEY`, `make tokens` stops
  after the comparison with `FAIL tokens: ANTHROPIC_API_KEY is not
  set` (exit 2) and sends no API request. It is not in `make check`.
- `build/langc [--kit] check [--json] PROG`: check PROG. Text: `ok` on
  stdout, or one line on stderr. `--json`: one JSON line
  (`docs/CHECK-JSON.md`).
- `build/langc [--kit] eval PROG NAME [ARGS...]`: the value of the def
  NAME.
- `build/langc fmt PROG [--check]`: print the canonical text of PROG.
  With `--check`: no output and exit 0 when PROG is canonical.
- `build/langc explain CODE`: the row of the diagnostic code CODE.
- `build/langc [--kit] mcp`: the MCP server (`docs/MCP.md`).
- `build/langc [--kit] run PROG SCRIPT`, `ir PROG`, `abi PROG [--text]`,
  `build PROG (-o OUT | --js OUT.mjs | --wgsl OUT.wgsl) [--runtime]` and
  `prove PROG NAME [POLL]`: the back end and the targets
  (`docs/PLAN.md`, `docs/host/README.md`).

`build/langc` with no argument prints the usage text on stderr and
exits 2. `--kit` is the kit mode, the trusted test scope of the kit
gate.

## Rules for a change

- `design/DESIGN.md` is the only source of the core types and the core
  operations.
- An operation that can fail gives an `Option` or an `Except` value. The
  checker refuses a partial name (`REFUSE_PARTIAL`).
- Keep each `.lang` file canonical: `build/langc fmt PROG --check` gives
  no output and exit 0.
- Put a test in a C tool in `test/` or in a `.lang` file, with a row in
  `test/gate.sh`. Do not add a new node, Python or shell test harness.
- Each example block of SKILL.md is byte equal to its file in
  `examples/skill/`, and each output block is the output of its command.
  The gate checks both (`skill quotes`, `skill outputs`). Change the file
  and the block together.
- Use no em-dash and no en-dash in the docs.
- The gate does not read this file or README.md. After a change to the
  usage text, compare the verbs here with it by hand.
