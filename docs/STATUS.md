# tranche-lang status

The build implements slices S0 to S12 of `docs/PLAN.md` section 10: the
seed and the port (S0 to S2), R0 (S3), the domain (S4 to S7), the targets
(S8), the agent kit (S9 to S11) and the close (S12) (`SPEC.md:466` to
:473). The plan is CLOSED (`SPEC.md:3`, :475 to :476). The plan has no
milestone column (`SPEC.md:462` to :464).

## Implemented

- F1, F2, F3, F11, F12 and F13: DONE on Wasm MVP with no deviation
  (`SPEC.md:133` to :134).
- F4 to F10 and F14: DONE, with the limits below (`SPEC.md:139` to :146).
- Rule R1: the type constructors are cell monads and their duals only
  (`SPEC.md:131` to :133).
- S3: N1 and N5 to N8 in the kernel and the eval, `Except Fail`,
  `REFUSE_PARTIAL`, `REFUSE_UNBOUNDED`, checked `U256` and `mulDiv`
  (`SPEC.md:469`).
- S4 to S7: Parts I, H, G and P of the domain (`SPEC.md:470`).
- S8: the new words on Wasm, ES and WGSL, N4, the N8 measure and the
  differential vectors (`SPEC.md:471`).
- S9 to S11: A1, A2 and A4 for the new words and codes, SKILL.md, G1 to G5,
  AGENTS.md (A3, A5) and the token comparison (A6) (`SPEC.md:472`).

## Open items

1. F15 is PARTIAL: only the domain file declares an indexed family
   (`SPEC.md:147`).
2. O3: the coproduct of tranches (one R for each partition). No slice of
   `docs/PLAN.md` section 10 does this work (`SPEC.md:421` to :423).
3. O7: ERC-1644 forced recovery. It needs a `Gov` authorization path that
   does not pass through the voter orbit first (`SPEC.md:435` to :437).
4. O12: the domain tags are the cairn-lang tags. A later slice changes
   them to "tranche" words, with new vectors (`SPEC.md:445` to :449).
5. The other rows with no Closed mark: O1, O2, O4 to O6, O8 and O9
   (`SPEC.md:412` to :458). O10, O11, O13 and O14 have a Closed mark;
   S12 closed O13 and O14 (`SPEC.md:413` to :415).

## Known limits

- A run-time tree (F4, F6): a fold over a tree at run time gives
  `REFUSE_RUNTIME_TREE`, a HOST-LIMIT (`SPEC.md:139`, :141).
- A run-time function value (F9) gives `REFUSE_RUNTIME_CLOSURE`, a
  HOST-LIMIT (`SPEC.md:144`).
- A walk over a run-time `List`, a fold with a run-time trip count and a
  run-time `unfold` limit give `REFUSE_UNBOUNDED`. `upTo K f z x` with a
  Nat literal K lowers (`SPEC.md:140` to :142).
- F14 has no cumulativity: a term of `Type 0` is not also a term of
  `Type 1` (`SPEC.md:146`).
- A def that lowers and reaches a secret op refuses `REFUSE_TARGET_SECRET`
  (`SPEC.md:424` to :428).

## Internal boundaries

The front end: `src/front/check.c` holds the builtin table of the checker,
and `src/front/lower.c` lowers a program to the IR (`src/ir.h`)
(`SPEC.md:129` to :131, :317). `src/front/codes.c` gives the text of each
refusal code (`SPEC.md:356` to :357). `src/front/jointr.c`,
`src/front/transfer.c` and `src/front/trwire.c` carry the S5 domain tags
(`SPEC.md:445` to :449).

The writers: `src/wasm.c`, `src/js.c` and `src/wgsl.c` read the IR
(`SPEC.md:317` to :318). `test/wasmtool.c`, `test/wgsltool.c` and
`test/notraptool.c` run and check the modules (`SPEC.md:380` to :387).

The domain and the tests: `domain/domain.lang` declares the families. A
program cannot use the host forms of `SPEC.md:71`, and
`test/check/expect.txt` gives their fixture rows (`SPEC.md:71` to :72). A
program uses `FreeMon`, not `List`: a cons-list name gives `REFUSE_CELL`
(`SPEC.md:140`). `test/gate.sh` runs the gate rows (`SPEC.md:122`).
