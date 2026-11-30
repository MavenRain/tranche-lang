# Host capability probe: tcc-wasm

Date: 2026-11-26. Host tree: the working tree of
`/Users/oobi/Documents/tranche-lang` on 0455b1d (tree cd28ae07), with the
S12 changes to 19 files not yet committed, read in place. Driver:
`build/langc`, built on 2026-11-26 by `make build/langc` in that tree
(s6-probe.log:11-16), with tcc 0.9.28rc 2026-09-04 mob@0fb54300 (AArch64
Darwin), wasm-validate 1.0.39 and node v23.10.0 (s6-probe.log:4-10). Other
work loaded the machine (load averages 9.18 to 11.05, s6-probe.log:2).
Thus each wall time is an upper bound. A cite `s6-probe.log:N`,
`s6-probe2.log:N` or `s7-probe3.log:N` is a line of a run log in
`tranche-lang-work/s12/`, outside the repo. Each section ends with its
status against the cairn-lang probe (`probe/CAPABILITY.md` at cairn-lang
a56e602): SAME or CHANGED.

The probe ran `sh s6-probe.sh > s6-probe.log 2>&1`, then
`sh s6-probe2.sh > s6-probe2.log 2>&1` and
`sh s7-probe3.sh > s7-probe3.log 2>&1`, all three in
`tranche-lang-work/s12/`. Each script does its own `cd` to the repository
root. Each step is one step line of a script; to run some steps, keep the
setup lines and those step lines. s6-probe.sh runs the recheck block below,
the base span, the probe steps of sections 1 to 10 and the cost rows on a
`Size` chain. s6-probe2.sh runs section 4 again with one file for each
probe, because a check stops at the first refusal of a file (section 4).
s7-probe3.sh prints the interface of `examples/dao.lang` (section 1). Each
step runs below `probe/guard.py`, which stops a command above 4096 MB
resident memory or above its time limit, 120 s (s6-probe.sh:15). The probe
writes only below a new temporary directory. The largest process in the
probe used 423.5 MB (s6-probe.log:216-217, the build of a chain of 1000
`Size` definitions joined to `examples/dao.lang`). The scripts, generated
inputs and logs are local artifacts, not files shipped with this
repository. They are provenance for this report, not a repository-local
replay command.

To recheck the repository fixtures from the repository root, run:

```sh
make check
python3 probe/guard.py --rss-mb 4096 --timeout 120 -- build/langc check examples/dao.lang
python3 probe/guard.py --rss-mb 4096 --timeout 120 -- build/langc --kit check examples/sigma.lang
python3 probe/guard.py --rss-mb 4096 --timeout 120 -- build/langc --kit check test/check/self.lang
python3 probe/guard.py --rss-mb 4096 --timeout 120 -- build/langc --kit check test/check/later.lang
```

`make check` runs the gate. The two guard commands after it exit 0, and
the last two intentionally exit 1 with `REFUSE_REC` (s6-probe.log:18-33).
The guard uses macOS libproc. These commands cover the checked-in
fixtures, not the custom probe inputs or the cost measurements in section
6.

The base span: `langc check` refuses a program with a `Nat` or another kit
item. The line is REFUSE_KIT `NAME: Nat is a kit item outside the base
span (PLAN section 4); only the kit mode langc --kit admits it`
(s6-probe.log:48, :52, :157; `langc explain REFUSE_KIT`,
s6-probe.log:55-56). The gate runs the kit-type programs with `--kit` when
`kit.txt` lists them (`test/gate.sh:61`, `:83`), and so do the kit steps
of s6-probe.sh. `test/check/kit.txt` lists `axiom.lang`, `later.lang`,
`rec.lang` and `self.lang`, and `examples/kit.txt` lists `circle.lang`,
`equality.lang`, `lists.lang`, `paths.lang`, `quot.lang`, `sigma.lang` and
`trunc.lang` (s6-probe.log:34-45). `examples/dao.lang` checks `ok` in the
base span in 1.465 s at 418.1 MB (s6-probe.log:18-21), and so does a chain
of `Size` definitions (s6-probe.log:146-149, :212-215). Against the
cairn-lang probe: SAME. The cairn-lang probe ran `test/check/rec.lang` and
`test/check/axiom.lang` in the base span; here `kit.txt` lists them, so
their steps run with `--kit` and give the same lines.

## Questions

