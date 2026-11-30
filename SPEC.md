# tranche-lang specification

Status: S0 to S12 DONE (section 10). The plan is CLOSED.

`docs/PLAN.md` holds the rulings and the slices. `docs/VALIDATION.md`
holds the evidence.

## 1. Purpose

tranche-lang is a language for one job: off-chain ownership interests
(PLAN :3). A measure of units on attested identities gives each holder a
pro-rata claim on the rent and sale inflows of an asset. The holdings are
encrypted, each transfer carries a zero-knowledge (ZK) proof, and each
opening needs a threshold of the committee (multi-party computation,
MPC). A threshold polity governs the rules off chain and can amend its
own rules. No checked program has a run-time error (PLAN :9).

A program declares the values of the four parts of the domain and the
laws that relate them (section 6): Part I, the identities and the
restriction (PLAN :279); Part H, the encrypted holdings and the transfer
(:301); Part G, the polity (:327); and Part P, distribution and payment
(:355). The compiler `langc` checks the program, its types and its laws,
and then writes the target.

The host is TinyCC. All of `langc` is C99 that TinyCC builds, `langc mcp`
too (PLAN :33). The targets are Wasm MVP (the primary target), an ES
module with JSON and WGSL compute (PLAN :506). Each build writes one
target: `-o OUT` for Wasm, `--js OUT` or `--wgsl OUT`
(`probe/CAPABILITY.md:91`, :101). Native code and EVM are not targets
(PLAN :178).

Its type formers are F1 to F15 (section 3). Its core types and core
operations are those of sections 5 and 6, from `design/DESIGN.md` (the
design, PLAN :11).

The port from cairn-lang brings the host cryptographic code: `group.h` on
secp256k1, SHA-256, the Sigma proofs, ElGamal, DLEQ, threshold, bLSAG,
FROST and DKG (PLAN :494). The guest values are an ideal model (PLAN
:410): `Enc` is the identity cell monad behind a sealed eliminator,
`bind` is homomorphic evaluation (affine maps only), `decrypt` is a
law-only monad morphism, `open q c = decrypt c` is the MPC law, and
`ZKProof W` is the `squash` cell. IND-CPA and proof soundness are
VALIDATION assumptions (:414). A program has no clock (PLAN :427). It
reads order only as an `OpPos` (:430).

The tools for agents are A1 to A6 (PLAN :528 to :533):

- `langc fmt` prints the one canonical form of a program (A1).
- `langc check --json` gives the diagnostics and the progress counts.
  Each diagnostic has a `fix` field with an edit or `null` (A2).
- `skills/tranche-lang/SKILL.md` has five graded examples, G1 to G5 (A3).
- `langc mcp` is an MCP server over stdio, in C (A4).
- `AGENTS.md` and the README table say when to use the language (A5).
- `docs/TOKEN-BASELINE.md` gives the counts of G1 to G5 in tranche-lang,
  Python and Rust (A6). Each count is an estimate, ceil(bytes / 4)
  (`docs/VALIDATION.md:69`, V21).

## 2. Programs

A program is one file, with no `import`. It is a sequence of definitions:

```
def NAME : TYPE := TERM
```

A definition can use the core names, the prelude names and the
definitions before it. Thus a program has no general recursion. Recursion
comes only from `fold` and `unfold` (F6, F7). A size is a term of the
domain family `Size` (`sz0`, `szS`, `domain/domain.lang:57`).

The compiler refuses these host forms in a program (`formers/tcc-wasm.md:61`
to :63). `test/check/expect.txt` gives the fixture rows:

- A `family` declaration gives `REFUSE_DATA` (rule R1, `data.lang`,
  expect.txt:1).
- An `axiom` gives `REFUSE_AXIOM` (rule R2, `axiom.lang`, expect.txt:2).
- A use of the definition itself or of a later one gives `REFUSE_REC`
  (rule R3, `rec.lang`, `self.lang`, `later.lang`, expect.txt:3 to :5).
- A core name, a domain name, a reserved name or a name that is already
  defined gives `REFUSE_NAME` (rule R4, `core-name.lang`,
  `domain-name.lang`, `reserved.lang`, `duplicate.lang`, expect.txt:6 to
  :9).

The domain adds these refusals. The counts are the expect.txt rows of each
code:

- A kit type, kit operation or kit literal without `--kit` gives
  `REFUSE_KIT` (22 rows).
- The kit cons list `List` in a guest program gives `REFUSE_CELL`
  (`guest-list.lang`, expect.txt:173). A guest program uses `FreeMon`.
- A `cofamily` or a law declaration in a guest program gives
  `REFUSE_DATA` (`cofamily-guest.lang`, expect.txt:174; `law-guest.lang`,
  :183). With `data.lang`, the code has 3 rows.
- A state that is not the one state of the design gives `REFUSE_STATE`
  (16 rows).
- A history write that is not the append gives `REFUSE_HISTORY_WRITE` (11
  rows).
- A use of time gives `REFUSE_TIME` (6 rows).
- A bad event field gives `REFUSE_EVENT` (`event-field.lang`,
  `event-field-name.lang`, `event-max.lang`, expect.txt:51, :52, :55).
  A duplicate event or an event def gives `REFUSE_NAME` (:53, :54), and so
  do `prop-def.lang` and `sprop-def.lang` (:88, :89). `REFUSE_NAME` has 8 rows.
