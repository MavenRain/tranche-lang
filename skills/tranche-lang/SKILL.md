---
name: tranche-lang
description: Write, check and repair tranche-lang programs (a Cubical TT language for the units of a property with private holdings, rent and sale inflows, withdrawals and confidential transfers, governed off chain by a threshold polity that amends its own covenant) with the langc checker. Use it when the task is in a yes row of the tranche-lang README table.
---

# tranche-lang

## Routing rule

Use tranche-lang when the task is in a "yes" row of the README table: a
holder that gets its part of a rent inflow and withdraws it (G1), a
confidential transfer between two attested identities under a table of
admitted class pairs (G2), a distribution to many holders with a residual
and a signed payment (G3), an encrypted amendment vote on a new
constitution (G4) or a treasury that keeps each inflow while no policy is
in force, with a change of the amendment threshold, the issuers and the
policy (G5). The holdings and the transfer amounts are ciphertexts, a
prover word gives the proof of each withdrawal and each transfer, and a
quorum opens the sealed ballots. Do not use tranche-lang for a general
contract, for a token that is not a unit of a property, or for a program
that can stop with a runtime error: an operation that can fail gives an
`Option` or an `Except` value, and the checker refuses the other forms.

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
Protocol server on stdin and stdout (docs/MCP.md). It has 5
tools. With `--kit`, each tool
runs in the kit mode.

## Verbs

`build/langc` with no argument prints this text on stderr, and the exit
code is 2:

```text
langc: USAGE: -: expected a command and a program path
usage: langc [--kit] check [--json] PROG
       langc [--kit] eval PROG NAME [ARGS...]
       langc [--kit] run PROG SCRIPT
       langc [--kit] ir PROG
       langc [--kit] abi PROG [--text]
       langc [--kit] build PROG (-o OUT | --js OUT.mjs | --wgsl OUT.wgsl) [--runtime]
       langc [--kit] prove PROG NAME [POLL]
       langc fmt PROG [--check]
       langc explain CODE
       langc [--kit] mcp
--kit: the kit mode, the trusted test scope of the kit gate
```

- `check [--json] PROG`: check PROG. Text: `ok` on stdout, or one line on
  stderr.
- `eval PROG NAME [ARGS...]`: the value of the def NAME.
- `fmt PROG [--check]`: print the canonical text of PROG; with `--check`,
  no output and exit 0 when PROG is canonical.
- `explain CODE`: the row of the diagnostic code CODE.
- `mcp`: the MCP server (docs/MCP.md).
- `run`, `ir`, `abi`, `build` and `prove`: the back end and the targets
  (README.md, docs/PLAN.md). This skill does not use them.

## Examples

The examples go from easy to hard. Run each command from the repository
root. The block below each command is its stdout and its stderr. The gate
(test/skilltool.c) compares each `lang` block with its file, runs each
command and compares the output and the exit code with the text. Each
example is a kit file (examples/skill/kit.txt): use `build/langc --kit`.
G1, G2 and G3 run a prover word, and the check of each took 2 to 3
minutes in the S10 runs. An `eval` runs the full check first, so only G5
has `eval` rows.

### G1

One property has one holder. A rent inflow of 3u credits the whole claim
to that holder (g1Credit: L6 sum with residual), and then the holder
withdraws 2u (g1Withdraw: L18 withdraw). idOf signs with `zkKey 0` and
g1Proof runs `withdrawProve`, so the file needs the kit.

File: examples/skill/g1-holder.lang

