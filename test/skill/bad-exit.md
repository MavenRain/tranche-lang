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

The exit code is 0.