- A map key or map value that is not admitted gives `REFUSE_MAP`
  (`map-key.lang`, `map-value.lang`, expect.txt:46, :47).
- A term that leaks a secret gives `REFUSE_LAW` (9 rows).
- A signature that the design does not give gives `REFUSE_SIG` (12 rows).
- A `natSub` result used as a `Nat`, and the literal 0 as the
  `NonZero Nat` divisor of `natDiv` or `natMod`, give `REFUSE_PARTIAL` at
  the check, not a trap at run time (`probe/CAPABILITY.md:170` to :177).
  The code has 6 rows (expect.txt:199 to :204: `partial-name-kit`,
  `partial-name-guest`, `partial-option-kit`, `partial-option-arg-kit`,
  `partial-zero-kit`, `partial-zero-word-kit`).

`test/check/expect.txt` has 208 rows. 103 of them are REFUSE rows with 14
codes.

The lowering adds 5 codes with no expect.txt row. `REFUSE_RUNTIME_TREE`
and `REFUSE_RUNTIME_CLOSURE` are HOST-LIMIT reasons (section 3,
`formers/tcc-wasm.md:42`, :48). `REFUSE_UNBOUNDED` refuses a walk over a
run-time `List` or `FreeMon` and a fold or `unfold` with a run-time trip
count or limit (`formers/tcc-wasm.md:33` to :37). Its build row is
`test/gate.sh:289` (`test/ir/unbounded.lang`), and its `check --json` rows
are in `test/json/` (`REFUSE_UNBOUNDED.json`, `.rows.json`,
`.open.json`). `REFUSE_LOWER` and `REFUSE_TARGET_SECRET` complete the
list. The compiler writes the target; a program cannot.

## 3. Type formers

The type formers are F1 to F15. `formers/tcc-wasm.md` gives the status of
each former on the primary target, Wasm MVP (rows :17 to :31), with the
`src/front/check.c` and `src/front/lower.c` lines. Rule R1 admits only cell
monads (CM) and their duals (CC) as type constructors (`docs/PLAN.md`
section 3, :222). F1, F2, F3, F11, F12 and F13 are DONE with no deviation
(`formers/tcc-wasm.md:17`, :18, :19, :27, :28, :29). The table gives
each other former.

| ID | Status on tcc-wasm | Effect on this language | Open item |
|---|---|---|---|
| F4 | DONE as `FreeMon`. HOST-LIMIT: a tree at run time (`formers/tcc-wasm.md:20`, :39 to :44) | `FreeMon` (`domain/domain.lang:138`) is the list of the language. A run-time fold over a linear spine lowers (one side of each `fmMul` is a static leaf). A run-time fold over a tree gives `REFUSE_RUNTIME_TREE`. A fold over a closed tree works (`formers/tcc-wasm.md:43`). | None |
| F5 | DONE over `Option`, `Sum E` and `List` (`formers/tcc-wasm.md:21`) | A guest uses `FreeMon`, not `List`: a cons-list name gives `REFUSE_CELL`. A walk over a run-time `List` gives `REFUSE_UNBOUNDED` (:33). The domain gives `fmMap` and `fmBind` on `FreeMon` (section 4). | None |
| F6 | DONE over `Nat`, `List` and the domain families. HOST-LIMIT: a tree at run time (`formers/tcc-wasm.md:22`) | A run-time fold over a tree gives `REFUSE_RUNTIME_TREE`. A fold with a run-time trip count gives `REFUSE_UNBOUNDED`; `upTo K f z x` with a `Nat` literal K is the bounded fold (:35). | None |
| F7 | DONE into `List`, with a `Nat` step limit (`formers/tcc-wasm.md:23`) | A run-time limit gives `REFUSE_UNBOUNDED`, and a literal limit lowers (:37). The guest corecursion is the cocell comonad `Stream` (`domain/domain.lang:64`). | None |
| F8 | DONE over `Option` and `List` (`formers/tcc-wasm.md:24`) | A guest uses `filter` on `Option`. List `filter` over a run-time list gives `REFUSE_UNBOUNDED` (:34). | None |
| F9 | DONE. HOST-LIMIT: a function value at run time (`formers/tcc-wasm.md:25`, :46 to :48) | A lambda stays only as the direct function argument of an eliminator. A function value that must exist at run time gives `REFUSE_RUNTIME_CLOSURE`. | None |
| F10 | DONE over `Type 0` and over `Nat` (`formers/tcc-wasm.md:26`) | A dependent function takes a type in `Type 0` or a `Nat`. | None |
| F14 | DONE for `Type 0` and `Type 1`, without cumulativity (`formers/tcc-wasm.md:30`) | A term of `Type 0` is not also a term of `Type 1`. | None |
| F15 | PARTIAL: only the domain file declares an indexed family (`formers/tcc-wasm.md:31`, :51 to :59) | The indexed families are `Pos` (`domain/domain.lang:1042`), `Word` (:1049), `ChoiceBag` (:1072) and `OrbitN` (:1077). A `family` in a program gives `REFUSE_DATA`. The index erases on Wasm (`formers/tcc-wasm.md:59`). | None |

