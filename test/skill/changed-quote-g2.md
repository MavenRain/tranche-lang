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
def x : Claims -> Claims -> Option Units :=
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