Each host must answer these questions. Each answer is one numbered section
below. An answer sets the status of a former in `formers/tcc-wasm.md`.

| Question | Section | Formers |
|---|---|---|
| Which commands check a file, print a normal form, build and run? | 1 | all |
| Does the host take several files, or must the driver join them? | 2 | all |
| Which recursion does the host accept, and how does it refuse the rest? | 3 | F6, F7 |
| Which `Nat` primitives exist? Does `Nat` have an eliminator? | 4 | F6, F7 |
| How does a result leave the host? | 5 | target |
| What do check and build cost (time and resident memory) at N = 100 and N = 1000? | 6 | all |
| Can a family take a parameter? Can a constructor of such a family appear in a term? | 7 | F4, F12, F15 |
| Can a program project a Sigma? Does the kernel accept Sigma eta? | 8 | F11 |
| How does a program use equality: transport, cong, an index type? | 9 | F12, F13 |
| How does the host report an axiom? | 10 | R2 |

## 1. Commands

| Job | Command | Result |
| --- | --- | --- |
| Check | `build/langc [--kit] check FILE` | `ok` and exit 0 for `examples/dao.lang` (s6-probe.log:18-21), or one line `langc: CODE: NAME: TEXT` and exit 1 (s6-probe.log:151-154). `check --json` prints one JSON object (section 10) |
| Print normal form | `build/langc [--kit] eval FILE NAME [ARGS...]` | The normal form of NAME: `none` for `natSub 4 9` and `5` for `natSub 9 4` (s6-probe2.log:5-8, :17-20). Exit 0. A partial `Nat` word is refused at the check, not trapped at run time (section 4) |
| Build | `build/langc [--kit] build FILE -o OUT`, or `--js OUT` or `--wgsl OUT` in place of `-o OUT` | One file. For `examples/dao.lang`: a wasm module of 71 bytes that `wasm-validate` accepts, a JavaScript module of 1895 bytes, or a WGSL file of 3900 bytes (s6-probe.log:90-104) |
| Run | `build/langc [--kit] run FILE SCRIPT` | Each call of SCRIPT and its result: `examples/lists.lang` with `test/run/lists.script` gives the same text as `test/run/lists.out` (s6-probe.log:120-123) |

- `langc` with no command prints the usage of 10 commands and exits 2:
  `check [--json]`, `eval`, `run`, `ir`, `abi [--text]`, `build` (with
  `--runtime`), `prove PROG NAME [POLL]`, `fmt [--check]`, `explain CODE`
  and `mcp`. A last row gives `--kit: the kit mode, the trusted test scope
  of the kit gate` (s6-probe.log:60-74).
- One file for each command: `check` with two files gives USAGE `too many
  arguments` and exit 2 (s6-probe.log:75-89, section 2).
- One output for each build: `-o` with `--js` gives USAGE `build takes one
  of -o OUT, --js OUT and --wgsl OUT` and exit 2 (s6-probe.log:105-119).
- `abi examples/dao.lang --text` exits 0 in 1.197 s at 421.5 MB and prints
  no row (s6-probe.log:124-127, s7-probe3.log:1-3): the interface of
  `examples/dao.lang` has no entry, and `abi examples/dao.lang` prints
  `{"entries":[]}` (s7-probe3.log:4-7). `explain CODE` prints the text of a
  code (s6-probe.log:55-56, :304-305; s6-probe2.log:33-34).
  `fmt examples/sigma.lang --check` prints nothing and exits 0
  (s6-probe.log:128-130).
- `make build/wasmtool` builds the host tool `build/wasmtool`. With no
  argument it prints `wasmtool: usage: wasmtool MODULE.wasm ABI.txt
  [BOUNDS.json] (calls on stdin)` and exits 2 (s6-probe.log:131-135).
- `PIN` gives the tool versions of the last green host gate (tcc
  0.9.28rc, node v23.10.0, wasm-validate 1.0.39), and the probe tools are
  the same (s6-probe.log:8-10, :136-139). `test/gate.sh` and the Makefile
  do not read `PIN` or the probe (s6-probe.log:140).
- Not probed: `ir`, `prove`, `mcp`, `build --runtime`, and a run of a built
  module in wasmtime or node.

Against the cairn-lang probe: CHANGED. The commands are the same. The
build sizes are new (cairn-lang: 105, 1863 and 3903 bytes), the usage has
the `--kit` row, the interface of `examples/dao.lang` is empty, and the
normal form of `natSub 4 9` is `none` (cairn-lang: `0`).