## 4. Structures

- **Monad**: `pure`, `map` and `bind` on `Option`, `Sum E` and `List` (F5,
  `formers/tcc-wasm.md:21`). A guest uses `FreeMon`, not `List`: a
  cons-list name gives `REFUSE_CELL` (the gate row `guest-list`). The
  domain gives `fmBind` and `fmMap` on `FreeMon`
  (`domain/domain.lang:157`, :160) and the fold `fmFold` (:154). The
  domain also gives `encBind`, `encMap` and `encOp2` on `Enc` (:261,
  :264, :267; `sealed family Enc`, :259), and `exBind` on `Except`
  (:682; `family Except`, :114).
- **Algebra**: `fold` on `Nat`, `List` and each domain family (F6,
  `formers/tcc-wasm.md:22`), and `fmFold` on `FreeMon`. `unfold` runs into
  `List` with a `Nat` step limit (F7, :23), but a guest cannot name
  `List`. The guest corecursion is the cocell comonad `Stream`
  (`cofamily Stream`, `domain/domain.lang:64`, with `sExtend` at :68 and
  `sDuplicate` at :71): its `extend` is the corecursor (rule R1).
- **Filterable**: `filter` on `Option` and `List` (F8,
  `formers/tcc-wasm.md:24`). A guest uses the `Option` form.

The host gives the carriers `Nat`, `Option`, `Sum E` and `List`, and a
guest cannot name `List`. The carriers that the host does not give are the
32 families of `domain/domain.lang` (2 of them sealed) and 1 cofamily:
`S1` (:38), `Trunc1` (:43), `Trunc0` (:49), `Size` (:57), `Parity` (:85),
`Empty` (:92), `Fail` (:97), `Except` (:114), `Bag` (:126), `FreeMon`
(:138), `Inclusion` (:238), `Enc` (sealed, :259), `Quorum` (:277),
`Transcript` (sealed, :291), `Juris` (:346), `Status` (:348), `Units`
(:365), `Kind` (:442), `W` (:444), `Fate` (:461), `Ct` (:547),
`HolderKey` (:563), `Nonce` (:565), `Inflow` (:615), `Instruction`
(:803), `PayAuth` (:848), `Auth` (:905), `Pos` (:1042), `Word` (:1049),
`ChoiceBag` (:1072), `OrbitN` (:1077) and `Charter` (:1089), and the
cofamily `Stream` (:64). A program cannot add a family (`REFUSE_DATA`,
F15).

## 5. Core types

PLAN section 4 gives each name a kind: slot, defined or primitive (PLAN
:262 to :268). The table gives the types of Parts I, H, G and P.

