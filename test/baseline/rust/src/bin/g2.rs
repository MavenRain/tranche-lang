//! G2: one confidential transfer between two holders (g2-transfer.lang, defs
//! trL2 and trFromBare).
//!
//! The sender holds 50 under the key 11 G and sends 5 to the receiver 13 G.
//! The proof is the TR range proof and the three joint-rule messages M1, M2
//! and M3. The sender signs the statement digest and the proof digest with a
//! Schnorr signature. The first line is the L2 result of the good transfer.
//! The second line is the transfer from a bare identity (no attestation).
use std::fmt;

use k256::elliptic_curve::bigint::Encoding;
use k256::elliptic_curve::ops::Reduce;
use k256::elliptic_curve::point::DecompressPoint;
use k256::elliptic_curve::sec1::{FromEncodedPoint, ToEncodedPoint};
use k256::elliptic_curve::subtle::Choice;
use k256::elliptic_curve::PrimeField;
use k256::{AffinePoint, EncodedPoint, FieldBytes, ProjectivePoint, Scalar, U256};
use sha2::{Digest, Sha256};

const TAG_KEY: &[u8] = b"cairn";
const TAG_ATTEST: &[u8] = b"tranche-attest";
const TAG_G1: &[u8] = b"tranche-g1";
const TAG_G2: &[u8] = b"tranche-g2";
const TAG_H: &[u8] = b"tranche-h";
const HP_TRIES: u64 = 256;

/// A big-endian 32-byte word.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Word([u8; 32]);

/// The word with these big-endian bytes at the end.
fn word(bytes: &[u8]) -> Word {
    let pad = 32usize.saturating_sub(bytes.len());
    Word(std::array::from_fn(|i| {
        i.checked_sub(pad).and_then(|k| bytes.get(k)).copied().unwrap_or(0)
    }))
}

impl fmt::Display for Word {
    /// The decimal text of the word.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let digits = self.0.iter().fold(Vec::<u32>::new(), |ds, b| {
            let (low, carry) = ds.iter().fold((Vec::new(), u32::from(*b)), |(acc, c), d| {
                let v = d * 256 + c;
                ([acc, vec![v % 10]].concat(), v / 10)
            });
            let high = std::iter::successors(Some(carry), |c| Some(c / 10))
                .take_while(|c| *c > 0)
                .map(|c| c % 10);
            low.into_iter().chain(high).collect()
        });
        let text: String = digits.iter().rev().map(u32::to_string).collect();
        f.write_str(if text.is_empty() { "0" } else { text.as_str() })
    }
}

/// SHA-256 of two big-endian 32-byte words, read as a big-endian word.
fn word_hash(a: &Word, b: &Word) -> Word {
    Word(Sha256::new().chain_update(a.0).chain_update(b.0).finalize().into())
}

/// The left fold of word_hash over the words.
fn chain(first: Word, rest: &[Word]) -> Word {
    rest.iter().fold(first, |h, w| word_hash(&h, w))
}

/// The word mod n.
fn scalar(w: &Word) -> Scalar {
    <Scalar as Reduce<U256>>::reduce_bytes(&FieldBytes::from(w.0))
}

fn scalar_word(s: &Scalar) -> Word {
    word(&s.to_repr())
}

fn u256_word(v: &U256) -> Word {
    word(&v.to_be_bytes())
}

/// The coordinate words of a point, (0, 0) for the point at infinity.
fn xy(p: &ProjectivePoint) -> (Word, Word) {
    let e = p.to_affine().to_encoded_point(false);
    let coord = |v: Option<&FieldBytes>| v.map_or(word(&[]), |b| word(b));
    (coord(e.x()), coord(e.y()))
}

/// The point with this x and the smaller root y, or None.
fn lift_x(x: &Word) -> Option<ProjectivePoint> {
    let root = |odd: u8| -> Option<AffinePoint> {
        AffinePoint::decompress(&FieldBytes::from(x.0), Choice::from(odd)).into()
    };
    root(0).zip(root(1)).map(|(a, b)| {
        let (pa, pb) = (ProjectivePoint::from(a), ProjectivePoint::from(b));
        if xy(&pa).1 < xy(&pb).1 { pa } else { pb }
    })
}

/// The first lift of hash(tag, i) from i = 0 (claimcom_generator).
fn tag_point(tag: &[u8]) -> Option<ProjectivePoint> {
    (0..HP_TRIES).find_map(|i| lift_x(&word_hash(&word(tag), &word(&i.to_be_bytes()))))
}

/// claimCom: juris G1 + status G2 + r H, None at r = 0.
fn claim_com(juris: Scalar, status: Scalar, r: Scalar) -> Option<ProjectivePoint> {
    let terms = [(TAG_G1, juris), (TAG_G2, status), (TAG_H, r)];
    if r == Scalar::ZERO {
        None
    } else {
        terms.iter().try_fold(ProjectivePoint::IDENTITY, |acc, (tag, k)| {
            tag_point(tag).map(|t| acc + t * k)
        })
    }
}

/// zkKey i: the test key hash("cairn", i) mod n.
fn zk_key(i: u64) -> Scalar {
    scalar(&word_hash(&word(TAG_KEY), &word(&i.to_be_bytes())))
}

fn challenge(d: &Word, m: &Word, q: &ProjectivePoint) -> Word {
    let (x, y) = xy(q);
    chain(word(TAG_ATTEST), &[*d, *m, x, y])
}

/// Role 0 is the private alpha, role 1 a decoy response.
fn nonce(x: &Scalar, d: &Word, m: &Word, i: usize, role: u64) -> Scalar {
    let rest = [scalar_word(x), *d, *m, word(&i.to_be_bytes()), word(&role.to_be_bytes())];
    scalar(&chain(word(TAG_ATTEST), &rest))
}

/// A ring signature: the challenge c_0 and the responses s_0 to s_(n-1).
#[derive(Clone)]
struct Sig {
    c0: Word,
    s: Vec<Scalar>,
}

/// The chain of the ring signature from the signer index j.
fn ring_sign(
    ring: &[ProjectivePoint],
    x: &Scalar,
    key: &ProjectivePoint,
    com: &ProjectivePoint,
    j: usize,
) -> Option<Sig> {
    let n = ring.len();
    let next = |i: usize| if i + 1 == n { 0 } else { i + 1 };
    let coords: Vec<Word> = ring
        .iter()
        .flat_map(|q| {
            let (a, b) = xy(q);
            [a, b]
        })
        .collect();
    let (first, rest) = coords.split_first()?;
    let d = chain(*first, rest);
    let ((kx, ky), (cx, cy)) = (xy(key), xy(com));
    let m = chain(kx, &[ky, cx, cy]);
    let alpha = nonce(x, &d, &m, j, 0);
    let start = challenge(&d, &m, &(ProjectivePoint::GENERATOR * alpha));
    let decoys = ring.iter().enumerate().cycle().skip(j + 1).take(n.saturating_sub(1));
    let (_, cs, ss) = decoys.fold(
        (start, vec![(next(j), start)], Vec::new()),
        |(c, cs, ss), (i, q)| {
            let s = nonce(x, &d, &m, i, 1);
            let c2 = challenge(&d, &m, &(ProjectivePoint::GENERATOR * s + *q * scalar(&c)));
            (c2, [cs, vec![(next(i), c2)]].concat(), [ss, vec![(i, s)]].concat())
        },
    );
    let find = |i: usize| cs.iter().find(|(k, _)| *k == i).map(|(_, c)| *c);
    let sj = alpha - scalar(&find(j)?) * x;
    let s = (0..n)
        .map(|i| {
            if i == j {
                Some(sj)
            } else {
                ss.iter().find(|(k, _)| *k == i).map(|(_, s)| *s)
            }
        })
        .collect::<Option<Vec<Scalar>>>()?;
    find(0).map(|c0| Sig { c0, s })
}

/// attestSign: the ring signature, None when x G is not in the ring.
fn attest_sign(
    ring: &[ProjectivePoint],
    x: &Scalar,
    key: &ProjectivePoint,
    com: &ProjectivePoint,
) -> Option<Sig> {
    let public = ProjectivePoint::GENERATOR * x;
    let j = ring.iter().position(|q| *q == public).filter(|_| *x != Scalar::ZERO)?;
    ring_sign(ring, x, key, com, j)
}

/// An ElGamal ciphertext (r G, m G + r P).
#[derive(Clone, Copy)]
struct Ct(ProjectivePoint, ProjectivePoint);

fn ct_enc(p: &ProjectivePoint, m: u64, r: u64) -> Ct {
    let g = ProjectivePoint::GENERATOR;
    Ct(g * Scalar::from(r), g * Scalar::from(m) + *p * Scalar::from(r))
}

fn ct_add(a: &Ct, b: &Ct) -> Ct {
    Ct(a.0 + b.0, a.1 + b.1)
}

fn ct_scale(a: &Ct, k: &Scalar) -> Ct {
    Ct(a.0 * k, a.1 * k)
}

