# Token baseline (S11)

This file compares the tokens of the worked examples G1 to G5 in
tranche-lang, Python and Rust (PLAN row A6). The counts in this file are
an offline estimate: ceil(bytes / 4) of each file (Q-S11-1 (a), the form
of cairn-lang S15). They are not tokenizer counts. The API part of `make
tokens` (the Anthropic `count_tokens` endpoint) did not run: no API
request was sent, because no `ANTHROPIC_API_KEY` was present (Q-S11-2
(a)). `make check` checks the file hashes and the estimate block in this
file, with no key and no network.

Status: the estimate is from 2026-11-26 (`build/tokcount --estimate`). The
offline part of `make tokens` ran on 2026-11-26 (`token outputs: 10 of 10`).
The API part did not run. That run was the last one that compared the
outputs of the Rust programs. The Rust files are now fixed text: `make
tokens` counts them, but does not compile or run them.

## The task

Each G is one worked example of `skills/tranche-lang/SKILL.md`. The 3
programs of a G perform the task in the selected eval rows and print the
same lines:

| G | task | eval rows |
| :--- | :--- | :--- |
| G1 | distribute a rent inflow of 3u to 1 holder | `g1Dist` |
| G2 | transfer between 2 attested identities and refuse an unattested sender | `trL2`, `trFromBare` |
| G3 | distribute a rent inflow of 10u to 3 holders | `g3Dist` |
| G4 | cast 2 sealed yes ballots on an amendment | `boxYY` |
| G5 | no policy in force: each inflow stays in the treasury | `g5DistD`, `g5Tr` |

The eval rows are the `TOKEN_EVALS` rows of the Makefile (Q-S11-7).
The tranche-lang byte totals cover the full worked example files, including
paths outside the selected eval rows.

## The files

- `examples/skill/g1-holder.lang` to `g5-treasury.lang`: the tranche-lang
  programs. All 5 run in kit mode: `examples/skill/kit.txt` names the 5
  files. The count is of the `.lang` file only: `kit.txt` is a list of
  file names, not program text.
- `test/baseline/g1-holder.py` to `g5-treasury.py`: the same tasks in
  Python, with the standard library only (`functools`, `hashlib`,
  `typing`).
- `test/baseline/rust/src/bin/g1.rs` to `g5.rs`: the same tasks in Rust,
  1 crate with 5 bins (Q-S11-3 (a)). All 5 bins use `k256` 0.13 (G5 uses
  only its `U256` type). G1 to G4 also use `sha2` 0.10. `Cargo.lock` pins
  the versions.

Each Python and each Rust program prints the eval lines of its G in the
order of the eval rows. The lines must be equal, byte for byte, to the
output of `langc --kit eval`. `make tokens` checks this for the Python
programs before it counts. For the Rust programs, the last check was on
2026-11-26. The file hashes show that the Rust files did not change after
the estimate of that date.

## The method

- Estimate: `build/tokcount --estimate` reads the full text of each file,
  comments included. The estimate of a file is ceil(bytes / 4), that is
  (bytes + 3) / 4 in integers. It needs no key and no network. An
  estimate is not a tokenizer count: it has no model and no message
  frame.
- Outputs: each producer run of `make tokens` (each `langc --kit eval`
  row, each Python program) adds 1 row `PRODUCER RC` to
  `build/tokens/G.rc`. `build/tokcount --outputs build/tokens` counts a
  producer when all its rc rows are 0, `G.want` is not empty and its
  output equals `G.want`. A producer that prints the right bytes and then
  fails is refused (Q-S11-4 (a), Q-S11-9 (a)).
- Request (the API part): `POST /v1/messages/count_tokens` with 1 user
  message. The message is the full text of 1 file, comments included. The
  reply is `{"input_tokens": N}`.
- Model (the API part): the first model in the reply of `GET /v1/models`
  on the run date. The API lists the most recently released models first.