```lang
-- G1 (S10, PLAN section 8): one property and one holder (supply 1, a Dirac
-- measure). One rent inflow of 3u credits the whole claim u = 3 * 2^32 to
-- that identity (g1Credit: L6 sum with residual, res 0u). Then the holder
-- withdraws 2u at pos 30 (g1Withdraw: L18 withdraw, one Instruction to the
-- key word). dirac and payKey are local defs (Q-S10-4): payKey is the x
-- word of the point 2 g, the key of one signer (threshold 1). idOf signs
-- with zkKey 0 and g1Proof runs withdrawProve, so the file needs the kit
-- (`langc --kit check`, 2 to 3 minutes) and the ir stage refuses it
-- (REFUSE_TARGET_SECRET). g1R and g1Z are the plain signature of
-- `build/frosttool wd` with the key 11: it signs the bal, w, pos, the
-- asset 3u and the proof. examples/paywd.lang has the bal half of L18
-- (lawL18Sum).
def g : CPoint :=
  pair 0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798u 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8u

def R : Claims -> Claims -> Option Units :=
  fun (h : Claims) (k : Claims) => fold none (fold none (fold none (fold none (some (unitsOf 100)) (claimStatus k)) none (claimJuris k)) (claimStatus h)) none (claimJuris h)

def tableRows : Rows := rowsOf (rTable R)

def payKey : Point := 0xc6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5u

def k0 : U256 := zkKey 0

def p0 : Option CPoint := ecMul g k0

def p1 : Option CPoint := ecMul g (zkKey 1)

def ring2 : Option (List CPoint) :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (cons a (cons b nil))))

def idOf : U256 -> U256 -> Option Identity :=
  fun (x : U256) (r : U256) => bind ring2 (fun (rg : List CPoint) => bind (ecMul g x) (fun (k : CPoint) => bind (claimCom 2 1 r) (fun (c : CPoint) => bind (attestSign rg k0 k c) (fun (s : List U256) => some (makeIdentity k c rg s)))))

def g1Cov : Option Covenant :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (makeCovenant (makePolity (fmUnit Point) 1 1 1 0u 0u) (fmCons CPoint a (fmCons CPoint b (fmUnit CPoint))) g tableRows (some 0) (payCfgOf payKey 3u))))

def g1Id : Option Identity := idOf 11u 23u

def g1Hold : Option Holding :=
  bind g1Id (fun (d : Identity) => bind (ecMul g 11u) (fun (k : CPoint) => bind (ctEnc k 1 (nonceOf 37u)) (fun (o : Ct) => bind (ctEnc g 1 (nonceOf 37u)) (fun (p : Ct) => some (makeHolding d o p)))))

def dirac : Holding -> Measure := fun (h : Holding) => pair (fmEta Holding h) (pair (unitsOf 1) 0u)

def g1M : Option Measure := bind g1Hold (fun (h : Holding) => some (dirac h))

def g1Dist : Option (Except (Prod Measure U256)) :=
  bind g1Cov (fun (n : Covenant) => bind g1M (fun (m : Measure) => some (distribute (fateOf n) m (inflowOf rent 3u))))

def g1Bal : Option Ct :=
  bind g1Hold (fun (h : Holding) => bind (ctScale (holdOwn h) 12884901888u) (fun (s : Ct) => ctAdd ctZero s))

def g1MDist : Option Measure :=
  bind g1Hold (fun (h : Holding) => bind g1Bal (fun (c : Ct) => some (pair (fmMul Holding (fmEta Holding (pair (holdId h) (pair (holdOwn h) (pair (holdPub h) c)))) (fmUnit Holding)) (pair (unitsOf 1) 3u))))

def g1Credit : Path (Option (Except (Prod Measure U256))) g1Dist (bind g1MDist (fun (m : Measure) => some (exEta (Prod Measure U256) (pair m 0u)))) :=
  refl

def g1Proof : Option (List U256) :=
  bind (ecMul g 11u) (fun (k : CPoint) => bind g1Bal (fun (c : Ct) => withdrawProve k c 2u (cons 12884901888u (cons 11u (cons 41u nil)))))

def g1R : U256 := 0x565fa41f780393c868e057f63938433f1658b69d541e46ff7bd7aa1c348f7c9bu

def g1Z : U256 := 0xead116d035f4971caeaf72b5ab7efef70458135e4847cbdc249abe96926f38fbu

def g1Run : U256 -> U256 -> Option (Except Instruction) :=
  fun (w : U256) (z : U256) => bind g1Cov (fun (n : Covenant) => bind g1Dist (fun (d : Except (Prod Measure U256)) => bind g1Id (fun (f : Identity) => bind g1Proof (fun (p : List U256) => some (exBind (Prod Measure U256) Instruction d (fun (s : Prod Measure U256) => exBind (Prod Measure Instruction) Instruction (withdrawOut n (first s) (makeWithdraw f w p g1R z 30)) (fun (o : Prod Measure Instruction) => exEta Instruction (second o))))))))

def g1Withdraw : Path (Option (Except Instruction)) (g1Run 2u g1Z) (some (exEta Instruction (instructionOf 0x774ae7f858a9411e5ef4246b70c65aac5649980be5c17891bbec17895da008cbu 3u 2u 30))) :=
  refl
```

`build/langc --kit check examples/skill/g1-holder.lang` gives:

```text
ok
```

The exit code is 0.

With no kit, check refuses the file at the def g, because a word
literal is a kit item.

`build/langc check examples/skill/g1-holder.lang` gives:

```text
langc: REFUSE_KIT: g: a word literal is a kit item outside the base span (PLAN section 4); only the kit mode langc --kit admits it
```

The exit code is 1.

### G2

A confidential transfer between two attested identities with private
claims. The table R admits one class pair with the cap 100, and the
amount 5 is hidden. After the good transfer, the sum of the `pub`
ciphertexts and the supply are the same (g2L2: L2 conservation).
`transfer` refuses an identity with no attestation, and it refuses the
nil proof (g2L5From, g2L5To, g2L5Proof: L5 R gate). The file makes the
proof in the guest with `transferProve`.

File: examples/skill/g2-transfer.lang