/// An identity: the key, the claim commitment, the ring and the signature.
#[derive(Clone)]
struct Id {
    key: ProjectivePoint,
    com: ProjectivePoint,
    ring: Vec<ProjectivePoint>,
    sig: Sig,
}

/// idOf: (x G, claimCom 2 1 r, ring2, the ring signature by zkKey 0).
fn id_of(x: u64, r: u64) -> Option<Id> {
    let g = ProjectivePoint::GENERATOR;
    let k0 = zk_key(0);
    let ring = vec![g * k0, g * zk_key(1)];
    let key = g * Scalar::from(x);
    let com = claim_com(Scalar::from(2u64), Scalar::ONE, Scalar::from(r))?;
    attest_sign(&ring, &k0, &key, &com).map(|sig| Id { key, com, ring, sig })
}

const TR_BITS: u32 = 32;
const TRW_PROOF_LEN: usize = 1053;
const TR_TAG: &[u8] = b"transfer";
const TR_Q_TAG: &[u8] = b"trq";
const TR_REST_TAG: &[u8] = b"trr";
const TR_NONCE_TAG: &[u8] = b"trw";
const TRW_CTX_TAG: &[u8] = b"trctx";
const TR_RAND_TAG: &[u8] = b"rand";
const TR_RAND_NONCE_TAG: &[u8] = b"randw";
const TR_OR_TAG: &[u8] = b"onehot";
const TR_OR_NONCE_TAG: &[u8] = b"onehotw";

/// A transfer refusal: C TR_REFUSED (1) or TR_BAD_PROOF (3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TrFail {
    Refused,
    BadProof,
}

/// One bit of a range proof.
#[derive(Clone, Copy)]
enum Bit {
    Zero,
    One,
}

/// Bit i of v.
fn bit_of(v: u64, i: u32) -> Bit {
    if v.checked_shr(i).map_or(0, |x| x & 1) == 1 { Bit::One } else { Bit::Zero }
}

fn bit_scalar(b: Bit) -> Scalar {
    match b {
        Bit::Zero => Scalar::ZERO,
        Bit::One => Scalar::ONE,
    }
}

/// The word of a small natural number.
fn nat(i: u64) -> Word {
    word(&i.to_be_bytes())
}

fn word_add(a: &Word, b: &Word) -> Word {
    u256_word(&U256::from_be_bytes(a.0).wrapping_add(&U256::from_be_bytes(b.0)))
}

fn word_sub(a: &Word, b: &Word) -> Word {
    u256_word(&U256::from_be_bytes(a.0).wrapping_sub(&U256::from_be_bytes(b.0)))
}

/// The coordinate words of the points, in order.
fn pt_words(ps: &[ProjectivePoint]) -> Vec<Word> {
    ps.iter()
        .flat_map(|p| {
            let (x, y) = xy(p);
            [x, y]
        })
        .collect()
}

/// The point with these coordinates: (0, 0) is infinity, None off the curve.
fn point_of(x: &Word, y: &Word) -> Option<ProjectivePoint> {
    let zero = word(&[]);
    if *x == zero && *y == zero {
        Some(ProjectivePoint::IDENTITY)
    } else {
        let e = EncodedPoint::from_affine_coordinates(
            &FieldBytes::from(x.0),
            &FieldBytes::from(y.0),
            false,
        );
        Option::<AffinePoint>::from(AffinePoint::from_encoded_point(&e)).map(ProjectivePoint::from)
    }
}

/// The ciphertext (r G, m G + r P) of scalars.
fn ct_enc_s(p: &ProjectivePoint, m: &Scalar, r: &Scalar) -> Ct {
    let g = ProjectivePoint::GENERATOR;
    Ct(g * r, g * m + *p * r)
}

fn ct_sub(a: &Ct, b: &Ct) -> Ct {
    Ct(a.0 - b.0, a.1 - b.1)
}

fn ct_words(c: &Ct) -> Vec<Word> {
    pt_words(&[c.0, c.1])
}

/// SigDleq (a, b, z).
#[derive(Clone, Copy)]
struct Dleq {
    a: ProjectivePoint,
    b: ProjectivePoint,
    z: Scalar,
}

/// SigOr (a0, b0, a1, b1, e0, e1, z0, z1).
#[derive(Clone, Copy)]
struct SigOr {
    p: [ProjectivePoint; 4],
    e: [Word; 2],
    z: [Scalar; 2],
}

/// A range proof: the bit ciphertexts, the OR proofs and the sum DLEQ.
#[derive(Clone)]
struct Range {
    bits: Vec<Ct>,
    proofs: Vec<SigOr>,
    total: Dleq,
}

/// The structured transfer proof.
#[derive(Clone)]
struct TrProof {
    same: [Dleq; 2],
    q_bits: Range,
    rest: Ct,
    rest_key: Dleq,
    rest_bits: Range,
}

/// The nine guest fields and the context word.
#[derive(Clone)]
struct TrSt {
    key_h: ProjectivePoint,
    key_k: ProjectivePoint,
    key_o: ProjectivePoint,
    com_h: ProjectivePoint,
    com_k: ProjectivePoint,
    q_h: Ct,
    q_k: Ct,
    q_o: Ct,
    own_h: Ct,
    ctx: Word,
}

/// C trw_ctx, binding H, K and the three Q ciphertexts in order.
fn trw_ctx(key_h: &ProjectivePoint, key_k: &ProjectivePoint, q_h: &Ct, q_k: &Ct, q_o: &Ct) -> Word {
    let ps = [*key_h, *key_k, q_h.0, q_h.1, q_k.0, q_k.1, q_o.0, q_o.1];
    chain(word(TRW_CTX_TAG), &pt_words(&ps))
}

fn tr_check_statement(st: &TrSt) -> Result<(), TrFail> {
    if st.q_h.0 == st.q_k.0 && st.q_k.0 == st.q_o.0 { Ok(()) } else { Err(TrFail::Refused) }
}

fn tr_secret_chain(tag: &[u8], x: &Scalar, ctx: &Word, pk: &ProjectivePoint, ct: &Ct) -> Word {
    let rest = [vec![scalar_word(x), *ctx], pt_words(&[*pk, ct.0, ct.1])].concat();
    chain(word(tag), &rest)
}

fn tr_rand_challenge(
    pk: &ProjectivePoint,
    ct: &Ct,
    m: &Scalar,
    a: &ProjectivePoint,
    b: &ProjectivePoint,
    ctx: &Word,
) -> Word {
    let rest = [
        vec![*ctx],
        pt_words(&[*pk, ct.0, ct.1]),
        vec![scalar_word(m)],
        pt_words(&[*a, *b]),
    ]
    .concat();
    chain(word(TR_RAND_TAG), &rest)
}

fn tr_sig_rand_prove(pk: &ProjectivePoint, ct: &Ct, m: &Scalar, r: &Scalar, ctx: &Word) -> Dleq {
    let base = tr_secret_chain(TR_RAND_NONCE_TAG, r, ctx, pk, ct);
    let w = scalar(&word_hash(&base, &scalar_word(m)));
    let (a, b) = (ProjectivePoint::GENERATOR * w, *pk * w);
    let e = tr_rand_challenge(pk, ct, m, &a, &b, ctx);
    Dleq { a, b, z: w + scalar(&e) * r }
}

fn tr_eq_holds(z: &Scalar, p: &ProjectivePoint, a: &ProjectivePoint, e: &Word, q: &ProjectivePoint) -> bool {
    *p * z == *a + *q * scalar(e)
}

fn tr_sig_rand_verify(pf: &Dleq, pk: &ProjectivePoint, ct: &Ct, m: &Scalar, ctx: &Word) -> Result<(), TrFail> {
    let e = tr_rand_challenge(pk, ct, m, &pf.a, &pf.b, ctx);
    let g = ProjectivePoint::GENERATOR;
    let v = ct.1 - g * m;
    let valid = tr_eq_holds(&pf.z, &g, &pf.a, &e, &ct.0) && tr_eq_holds(&pf.z, pk, &pf.b, &e, &v);
    if valid { Ok(()) } else { Err(TrFail::BadProof) }
}

fn tr_or_challenge(pk: &ProjectivePoint, ct: &Ct, points: &[ProjectivePoint; 4], ctx: &Word, j: u32) -> Word {
    let ps = [[*pk, ct.0, ct.1].as_slice(), points.as_slice()].concat();
    let rest = [vec![*ctx, nat(u64::from(j))], pt_words(&ps)].concat();
    chain(word(TR_OR_TAG), &rest)
}

fn tr_simulate(
    pk: &ProjectivePoint,
    c1: &ProjectivePoint,
    y: &ProjectivePoint,
    e: &Word,
    z: &Scalar,
) -> (ProjectivePoint, ProjectivePoint) {
    let es = scalar(e);
    (ProjectivePoint::GENERATOR * z - *c1 * es, *pk * z - *y * es)
}