- Frame (the API part): N includes the tokens of the message frame. Thus
  `make tokens` also counts a fixed 1-byte message, `x`. The net count of
  a file is N minus the count of that message.
- Ratios: each ratio divides 2 estimates now (2 net counts on the API
  part), half up, with 2 decimals. One line gives each Python file and
  each Rust file over the tranche-lang file of the same G. The last 2
  lines give the sum of each language over the sum of the 5 tranche-lang
  files. Each file is a full alternative, thus the table has no total
  row.
- Hashes: the SHA-256 of each counted file. `make check` runs
  `build/tokcount --check docs/TOKEN-BASELINE.md`. Each hash in the table
  must be the hash of the file now. `make check` also compares the lines
  between the markers with the output of `build/tokcount --estimate`.
  Thus a changed program fails the gate until a new estimate block
  replaces the old one.

## The run

The estimate: from the repo root, offline, with no key:

```
build/tokcount --estimate
```

The output is the block between the markers below, byte for byte.

`make tokens`: from the repo root, outside the sandbox (the API part uses
the network), with `ANTHROPIC_API_KEY` set for the API part:

```
make tokens
```

The rule does these steps:

1. It makes a new `build/tokens/` and writes the date and the Python
   version to `build/tokens/versions.txt`.
2. It runs the 7 eval rows (`build/langc --kit eval`) and each Python
   program, and adds the rc rows to `build/tokens/G.rc`.
3. It runs `build/tokcount --outputs build/tokens`.
4. It stops with `FAIL tokens: ANTHROPIC_API_KEY is not set` when there
   is no key.
5. It gets the model list and selects the model (`build/tokcount
   --model`).
6. It sends 1 request for the frame message and 1 request for each of the
   15 files (`build/tokcount --request` makes each body). It keeps each
   reply in `build/tokens/`.
7. It writes the table with `build/tokcount --table build/tokens`.

The run of 2026-11-26 (Q-S11-2 (a)): steps 1 to 3 ran, with the result
`token outputs: 10 of 10`. Step 4 stopped the rule with `FAIL tokens:
ANTHROPIC_API_KEY is not set` (make exit 2). Thus no API request ran.
The versions (`build/tokens/versions.txt`):

```
2026-11-26T01:55:06Z
Python 3.15.0
rustc 1.96.0-nightly (cf7da0b72 2026-03-30)
cargo 1.96.0-nightly (e84cb639e 2026-03-21)
```

In that run, step 1 also built the Rust crate and step 2 also ran the 5
Rust bins. The rule does not do this now.

Now the lines between the markers below come from `build/tokcount
--estimate`. On the API part, step 7 replaces them.

## The table

Model: none (an offline estimate). Date: 2026-11-26.