## 2. Several files

No. A program is one file, with no import form. A file that starts with
`import domain` gives PARSE_EXPECT `expected 'def', 'axiom', 'family',
'cofamily', 'state', 'event', 'sealed' or 'law', found a name` and exit 1
(s6-probe.log:142-145). `langc check` with two files gives USAGE `too many
arguments` and exit 2 (s6-probe.log:75-89). A program uses the domain names
with no import: a chain of `Size` definitions (`def d1 : Size := szS d0`,
s6-probe.sh:60) checks `ok` (s6-probe.log:146-149). Thus a driver must join
the parts of a program into one file. The cost rows do this: the probe
joins the `Size` chain and `examples/dao.lang` into one file, and the build
of that file exits 0 (s6-probe.log:204-206, :216-218; section 6). Against
the cairn-lang probe: SAME.

## 3. Recursion and totality

No recursive definition checks. `def rec` (`test/check/rec.lang`) gives
REFUSE_REC `loop: def rec is refused (rule R3); use fold or unfold` and
exit 1 (s6-probe.log:151-154). With `--kit`, a call of the definition
itself (`test/check/self.lang`) or of a later name
(`test/check/later.lang`) gives REFUSE_REC and exit 1: `spin: spin is this
definition or a later one; a definition can use only earlier ones (rule
R3)` (s6-probe.log:26-29), and the same line for `late` in `early`
(s6-probe.log:30-33). In the base span these two files stop first at
REFUSE_KIT (s6-probe.log:47-54; the base-span paragraph above). Recursion
is `fold` and `unfold`, as the REFUSE_REC line says. F6 (algebra fold) is
DONE over Nat, List and the domain families, and F7 (algebra unfold) is
DONE into List with a Nat step limit (`formers/tcc-wasm.md:22-23`). The
probe ran no `fold` or `unfold` of its own. Against the cairn-lang probe:
SAME.

## 4. Nat

The primitives are `natAdd`, `natSub`, `natDiv` and `natMod`, with the
comparisons `natEq` and `natLe` (`src/front/check.c:208-211`, :224-225),
and `natIsSet` (:260). `natMul` gives NAME_UNKNOWN and exit 1
(s6-probe.log:184-187). `natRec` gives NAME_UNKNOWN too
(s6-probe.log:188-191): `Nat` has no eliminator primitive, and the
eliminator is the algebra `fold` (F6, section 3). The base span refuses
`Nat`: `test/check/kit-type-nat.lang` gives REFUSE_KIT and exit 1
(s6-probe.log:156-159). Thus the steps below run with `--kit`.

`natAdd` and `natSub` give an `Option Nat`. `natSub 4 9` is `none` and
`natSub 9 4` is `5` (s6-probe2.log:5-8, :17-20). The largest value is
18446744073709551615, that is 2^64 - 1 (s6-probe2.log:9-12). The sum of
that value and 1 is `none`, with no trap (s6-probe2.log:13-16). A `natSub`
used as a `Nat` gives REFUSE_PARTIAL `bad: natSub gives an Option, not a
value of type Nat: take it apart with option or bind` and exit 1
(s6-probe2.log:29-32). The divisor of `natDiv` and `natMod` is a
`NonZero Nat`: a division by 0 (`divz`) and a modulo by 0 (`modz`) give
REFUSE_PARTIAL `the literal 0 is not a value of NonZero Nat: use nonZero,
which gives an Option` and exit 1 at the check, not a trap at run time
(s6-probe2.log:21-28). `langc explain REFUSE_PARTIAL` prints the text of
the code (s6-probe2.log:33-34). In s6-probe.log one file holds all five
probes, and the check of that file stops at `divz`, so each eval step there
gives that line (s6-probe.log:160-183). A literal above 2^64 - 1 gives
LEX_NAT_RANGE (s6-probe.log:192-195). A definition cannot recurse on a
`Nat` (section 3). The base span counts with the domain family `Size`
(`domain/domain.lang:57`).

Against the cairn-lang probe: CHANGED. In cairn-lang, `natSub 4 9` is 0,
and an overflow, a division by 0 and a modulo by 0 give EVAL_OVERFLOW,
print `trap` and exit 0. Here no `Nat` word traps: an overflow and a
subtraction below zero give `none`, and a 0 divisor is refused at the
check. The primitives, `natMul`, `natRec`, the largest value and
LEX_NAT_RANGE are the same.