fn tr_sig_or_prove(pk: &ProjectivePoint, ct: &Ct, bit: Bit, r: &Scalar, ctx: &Word, j: u32) -> SigOr {
    let g = ProjectivePoint::GENERATOR;
    let base = word_hash(&tr_secret_chain(TR_OR_NONCE_TAG, r, ctx, pk, ct), &nat(u64::from(j)));
    let w = scalar(&word_hash(&base, &nat(0)));
    let es = word_hash(&base, &nat(1));
    let zs = scalar(&word_hash(&base, &nat(2)));
    let real = (g * w, *pk * w);
    let y = ct.1 - g * (Scalar::ONE - bit_scalar(bit));
    let sim = tr_simulate(pk, &ct.0, &y, &es, &zs);
    let points = match bit {
        Bit::Zero => [real.0, real.1, sim.0, sim.1],
        Bit::One => [sim.0, sim.1, real.0, real.1],
    };
    let er = word_sub(&tr_or_challenge(pk, ct, &points, ctx, j), &es);
    let zr = w + scalar(&er) * r;
    match bit {
        Bit::Zero => SigOr { p: points, e: [er, es], z: [zr, zs] },
        Bit::One => SigOr { p: points, e: [es, er], z: [zs, zr] },
    }
}

fn tr_sig_or_verify(pf: &SigOr, pk: &ProjectivePoint, ct: &Ct, ctx: &Word, j: u32) -> Result<(), TrFail> {
    let g = ProjectivePoint::GENERATOR;
    let ch = tr_or_challenge(pk, ct, &pf.p, ctx, j);
    let [a0, b0, a1, b1] = pf.p;
    let [e0, e1] = pf.e;
    let [z0, z1] = pf.z;
    let d = ct.1 - g;
    let tests = [
        (z0, g, a0, e0, ct.0),
        (z0, *pk, b0, e0, ct.1),
        (z1, g, a1, e1, ct.0),
        (z1, *pk, b1, e1, d),
    ];
    let valid = word_add(&e0, &e1) == ch && tests.iter().all(|(z, p, a, e, q)| tr_eq_holds(z, p, a, e, q));
    if valid { Ok(()) } else { Err(TrFail::BadProof) }
}

fn tr_nonce(base: &Word, i: u64) -> Scalar {
    scalar(&word_hash(base, &nat(i)))
}

/// ct minus the sum of 2^i times bit i.
fn tr_range_rest(bits: &[Ct], ct: &Ct) -> Option<Ct> {
    bits.split_last().map(|(last, init)| {
        let total = init.iter().rev().fold(*last, |acc, b| ct_add(&ct_add(&acc, &acc), b));
        ct_sub(ct, &total)
    })
}

/// The low n bits of v, as C build.
fn tr_range_build(pk: &ProjectivePoint, ct: &Ct, v: u64, r: &Scalar, base: &Word, ctx: &Word) -> Option<Range> {
    let parts: Vec<(Scalar, Ct, SigOr)> = (0..TR_BITS)
        .map(|i| {
            let ri = tr_nonce(base, u64::from(i));
            let bit = bit_of(v, i);
            let c = ct_enc_s(pk, &bit_scalar(bit), &ri);
            (ri, c, tr_sig_or_prove(pk, &c, bit, &ri, ctx, i))
        })
        .collect();
    let t = parts.iter().rev().fold(Scalar::ZERO, |acc, (ri, _, _)| acc + acc + ri);
    let bits: Vec<Ct> = parts.iter().map(|(_, c, _)| *c).collect();
    let proofs: Vec<SigOr> = parts.iter().map(|(_, _, p)| *p).collect();
    let d = tr_range_rest(&bits, ct)?;
    let total = tr_sig_rand_prove(pk, &d, &Scalar::ZERO, &(*r - t), ctx);
    Some(Range { bits, proofs, total })
}

fn tr_range_verify(pf: &Range, pk: &ProjectivePoint, ct: &Ct, ctx: &Word) -> Result<(), TrFail> {
    let n = usize::try_from(TR_BITS).map_err(|_| TrFail::Refused)?;
    let sized = pf.bits.len() == n && pf.proofs.len() == n;
    let ok_size = if sized { Ok(()) } else { Err(TrFail::Refused) };
    ok_size?;
    (0..TR_BITS)
        .zip(pf.proofs.iter().zip(pf.bits.iter()))
        .try_for_each(|(i, (p, b))| tr_sig_or_verify(p, pk, b, ctx, i))?;
    let rest = tr_range_rest(&pf.bits, ct).ok_or(TrFail::Refused)?;
    tr_sig_rand_verify(&pf.total, pk, &rest, &Scalar::ZERO, ctx)
}

/// Part 0 binds K, part 1 binds O.
fn tr_same_part(st: &TrSt, i: u32) -> (ProjectivePoint, Ct) {
    let (key, q) = if i == 0 { (st.key_k, st.q_k) } else { (st.key_o, st.q_o) };
    (st.key_h - key, Ct(st.q_h.0, st.q_h.1 - q.1))
}

fn tr_rest_part(st: &TrSt, rest: &Ct) -> (ProjectivePoint, Ct) {
    let d = ct_sub(&ct_sub(&st.own_h, &st.q_h), rest);
    (d.0, Ct(st.key_h, d.1))
}

fn tr_contexts(ctx: &Word) -> [Word; 3] {
    [TR_TAG, TR_Q_TAG, TR_REST_TAG].map(|tag| word_hash(&word(tag), ctx))
}

/// C transfer_prove: the structured proof, None out of range.
fn tr_transfer_prove(st: &TrSt, q: u64, r: &Word, mu: u64, x_h: &Word, seed: &Word) -> Option<TrProof> {
    let in_range = q <= mu && mu < 1 << 32;
    let fits = if in_range { tr_check_statement(st).ok() } else { None };
    fits?;
    let [sctx, qctx, rctx] = tr_contexts(&st.ctx);
    let base = chain(word(TR_NONCE_TAG), &[*seed, st.ctx, nat(q), *r, nat(mu), *x_h]);
    let same = [0, 1].map(|i| {
        let (k, c) = tr_same_part(st, i);
        tr_sig_rand_prove(&k, &c, &Scalar::ZERO, &scalar(r), &sctx)
    });
    let q_bits = tr_range_build(&st.key_h, &st.q_h, q, &scalar(r), &word_hash(&base, &word(TR_Q_TAG)), &qctx)?;
    let t = tr_nonce(&base, 0);
    let rest = ct_enc_s(&st.key_h, &(Scalar::from(mu) - Scalar::from(q)), &t);
    let (rk, rc) = tr_rest_part(st, &rest);
    let rest_key = tr_sig_rand_prove(&rk, &rc, &Scalar::ZERO, &scalar(x_h), &sctx);
    let rest_base = word_hash(&base, &word(TR_REST_TAG));
    let rest_bits = tr_range_build(&st.key_h, &rest, mu.wrapping_sub(q), &t, &rest_base, &rctx)?;
    Some(TrProof { same, q_bits, rest, rest_key, rest_bits })
}

/// C transfer_verify.
fn tr_transfer_verify(pf: &TrProof, st: &TrSt) -> Result<(), TrFail> {
    tr_check_statement(st)?;
    let [sctx, qctx, rctx] = tr_contexts(&st.ctx);
    [0, 1].iter().zip(pf.same.iter()).try_for_each(|(i, d)| {
        let (k, c) = tr_same_part(st, *i);
        tr_sig_rand_verify(d, &k, &c, &Scalar::ZERO, &sctx)
    })?;
    tr_range_verify(&pf.q_bits, &st.key_h, &st.q_h, &qctx)?;
    let (rk, rc) = tr_rest_part(st, &pf.rest);
    tr_sig_rand_verify(&pf.rest_key, &rk, &rc, &Scalar::ZERO, &sctx)?;
    tr_range_verify(&pf.rest_bits, &st.key_h, &pf.rest, &rctx)
}

fn trw_dleq_put(pf: &Dleq) -> Vec<Word> {
    [pt_words(&[pf.a, pf.b]), vec![scalar_word(&pf.z)]].concat()
}

fn trw_or_put(pf: &SigOr) -> Vec<Word> {
    let [e0, e1] = pf.e;
    let [z0, z1] = &pf.z;
    let tail = [e0, e1, scalar_word(z0), scalar_word(z1)];
    [pt_words(&pf.p), tail.to_vec()].concat()
}

fn trw_range_put(pf: &Range) -> Vec<Word> {
    [
        pf.bits.iter().flat_map(ct_words).collect::<Vec<Word>>(),
        pf.proofs.iter().flat_map(trw_or_put).collect(),
        trw_dleq_put(&pf.total),
    ]
    .concat()
}

/// 1053 words, in front/trwire.c put order.
fn trw_proof_put(pf: &TrProof) -> Vec<Word> {
    let [same0, same1] = &pf.same;
    [
        trw_dleq_put(same0),
        trw_dleq_put(same1),
        trw_range_put(&pf.q_bits),
        ct_words(&pf.rest),
        trw_dleq_put(&pf.rest_key),
        trw_range_put(&pf.rest_bits),
    ]
    .concat()
}