<!-- tokcount begin -->
| file | bytes | estimate | sha256 |
| :--- | ---: | ---: | :--- |
| examples/skill/g1-holder.lang | 4310 | 1078 | 440b11534e8f23b4e3ecca89e0062b0c90d6be78221422873533d30cd54876cb |
| test/baseline/g1-holder.py | 9465 | 2367 | bf93bb8a4e4a4039967b95d3819505d7b9a6836e8f37668cc968917509d617dc |
| test/baseline/rust/src/bin/g1.rs | 13494 | 3374 | 93178e86d01a37c3c38eb33f13f526bd04d038bc5c1fff9cc20a7a9513b36d26 |
| examples/skill/g2-transfer.lang | 8154 | 2039 | f0187fe4097db3360b7c22571aee0e21ad82f1a9b489c5e25d75482ce44ebdbb |
| test/baseline/g2-transfer.py | 43576 | 10894 | 863bc8fa2b54e4c9a49d1acc1bc129274096448e461bee68a597fb6ff3d9e758 |
| test/baseline/rust/src/bin/g2.rs | 53383 | 13346 | 5b7017b161b469f7cafa82bc3c47323be861701c0639a73880a4ee78aba1d4dc |
| examples/skill/g3-distribute.lang | 6058 | 1515 | 2ddd598b3d0c2a8f7a3bfce3424c49acc51e04c2038b4730337e7348ab03f9a2 |
| test/baseline/g3-distribute.py | 9942 | 2486 | 67e18bbd9a2229ec54a015dc80ea53942242a74fe127c05d97c65bcdc3829cbe |
| test/baseline/rust/src/bin/g3.rs | 13994 | 3499 | 63412cfb46ca24ee6e2ba9b804821fac14d5e42d6c93594c0f78a6aa55a1934b |
| examples/skill/g4-amend.lang | 5748 | 1437 | 7f0833f897dc3904a91f67c3c92c224125d4ddd3215b871c3516cfd164e561ef |
| test/baseline/g4-amend.py | 10669 | 2668 | bd5758da2335e91ea708003382b006b929094c66b289ce42064db18b1d231171 |
| test/baseline/rust/src/bin/g4.rs | 15038 | 3760 | 7e3f62084174ad0a639a7508058c1ceab6daf0d4725be2ca124fd4dcdff086af |
| examples/skill/g5-treasury.lang | 4847 | 1212 | c5a04766f642595a835e0bb52761b5c41d6182f612c67f2a27f1b8655e6fefb7 |
| test/baseline/g5-treasury.py | 2620 | 655 | 000ea294b9aab0d2f3ac87c3f653186f3e7e724e36d93693933e03238c564c36 |
| test/baseline/rust/src/bin/g5.rs | 5298 | 1325 | f3785a54dd48364eac991d5eae8860ae94e3d446bfa2fd47a1e5a29a265f6490 |

estimate: ceil(bytes / 4) of each file; this is not a tokenizer count.

ratio of the estimates (test/baseline/g1-holder.py over examples/skill/g1-holder.lang): 2.20
ratio of the estimates (test/baseline/rust/src/bin/g1.rs over examples/skill/g1-holder.lang): 3.13
ratio of the estimates (test/baseline/g2-transfer.py over examples/skill/g2-transfer.lang): 5.34
ratio of the estimates (test/baseline/rust/src/bin/g2.rs over examples/skill/g2-transfer.lang): 6.55
ratio of the estimates (test/baseline/g3-distribute.py over examples/skill/g3-distribute.lang): 1.64
ratio of the estimates (test/baseline/rust/src/bin/g3.rs over examples/skill/g3-distribute.lang): 2.31
ratio of the estimates (test/baseline/g4-amend.py over examples/skill/g4-amend.lang): 1.86
ratio of the estimates (test/baseline/rust/src/bin/g4.rs over examples/skill/g4-amend.lang): 2.62
ratio of the estimates (test/baseline/g5-treasury.py over examples/skill/g5-treasury.lang): 0.54
ratio of the estimates (test/baseline/rust/src/bin/g5.rs over examples/skill/g5-treasury.lang): 1.09
ratio of the estimates (the 5 Python files over the 5 tranche-lang files): 2.62
ratio of the estimates (the 5 Rust files over the 5 tranche-lang files): 3.48
<!-- tokcount end -->

Result: for the 5 G together, the estimate of the Python files is 2.62
times the estimate of the tranche-lang files, and the estimate of the
Rust files is 3.48 times the estimate of the tranche-lang files.

## Notes

- Versions: the estimate uses no tool version; it reads only the bytes of
  the files. The versions above are from the run of 2026-11-26.
- A `make tokens` run that replaces the estimate block must also remove
  the estimate compare of `make check` (the 2 Makefile lines after
  `build/tokcount --check`).
- Cargo dependencies apply to the full crate. Thus `k256` and `sha2`
  build with each bin, but `g5.rs` does not use `sha2`.
- The Rust build of the run gave no warnings. Three items have
  `#[allow(dead_code)]`: the inflow kinds of G1 and G3 (these G have rent
  inflows only) and the `supply` field of G5.