| Type | Meaning (PLAN section) | Definition |
|---|---|---|
| `Claims` | Jurisdiction and investor status, 2 closed sums. The claims are private: the ledger holds only their commitment (4.1, PLAN :283) | `Prod Juris Status` (`domain/domain.lang:350`), with `family Juris` (:346) and `family Status` (:348) |
| ClaimCom | A Pedersen commitment to the claims on secp256k1. The holder keeps the opening secret (4.1, PLAN :284) | A `CPoint` (`domain/domain.lang:387`), the second part of `Identity`. The domain has no `ClaimCom` def |
| `Identity` | A key, the claim commitment, a copy of the issuer ring and a ring signature on the key and the commitment (4.1, PLAN :285) | `Prod CPoint (Prod CPoint (Prod (List CPoint) (List U256)))` (`domain/domain.lang:509`) |
| `Rows` | The table of the slot R: the admitted claim pairs, each with a cap. The Covenant holds it (4.1, PLAN :287) | `FreeMon (Prod (Prod Claims Claims) Units)` (`domain/domain.lang:367`) |
| `Units` | A `Nat` below `2^B`, B = 32 (4.2, PLAN :305) | `family Units` (`domain/domain.lang:365`) |
| `Ct` | An exponential ElGamal ciphertext on secp256k1 (4.2, PLAN :306) | `family Ct` (`domain/domain.lang:547`) |
| `Nonce` | The randomness of `ctEnc` (4.2, PLAN :306) | `family Nonce` (`domain/domain.lang:565`) |
| `Holding` | An identity and 3 ciphertexts: `own` and `pub` hold the units, `bal` holds the claim balance (4.2, PLAN :307) | `Prod Identity (Prod Ct (Prod Ct Ct))` (`domain/domain.lang:579`) |
| `Measure` | The holdings, with the public `supply` and `distributed` (4.2, PLAN :308) | `Prod (FreeMon Holding) (Prod Units U256)` (`domain/domain.lang:592`) |
| `Issue` | An issue entry that the polity authorizes; only it changes `supply` (4.2, PLAN :308) | `Prod Identity (Prod Units (Prod (Prod Ct Ct) (List U256)))` (`domain/domain.lang:874`) |
| `HolderKey` | The secret key of a holder, a secret mark (4.2, PLAN :309) | `family HolderKey` (`domain/domain.lang:563`) |
| `TransferProof` | One `ZKProof` that is a Sigma composition of 5 proofs (4.2, PLAN :310) | `Prod (List U256) (Prod (List U256) (Prod (List U256) (List U256)))` (`domain/domain.lang:709`) |
| `Transfer` | The 2 identities, the 3 ciphertexts of q, the proof and the signature (4.2, PLAN :311) | `Prod Identity (Prod Identity (Prod (Prod Ct (Prod Ct Ct)) (Prod TransferProof (Prod U256 U256))))` (`domain/domain.lang:717`) |
| Member | 1 public key. Members vote; holders do not vote by their units (4.3, PLAN :331) | `Point` (`domain/domain.lang:307`). The domain has no `Member` def |
| `Covenant` | The cairn-lang `Polity` with the issuers, `keyOpenC`, the rows, the policy and the payment part (4.3, PLAN :332) | `Prod Polity (Prod (FreeMon CPoint) (Prod CPoint (Prod Rows (Prod (Option D) PayCfg))))` (`domain/domain.lang:413`), with `Polity` (:322) |
| `D` | An index into the program table of `W` (4.3, PLAN :333) | `Nat` (`domain/domain.lang:395`) |
| Tally | The opened sum of the yes votes: the count, not who voted what (4.3, PLAN :334) | `Units`. The domain has no `Tally` def |
| `CDecided` | A decided amendment: the fold of these is `Gov` (4.3, PLAN :335) | `Prod Covenant Count` (`domain/domain.lang:478`) |
| `AmendBallot` | The cairn-lang ballot on a whole new Covenant, with its ring (4.3, PLAN :336) | `Prod SealedBallot (Prod (List CPoint) (List U256))` (`domain/domain.lang:999`), with `SealedBallot` (:955) |
| `Fate` | `impossible` or `debreu D` (4.3, PLAN :337) | `family Fate` (`domain/domain.lang:461`) |
| `IsSelfConstituting` | The witness of a self-constituting polity: an aggregation and a path (4.3, PLAN :338) | `Covenant -> Covenant -> Type 0` (`domain/domain.lang:506`), with `AggOf` (:503) |
| `Kind` | `rent` or `sale` (4.4, PLAN :366) | `family Kind` (`domain/domain.lang:442`) |
| `W` | The slot that selects the distributable inflow (4.4, PLAN :367) | `family W` (`domain/domain.lang:444`) |
| `Inflow` | A kind and an amount, a ledger entry that the polity authorizes (4.4, PLAN :368) | `family Inflow` (`domain/domain.lang:615`) |
| `Withdraw` | An identity, the amount, the proof, the signature as 2 words and the position (4.4, PLAN :371) | `Prod Identity (Prod U256 (Prod WithdrawProof (Prod U256 (Prod U256 OpPos))))` (`domain/domain.lang:785`), with `WithdrawProof` (:783) |
| `Instruction` | The payee, the asset, the amount and the position: the output of `withdrawOut` (4.4, PLAN :373) | `family Instruction` (`domain/domain.lang:803`) |
| `PayAuth`, `PayLog` | The payment authorization and the payment log (4.4, PLAN :374) | `family PayAuth` (`domain/domain.lang:848`), `PayLog` = `FreeMon Instruction` (:850) |

`Share` with `open`, and `Deal` with `Reshare`, are primitive (PLAN :339,
:340): the host C of cairn-lang implements them, and the domain has no
type for them.

The kit base data (O1) are `Scalar`, `Point`, `Digest` and `U256`, and
`Nat` stays in the kernel. The kit has no `Addr`, `msg.sender`, token,
block or clock (PLAN :270 to :273). The domain defines `Digest` and
`Point` as `U256` (`domain/domain.lang:188`, :307) and `CPoint` as
`Prod U256 U256` (:387).

`natAdd` and `natSub` give an `Option Nat`: an overflow and a subtraction
below zero give `none`, with no trap (`probe/CAPABILITY.md:167` to :170).

## 6. Core operations

The operations are defs of `domain/domain.lang` or kit words of
`src/front/check.c`, and PLAN section 4 gives their meaning. A kit word
has a fixed number of arguments. The table gives each result type.