fn trw_points_get(words: &[Word]) -> Option<Vec<ProjectivePoint>> {
    words.chunks(2).map(|c| c.first().zip(c.get(1)).and_then(|(x, y)| point_of(x, y))).collect()
}

fn trw_ct_get(words: &[Word]) -> Option<Ct> {
    let p = trw_points_get(words)?;
    p.first().zip(p.get(1)).map(|(a, b)| Ct(*a, *b)).filter(|_| p.len() == 2)
}

fn trw_dleq_get(words: &[Word]) -> Option<Dleq> {
    let p = trw_points_get(words.get(0..4)?)?;
    Some(Dleq { a: *p.first()?, b: *p.get(1)?, z: scalar(words.get(4)?) })
}

fn trw_or_get(words: &[Word]) -> Option<SigOr> {
    let p = <[ProjectivePoint; 4]>::try_from(trw_points_get(words.get(0..8)?)?).ok()?;
    let w = words.get(8..12)?;
    Some(SigOr {
        p,
        e: [*w.first()?, *w.get(1)?],
        z: [scalar(w.get(2)?), scalar(w.get(3)?)],
    })
}

fn trw_range_get(words: &[Word]) -> Option<Range> {
    let bits = words.get(0..128)?.chunks(4).map(trw_ct_get).collect::<Option<Vec<Ct>>>()?;
    let proofs = words.get(128..512)?.chunks(12).map(trw_or_get).collect::<Option<Vec<SigOr>>>()?;
    Some(Range { bits, proofs, total: trw_dleq_get(words.get(512..517)?)? })
}

const JR_TAG: &[u8] = b"tranche-joint";
const JR_F_TAG: &[u8] = b"jrf";
const JR_Y_TAG: &[u8] = b"jry";
const JR_G_TAG: &[u8] = b"jrg";
const JR_NONCE_TAG: &[u8] = b"jrw";
const GATE_LEN: usize = 533;

/// A joint refusal: JR_REFUSED, JR_BAD_PROOF or JR_CLOSED.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum JrFail {
    Refused,
    BadProof,
    Closed,
}

impl From<TrFail> for JrFail {
    fn from(f: TrFail) -> Self {
        match f {
            TrFail::Refused => JrFail::Refused,
            TrFail::BadProof => JrFail::BadProof,
        }
    }
}

/// An OR atom (b1, p1, b2, p2): the same secret x with p1 = x b1, p2 = x b2.
type Atom = [ProjectivePoint; 4];

/// A disjunction of conjunctions of atoms.
type Statement = Vec<Vec<Atom>>;

/// An OR proof: one challenge per branch and one (a, b, z) per atom.
#[derive(Clone)]
struct OrPf {
    es: Vec<Word>,
    atoms: Vec<Vec<Dleq>>,
}

/// The admission table of the classes.
#[derive(Clone)]
struct Table {
    juris: Vec<u64>,
    status: Vec<u64>,
    admit: Vec<Vec<u64>>,
    cap: Vec<Vec<u64>>,
}

fn cell(m: &[Vec<u64>], a: usize, b: usize) -> Option<u64> {
    m.get(a).and_then(|r| r.get(b)).copied()
}

/// The joint context of jr_setup.
#[derive(Clone)]
struct Cx {
    j: ProjectivePoint,
    mh: Scalar,
    mk: Scalar,
    mu: Scalar,
    qj: Ct,
    caps: Vec<u64>,
    gens: [ProjectivePoint; 3],
    cg: Word,
    cf: Word,
    cy: Word,
}

/// Message 1: the cap gates, the class ciphertexts and the F proof.
#[derive(Clone)]
struct M1 {
    gates: Vec<Range>,
    fs: Vec<Ct>,
    fp: OrPf,
}

/// Message 2: Y, the Y proof, the share D and its proof.
#[derive(Clone)]
struct M2 {
    y: Ct,
    yp: OrPf,
    d: ProjectivePoint,
    dp: Dleq,
}

/// Message 3 (and a share): the point D and its proof.
#[derive(Clone)]
struct M3 {
    d: ProjectivePoint,
    dp: Dleq,
}

fn nat_us(i: usize) -> Word {
    word(&i.to_be_bytes())
}

fn ct_zero() -> Ct {
    Ct(ProjectivePoint::IDENTITY, ProjectivePoint::IDENTITY)
}

fn jr_eq(z: &Scalar, b: &ProjectivePoint, a: &ProjectivePoint, e: &Scalar, p: &ProjectivePoint) -> bool {
    *b * z == *a + *p * e
}

fn jr_sim(b: &ProjectivePoint, p: &ProjectivePoint, e: &Scalar, z: &Scalar) -> ProjectivePoint {
    *b * z - *p * e
}

fn jr_nonce(base: &Word, i: usize) -> Scalar {
    scalar(&word_hash(base, &nat_us(i)))
}

fn jr_nonce_base(seed: &Word, ctx: &Word, x: &Word, y: &Word, cls: usize) -> Word {
    chain(word(JR_NONCE_TAG), &[*seed, *ctx, *x, *y, nat_us(cls)])
}

fn jr_caps(table: &Table) -> Option<Vec<u64>> {
    let c = table.juris.len();
    let admitted: Vec<u64> = (0..c)
        .flat_map(|a| (0..c).map(move |b| (a, b)))
        .filter(|(a, b)| cell(&table.admit, *a, *b).is_some_and(|v| v != 0))
        .map(|(a, b)| cell(&table.cap, a, b))
        .collect::<Option<Vec<u64>>>()?;
    let caps: Vec<u64> = admitted.into_iter().collect::<std::collections::BTreeSet<u64>>().into_iter().collect();
    let valid = 0 < c && c <= 8 && caps.len() <= 8 && caps.iter().all(|v| *v < 1 << 32);
    Some(caps).filter(|_| valid)
}

fn jr_setup(table: &Table, st: &TrSt) -> Option<Cx> {
    let caps = jr_caps(table).filter(|_| st.q_h.0 == st.q_k.0)?;
    let (kh, kk) = (st.key_h, st.key_k);
    let m_of = |last: &ProjectivePoint| scalar(&chain(word(JR_TAG), &pt_words(&[kh, kk, *last])));
    let (mh, mk) = (m_of(&kh), m_of(&kk));
    let j = kh * mh + kk * mk;
    let mu = mh + mk;
    let gens = [tag_point(TAG_G1)?, tag_point(TAG_G2)?, tag_point(TAG_H)?];
    let degenerate = mu == Scalar::ZERO || j == ProjectivePoint::IDENTITY;
    Some(Cx {
        j,
        mh,
        mk,
        mu,
        qj: Ct(st.q_h.0, st.q_h.1 * mh + st.q_k.1 * mk),
        caps,
        gens,
        cg: word_hash(&word(JR_G_TAG), &st.ctx),
        cf: word_hash(&word(JR_F_TAG), &st.ctx),
        cy: word_hash(&word(JR_Y_TAG), &st.ctx),
    })
    .filter(|_| !degenerate)
}

fn jr_or_challenge(st: &Statement, pf: &[Vec<Dleq>], ctx: &Word) -> Scalar {
    let words: Vec<Word> = st
        .iter()
        .zip(pf.iter())
        .flat_map(|(branch, atoms)| {
            branch.iter().zip(atoms.iter()).flat_map(|(&[b1, p1, b2, p2], d)| {
                pt_words(&[b1, p1, b2, p2, d.a, d.b])
            })
        })
        .collect();
    scalar(&chain(*ctx, &words))
}

fn jr_or_atom(atom: &Atom, w: Scalar, e: Option<&Scalar>) -> Dleq {
    let [b1, p1, b2, p2] = atom;
    e.map_or(Dleq { a: *b1 * w, b: *b2 * w, z: w }, |e| Dleq {
        a: jr_sim(b1, p1, e, &w),
        b: jr_sim(b2, p2, e, &w),
        z: w,
    })
}

fn jr_or_prove(st: &Statement, real: usize, secrets: &[Scalar], base: &Word, ctx: &Word) -> Option<OrPf> {
    let k = st.first()?.len();
    let branches: Vec<(Scalar, Vec<Dleq>)> = st
        .iter()
        .enumerate()
        .map(|(i, branch)| {
            let d: usize = (0..i).map(|a| if a == real { k } else { k + 1 }).sum();
            let sim = Some(jr_nonce(base, d)).filter(|_| i != real);
            let start = if i == real { d } else { d + 1 };
            let atoms = branch
                .iter()
                .enumerate()
                .map(|(j, atom)| jr_or_atom(atom, jr_nonce(base, start + j), sim.as_ref()))
                .collect();
            (sim.unwrap_or(Scalar::ZERO), atoms)
        })
        .collect();
    let atoms: Vec<Vec<Dleq>> = branches.iter().map(|(_, a)| a.clone()).collect();
    let sum = branches.iter().fold(Scalar::ZERO, |acc, (e, _)| acc + e);
    let er = jr_or_challenge(st, &atoms, ctx) - sum;
    let es = branches.iter().enumerate().map(|(i, (e, _))| scalar_word(if i == real { &er } else { e })).collect();
    let out = atoms
        .iter()
        .enumerate()
        .map(|(i, branch)| {
            branch
                .iter()
                .enumerate()
                .map(|(j, d)| {
                    let z = if i == real { secrets.get(j).map(|x| d.z + er * x) } else { Some(d.z) };
                    z.map(|z| Dleq { a: d.a, b: d.b, z })
                })
                .collect::<Option<Vec<Dleq>>>()
        })
        .collect::<Option<Vec<Vec<Dleq>>>>()?;
    Some(OrPf { es, atoms: out })
}