## 5. How a result leaves the host

As printed text or as one file of a target. `eval` prints the normal form
(s6-probe2.log:5-20), and `run` prints each call of a script
(s6-probe.log:120-123). `build` writes one file: a wasm module with `-o`, a
JavaScript module with `--js`, or a WGSL file with `--wgsl`
(s6-probe.log:90-101). One build gives one target (s6-probe.log:105-119).
`wasm-validate` accepts the wasm module of `examples/dao.lang`
(s6-probe.log:102-104). `check --json` prints the diagnostics as one JSON
object (s6-probe.log:292-295), and `abi` prints the interface of a program
(s7-probe3.log:4-7). The probe did not run a built module (section 1).
Against the cairn-lang probe: CHANGED in two details only: the JSON object
has 3 more keys (section 10), and the interface of `examples/dao.lang` has
no entry (section 1). The path is the same.

## 6. Cost

Each file has N chained `Size` definitions (`def dI : Size := szS dJ`,
s6-probe.sh:60). All three rows run in the base span. Check runs `langc
check` on the chain. Build joins the chain and `examples/dao.lang` into one
file and runs `langc build FILE -o OUT`. Run is `langc eval` of the last
definition `dN`, because the probe did not run a built module (section 1).
Each cell gives the wall time and the peak resident memory, the larger of
the two `probe/guard.py` peaks (s6-probe.log:196-223).

| Step | N = 100 | N = 1000 |
| --- | --- | --- |
| Check (`langc check FILE`) | 0.027 s, 19.6 MB | 0.052 s, 24.0 MB |
| Build (the chain joined to `examples/dao.lang`, `langc build FILE -o OUT`) | 1.088 s, 418.6 MB | 1.132 s, 423.5 MB |
| Run (`langc eval FILE dN`) | 0.027 s, 19.7 MB | 0.053 s, 26.1 MB |

- The eval output is 602 and 6002 bytes by `wc -c` (s6-probe.log:209,
  :221). The Run row runs in `sh -c "... | wc -c"` (s6-probe.sh:121), so its
  peak includes the shell and `wc`.
- `dao100.wasm` and `dao1000.wasm` are 71 bytes, the same as the module of
  `examples/dao.lang` alone (s6-probe.log:99, :207, :219). The build does
  not lower the unused chain definitions.
- `examples/dao.lang` alone builds in 1.169 s at 417.3 MB
  (s6-probe.log:197-199). Thus almost all of the build cost is fixed. At
  N = 1000 the chain adds about 6.2 MB; the wall times (1.088 s to
  1.169 s) differ less than the noise of the loaded machine.

Against the cairn-lang probe: CHANGED numbers, SAME shape. Each number is
new (cairn-lang: build 1.17 s and 1.216 s at 412.0 MB and 415.7 MB), and
the build cost is fixed in both hosts.

## 7. Parametric families

A program cannot declare a family: `test/check/data.lang` gives REFUSE_DATA
`Coin: a program cannot declare a family (rule R1); only domain/domain.lang
can` and exit 1 (s6-probe.log:225-228), and a program with a family `Box`
gives the same line for `Box` (s6-probe.log:229-232). In
`domain/domain.lang`, `Trunc1` (:43) and `Trunc0` (:49) are families,
`Stream` (:64) is a cofamily, and `Pos`, `Word`, `ChoiceBag` and `OrbitN`
take a `Size` index, with the type `Size -> Type 0` (:1042, :1049, :1072,
:1077). The constructor `trunc1` takes its type as an explicit argument:
with the type left out it gives TYPE_ARITY `trunc1 needs 2 arguments, found
1` (s6-probe.log:233-236), and with the type it checks `ok`
(s6-probe.log:237-240). A constructor of an index family appears in a term:
`def p : Pos (szS sz0) := posFirst sz0` (s6-probe.sh:50) checks `ok`
(s6-probe.log:241-244). `examples/trunc.lang` and `examples/quot.lang`
check `ok` (s6-probe.log:245-252). `FreeMon` (`domain/domain.lang:138`) is
F4, DONE with the HOST-LIMIT a run-time tree (`formers/tcc-wasm.md:20`).
Thus F15 stays PARTIAL: only the domain file declares an indexed family
(`formers/tcc-wasm.md:31`). Probe files: the step files of
s6-probe.sh:47-50 and `examples/trunc.lang`. Against the cairn-lang probe:
SAME.