```lang
-- G2 (S10, PLAN section 8): a confidential transfer between two attested
-- identities with private claims. The table R admits only the self pair of
-- the class (jurisB, accredited), with the cap 100. The covenant cov has
-- the attestors p0 and p1 (zkKey 0 and zkKey 1), the open key (x 17) and
-- the rows of the table. idOf x r is an identity with the key x G and the
-- class commitment claimCom 2 1 r, with an attestation of p0 on the ring
-- (p0, p1); bareOf x r has no attestation. holdH is the one holding of the
-- sender (the key 11): own 50 and pub 50. qAll holds the hidden amount q =
-- 5 under the keys of the sender, the receiver (the key 13) and the open
-- key. gChain makes the TransferProof of the good chain in the guest, with
-- the joint R row proof: it calls `jrSend`, `jrSelect`, `jrOpen` and
-- `transferProve`, so the file has no literal proof words (Q-S10-12).
-- gProof is that proof, or the nil proof if a prover word refuses. (rxG,
-- zG) and (rxN, zN) are literal signatures of the host FROST signer (1 of
-- 1, the key 11) on the good proof and on the nil proof. g2L2 (L2): after
-- the good transfer, the sum of the pub Ct of the holdings is the pub Ct of
-- holdH, and the supply is the same. g2L5From and g2L5To (L5): `transfer`
-- refuses an identity with no attestation (badAttest). g2L5Proof (L5):
-- `transfer` refuses the nil proof (badProof). q is below the cap, and the
-- file has no row with q above the cap. idOf signs with zkKey 0, so the
-- file needs the kit (`langc --kit check`, below the cap of 200 s) and the
-- ir stage refuses it (REFUSE_TARGET_SECRET).
def R : Claims -> Claims -> Option Units :=
  fun (h : Claims) (k : Claims) => fold none (fold none (fold none (fold none (some (unitsOf 100)) (claimStatus k)) none (claimJuris k)) (claimStatus h)) none (claimJuris h)

def table : List (Prod (Prod Claims Claims) Units) := rTable R

def tableRows : Rows := rowsOf table

def cls : Claims := pair jurisB accredited

def g : CPoint :=
  pair 0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798u 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8u

def st : Option (Prod CPoint (Prod CPoint (Prod CPoint (Prod CPoint (Prod CPoint (Prod Ct (Prod Ct (Prod Ct Ct)))))))) :=
  bind (ecMul g 11u) (fun (kh : CPoint) => bind (ecMul g 13u) (fun (kk : CPoint) => bind (ecMul g 17u) (fun (ko : CPoint) => bind (claimCom 2 1 23u) (fun (ch : CPoint) => bind (claimCom 2 1 29u) (fun (ck : CPoint) => bind (ctEnc kh 5 (nonceOf 19u)) (fun (qh : Ct) => bind (ctEnc kk 5 (nonceOf 19u)) (fun (qk : Ct) => bind (ctEnc ko 5 (nonceOf 19u)) (fun (qo : Ct) => bind (ctEnc kh 50 (nonceOf 37u)) (fun (oh : Ct) => some (pair kh (pair kk (pair ko (pair ch (pair ck (pair qh (pair qk (pair qo oh)))))))))))))))))

def k0 : U256 := zkKey 0

def p0 : Option CPoint := ecMul g k0

def p1 : Option CPoint := ecMul g (zkKey 1)

def ring2 : Option (List CPoint) :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (cons a (cons b nil))))

def idOf : U256 -> U256 -> Option Identity :=
  fun (x : U256) (r : U256) => bind ring2 (fun (rg : List CPoint) => bind (ecMul g x) (fun (k : CPoint) => bind (claimCom 2 1 r) (fun (c : CPoint) => bind (attestSign rg k0 k c) (fun (s : List U256) => some (makeIdentity k c rg s)))))

def bareOf : U256 -> U256 -> Option Identity :=
  fun (x : U256) (r : U256) => bind ring2 (fun (rg : List CPoint) => bind (ecMul g x) (fun (k : CPoint) => bind (claimCom 2 1 r) (fun (c : CPoint) => some (makeIdentity k c rg nil))))

def cov : Option Covenant :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => bind (ecMul g 17u) (fun (ko : CPoint) => some (makeCovenant (makePolity (fmUnit Point) 1 1 1 0u 0u) (fmCons CPoint a (fmCons CPoint b (fmUnit CPoint))) ko tableRows none (payCfgOf 0u 0u)))))

def holdH : Option Holding :=
  bind (idOf 11u 23u) (fun (d : Identity) => bind (ecMul g 11u) (fun (kh : CPoint) => bind (ecMul g 17u) (fun (ko : CPoint) => bind (ctEnc kh 50 (nonceOf 37u)) (fun (o : Ct) => bind (ctEnc ko 50 (nonceOf 37u)) (fun (p : Ct) => some (makeHolding d o p))))))

def qAll : Option (Prod Ct (Prod Ct Ct)) :=
  bind (ecMul g 11u) (fun (kh : CPoint) => bind (ecMul g 13u) (fun (kk : CPoint) => bind (ecMul g 17u) (fun (ko : CPoint) => bind (ctEnc kh 5 (nonceOf 19u)) (fun (qh : Ct) => bind (ctEnc kk 5 (nonceOf 19u)) (fun (qk : Ct) => bind (ctEnc ko 5 (nonceOf 19u)) (fun (qo : Ct) => some (pair qh (pair qk qo))))))))

def trRun : (FreeMon Holding -> FreeMon Holding) -> Option Identity -> Option Identity -> TransferProof -> U256 -> U256 -> Option (Except Nat) :=
  fun (b : FreeMon Holding -> FreeMon Holding) (f : Option Identity) (t : Option Identity) (p : TransferProof) (rx : U256) (z : U256) => bind cov (fun (n : Covenant) => bind holdH (fun (h : Holding) => bind f (fun (d : Identity) => bind t (fun (e : Identity) => bind qAll (fun (q : Prod Ct (Prod Ct Ct)) => some (exBind Measure Nat (makeMeasure (b (fmEta Holding h)) (unitsOf 100) 0u) (fun (s : Measure) => exBind Measure Nat (transfer n s (makeTransfer d e q p rx z)) (fun (r : Measure) => option (exFail Nat overflow) (fun (c : Nat) => exEta Nat c) (len Holding (holders r))))))))))

def bagId : FreeMon Holding -> FreeMon Holding := fun (m : FreeMon Holding) => m

def nilPf : TransferProof := pair nil (pair nil (pair nil nil))

def rxN : U256 := 0xe8c4b7791a89528519ea87f22a6ba9f1ce02b2f2d92c817e1f235814cf0dd173u

def zN : U256 := 0x7ebd587a750312bc5865fa39d7fe685acb69e44577f0dfedc5901d1a9a8cfd04u

def trFromBare : Option (Except Nat) := trRun bagId (bareOf 11u 23u) (idOf 13u 29u) nilPf rxN zN

def trToBare : Option (Except Nat) := trRun bagId (idOf 11u 23u) (bareOf 13u 29u) nilPf rxN zN

def trNilPf : Option (Except Nat) := trRun bagId (idOf 11u 23u) (idOf 13u 29u) nilPf rxN zN

def gChain : Option TransferProof :=
  bind st (fun (s : Prod CPoint (Prod CPoint (Prod CPoint (Prod CPoint (Prod CPoint (Prod Ct (Prod Ct (Prod Ct Ct)))))))) => bind (jrSend tableRows cls s (unitsOf 5) (cons 19u (cons 23u (cons 31u nil)))) (fun (m1 : List U256) => bind (jrSelect tableRows cls s m1 (cons 29u (cons 13u (cons 41u nil)))) (fun (m2 : List U256) => bind (jrOpen tableRows s m1 m2 (cons 11u nil)) (fun (m3 : List U256) => bind (transferProve s (unitsOf 5) (unitsOf 50) (cons 19u (cons 11u (cons 43u nil)))) (fun (pf : List U256) => some (pair pf (pair m1 (pair m2 m3))))))))

def gProof : TransferProof := option nilPf (fun (t : TransferProof) => t) gChain

def rxG : U256 := 0x6a03cf6d9fad0d9353aa809e4d0f3ff5e655af314ededaf5c3edda4b6c18ae8fu

def zG : U256 := 0xd84f9b49757cc5be7b461f35bb26528476865ed3f55a4a8ad851b05e8a19185cu

def pubSum : Measure -> Except Ct :=
  fun (s : Measure) => trOwnOf (fmChain Holding (Prod Flag (Prod CPoint CPoint)) (isSetProd Flag (Prod CPoint CPoint) flagIsSet (isSetProd CPoint CPoint cpointIsSet cpointIsSet)) (fun (b : Prod Flag (Prod CPoint CPoint)) (h : Holding) => option (pair flagNo (second b)) (fun (c : Ct) => pair (first b) (pair (ctC1 c) (ctC2 c))) (ctAdd (ctOf (first (second b)) (second (second b))) (holdPub h))) (pair flagYes (pair (pair 0u 0u) (pair 0u 0u))) (holders s))

def trL2 : Option (Except Nat) :=
  bind cov (fun (n : Covenant) => bind holdH (fun (h : Holding) => bind (idOf 11u 23u) (fun (d : Identity) => bind (idOf 13u 29u) (fun (e : Identity) => bind qAll (fun (q : Prod Ct (Prod Ct Ct)) => some (exBind Measure Nat (makeMeasure (fmEta Holding h) (unitsOf 100) 0u) (fun (s : Measure) => exBind Measure Nat (transfer n s (makeTransfer d e q gProof rxG zG)) (fun (r : Measure) => exBind Ct Nat (pubSum s) (fun (a : Ct) => exBind Ct Nat (pubSum r) (fun (b : Ct) => exEta Nat (flagIf (cpointEq (ctC1 a) (ctC1 b)) (flagIf (cpointEq (ctC2 a) (ctC2 b)) (flagIf (u256Eq (toU256 (unitsVal (supply s))) (toU256 (unitsVal (supply r)))) 0 2) 2) 2)))))))))))

def g2L2 : Path (Option (Except Nat)) trL2 (some (exEta Nat 0)) := refl

def g2L5From : Path (Option (Except Nat)) trFromBare (some (exFail Nat badAttest)) := refl

def g2L5To : Path (Option (Except Nat)) trToBare (some (exFail Nat badAttest)) := refl

def g2L5Proof : Path (Option (Except Nat)) trNilPf (some (exFail Nat badProof)) := refl
```