fn jr_or_verify(st: &Statement, pf: &OrPf, ctx: &Word) -> Result<(), JrFail> {
    let es: Option<Vec<Scalar>> =
        pf.es.iter().map(|w| Option::from(Scalar::from_repr(FieldBytes::from(w.0)))).collect();
    let good = es.is_some_and(|es| {
        let sum = es.iter().fold(Scalar::ZERO, |acc, e| acc + e);
        sum == jr_or_challenge(st, &pf.atoms, ctx)
            && st.iter().zip(pf.atoms.iter()).zip(es.iter()).all(|((branch, atoms), e)| {
                branch.iter().zip(atoms.iter()).all(|([b1, p1, b2, p2], d)| {
                    jr_eq(&d.z, b1, &d.a, e, p1) && jr_eq(&d.z, b2, &d.b, e, p2)
                })
            })
    });
    if good { Ok(()) } else { Err(JrFail::BadProof) }
}

fn jr_class_atom(com: &ProjectivePoint, table: &Table, cx: &Cx, a: usize) -> Option<Atom> {
    let [g1, g2, h] = cx.gens;
    let juris = Scalar::from(*table.juris.get(a)?);
    let status = Scalar::from(*table.status.get(a)?);
    let inf = ProjectivePoint::IDENTITY;
    Some([h, *com - g1 * juris - g2 * status, inf, inf])
}

fn jr_zero_atom(ct: &Ct, cx: &Cx) -> Atom {
    [ProjectivePoint::GENERATOR, ct.0, cx.j, ct.1]
}

/// Bit 32 of the gate of the cap of (a, b), the zero ciphertext when not admitted.
fn jr_gate_bit(gates: &[Range], table: &Table, cx: &Cx, a: usize, b: usize) -> Option<Ct> {
    let admitted = cell(&table.admit, a, b)? != 0;
    let gate = |cap: u64| {
        let i = cx.caps.iter().position(|v| *v == cap)?;
        gates.get(i)?.bits.get(32).copied()
    };
    if admitted { gate(cell(&table.cap, a, b)?) } else { Some(ct_zero()) }
}

fn jr_f_statement(gates: &[Range], fs: &[Ct], table: &Table, st: &TrSt, cx: &Cx) -> Option<Statement> {
    (0..fs.len())
        .map(|a| {
            let zeros = fs
                .iter()
                .enumerate()
                .map(|(b, f)| jr_gate_bit(gates, table, cx, a, b).map(|g| jr_zero_atom(&ct_sub(f, &g), cx)))
                .collect::<Option<Vec<Atom>>>()?;
            jr_class_atom(&st.com_h, table, cx, a).map(|c| [vec![c], zeros].concat())
        })
        .collect()
}

fn jr_y_statement(fs: &[Ct], y: &Ct, table: &Table, st: &TrSt, cx: &Cx) -> Option<Statement> {
    fs.iter()
        .enumerate()
        .map(|(b, f)| jr_class_atom(&st.com_k, table, cx, b).map(|c| vec![c, jr_zero_atom(&ct_sub(y, f), cx)]))
        .collect()
}

/// mu times the weighted bits, plus Qj, minus mu (cap + 2^32) G.
fn jr_gate_cipher(bits: &[Ct], cx: &Cx, cap: u64) -> Option<Ct> {
    let weighted = ct_sub(&ct_zero(), &tr_range_rest(bits, &ct_zero())?);
    let acc = ct_add(&ct_scale(&weighted, &cx.mu), &cx.qj);
    let k = cx.mu * (Scalar::from(cap) + Scalar::from(1u64 << 32));
    Some(Ct(acc.0, acc.1 - ProjectivePoint::GENERATOR * k))
}

fn jr_make_share(y: &Ct, key: &ProjectivePoint, mu: &Scalar, x: &Scalar, ctx: &Word) -> M3 {
    let t = *mu * x;
    let d = y.0 * t;
    M3 { d, dp: tr_sig_rand_prove(&y.0, &Ct(*key * mu, d), &Scalar::ZERO, &t, ctx) }
}

fn jr_check_share(d: &ProjectivePoint, pf: &Dleq, y: &Ct, key: &ProjectivePoint, mu: &Scalar, ctx: &Word) -> Result<(), JrFail> {
    tr_sig_rand_verify(pf, &y.0, &Ct(*key * mu, *d), &Scalar::ZERO, ctx).map_err(JrFail::from)
}

fn jr_check_gate(gate: &Range, slot: u32, cap: u64, cx: &Cx) -> Result<(), JrFail> {
    (slot..)
        .zip(gate.proofs.iter().zip(gate.bits.iter()))
        .try_for_each(|(s, (pf, ct))| tr_sig_or_verify(pf, &cx.j, ct, &cx.cg, s))?;
    jr_gate_cipher(&gate.bits, cx, cap)
        .ok_or(TrFail::Refused)
        .and_then(|c| tr_sig_rand_verify(&gate.total, &cx.j, &c, &Scalar::ZERO, &cx.cg))
        .map_err(JrFail::from)
}

fn jr_check_m1(m1: &M1, table: &Table, st: &TrSt, cx: &Cx) -> Result<(), JrFail> {
    (0u32..)
        .step_by(33)
        .zip(m1.gates.iter())
        .zip(cx.caps.iter())
        .try_for_each(|((slot, gate), cap)| jr_check_gate(gate, slot, *cap, cx))?;
    jr_f_statement(&m1.gates, &m1.fs, table, st, cx)
        .ok_or(JrFail::Refused)
        .and_then(|f| jr_or_verify(&f, &m1.fp, &cx.cf))
}

fn jr_check_m2(m1: &M1, m2: &M2, table: &Table, st: &TrSt, cx: &Cx) -> Result<(), JrFail> {
    jr_y_statement(&m1.fs, &m2.y, table, st, cx)
        .ok_or(JrFail::Refused)
        .and_then(|y| jr_or_verify(&y, &m2.yp, &cx.cy))?;
    jr_check_share(&m2.d, &m2.dp, &m2.y, &st.key_k, &cx.mk, &cx.cy)
}

fn jr_or_words(pf: &OrPf) -> Vec<Word> {
    [pf.es.clone(), pf.atoms.iter().flatten().flat_map(trw_dleq_put).collect()].concat()
}

fn jr_or_get(w: &[Word], n: usize, k: usize) -> Option<OrPf> {
    let size = n.checked_mul(k)?.checked_mul(5)?;
    let body = w.get(n..n.checked_add(size)?)?;
    let ds = body.chunks(5).map(trw_dleq_get).collect::<Option<Vec<Dleq>>>()?;
    Some(OrPf { es: w.get(0..n)?.to_vec(), atoms: ds.chunks(k.max(1)).map(<[Dleq]>::to_vec).collect() })
}

fn jr_gate_get(w: &[Word]) -> Option<Range> {
    let bits = w.get(0..132)?.chunks(4).map(trw_ct_get).collect::<Option<Vec<Ct>>>()?;
    let proofs = w.get(132..528)?.chunks(12).map(trw_or_get).collect::<Option<Vec<SigOr>>>()?;
    Some(Range { bits, proofs, total: trw_dleq_get(w.get(528..GATE_LEN)?)? })
}

fn jr_m1_words(m1: &M1) -> Vec<Word> {
    [
        m1.gates.iter().flat_map(trw_range_put).collect::<Vec<Word>>(),
        m1.fs.iter().flat_map(ct_words).collect(),
        jr_or_words(&m1.fp),
    ]
    .concat()
}

fn jr_m1_get(w: &[Word], c: usize, m: usize) -> Option<M1> {
    let start = GATE_LEN.checked_mul(m)?;
    let mid = start.checked_add(c.checked_mul(4)?)?;
    let gates = w.get(0..start)?.chunks(GATE_LEN).map(jr_gate_get).collect::<Option<Vec<Range>>>()?;
    let fs = w.get(start..mid)?.chunks(4).map(trw_ct_get).collect::<Option<Vec<Ct>>>()?;
    Some(M1 { gates, fs, fp: jr_or_get(w.get(mid..)?, c, c.checked_add(1)?)? })
}

fn jr_m2_words(m2: &M2) -> Vec<Word> {
    [ct_words(&m2.y), jr_or_words(&m2.yp), pt_words(&[m2.d]), trw_dleq_put(&m2.dp)].concat()
}