| Operation | Type | Meaning (PLAN section) |
|---|---|---|
| `attested` | `Covenant -> Identity -> Except Identity` (`domain/domain.lang:531`) | `exEta` of the identity when the ring signature verifies and each key of `ring` is in `issuers`, else a `Fail` (4.1, PLAN :286) |
| `rTable` | Kit word, 1 argument, gives a `List` (`src/front/check.c:252`) | The compiler makes the table of `R` over the closed sums `Juris` and `Status` (4.1, PLAN :287) |
| `rowsOf` | `List (Prod (Prod Claims Claims) Units) -> Rows` (`domain/domain.lang:369`) | The `Rows` of the list that `rTable R` gives (4.1, PLAN :287) |
| `toUnits` | `Nat -> Except Units` (`domain/domain.lang:544`) | The checked constructor: `outOfRange` at `2^32` and above (4.2, PLAN :305) |
| `ctEnc` | `CPoint -> Nat -> Nonce -> Option Ct` (`domain/domain.lang:567`) | Exponential ElGamal encryption: `c1 = r G`, `c2 = m G + r K` (4.2, PLAN :306) |
| `ctAdd`, `ctSub` | `Ct -> Ct -> Option Ct` (`domain/domain.lang:551`, :560) | The homomorphic sum and difference of 2 ciphertexts (4.2, PLAN :306) |
| `ctScale` | `Ct -> U256 -> Option Ct` (`domain/domain.lang:554`) | The homomorphic product of a ciphertext and a public word (4.2, PLAN :306) |
| `decryptIn` | `HolderKey -> Ct -> Except Units` (`domain/domain.lang:570`) | `c2 - sk c1`, then `elgLog`; a none gives `outOfRange` (L17). The holder runs it on `own` (4.2, PLAN :309) |
| `issue` | `Covenant -> FreeMon CDecided -> Auth -> Measure -> Issue -> Except Measure` (`domain/domain.lang:944`) | Add an issue entry that the polity authorizes. Only it changes `supply` (4.2, PLAN :308) |
| `jrSend`, `jrSelect`, `jrOpen` | Kit words, 5 arguments each, give an `Option` (`src/front/check.c:243` to :245) | The 3 rounds of the joint R row proof (4.2, PLAN :310) |
| `transferVerify` | Kit word, 3 arguments, gives an `Option` (`src/front/check.c:247`); `transferProve` has 4 (:246) | Check the `TransferProof` (4.2, PLAN :310). The Wasm and JS builds lower it; the WGSL build refuses with `REFUSE_LOWER` (HOST-LIMIT, PLAN :126) |
| `transfer` | `Covenant -> Measure -> Transfer -> Except Measure` (`domain/domain.lang:765`) | interest-lang tau(h, k, q): defined only when R(h, k, q) and q <= mu(h); then it moves the ciphertexts of `q` from `h` to `k` (4.2, PLAN :312) |
| `makeCovenant` | `Polity -> FreeMon CPoint -> CPoint -> Rows -> Option D -> PayCfg -> Covenant` (`domain/domain.lang:416`) | The constructor of a Covenant (4.3, PLAN :332) |
| `covRows`, `covPolicy` | `Covenant -> Rows` and `Covenant -> Option D` (`domain/domain.lang:425`, :427) | The rows and the policy of a Covenant (4.3, PLAN :332) |
| `policyOf` | `D -> W` (`domain/domain.lang:455`) | 0 gives `wAll`, 1 gives `wRent` (a sale gives `0u`), and each other index gives `wZero` (4.3, PLAN :333) |
| `policyKnown` | `D -> Flag` (`domain/domain.lang:457`) | Yes when the index is at most 1 (4.3, PLAN :333) |
| `decideC` | `Covenant -> CDecided -> Flag` (`domain/domain.lang:480`) | Read `tAmend` of the Covenant in force (4.3, PLAN :335) |
| `amendC`, `Gov` | `Covenant -> FreeMon CDecided -> Covenant` (`domain/domain.lang:486`, :488) | `Gov` = `amendC`: the fold of the decided amendments in ledger order over the whole Covenant (4.3, PLAN :335) |
| `GovPi` | `Covenant -> Option (Prod Rows W)` (`domain/domain.lang:493`) | `none` when the policy is `none`, else the rows and `policyOf` of the policy (4.3, PLAN :335) |
| `fateOf` | `Covenant -> Fate` (`domain/domain.lang:463`) | Read the `policy` in force: `none` gives `impossible`, `some d` gives `debreu d` (4.3, PLAN :337) |
| `AggOf` | `Fate -> Type 0` (`domain/domain.lang:503`) | The aggregation type of a fate, for `IsSelfConstituting` (L13) (4.3, PLAN :338) |
| `wApply` | `W -> Kind -> U256 -> U256` (`domain/domain.lang:446`) | The clamp: a value above the amount gives the amount (4.4, PLAN :367) |
| `claim` | `U256 -> Measure -> Option U256` (`domain/domain.lang:630`) | `u = mulDiv A (2^P) supply` when `supply > 0`, else 0 (4.4, PLAN :369) |
| `distribute` | `Fate -> Measure -> Inflow -> Except (Prod Measure U256)` (`domain/domain.lang:658`) | Credit 1 inflow. Under `impossible` it credits nothing, and the inflow stays in the treasury (4.4, PLAN :370) |
| `treasury` | `Fate -> Measure -> List Inflow -> Except (Prod Measure U256)` (`domain/domain.lang:693`) | A fold of `distribute` over the inflows (4.4, PLAN :375) |
| `makeWithdraw` | `Identity -> U256 -> WithdrawProof -> U256 -> U256 -> OpPos -> Withdraw` (`domain/domain.lang:788`) | The constructor of a withdrawal (4.4, PLAN :371) |
| `wdDigest` | `CPoint -> Ct -> U256 -> OpPos -> Digest -> U256` (`domain/domain.lang:805`) | The hash chain of `tagWithdraw`, the key, the ciphertext, the amount, the position and a digest (4.4, PLAN :371) |
| `withdrawOut` | `Covenant -> Measure -> Withdraw -> Except (Prod Measure Instruction)` (`domain/domain.lang:835`) | First check the integer bound `w < 2^(Bbal - P)` (`outOfRange`), then take `w * 2^P` from `bal h` and give 1 `Instruction` (L18) (4.4, PLAN :372) |
| `ixDigest`, `ixHead` | `Instruction -> Digest` and `PayLog -> Digest` (`domain/domain.lang:852`, :857) | The digest of 1 instruction and the head of the payment log (4.4, PLAN :374) |
| `payOk`, `paySnoc` | `Covenant -> PayAuth -> Instruction -> PayLog -> Flag` and the same with `Option PayLog` (`domain/domain.lang:859`, :862) | Check a payment authorization, and add 1 instruction to the log when it holds. This is the accrue-lang S7 form, ported (4.4, PLAN :374) |