`build/langc --kit check examples/skill/g2-transfer.lang` gives:

```text
ok
```

The exit code is 0.

### G3

One property has three holders with one unit each. A rent inflow of 10u
gives the same claim to each unit and leaves the residual 1u (g3Credit,
g3L6: L6 sum with residual). Then one holder withdraws 2u (g3Withdraw:
L18 withdraw), and the pay key signs that Instruction into the empty pay
log (g3Pay).

File: examples/skill/g3-distribute.lang

```lang
-- G3 (S10, PLAN section 8): one property and three holders (supply 3, one
-- unit each). One rent inflow of 10u gives the claim 14316557653 to each
-- unit (g3Claim) and leaves the residual 1u (g3Credit: L6 sum with
-- residual; g3L6: 3 claims and the residual are 10 * 2^32). Then the holder
-- with the key 11 withdraws 2u at pos 30 (g3Withdraw: L18 withdraw), and
-- the pay key signs that Instruction into the empty pay log (g3Pay:
-- PayAuth). holdOf, bag3, credit, headOf and payKey are local defs
-- (Q-S10-4): payKey is the x word of the point 2 g, the key of one signer
-- (threshold 1). idOf signs with zkKey 0 and g3Proof runs withdrawProve, so
-- the file needs the kit (`langc --kit check`, 2 to 3 minutes) and the ir
-- stage refuses it (REFUSE_TARGET_SECRET). g3R, g3Z, g3PayR and g3PayZ are
-- the plain signatures of `build/frosttool g3` (Q-S10-11): the key 11 signs
-- the withdrawal (the bal, w, pos, the asset 3u and the proof), and the key
-- 2 signs the PayAuth (the head of the empty pay log and the digest of the
-- Instruction).
def g : CPoint :=
  pair 0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798u 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8u

def R : Claims -> Claims -> Option Units :=
  fun (h : Claims) (k : Claims) => fold none (fold none (fold none (fold none (some (unitsOf 100)) (claimStatus k)) none (claimJuris k)) (claimStatus h)) none (claimJuris h)

def tableRows : Rows := rowsOf (rTable R)

def payKey : Point := 0xc6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5u

def k0 : U256 := zkKey 0

def p0 : Option CPoint := ecMul g k0

def p1 : Option CPoint := ecMul g (zkKey 1)

def ring2 : Option (List CPoint) :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (cons a (cons b nil))))

def idOf : U256 -> U256 -> Option Identity :=
  fun (x : U256) (r : U256) => bind ring2 (fun (rg : List CPoint) => bind (ecMul g x) (fun (k : CPoint) => bind (claimCom 2 1 r) (fun (c : CPoint) => bind (attestSign rg k0 k c) (fun (s : List U256) => some (makeIdentity k c rg s)))))

def g3Cov : Option Covenant :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (makeCovenant (makePolity (fmUnit Point) 1 1 1 0u 0u) (fmCons CPoint a (fmCons CPoint b (fmUnit CPoint))) g tableRows (some 0) (payCfgOf payKey 3u))))

def g3Id : Option Identity := idOf 11u 23u

def holdOf : U256 -> U256 -> U256 -> Option Holding :=
  fun (x : U256) (r : U256) (t : U256) => bind (idOf x r) (fun (d : Identity) => bind (ecMul g x) (fun (k : CPoint) => bind (ctEnc k 1 (nonceOf t)) (fun (o : Ct) => bind (ctEnc g 1 (nonceOf t)) (fun (p : Ct) => some (makeHolding d o p)))))

def g3A : Option Holding := holdOf 11u 23u 37u

def g3B : Option Holding := holdOf 12u 24u 38u

def g3C : Option Holding := holdOf 13u 25u 39u

def bag3 : Holding -> Holding -> Holding -> U256 -> Measure :=
  fun (a : Holding) (b : Holding) (c : Holding) (t : U256) => pair (fmCons Holding a (fmCons Holding b (fmCons Holding c (fmUnit Holding)))) (pair (unitsOf 3) t)

def g3M : Option Measure :=
  bind g3A (fun (a : Holding) => bind g3B (fun (b : Holding) => bind g3C (fun (c : Holding) => some (bag3 a b c 0u))))

def g3Dist : Option (Except (Prod Measure U256)) :=
  bind g3Cov (fun (n : Covenant) => bind g3M (fun (m : Measure) => some (distribute (fateOf n) m (inflowOf rent 10u))))

def g3Claim : Path (Option U256) (bind g3M (fun (m : Measure) => claim 10u m)) (some 14316557653u) :=
  refl

def credit : Holding -> Option Holding :=
  fun (h : Holding) => bind (ctScale (holdOwn h) 14316557653u) (fun (s : Ct) => bind (ctAdd ctZero s) (fun (c : Ct) => some (pair (holdId h) (pair (holdOwn h) (pair (holdPub h) c)))))

def g3MDist : Option Measure :=
  bind g3A (fun (a : Holding) => bind g3B (fun (b : Holding) => bind g3C (fun (c : Holding) => bind (credit a) (fun (x : Holding) => bind (credit b) (fun (y : Holding) => bind (credit c) (fun (z : Holding) => some (bag3 x y z 10u)))))))

def g3Credit : Path (Option (Except (Prod Measure U256))) g3Dist (bind g3MDist (fun (m : Measure) => some (exEta (Prod Measure U256) (pair m 1u)))) :=
  refl

def g3L6 : Path (Option U256) (bind (u256Mul 14316557653u 3u) (fun (t : U256) => u256Add t 1u)) (some 42949672960u) :=
  refl

def g3Bal : Option Ct :=
  bind g3A (fun (h : Holding) => bind (ctScale (holdOwn h) 14316557653u) (fun (s : Ct) => ctAdd ctZero s))

def g3Proof : Option (List U256) :=
  bind (ecMul g 11u) (fun (k : CPoint) => bind g3Bal (fun (c : Ct) => withdrawProve k c 2u (cons 14316557653u (cons 11u (cons 41u nil)))))

def g3R : U256 := 0x4c417e220319b7bb19302c5a7282730514880734843c6c5d543a1ebec0341499u

def g3Z : U256 := 0x2ac7082d6082758c55cc3d38aad80042032a4eb0166fda16ad986fd0e90beb02u

def g3Run : U256 -> U256 -> Option (Except Instruction) :=
  fun (w : U256) (z : U256) => bind g3Cov (fun (n : Covenant) => bind g3Dist (fun (d : Except (Prod Measure U256)) => bind g3Id (fun (f : Identity) => bind g3Proof (fun (p : List U256) => some (exBind (Prod Measure U256) Instruction d (fun (s : Prod Measure U256) => exBind (Prod Measure Instruction) Instruction (withdrawOut n (first s) (makeWithdraw f w p g3R z 30)) (fun (o : Prod Measure Instruction) => exEta Instruction (second o))))))))

def g3Withdraw : Path (Option (Except Instruction)) (g3Run 2u g3Z) (some (exEta Instruction (instructionOf 0x774ae7f858a9411e5ef4246b70c65aac5649980be5c17891bbec17895da008cbu 3u 2u 30))) :=
  refl

def g3Ix : Instruction :=
  instructionOf 0x774ae7f858a9411e5ef4246b70c65aac5649980be5c17891bbec17895da008cbu 3u 2u 30

def headOf : Option PayLog -> Option Digest :=
  fun (o : Option PayLog) => bind o (fun (l : PayLog) => some (ixHead l))

def g3PayR : U256 := 0x3128be42c1e9ef8f27d476b9f8b1cb33cc42da9e2ec39f7fcd5f08a0d976c7cfu

def g3PayZ : U256 := 0xd3fb20482242dc8b0e2fb4529cf470f5c1f7912ffaa68d5191a44e8a7bca404cu

def g3Pay : Path (Option Digest) (bind g3Cov (fun (n : Covenant) => headOf (paySnoc n (payAuthOf g3PayR g3PayZ) g3Ix (fmUnit Instruction)))) (some (ixHead (fmEta Instruction g3Ix))) :=
  refl
```