fn jr_m2_get(w: &[Word], c: usize) -> Option<M2> {
    let end = c.checked_mul(11)?.checked_add(4)?;
    Some(M2 {
        y: trw_ct_get(w.get(0..4)?)?,
        yp: jr_or_get(w.get(4..end)?, c, 2)?,
        d: point_of(w.get(end)?, w.get(end.checked_add(1)?)?)?,
        dp: trw_dleq_get(w.get(end.checked_add(2)?..end.checked_add(7)?)?)?,
    })
}

fn jr_m3_words(m3: &M3) -> Vec<Word> {
    [pt_words(&[m3.d]), trw_dleq_put(&m3.dp)].concat()
}

fn jr_m3_get(w: &[Word]) -> Option<M3> {
    Some(M3 { d: point_of(w.first()?, w.get(1)?)?, dp: trw_dleq_get(w.get(2..)?)? })
}

const JR_AUTH_TAG: &[u8] = b"cairn-auth";

/// The result of schnorr_verify.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Auth {
    Ok,
    Refused,
    BadSig,
}

/// 533 m + 4 c + c + 5 c (c + 1), the M1 size.
fn jr_m1_size(c: usize, m: usize) -> Option<usize> {
    let fp = c.checked_mul(c.checked_add(1)?)?.checked_mul(5)?;
    GATE_LEN.checked_mul(m)?.checked_add(c.checked_mul(5)?)?.checked_add(fp)
}

fn jr_send_gate(cx: &Cx, base: &Word, q: u64, r: &Word, j: usize) -> Option<Range> {
    let cap = *cx.caps.get(j)?;
    let w = (cap + (1 << 32)).checked_sub(q)?;
    let slot = j.checked_mul(33)?;
    let parts: Vec<(Scalar, Ct, SigOr)> = (0u32..33)
        .zip(slot..)
        .map(|(i, s)| {
            let si = jr_nonce(base, s);
            let bit = bit_of(w, i);
            let c = ct_enc_s(&cx.j, &bit_scalar(bit), &si);
            u32::try_from(s).ok().map(|s32| (si, c, tr_sig_or_prove(&cx.j, &c, bit, &si, &cx.cg, s32)))
        })
        .collect::<Option<Vec<(Scalar, Ct, SigOr)>>>()?;
    let sum = parts.iter().rev().fold(Scalar::ZERO, |acc, (si, _, _)| acc + acc + si);
    let t = cx.mu * sum + scalar(r);
    let bits: Vec<Ct> = parts.iter().map(|(_, c, _)| *c).collect();
    let proofs: Vec<SigOr> = parts.iter().map(|(_, _, p)| *p).collect();
    let total = jr_gate_cipher(&bits, cx, cap)?;
    Some(Range { bits, proofs, total: tr_sig_rand_prove(&cx.j, &total, &Scalar::ZERO, &t, &cx.cg) })
}

/// jrSend host path: serialized M1, or None on refusal.
fn jr_send(table: &Table, st: &TrSt, q: u64, r: &Word, a: usize, r_h: &Word, seed: &Word) -> Option<Vec<Word>> {
    let c = table.juris.len();
    let cx = jr_setup(table, st).filter(|_| q < 1 << 32 && a < c)?;
    let base = jr_nonce_base(seed, &st.ctx, &nat(q), r, a);
    let gates = (0..cx.caps.len()).map(|j| jr_send_gate(&cx, &base, q, r, j)).collect::<Option<Vec<Range>>>()?;
    let xs: Vec<Scalar> = (0..c).map(|b| jr_nonce(&base, 512 + b)).collect();
    let fs = xs
        .iter()
        .enumerate()
        .map(|(b, x)| jr_gate_bit(&gates, table, &cx, a, b).map(|g| ct_add(&ct_enc_s(&cx.j, &Scalar::ZERO, x), &g)))
        .collect::<Option<Vec<Ct>>>()?;
    let fst = jr_f_statement(&gates, &fs, table, st, &cx)?;
    let secrets = [vec![scalar(r_h)], xs].concat();
    let fp = jr_or_prove(&fst, a, &secrets, &word_hash(&base, &word(JR_F_TAG)), &cx.cf)?;
    Some(jr_m1_words(&M1 { gates, fs, fp }))
}

/// jrSelect host path: serialized M2, or None on refusal.
fn jr_select(table: &Table, st: &TrSt, words1: &[Word], b: usize, r_k: &Word, x_k: &Word, seed: &Word) -> Option<Vec<Word>> {
    let c = table.juris.len();
    let cx = jr_setup(table, st)?;
    let m = cx.caps.len();
    let size = jr_m1_size(c, m)?;
    let m1 = jr_m1_get(words1, c, m).filter(|_| b < c && words1.len() == size)?;
    jr_check_m1(&m1, table, st, &cx).ok()?;
    let base = jr_nonce_base(seed, &st.ctx, r_k, x_k, b);
    let x = jr_nonce(&base, 0);
    let y = ct_add(m1.fs.get(b)?, &ct_enc_s(&cx.j, &Scalar::ZERO, &x));
    let yst = jr_y_statement(&m1.fs, &y, table, st, &cx)?;
    let yp = jr_or_prove(&yst, b, &[scalar(r_k), x], &word_hash(&base, &word(JR_Y_TAG)), &cx.cy)?;
    let share = jr_make_share(&y, &st.key_k, &cx.mk, &scalar(x_k), &cx.cy);
    Some(jr_m2_words(&M2 { y, yp, d: share.d, dp: share.dp }))
}

fn jr_decode_pair(table: &Table, st: &TrSt, words1: &[Word], words2: &[Word]) -> Option<(Cx, M1, M2)> {
    let cx = jr_setup(table, st)?;
    let (c, m) = (table.juris.len(), cx.caps.len());
    let sized = words1.len() == jr_m1_size(c, m)? && words2.len() == c.checked_mul(11)?.checked_add(11)?;
    let m1 = jr_m1_get(words1, c, m).filter(|_| sized)?;
    jr_m2_get(words2, c).map(|m2| (cx, m1, m2))
}

fn jr_outcome(m2: &M2, dh: &ProjectivePoint) -> Result<(), JrFail> {
    if m2.y.1 - dh - m2.d == ProjectivePoint::GENERATOR { Ok(()) } else { Err(JrFail::Closed) }
}

/// jrOpen: M3 words when open, no words when closed, or None on failure.
fn jr_open(table: &Table, st: &TrSt, words1: &[Word], words2: &[Word], x_h: &Word) -> Option<Vec<Word>> {
    let (cx, m1, m2) = jr_decode_pair(table, st, words1, words2)?;
    jr_check_m1(&m1, table, st, &cx).and_then(|()| jr_check_m2(&m1, &m2, table, st, &cx)).ok()?;
    let m3 = jr_make_share(&m2.y, &st.key_h, &cx.mh, &scalar(x_h), &cx.cy);
    Some(jr_outcome(&m2, &m3.d).map_or(Vec::new(), |()| jr_m3_words(&m3)))
}

/// The C jointr_verify result, from canonical serialized messages.
fn jointr_verify(table: &Table, st: &TrSt, words1: &[Word], words2: &[Word], words3: &[Word]) -> Result<(), JrFail> {
    let (cx, m1, m2) = jr_decode_pair(table, st, words1, words2).ok_or(JrFail::Refused)?;
    let m3 = jr_m3_get(words3).filter(|_| words3.len() == 7).ok_or(JrFail::Refused)?;
    jr_check_m1(&m1, table, st, &cx)?;
    jr_check_m2(&m1, &m2, table, st, &cx)?;
    jr_check_share(&m3.d, &m3.dp, &m2.y, &st.key_h, &cx.mh, &cx.cy)?;
    jr_outcome(&m2, &m3.d)
}

fn jr_send_words(table: &Table, a: usize, st: &TrSt, q: u64, secrets: &[Word]) -> Option<Vec<Word>> {
    match secrets {
        [r, r_h, seed] => jr_send(table, st, q, r, a, r_h, seed),
        _ => None,
    }
}

fn jr_select_words(table: &Table, b: usize, st: &TrSt, m1: &[Word], secrets: &[Word]) -> Option<Vec<Word>> {
    match secrets {
        [r_k, x_k, seed] => jr_select(table, st, m1, b, r_k, x_k, seed),
        _ => None,
    }
}

fn jr_open_words(table: &Table, st: &TrSt, m1: &[Word], m2: &[Word], secrets: &[Word]) -> Option<Vec<Word>> {
    match secrets {
        [x_h] => jr_open(table, st, m1, m2, x_h),
        _ => None,
    }
}

/// frost.c verification of (rx, z) and message (head, e).
fn schnorr_verify(px: &Word, sig: &[Word], head: &Word, e: &Word) -> Auth {
    let parts = sig.first().zip(sig.get(1)).filter(|_| sig.len() == 2);
    parts
        .and_then(|(rx, zw)| {
            let z = Option::<Scalar>::from(Scalar::from_repr(FieldBytes::from(zw.0)))?;
            let (p, r) = (lift_x(px)?, lift_x(rx)?);
            let c = scalar(&chain(word(JR_AUTH_TAG), &[*px, *rx, *head, *e]));
            Some(if ProjectivePoint::GENERATOR * z == r + p * c { Auth::Ok } else { Auth::BadSig })
        })
        .unwrap_or(Auth::Refused)
}