Some parts are host C, not guest code. `Share` and `open` are partial
decryption with a DLEQ proof, and `tOpen` valid shares combined by
Lagrange (cairn-lang `src/front/threshold.c`). `open` gives `noQuorum`
below `tOpen` valid shares (N6) (PLAN :339). `Deal` and `Reshare` are the
cairn-lang `src/front/dkg.c`: a Pedersen DKG with Feldman commitments, and
a reshare when `members` or a threshold changes (PLAN :340).

Conservation holds by the group law: the same ciphertext of `q` leaves
`pub h` and enters `pub k`, so the sum of the `pub` ciphertexts does not
change (L2, PLAN :314 to :316). A transfer enters the ledger only with a
FROST threshold Schnorr signature of the append committee under
`keyAppend` on `(head r, e)`, and the ledger refuses a second entry with
the same digest (`replay`) (PLAN :318 to :321). ERC-1644 forced recovery
is not a holder transfer: only `Gov` can authorize it, and it waits for a
slice (O7) (PLAN :323 to :325).

The sum law with fixed point (PLAN :377 to :390): each unit gets
`u = floor(A * 2^P / supply)`, and `Sum_h mu(h) * u + res A = A * 2^P`.
When `supply > 0`, `0 <= res A < supply`; when `supply = 0`, `u = 0` and
the whole inflow stays in the treasury. `u` and `supply` are public, so
the ledger computes `res A` in public, and `res A` goes to the treasury
(L6).

The `Enc` readings of cairn-lang hold (PLAN :410 to :417): `Enc` is the
identity cell monad behind a sealed eliminator, `bind` is homomorphic
evaluation (affine maps only, for exponential ElGamal), `decrypt` is a
law-only monad morphism `Enc -> Id`, `open q c = decrypt c` is the MPC
law, and `ZKProof W` is the `squash` cell. tranche-lang adds N7: the
`decrypt` of the law is `decryptIn` in the range, and the law holds for
each plaintext below `2^B` (L17).

Laws (PLAN section 6, :460 to :478): L1 zero, L2 conservation, L3 chains,
L4 disjoint, L5 R gate, L6 sum with residual, L7 claims travel, L8 amend,
L9 tally, L10 MPC, L11 orbit, L12 legitimacy, L13 self-constituting, L14
amend fold, L15 one ballot, L16 fates, L17 range and L18 withdraw. V1 to
V6 are the PLAN section 5 assumptions, including SHA-256 collision
resistance and ElGamal IND-CPA under DDH (PLAN :478).

Bounds: each run-time list has a capacity that the program fixes (N3,
PLAN :196; `maxHolders` = 1024, PLAN :308). `decryptIn` is total only in
the static range B = 32 (N7, PLAN :200, :305). The checker gives each
entry point a static bound on its operations, its stack depth and its
memory (N8, PLAN :201). The fixed point uses P = 32 and Bbal = 160 (PLAN
:613 to :614); the checker requires `B <= P < Bbal` and
`2^(Bbal + 1) < n`, where `n` is the group order (PLAN :618 to :619).

## 7. Target and instance encoding

`src/front/lower.c` lowers a program to the IR (`src/ir.h`), and 3 writers
read the IR: `src/wasm.c`, `src/js.c` and `src/wgsl.c` (PLAN :512 to :514).
`langc build` lowers a def when its value is first-order at run time
(`formers/tcc-wasm.md:9`). One build writes one file of one target: a wasm
module with `-o`, a JavaScript module with `--js` or a WGSL file with
`--wgsl` (`probe/CAPABILITY.md:196`, :198). `wasm-validate` accepts the
wasm module of `examples/dao.lang` (:199). `langc abi` prints the interface
of a program (:201), and the interface of `examples/dao.lang` has no entry
(:204). Wasm is the primary target: the gate runs it first, and the
differential tests compare it with `langc eval` (PLAN :31).

The writers (PLAN section 7.2):

- Wasm MVP: `src/wasm.c`, from cairn-lang `src/wasm.c` and
  `src/front/lower.c` (S8). The prelude computes on i64 limbs, with point
  add and multiply and SHA-256, plus the N7 table. Each party runs it:
  holders, issuers, members, and the open, append and pay committees
  (PLAN :512). The module fixes memory at the largest entry heap bound
  plus the static prefix, rounded to 64 KiB pages with a minimum of one.
  The allocator cannot grow memory. A bound above the Wasm32 limit refuses
  with `REFUSE_LOWER` and names N4 (Q-S8-6, PLAN :110).
  `src/front/lower.c:4495` gives `REFUSE_LOWER` for a heap that does not
  lower (N4).