`build/langc --kit check examples/skill/g3-distribute.lang` gives:

```text
ok
```

The exit code is 0.

### G4

An encrypted amendment vote on a new constitution. The old covenant
covOld distributes a rent inflow only. The new covenant covNew
distributes the sale proceeds too. Two members cast sealed yes ballots,
and the quorum opens the box (g4Tally: the tally is 2). A relabel of a
profile of votes keeps the count of the yes votes (g4L11: L11 orbit).
Under covOld, 2 yes votes enact each Covenant with the policy `some 0`
(g4L8: L8 amend). Then a sale inflow of 100u distributes 100u
(g4SaleNew).

File: examples/skill/g4-amend.lang

```lang
-- G4 (S10, PLAN section 8): an encrypted amendment vote on a new
-- constitution whose policy turns on the distribution of sale proceeds. The
-- covenant cov has the polity of p0 and p1 (zkKey 0 and zkKey 1), tAmend 1
-- and no policy. covOld is cov with the policy some 1 (wRent): it
-- distributes a rent inflow and gives 0u for a sale. covNew, the new
-- constitution, is cov with the policy some 0 (wAll): it distributes the
-- sale proceeds too. y0 and y1 are the AmendBallot values of the two
-- members: each is a yes vote with a ring signature (`zkSign`) on the ring
-- (p0, p1), and castIn puts a ballot into the box of sealed ballots under
-- covOld. tally, decide, enactOf and saleOf are local defs (Q-S10-4). tally
-- opens the sealed box with the quorum govQ and counts the yes votes.
-- decide is `decideC` of covOld on covNew and a count. enactOf is `Gov` of
-- covOld on that one decided amendment. saleOf is the part of a sale inflow
-- of 100u that the policy of a covenant distributes (`GovPi`). g4Tally: the
-- tally of the box with y0 and y1 is 2. g4L11 (L11): a relabel of a profile
-- of votes keeps the count of the yes votes (prof2 is (yes, no), and swap2
-- swaps its two positions). g4Decide: the decision at that tally is
-- flagYes. g4L8 (L8): under covOld, 2 yes votes enact each Covenant with
-- the policy some 0. g4SaleOld and g4SaleNew: the sale inflow gives 0u
-- under covOld and 100u under the covenant that the vote enacts. ballotOf
-- signs with zkKey 0 and zkKey 1, so the file needs the kit (`langc --kit
-- check`, below the cap of 60 s) and the ir stage refuses it
-- (REFUSE_TARGET_SECRET).
def g : CPoint :=
  pair 0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798u 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8u

def k0 : U256 := zkKey 0

def k1 : U256 := zkKey 1

def p0 : Option CPoint := ecMul g k0

def p1 : Option CPoint := ecMul g k1

def ring : Option (List CPoint) :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (cons a (cons b nil))))

def poll : Digest := 0u

def cov : Option Covenant :=
  bind p0 (fun (a : CPoint) => bind p1 (fun (b : CPoint) => some (makeCovenant (makePolity (fmCons Point (first a) (fmCons Point (first b) (fmUnit Point))) 1 1 1 0u 0u) (fmCons CPoint a (fmCons CPoint b (fmUnit CPoint))) a (fmUnit (Prod (Prod Claims Claims) Units)) none (payCfgOf 0u 0u))))

def covOld : Option Covenant :=
  bind cov (fun (n : Covenant) => some (makeCovenant (polity n) (issuers n) (keyOpenC n) (covRows n) (some 1) (covPay n)))

def covNew : Option Covenant :=
  bind cov (fun (n : Covenant) => some (makeCovenant (polity n) (issuers n) (keyOpenC n) (covRows n) (some 0) (covPay n)))

def ballotOf : Option (List CPoint) -> U256 -> Digest -> Verdict -> Option AmendBallot :=
  fun (ro : Option (List CPoint)) (k : U256) (s : Digest) (v : Verdict) => bind ro (fun (rg : List CPoint) => bind (zkSign rg k s amendChoice) (fun (sg : List U256) => mkAmend v rg sg poll))

def castIn : Option Box -> Option AmendBallot -> Option Box :=
  fun (ob : Option Box) (oa : Option AmendBallot) => bind covOld (fun (n : Covenant) => bind ob (fun (box : Box) => bind oa (fun (a : AmendBallot) => castAmend n poll a box)))

def box0 : Option Box := some (fmUnit SealedBallot)

def y0 : Option AmendBallot := ballotOf ring k0 poll flagYes

def y1 : Option AmendBallot := ballotOf ring k1 poll flagYes

def boxYY : Option Box := castIn (castIn box0 y0) y1

def govQ : Quorum := quorum (szS sz0) (szS (szS sz0))

def profCount : (k : Size) -> (Pos k -> Sum Unit Unit) -> Option Count :=
  fun (n : Size) => elim (fun (k : Size) => (Pos k -> Sum Unit Unit) -> Option Count) (fun (c : Pos sz0 -> Sum Unit Unit) => some 0) (fun (m : Size) (ih : (Pos m -> Sum Unit Unit) -> Option Count) (c : Pos (szS m) -> Sum Unit Unit) => either (fun (u : Unit) => bind (ih (fun (p : Pos m) => c (posNext m p))) opSucc) (fun (u : Unit) => ih (fun (p : Pos m) => c (posNext m p))) (c (posFirst m))) n

def size2 : Size := szS (szS sz0)

def prof2 : Pos size2 -> Sum Unit Unit :=
  consP (szS sz0) (inl unit) (consP sz0 (inr unit) (fun (q : Pos sz0) => inl unit))

def swap2 : Word size2 := wordSwap sz0 (wordNil size2)

def tally : Option Box -> Option Count :=
  fun (ob : Option Box) => bind ob (fun (box : Box) => open (Option Count) govQ (tallyBox box))

def g4Tally : Path (Option Count) (tally boxYY) (some 2) := refl

def g4L11 : Path (Option Count) (profCount size2 (actW size2 swap2 prof2)) (profCount size2 prof2) :=
  refl

def decide : Option Count -> Option Flag :=
  fun (oy : Option Count) => bind covOld (fun (n : Covenant) => bind covNew (fun (c : Covenant) => bind oy (fun (y : Count) => some (decideC n (pair c y)))))

def g4Decide : Path (Option Flag) (decide (tally boxYY)) (some flagYes) := refl

def enactOf : Option Count -> Option Covenant :=
  fun (oy : Option Count) => bind covOld (fun (n : Covenant) => bind covNew (fun (c : Covenant) => bind oy (fun (y : Count) => some (Gov n (fmCons CDecided (pair c y) (fmUnit CDecided))))))

def g4L8 : (c : Covenant) -> Path (Option Covenant) (bind covOld (fun (n : Covenant) => some (Gov n (fmCons CDecided (pair (makeCovenant (polity c) (issuers c) (keyOpenC c) (covRows c) (some 0) (covPay c)) 2) (fmUnit CDecided))))) (some (makeCovenant (polity c) (issuers c) (keyOpenC c) (covRows c) (some 0) (covPay c))) :=
  fun (c : Covenant) => refl

def saleOf : Option Covenant -> Option U256 :=
  fun (oc : Option Covenant) => bind oc (fun (n : Covenant) => bind (GovPi n) (fun (rw : Prod Rows W) => some (wApply (second rw) sale 100u)))

def g4SaleOld : Path (Option U256) (saleOf covOld) (some 0u) := refl

def g4SaleNew : Path (Option U256) (saleOf (enactOf (tally boxYY))) (some 100u) := refl
```