// --- Part 4: the TR wire tail and the guest closure (Python rows 496-540, 1086-1367) ---

const TAG_TRANSFER: &[u8] = b"tranche-transfer";
const MEASURE_CAP: usize = 1024;
const RING_MAX: usize = 28;
const SIG_GOOD: [U256; 2] = [
    U256::from_be_hex("6a03cf6d9fad0d9353aa809e4d0f3ff5e655af314ededaf5c3edda4b6c18ae8f"),
    U256::from_be_hex("d84f9b49757cc5be7b461f35bb26528476865ed3f55a4a8ad851b05e8a19185c"),
];
const SIG_NIL: [U256; 2] = [
    U256::from_be_hex("e8c4b7791a89528519ea87f22a6ba9f1ce02b2f2d92c817e1f235814cf0dd173"),
    U256::from_be_hex("7ebd587a750312bc5865fa39d7fe685acb69e44577f0dfedc5901d1a9a8cfd04"),
];

/// Decode a TR proof: the exact length and the points (no validity check).
fn trw_proof_get(words: &[Word]) -> Option<TrProof> {
    (words.len() == TRW_PROOF_LEN).then_some(())?;
    Some(TrProof {
        same: [trw_dleq_get(words.get(0..5)?)?, trw_dleq_get(words.get(5..10)?)?],
        q_bits: trw_range_get(words.get(10..527)?)?,
        rest: trw_ct_get(words.get(527..531)?)?,
        rest_key: trw_dleq_get(words.get(531..536)?)?,
        rest_bits: trw_range_get(words.get(536..)?)?,
    })
}

/// The nine guest fields with the context word (eval.c tk_statement).
/// The points are on the curve by construction.
fn tr_statement(keys: [ProjectivePoint; 5], cts: [Ct; 4]) -> TrSt {
    let [key_h, key_k, key_o, com_h, com_k] = keys;
    let [q_h, q_k, q_o, own_h] = cts;
    let ctx = trw_ctx(&key_h, &key_k, &q_h, &q_k, &q_o);
    TrSt { key_h, key_k, key_o, com_h, com_k, q_h, q_k, q_o, own_h, ctx }
}

/// Guest transferProve st q mu [r, x_h, seed], some words or None.
fn tr_prove_words(st: &TrSt, q: u64, mu: u64, secrets: &[Word]) -> Option<Vec<Word>> {
    let [r, x_h, seed] = <[Word; 3]>::try_from(secrets).ok()?;
    tr_transfer_prove(st, q, &r, mu, &x_h, &seed).map(|pf| trw_proof_put(&pf))
}

/// Decode, then run the TR check. None on a bad wire or a host refusal.
fn tr_verify_words(words: &[Word], st: &TrSt) -> Option<Result<(), TrFail>> {
    trw_proof_get(words)
        .map(|pf| tr_transfer_verify(&pf, st))
        .filter(|r| *r != Err(TrFail::Refused))
}

fn tr_fixture_statement() -> Option<TrSt> {
    let g = ProjectivePoint::GENERATOR;
    let [h, k, o] = [11u64, 13, 17].map(|x| g * Scalar::from(x));
    let [q_h, q_k, q_o] = [h, k, o].map(|p| ct_enc(&p, 5, 19));
    let com_h = claim_com(Scalar::from(2u64), Scalar::ONE, Scalar::from(23u64))?;
    let com_k = claim_com(Scalar::from(2u64), Scalar::ONE, Scalar::from(29u64))?;
    Some(tr_statement([h, k, o, com_h, com_k], [q_h, q_k, q_o, ct_enc(&h, 50, 37)]))
}

/// A guest exFail tag.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExFail {
    BadAttest,
    BadProof,
    BadSig,
    Full,
}

fn ex_tag(e: ExFail) -> &'static str {
    match e {
        ExFail::BadAttest => "badAttest",
        ExFail::BadProof => "badProof",
        ExFail::BadSig => "badSig",
        ExFail::Full => "full",
    }
}

/// A G2 identity. A bare identity has no signature (the empty tuple).
#[derive(Clone)]
struct Ident {
    key: ProjectivePoint,
    com: ProjectivePoint,
    ring: Vec<ProjectivePoint>,
    sig: Option<Sig>,
}

fn ident(id: Id) -> Ident {
    Ident { key: id.key, com: id.com, ring: id.ring, sig: Some(id.sig) }
}

/// RING: the keys of zkKey 0 and zkKey 1.
fn ring2() -> Vec<ProjectivePoint> {
    let g = ProjectivePoint::GENERATOR;
    vec![g * zk_key(0), g * zk_key(1)]
}

fn bare_of(x: u64, r: u64) -> Option<Ident> {
    claim_com(Scalar::from(2u64), Scalar::ONE, Scalar::from(r)).map(|com| Ident {
        key: ProjectivePoint::GENERATOR * Scalar::from(x),
        com,
        ring: ring2(),
        sig: None,
    })
}

/// The closed attestVerify path, with the signature length check.
/// A Python None (a refused input) and False both give false.
fn attest_verify(ring: &[ProjectivePoint], key: &ProjectivePoint, com: &ProjectivePoint, sig: Option<&Sig>) -> bool {
    let sized = (1..=RING_MAX).contains(&ring.len()) && ring.iter().all(|p| *p != ProjectivePoint::IDENTITY);
    sized
        .then_some(sig)
        .flatten()
        .filter(|s| s.s.len() == ring.len())
        .and_then(|s| {
            let ws = pt_words(ring);
            let (first, rest) = ws.split_first()?;
            let d = chain(*first, rest);
            let (kx, ky) = xy(key);
            let (cx, cy) = xy(com);
            let m = chain(kx, &[ky, cx, cy]);
            let g = ProjectivePoint::GENERATOR;
            let end = ring.iter().zip(&s.s).fold(s.c0, |c, (p, z)| challenge(&d, &m, &(g * z + *p * scalar(&c))));
            Some(end == s.c0)
        })
        .unwrap_or(false)
}

/// A class (jurisdiction, status) and a row of the transfer rule.
type Class = (u64, u64);

#[derive(Clone, Copy)]
struct Row {
    h: Class,
    k: Class,
    cap: u64,
}

/// The covenant fields that G2 reads.
struct Cov {
    issuers: Vec<ProjectivePoint>,
    key_open: ProjectivePoint,
    rows: Vec<Row>,
}

fn attested(cov: &Cov, id: &Ident) -> Result<(), ExFail> {
    let valid = attest_verify(&id.ring, &id.key, &id.com, id.sig.as_ref());
    let ring_in = id.ring.iter().all(|p| cov.issuers.contains(p));
    (valid && ring_in).then_some(()).ok_or(ExFail::BadAttest)
}

fn r_rule(h: Class, k: Class) -> Option<u64> {
    (h == (2, 1) && k == (2, 1)).then_some(100)
}

fn table_rows() -> Vec<Row> {
    let claims: Vec<Class> = [1u64, 2, 3].iter().flat_map(|j| [0u64, 1].map(|s| (*j, s))).collect();
    claims
        .iter()
        .flat_map(|h| claims.iter().filter_map(move |k| r_rule(*h, *k).map(|cap| Row { h: *h, k: *k, cap })))
        .collect()
}

fn rows_table(rows: &[Row]) -> Table {
    let classes = rows.iter().flat_map(|r| [r.h, r.k]).fold(Vec::new(), |acc: Vec<Class>, c| {
        if acc.contains(&c) {
            acc
        } else {
            [acc, vec![c]].concat()
        }
    });
    let cap = |h: &Class, k: &Class| rows.iter().rev().find(|r| r.h == *h && r.k == *k).map(|r| r.cap);
    let grid = |f: &dyn Fn(Option<u64>) -> u64| -> Vec<Vec<u64>> {
        classes.iter().map(|h| classes.iter().map(|k| f(cap(h, k))).collect()).collect()
    };
    Table {
        juris: classes.iter().map(|c| c.0).collect(),
        status: classes.iter().map(|c| c.1).collect(),
        admit: grid(&|c| u64::from(c.is_some())),
        cap: grid(&|c| c.unwrap_or(0)),
    }
}

fn covenant() -> Cov {
    Cov {
        issuers: ring2(),
        key_open: ProjectivePoint::GENERATOR * Scalar::from(17u64),
        rows: table_rows(),
    }
}

/// A holding: the identity, the own and public ciphertexts and the balance.
#[derive(Clone)]
struct Holding {
    id: Ident,
    own: Ct,
    publ: Ct,
    bal: Ct,
}

fn make_holding(id: Ident, own: Ct, publ: Ct) -> Holding {
    Holding { id, own, publ, bal: ct_zero() }
}