- ES module and JSON: `src/js.c`, from cairn-lang `src/js.c` (S9). The
  prelude uses BigInt. ES is for the public checks of the ledger and of the
  proofs. JS is not constant time, so a program that touches a secret key,
  a key share or a nonce is refused with `REFUSE_TARGET_SECRET` (PLAN :513).
- WGSL compute: `src/wgsl.c`, from cairn-lang `src/wgsl.c` (S10), on u32
  limbs. WGSL is for batch work such as ballot proof checks and credits
  across many holders (PLAN :514). The heap slice of
  one invocation, `HEAP_WORDS`, comes from the largest `check --json`
  memory bound of the entries of the module (Q-S8-23, PLAN :120).

`attestVerify`, `issueVerify`, `transferVerify` and `withdrawVerify`
lower to Wasm and JS. WGSL supports `attestVerify` and `issueVerify`
(Q-S8-1, PLAN :105). WGSL builds of `withdrawVerify` and `transferVerify`
give `REFUSE_LOWER` (HOST-LIMIT, Q-S8-27, Q-S8-29, PLAN :124, :126;
`src/front/lower.c:4354`, :4349). A build that reaches a secret operation
gives `REFUSE_TARGET_SECRET` (PLAN O4, :592).
`src/front/lower.c:966` gives `REFUSE_TARGET_SECRET`, and
`src/front/codes.c:28` gives its text.

The kit HOST-LIMITs (N2, PLAN :195): no recursion at run time, no run-time
closure and no run-time tree fold, so the stack depth has a static bound. A
function value that must exist at run time gives `REFUSE_RUNTIME_CLOSURE`
(`src/front/lower.c:867`), and a fold over a tree that exists only at run
time gives `REFUSE_RUNTIME_TREE` (:945, :1737). These refusals are
HOST-LIMIT reasons, not defects (`formers/tcc-wasm.md:48`). A construct
that does not lower gives `REFUSE_LOWER` (`src/front/lower.c:76`, :951).
`src/front/codes.c:25` to :27 give the texts of the 3 codes.

| Value | Encoding | Source |
|---|---|---|
| `Scalar` (the field of the group order), `Point` (the group), `Digest` (32 bytes), `U256` (asset amounts) | The kit base data (O1). The prelude computes on i64 limbs (Wasm), BigInt (ES) or u32 limbs (WGSL) | PLAN :270, :271, :512 to :514 |
| `Nat` | Stays internal to the kernel (not kit base data) | PLAN :271 |
| The result of a partial operation | `Option`; a `none` result does not trap | `formers/tcc-wasm.md:12` |
| Flag words | The IR keeps them as backend backstops | `formers/tcc-wasm.md:13` |
| Types and universes | Erase on Wasm | `formers/tcc-wasm.md:10` |
| Proof contents | Erase. `ZKProof` is a def, not a family: `ZKProof W` is `Trunc1 W` | `formers/tcc-wasm.md:10`; `domain/domain.lang:289` |
| The index of an indexed family | Erases on Wasm | `formers/tcc-wasm.md:59` |
| A function value or a tree at run time | No encoding: `REFUSE_RUNTIME_CLOSURE` or `REFUSE_RUNTIME_TREE` (HOST-LIMIT) | `formers/tcc-wasm.md:48` |

Differential tests: each target runs the same vectors as `langc eval`
(PLAN :516). The Wasm runner is wasmtime, through the C API that
`test/wasmtool.c` links (`docs/VALIDATION.md:54` V6). `test/wgsltool.c`
reads `HEAP_WORDS` from the module (PLAN :120). For N8, the gate builds
instrumented JS with `--js-count` and checks each counted run against its
`check --json` ops bound (Q-S8-32 and Q-S8-33, PLAN :129 to :130).
`test/gate.sh` carries 5 `withdrawVerify` vector rows of
`test/ir/withdraw-verify.lang` on Wasm and JS, one for each outcome class
(Q-S8-28, PLAN :125). S8 added the N4 tool `test/notraptool.c` (PLAN :577).

## 8. Host and target

The host is TinyCC: `tcc -v` gives 0.9.28rc 2026-09-04 (mob@0fb54300,
AArch64 Darwin). The repo has a `PIN` file (7 lines). It records the
`tcc` version and path, `node` v23.10.0, and `wasm-validate` and
`wasm-objdump` 1.0.39, from `/opt/homebrew/bin`. It also records the kit
host check `make -C hosts/tcc-wasm check` GREEN on 2026-10-08. No gate
reads `PIN`.

The targets are Wasm MVP (primary), an ES module with JSON, and WGSL
compute (section 7). `probe/CAPABILITY.md` (S12) holds the host probe. It
ran `build/langc` on 0455b1d with the S12 changes in place, built on
2026-11-26 with that `tcc`, wasm-validate 1.0.39 and node v23.10.0
(`probe/CAPABILITY.md:3` to :8). The host facts of the design come from
the former rows F1 to F15 of `formers/tcc-wasm.md` (section 3) and from
the kit HOST-LIMITs (section 7).

The C tool `test/wasmtool.c` runs each Wasm module
(`docs/VALIDATION.md:54`, V6). The differential rows compare each target
with `langc eval` on the same vectors (PLAN :516).

## 9. Open items