`build/langc --kit check examples/skill/g4-amend.lang` gives:

```text
ok
```

The exit code is 0.

`check --json` gives the diagnostic REFUSE_TARGET_SECRET for this file,
because the def k0 touches a secret key or a witness.

`build/langc --kit check --json examples/skill/g4-amend.lang` gives:

```text
{"diagnostics":[{"code":"REFUSE_TARGET_SECRET","span":null,"message":"k0: the operation touches a secret key or a witness (O6)","fix":null}],"progress":{"parsed":31,"typed":31,"laws_discharged":4,"laws_total":4},"bounds":[],"fails":[],"tables":[]}
```

The exit code is 1.

### G5

No policy is in force, so each inflow stays in the treasury. The fate of
the covenant covN is `impossible`: `distribute` credits nothing, and
there is no proof of `IsSelfConstituting covN covN` (g5Impossible,
g5Distributed, g5L16: L16 fates). `treasury` keeps a rent inflow of 100u
and a sale inflow of 7u (g5Treasury). Then 1 yes vote amends tAmend, the
issuers and the policy (g5Amend). A second amendment with 1 yes vote is
below the new tAmend 2, and it changes nothing (g5Fold; g5L14 and
g5L14Gov: L14 amend fold).

File: examples/skill/g5-treasury.lang