fn hold_h() -> Option<Holding> {
    let g = ProjectivePoint::GENERATOR;
    id_of(11, 23).map(|d| {
        make_holding(
            ident(d),
            ct_enc(&(g * Scalar::from(11u64)), 50, 37),
            ct_enc(&(g * Scalar::from(17u64)), 50, 37),
        )
    })
}

fn q_all() -> [Ct; 3] {
    [11u64, 13, 17].map(|x| ct_enc(&(ProjectivePoint::GENERATOR * Scalar::from(x)), 5, 19))
}

/// A measure: the holdings, the supply and the distributed amount.
#[derive(Clone)]
struct Measure {
    hs: Vec<Holding>,
    supply: u64,
    distributed: u64,
}

fn make_measure(hs: Vec<Holding>, supply: u64, distributed: u64) -> Result<Measure, ExFail> {
    (hs.len() <= MEASURE_CAP).then_some(Measure { hs, supply, distributed }).ok_or(ExFail::Full)
}

/// The four word lists of a transfer proof: TR, M1, M2 and M3.
#[derive(Clone, Default)]
struct Proof {
    pf: Vec<Word>,
    m1: Vec<Word>,
    m2: Vec<Word>,
    m3: Vec<Word>,
}

fn g_chain(table: &Table, st: &TrSt) -> Option<Proof> {
    let m1 = jr_send_words(table, 0, st, 5, &[19u64, 23, 31].map(nat))?;
    let m2 = jr_select_words(table, 0, st, &m1, &[29u64, 13, 41].map(nat))?;
    let m3 = jr_open_words(table, st, &m1, &m2, &[nat(11)])?;
    tr_prove_words(st, 5, 50, &[19u64, 11, 43].map(nat)).map(|pf| Proof { pf, m1, m2, m3 })
}

/// eval.c folds the last word first; the hash takes (acc, word).
fn words_digest(a: Word, words: &[Word]) -> Word {
    words.iter().rev().fold(a, |acc, w| word_hash(&acc, w))
}

fn tr_proof_digest(p: &Proof) -> Word {
    [&p.pf, &p.m1, &p.m2, &p.m3].iter().fold(word(&[]), |a, ws| words_digest(a, ws))
}

fn tr_digest(st: &TrSt) -> Word {
    let points = pt_words(&[st.key_h, st.key_k, st.key_o, st.com_h, st.com_k]);
    let ciphers = [st.q_h, st.q_k, st.q_o, st.own_h].iter().flat_map(ct_words).collect::<Vec<Word>>();
    [points, ciphers].concat().iter().fold(word(TAG_TRANSFER), |acc, w| word_hash(&acc, w))
}

/// The own ciphertext of the last holding with this key.
fn tr_own(s: &Measure, key: &ProjectivePoint) -> Result<Ct, ExFail> {
    s.hs.iter().rev().find(|h| h.id.key == *key).map(|h| h.own).ok_or(ExFail::BadProof)
}

/// A transfer: the sender, the receiver, Q, the proof and the signature.
struct Tx<'a> {
    f: &'a Ident,
    k: &'a Ident,
    q: &'a [Ct; 3],
    proof: &'a Proof,
    sig: [Word; 2],
}

fn tr_st(cov: &Cov, t: &Tx, own: Ct) -> TrSt {
    let [q_h, q_k, q_o] = *t.q;
    tr_statement([t.f.key, t.k.key, cov.key_open, t.f.com, t.k.com], [q_h, q_k, q_o, own])
}

/// The checked ciphertext operations cannot fail: a Ct holds curve points only.
fn ct_move(fo: bool, fi: bool, c: &Ct, a: &Ct, b: &Ct) -> Ct {
    let d = if fo { ct_sub(c, a) } else { *c };
    if fi { ct_add(&d, b) } else { d }
}

fn tr_bag(kf: &ProjectivePoint, kt: &ProjectivePoint, q: &[Ct; 3], hs: &[Holding]) -> Vec<Holding> {
    let [q_h, q_k, q_o] = q;
    hs.iter()
        .map(|h| {
            let (fo, fi) = (h.id.key == *kf, h.id.key == *kt);
            Holding {
                id: h.id.clone(),
                own: ct_move(fo, fi, &h.own, q_h, q_k),
                publ: ct_move(fo, fi, &h.publ, q_o, q_o),
                bal: h.bal,
            }
        })
        .collect()
}

fn tr_new(s: &Measure, key: &ProjectivePoint) -> bool {
    !s.hs.iter().any(|h| h.id.key == *key)
}

fn tr_room(s: &Measure, key: &ProjectivePoint) -> bool {
    !tr_new(s, key) || s.hs.len() < MEASURE_CAP
}

fn tr_end(s: &Measure, id: &Ident, q: &[Ct; 3], hs: Vec<Holding>) -> Result<Measure, ExFail> {
    let [_, q_k, q_o] = *q;
    let new = tr_new(s, &id.key).then(|| make_holding(id.clone(), q_k, q_o));
    make_measure([hs, new.into_iter().collect()].concat(), s.supply, s.distributed)
}

/// None on a host refusal; else both the TR and the JR checks pass.
fn transfer_verify(table: &Table, st: &TrSt, proof: &Proof) -> Option<bool> {
    let tr = tr_verify_words(&proof.pf, st)?;
    let jr = jointr_verify(table, st, &proof.m1, &proof.m2, &proof.m3);
    (jr != Err(JrFail::Refused)).then_some(tr.is_ok() && jr.is_ok())
}

fn tr_check(cov: &Cov, s: &Measure, t: &Tx, st: &TrSt) -> Result<Measure, ExFail> {
    let auth = schnorr_verify(&xy(&t.f.key).0, &t.sig, &tr_digest(st), &tr_proof_digest(t.proof));
    match () {
        _ if auth != Auth::Ok => Err(ExFail::BadSig),
        _ if !tr_room(s, &t.k.key) => Err(ExFail::Full),
        _ if transfer_verify(&rows_table(&cov.rows), st, t.proof) != Some(true) => Err(ExFail::BadProof),
        _ => tr_end(s, t.k, t.q, tr_bag(&t.f.key, &t.k.key, t.q, &s.hs)),
    }
}

fn transfer(cov: &Cov, s: &Measure, t: &Tx) -> Result<Measure, ExFail> {
    attested(cov, t.f)
        .and_then(|()| attested(cov, t.k))
        .and_then(|()| tr_own(s, &t.f.key))
        .and_then(|own| tr_check(cov, s, t, &tr_st(cov, t, own)))
}

/// The evaluated fmChain of the public ciphertext additions.
fn pub_sum(s: &Measure) -> Ct {
    s.hs.iter().fold(ct_zero(), |a, h| ct_add(&a, &h.publ))
}

fn l2_result(s: &Measure, r: &Measure) -> u64 {
    let (a, b) = (pub_sum(s), pub_sum(r));
    if a.0 == b.0 && a.1 == b.1 && s.supply == r.supply { 0 } else { 2 }
}

fn tr_l2(cov: &Cov, h: &Holding, t: &Tx) -> Result<u64, ExFail> {
    make_measure(vec![h.clone()], 100, 0).and_then(|s| transfer(cov, &s, t).map(|r| l2_result(&s, &r)))
}

fn tr_run(cov: &Cov, h: &Holding, t: &Tx) -> Result<usize, ExFail> {
    make_measure(vec![h.clone()], 100, 0).and_then(|s| transfer(cov, &s, t).map(|r| r.hs.len()))
}

fn show_option(v: Option<String>) -> String {
    v.map_or_else(|| "none".to_string(), |s| format!("some {s}"))
}

fn show_nat_except<T: fmt::Display>(e: Result<T, ExFail>) -> String {
    e.map_or_else(|f| format!("(exFail Nat {})", ex_tag(f)), |v| format!("(exEta Nat {v})"))
}

fn main() {
    let cov = covenant();
    let (h, f, k, q) = (hold_h(), id_of(11, 23).map(ident), id_of(13, 29).map(ident), q_all());
    let nil = Proof::default();
    let proof = tr_fixture_statement()
        .and_then(|st| g_chain(&rows_table(&cov.rows), &st))
        .unwrap_or_else(|| nil.clone());
    let good = h.as_ref().zip(f.as_ref()).zip(k.as_ref()).map(|((holding, sender), receiver)| {
        let t = Tx { f: sender, k: receiver, q: &q, proof: &proof, sig: SIG_GOOD.map(|v| u256_word(&v)) };
        show_nat_except(tr_l2(&cov, holding, &t))
    });
    let bare = h.as_ref().zip(bare_of(11, 23)).zip(k.as_ref()).map(|((holding, sender), receiver)| {
        let t = Tx { f: &sender, k: receiver, q: &q, proof: &nil, sig: SIG_NIL.map(|v| u256_word(&v)) };
        show_nat_except(tr_run(&cov, holding, &t))
    });
    println!("{}", show_option(good));
    println!("{}", show_option(bare));
}