The open items are the O rows of `docs/PLAN.md` section 11 (:583 to
:664, O1 to O14). No row has a DONE mark. 4 rows have a Closed mark: O10
(Q-S4-2 (b), :634), O11 (Q-S4-1 (a), :642), O13 (Q-S12-4 (a), :658) and
O14 (Q-S12-5 (a), :664). O1 to O9 and O12 have no Closed mark.

- O1. The kit base data is `Scalar`, `Point`, `Digest` and `U256`. A
  slice that needs more records why here first (PLAN :585).
- O2. cairn-lang S14 (SKILL.md) is committed: 2df0354. S2 ported 60768e8
  only. S10 takes the cairn-lang S14 form from 2df0354 (PLAN :587).
- O3. The coproduct of tranches (one R per partition) waits for a slice
  after S7. S5 builds one partition (PLAN :589). No slice of section 10
  does this work.
- O4. (S4, S5; Q-S4-9 (a), Q-S5-4 (a)) The secret marks of
  `REFUSE_TARGET_SECRET`: the claim opening (S4), and the domain families
  `HolderKey` and `Nonce` (S5). Each def that lowers and reaches a secret
  op, transitive over def refs, refuses `REFUSE_TARGET_SECRET`
  (PLAN :592).
- O5. The test vectors come from the published standards: NIST CAVP for
  SHA-256, SEC 2 for secp256k1 and the FROST RFC 9591 vectors
  (PLAN :602).
- O6. (S5, S6; Q-S5-8 (a)) The issue of new units is a ledger entry that
  only `Gov` authorizes. `issue` takes the authority as an argument, and
  S6 binds it to `Gov` (PLAN :605).
- O7. ERC-1644 forced recovery is out of S5. It needs a `Gov`
  authorization path that does not pass through the voter orbit
  (PLAN :610).
- O8. (S7) The static ranges of the claim balances: `P = 32` and
  `Bbal = 160`. The checker requires `B <= P < Bbal` and
  `2^(Bbal + 1) < n`, where `n` is the group order (PLAN :612). The code
  names are `pBits` and `balBits` (Q-S7-8 (a), PLAN :100).
- O9. (S3) The kernel words that return `Option` stay. S3 decides which
  new words return `Except Fail`, and `check --json` shows the `Fail`
  value of each edge row (PLAN :624).
- O12. (S2-Q1 (a)) The domain tags of the port are the cairn-lang tags
  ("cairn", "cairn-genesis" and 5 more) as hex constants. A later slice
  changes them to "tranche" words with new vectors. S5 adds
  "tranche-joint" and the short tags of `src/front/jointr.c`,
  `src/front/transfer.c` and `src/front/trwire.c` (PLAN :643).
- O13. (S10, Q-S10-6) The fmt glob of the gate omitted
  `examples/skill/` in S10 (PLAN :653). S12 adds `examples/skill/*.lang`
  to the fmt glob (`test/gate.sh:949`).
- O14. (S10, Q-S10-7) The older files of `examples/` cite a law by a
  cairn-lang law number (PLAN :659). S12 gives each such comment site the
  section 6 number and the name (22 rows). Where section 6 has no match,
  the comment gives the cairn-lang law number and the name (10 rows).
  The sites are in `examples/`, `domain/domain.lang` and `test/check/`:
  32 comment rows.

## 10. Milestones

The slices of `docs/PLAN.md` section 10 (:565, S0 to S12) are grouped
below by content. The plan has no milestone column. S0 to S11 record
their commit hashes. S12 records the close date.

| Group | Slices | Content | Commits or close date | Status |
|---|---|---|---|---|
| Seed and port | S0 to S2 | The seed from tcc-wasm and the gate; the S1 rulings; the port of the cairn-lang diff e222eba..60768e8 | a8875da, 40a0538, 9aafbf8 (2026-11-01) | DONE |
| R0 | S3 | N1, N5 to N8 in the kernel and the eval; `Except Fail`; `REFUSE_PARTIAL`, `REFUSE_UNBOUNDED`; checked `U256`, `mulDiv` | 4157f5f (2026-11-02) | DONE |
| Domain | S4 to S7 | Part I (claims, the issuer ring, `attested`), Part H (units, ciphertexts, the joint R row proof, `transfer`), Part G (`D`, the policy, the amendment ballots, `Gov`), Part P (the claim balances, `distribute`, `withdrawOut`, Treasury); L1 to L18 | 440fbb6 (2026-11-03), 5c43978 (2026-11-05), 2b14b52 (2026-11-06), 8b745d9 (2026-11-09) | DONE |
| Targets | S8 | The new words on Wasm, ES and WGSL; N4, `test/notraptool.c`, the N8 measure; differential vectors | d3169ab (2026-11-15) | DONE |
| Agent | S9 to S11 | A1, A2 and A4 for the new words and codes; SKILL.md, G1 to G5 and AGENTS.md (A3, A5); the token comparison (A6) | 536a7b3 (2026-11-20), 8497093 (2026-11-23), 0455b1d (2026-11-26) | DONE |
| Close | S12 | SPEC.md, `probe/CAPABILITY.md`, `docs/VALIDATION.md`, the final gate | 2026-11-29 | DONE |

Status 2026-11-29 (S12 closed): S0 to S12 are DONE (PLAN
:569 to :581). The plan is CLOSED.