## 8. Sigma projection and eta

The projections check: the projection step (s6-probe.sh:51-53) checks `ok`
in the base span (s6-probe.log:254-257), and `examples/sigma.lang` checks
`ok` with `--kit` (s6-probe.log:22-25). A Sigma pattern does not parse: a
`fun` with a Sigma pattern (s6-probe.sh:54) gives PARSE_EXPECT `expected
':', found ')'` (s6-probe.log:258-261). The kernel accepts Sigma eta: the
eta step (s6-probe.sh:55) checks `ok` with `--kit` (s6-probe.log:262-265)
and in the base span (s6-probe.log:266-269). F11 (Sigma) is DONE
(`formers/tcc-wasm.md:27`). Against the cairn-lang probe: SAME. The
cairn-lang probe ran the eta step only with `--kit`.

## 9. Equality

A program writes equality as `Path A x y`, with `refl` and `cong` (F12 and
F13, both DONE, `formers/tcc-wasm.md:28-29`). `transport`, `J` and `trans`
are definitions in `domain/domain.lang:7`, :13 and :21. A program that uses
`transport` checks `ok` (s6-probe.log:271-274), and so does a program that
uses `trans` (s6-probe.log:275-278). The families with path constructors
are `S1` (`domain/domain.lang:38`, a higher inductive family with
`loop (i : I)`, s7-probe3.log:8-9), `Trunc1` and `Trunc0`.
`examples/paths.lang`, `examples/equality.lang` and `examples/circle.lang`
check `ok` (s6-probe.log:279-290); the circle check takes 0.118 s at
192.9 MB (s6-probe.log:289). `trunc1` takes its type as an argument
(section 7), so one family serves each index type. Against the cairn-lang
probe: SAME.

## 10. Axiom detection

No command lists the axioms of a file (the usage, s6-probe.log:60-74).
`langc check FILE` prints only `ok` for a file with no axiom
(s6-probe.log:18-21). `langc check --json FILE` prints one JSON object. For
a one-definition axiom-free probe input, it prints
`{"diagnostics":[],"progress":{"parsed":1,"typed":1,"laws_discharged":0,"laws_total":0},"bounds":[],"fails":[],"tables":[]}`
and exits 0 (s6-probe.log:292-295). For `test/check/axiom.lang`, it prints
one diagnostic REFUSE_AXIOM `magic: an axiom has no proof (rule R2)` with
the span 1:1 to 1:18 and `"fix":null`, `typed` 0, and exits 1
(s6-probe.log:296-299). A plain `check` of that file gives REFUSE_AXIOM and
exit 1 (s6-probe.log:300-303). `langc explain REFUSE_AXIOM` prints the text
of the code (s6-probe.log:304-305). Thus a program with an axiom does not
check, and R2 holds at the check. Against the cairn-lang probe: CHANGED
JSON. The object has 3 more keys, `bounds`, `fails` and `tables`, and the
diagnostic has a `fix` key. The plain check and the explain text are the
same.

## Consequences for M0

1. A program is one file. The domain names need no import (section 2).
2. No `def rec`, and no call of the definition itself or of a later one:
   recursion is `fold` and `unfold` (section 3, R3).
3. A program with a kit type (`Nat`) runs with `langc --kit`, as the gate
   does when `test/check/kit.txt` or `examples/kit.txt` lists it. The base
   span refuses it with REFUSE_KIT (the base-span paragraph, section 4).
4. A `Nat` is at most 2^64 - 1. `natAdd` and `natSub` give an `Option Nat`:
   an overflow and a subtraction below zero are `none`. The divisor of
   `natDiv` and `natMod` is a `NonZero Nat`, and `nonZero` gives an
   `Option`; a 0 divisor is refused at the check with REFUSE_PARTIAL. Thus
   no `Nat` word traps at run time, and a driver reads the normal form
   (section 4).
5. One build writes one target: `-o` (wasm), `--js` or `--wgsl` (sections
   1 and 5).
6. A program cannot declare a family, so F15 stays PARTIAL (section 7, R1).
7. A build costs about 1.1 to 1.2 s and 420 MB, and almost all of it is
   fixed. The unused definitions add no byte to the module (section 6).
8. An axiom stops the check with REFUSE_AXIOM and exit 1 (section 10, R2).