```lang
-- G5 (S10, PLAN section 8): no policy is in force (`policy = none`), so
-- each inflow stays in the treasury; then the polity amends tAmend, the
-- issuers and the policy. covN has one member, the issuer g, tAmend 1 and
-- the policy none. g5Impossible: the fate of covN is `impossible`. g5L16
-- (L16): there is no proof of `IsSelfConstituting covN covN`. distOf is the
-- part of an inflow that the policy in force distributes (`GovPi`), and
-- keepOf is the part that stays in the treasury. g5DistNone and g5KeepNone:
-- under covN, a rent inflow of 100u distributes 0u and keeps 100u. g5M is a
-- Measure with no Holding. g5Distributed: `distribute` under the fate of
-- covN credits nothing, so `distributed` stays 0u. g5Treasury: `treasury`
-- under the fate of covN, on a rent inflow of 100u and then a sale inflow
-- of 7u, keeps 107 * 2^32. covA is covN with tAmend 2, the issuers iss2
-- (the point 2 G) and g, and the policy some 0 (wAll). g5L1 is one decided
-- amendment to covA with 1 yes vote, and g5L2 is one decided amendment back
-- to covN with 1 yes vote. g5A is `Gov` of covN on g5L1. g5Amend: covN has
-- tAmend 1, so the 1 yes vote of g5L1 enacts covA. g5TAmendNew, g5IssNew
-- and g5DistNew: under g5A, tAmend is 2, issN counts 2 issuers, and a sale
-- inflow of 100u distributes 100u. g5L14 and g5L14Gov (L14): amendC folds
-- the left factor of a product first, and amendC is `Gov`. g5Fold: the 1
-- yes vote of g5L2 is below tAmend 2 of covA, so the fold of g5L1 then g5L2
-- keeps covA. The def g is a word literal, a kit item, so the file needs
-- the kit (`langc --kit check`, below the cap of 60 s): with no kit, check
-- gives REFUSE_KIT at g. `langc --kit ir` gives exit 0 and no output.
def g : CPoint :=
  pair 0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798u 0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8u

def covN : Covenant :=
  makeCovenant (makePolity (fmCons Point (first g) (fmUnit Point)) 1 1 1 0u 0u) (fmCons CPoint g (fmUnit CPoint)) g (fmUnit (Prod (Prod Claims Claims) Units)) none (payCfgOf 0u 0u)

def distOf : Covenant -> Kind -> U256 -> U256 :=
  fun (n : Covenant) (k : Kind) (a : U256) => option 0u (fun (rw : Prod Rows W) => wApply (second rw) k a) (GovPi n)

def keepOf : Covenant -> Kind -> U256 -> Option U256 :=
  fun (n : Covenant) (k : Kind) (a : U256) => u256Sub a (distOf n k a)

def issN : Covenant -> Option Nat :=
  fun (n : Covenant) => fmChain CPoint (Option Nat) optNatIsSet (fun (c : Option Nat) (p : CPoint) => bind c (fun (m : Nat) => natAdd m 1)) (some 0) (issuers n)

def iss2 : CPoint :=
  pair 0xc6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5u 0x1ae168fea63dc339a3c58419466ceaeef7f632653266d0e1236431a950cfe52au

def covA : Covenant :=
  makeCovenant (makePolity (members (polity covN)) 1 2 1 0u 0u) (fmCons CPoint iss2 (issuers covN)) (keyOpenC covN) (covRows covN) (some 0) (covPay covN)

def g5L1 : FreeMon CDecided := fmCons CDecided (pair covA 1) (fmUnit CDecided)

def g5L2 : FreeMon CDecided := fmCons CDecided (pair covN 1) (fmUnit CDecided)

def g5A : Covenant := Gov covN g5L1

def g5M : Except Measure := makeMeasure (fmUnit Holding) (unitsOf 100) 0u

def g5DistD : Except U256 :=
  exBind Measure U256 g5M (fun (s : Measure) => exBind (Prod Measure U256) U256 (distribute (fateOf covN) s (inflowOf rent 100u)) (fun (r : Prod Measure U256) => exEta U256 (distributed (first r))))

def g5Tr : Except U256 :=
  exBind Measure U256 g5M (fun (s : Measure) => exBind (Prod Measure U256) U256 (treasury (fateOf covN) s (cons (inflowOf rent 100u) (cons (inflowOf sale 7u) nil))) (fun (r : Prod Measure U256) => exEta U256 (second r)))

def g5Impossible : Path Fate (fateOf covN) impossible := refl

def g5L16 : IsSelfConstituting covN covN -> Empty :=
  fun (w : IsSelfConstituting covN covN) => first (payload w)

def g5DistNone : Path U256 (distOf covN rent 100u) 0u := refl

def g5KeepNone : Path (Option U256) (keepOf covN rent 100u) (some 100u) := refl

def g5Distributed : Path (Except U256) g5DistD (exEta U256 0u) := refl

def g5Treasury : Path (Except U256) g5Tr (exEta U256 459561500672u) := refl

def g5Amend : Path Covenant g5A covA := refl

def g5TAmendNew : Path Nat (tAmend (polity g5A)) 2 := refl

def g5IssNew : Path (Option Nat) (issN g5A) (some 2) := refl

def g5DistNew : Path U256 (distOf g5A sale 100u) 100u := refl

def g5L14 : (ps : FreeMon CDecided) -> (qs : FreeMon CDecided) -> (n : Covenant) -> Path Covenant (amendC n (fmMul CDecided ps qs)) (amendC (amendC n ps) qs) :=
  fun (ps : FreeMon CDecided) (qs : FreeMon CDecided) (n : Covenant) => refl

def g5L14Gov : (n : Covenant) -> (L : FreeMon CDecided) -> Path Covenant (amendC n L) (Gov n L) :=
  fun (n : Covenant) (L : FreeMon CDecided) => refl

def g5Fold : Path Covenant (Gov covN (fmMul CDecided g5L1 g5L2)) covA := refl
```

`build/langc --kit check examples/skill/g5-treasury.lang` gives:

```text
ok
```

The exit code is 0.

`check --json` gives no diagnostic for this file.

`build/langc --kit check --json examples/skill/g5-treasury.lang` gives:

```text
{"diagnostics":[],"progress":{"parsed":26,"typed":26,"laws_discharged":0,"laws_total":0},"bounds":[],"fails":[{"def":"g5M","values":[]},{"def":"g5DistD","values":[]},{"def":"g5Tr","values":[]}],"tables":[]}
```

The exit code is 0.

`distribute` under the fate of covN credits nothing.

`build/langc --kit eval examples/skill/g5-treasury.lang g5DistD` gives:

```text
exEta U256 0u
```

The exit code is 0.

`treasury` keeps the 2 inflows: 107 * 2^32 is 459561500672.

`build/langc --kit eval examples/skill/g5-treasury.lang g5Tr` gives:

```text
exEta U256 459561500672u
```

The exit code is 0.
