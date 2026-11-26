//! G3: three holders take one rent inflow (g3-distribute.lang, def g3Dist).
//!
//! The measure has three holdings of one unit each, supply 3. The holder keys
//! are 11 G, 12 G and 13 G on secp256k1 (holdOf with the nonces 37, 38 and
//! 39). Each identity holds a claim commitment and a ring signature over the
//! ring of the two test keys. The covenant has policy 0 (wAll), so all of the
//! rent of 10u is distributed. The claim per unit is u = floor(10 * 2^32 / 3),
//! 14316557653. The balance of each holding becomes u times its own
//! ciphertext, and the residual is 10 * 2^32 - 3 u = 1. The program prints
//! the normal form of g3Dist.
use std::fmt;

use k256::elliptic_curve::bigint::{CheckedAdd, CheckedMul, CheckedSub, Encoding};
use k256::elliptic_curve::ops::Reduce;
use k256::elliptic_curve::point::DecompressPoint;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::elliptic_curve::subtle::{Choice, CtOption};
use k256::elliptic_curve::PrimeField;
use k256::{AffinePoint, FieldBytes, ProjectivePoint, Scalar, U256};
use sha2::{Digest, Sha256};

const TAG_KEY: &[u8] = b"cairn";
const TAG_ATTEST: &[u8] = b"tranche-attest";
const TAG_G1: &[u8] = b"tranche-g1";
const TAG_G2: &[u8] = b"tranche-g2";
const TAG_H: &[u8] = b"tranche-h";
const HP_TRIES: u64 = 256;
const TWO_P: U256 = U256::from_u64(1 << 32);
const LIM_A: U256 =
    U256::from_be_hex("0000000000000000000000000000000100000000000000000000000000000000");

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

fn opt(v: CtOption<U256>) -> Option<U256> {
    v.into()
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

#[derive(Clone)]
struct Holding {
    id: Id,
    own: Ct,
    view: Ct,
    bal: Ct,
}

#[derive(Clone)]
struct Measure {
    bag: Vec<Holding>,
    supply: U256,
    distributed: U256,
}

/// The fail names of the domain Except.
enum Fail {
    Full,
    OutOfRange,
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Fail::Full => "full",
            Fail::OutOfRange => "outOfRange",
        })
    }
}

/// The covenant policies: 0 is wAll, 1 is wRent, else wZero.
#[derive(Clone, Copy)]
enum Policy {
    All,
    Rent,
    Zero,
}

fn policy_of(d: u64) -> Policy {
    match d {
        0 => Policy::All,
        1 => Policy::Rent,
        _ => Policy::Zero,
    }
}

/// The inflow kinds: rent, or any other kind (G3 has rent only).
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rent,
    Other,
}

/// wApply (policyOf d).
fn w_apply(policy: Policy, kind: Kind, a: U256) -> U256 {
    let m = match policy {
        Policy::All => a,
        Policy::Rent => {
            if kind == Kind::Rent {
                a
            } else {
                U256::ZERO
            }
        }
        Policy::Zero => U256::ZERO,
    };
    m.min(a)
}

/// distBal: each bal gets bal + u own.
fn dist_bal(u: &U256, bag: &[Holding]) -> Option<Vec<Holding>> {
    let k = <Scalar as Reduce<U256>>::reduce(*u);
    Some(bag.iter().map(|h| Holding { bal: ct_add(&h.bal, &ct_scale(&h.own, &k)), ..h.clone() }).collect())
}

type Out = Result<(Measure, U256), Fail>;

/// distEnd: the new measure and (a - x) 2^P + (x 2^P - u supply).
fn dist_end(s: &Measure, n: U256, a: U256, x: U256, u: U256, b: Option<Vec<Holding>>) -> Out {
    let z = opt(x.checked_mul(&TWO_P))
        .zip(opt(u.checked_mul(&s.supply)))
        .and_then(|(q, r)| opt(q.checked_sub(&r)));
    let p = opt(a.checked_sub(&x)).and_then(|k| opt(k.checked_mul(&TWO_P)));
    let t = p.zip(z).and_then(|(p, z)| opt(p.checked_add(&z)));
    let bag = b.ok_or(Fail::OutOfRange)?;
    t.map(|t| (Measure { bag, supply: s.supply, distributed: n }, t)).ok_or(Fail::Full)
}

/// distOn: n = distributed + x below limA, u = claim x s.
fn dist_on(s: &Measure, a: U256, x: U256) -> Out {
    let n = opt(s.distributed.checked_add(&x)).filter(|n| *n < LIM_A);
    let u = opt(x.checked_mul(&TWO_P)).and_then(|q| opt(q.checked_div(&s.supply)));
    n.zip(u).ok_or(Fail::Full).and_then(|(n, u)| dist_end(s, n, a, x, u, dist_bal(&u, &s.bag)))
}

/// distribute: the new measure and the residual, or the fail name.
fn distribute(fate: Option<Policy>, s: &Measure, kind: Kind, a: U256) -> Out {
    fate.filter(|_| s.supply != U256::ZERO).map_or_else(
        || opt(a.checked_mul(&TWO_P)).map(|t| (s.clone(), t)).ok_or(Fail::Full),
        |p| dist_on(s, a, w_apply(p, kind, a)),
    )
}

fn prod(a: &str, b: &str) -> String {
    format!("(Prod {a} {b})")
}

fn pair(a: &str, b: &str) -> String {
    format!("(pair {a} {b})")
}

fn point(q: &ProjectivePoint) -> String {
    let (x, y) = xy(q);
    pair(&format!("{x}u"), &format!("{y}u"))
}

fn cons_list(items: &[String]) -> String {
    items.iter().rev().fold("nil".to_string(), |acc, it| format!("(cons {it} {acc})"))
}

fn ct(c: &Ct) -> String {
    format!("(ctOf {} {})", point(&c.0), point(&c.1))
}

fn ident(d: &Id) -> String {
    let ring: Vec<String> = d.ring.iter().map(point).collect();
    let sig: Vec<String> = std::iter::once(d.sig.c0)
        .chain(d.sig.s.iter().map(scalar_word))
        .map(|w| format!("{w}u"))
        .collect();
    pair(&point(&d.key), &pair(&point(&d.com), &pair(&cons_list(&ring), &cons_list(&sig))))
}

fn holding(h: &Holding) -> String {
    pair(&ident(&h.id), &pair(&ct(&h.own), &pair(&ct(&h.view), &ct(&h.bal))))
}

/// The FreeMon text: fmMul (fmEta h) of the rest, to fmUnit.
fn bag(hold_t: &str, hs: &[Holding]) -> String {
    hs.iter().rev().fold(format!("(fmUnit {hold_t})"), |acc, h| {
        format!("(fmMul {hold_t} (fmEta {hold_t} {}) {acc})", holding(h))
    })
}

fn show_except(e: &Out) -> String {
    let cpoint_t = prod("U256", "U256");
    let list_t = format!("(List {cpoint_t})");
    let id_t = prod(&cpoint_t, &prod(&cpoint_t, &prod(&list_t, "(List U256)")));
    let hold_t = prod(&id_t, &prod("Ct", &prod("Ct", "Ct")));
    let out_t = prod(&prod(&format!("(FreeMon {hold_t})"), &prod("Units", "U256")), "U256");
    e.as_ref().map_or_else(
        |fail| format!("(exFail {out_t} {fail})"),
        |(m, t)| {
            let units = format!("(unitsOf {})", u256_word(&m.supply));
            let n = format!("{}u", u256_word(&m.distributed));
            let body = pair(&pair(&bag(&hold_t, &m.bag), &pair(&units, &n)), &format!("{}u", u256_word(t)));
            format!("(exEta {out_t} {body})")
        },
    )
}

/// holdOf: the identity, own and pub of 1 under nonce t, bal zero.
fn hold_of(x: u64, r: u64, t: u64) -> Option<Holding> {
    let g = ProjectivePoint::GENERATOR;
    let key = g * Scalar::from(x);
    let zero = Ct(ProjectivePoint::IDENTITY, ProjectivePoint::IDENTITY);
    id_of(x, r).map(|id| Holding { id, own: ct_enc(&key, 1, t), view: ct_enc(&g, 1, t), bal: zero })
}

/// bag3 a b c 0u: fmCons a (fmCons b (fmCons c fmUnit)), supply 3.
fn bag3(a: Holding, b: Holding, c: Holding) -> Measure {
    Measure { bag: vec![a, b, c], supply: U256::from_u64(3), distributed: U256::ZERO }
}

fn main() {
    let m = hold_of(11, 23, 37)
        .zip(hold_of(12, 24, 38))
        .zip(hold_of(13, 25, 39))
        .map(|((a, b), c)| bag3(a, b, c));
    let text = m.map(|m| {
        show_except(&distribute(Some(policy_of(0)), &m, Kind::Rent, U256::from_u64(10)))
    });
    println!("{}", text.map_or("none".to_string(), |v| format!("some {v}")));
}
