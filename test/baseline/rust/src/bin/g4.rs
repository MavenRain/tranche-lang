//! G4: the box of two sealed yes ballots (g4-amend.lang, def boxYY).
//!
//! The polity has the members p0 = (zkKey 0) G and p1 = (zkKey 1) G on
//! secp256k1 (the x words only). covOld is cov with the policy some 1;
//! castAmend reads only the members, so the program keeps only the members.
//! Each member signs the poll id 0u with the choice word amendChoice (1u) on
//! the ring (p0, p1): zkSign gives the bLSAG list c_0, s_0 to s_(n-1), I.x,
//! I.y (blsag.c). mkAmend makes the sealed ballot of the vote flagYes with the
//! link tag amendTag = hash (hash I.x I.y) d. castAmend checks each ring key
//! (a member x with y at most (p - 1) / 2), zkVerify and the link tag, and
//! castBallot refuses a used tag. The program casts y0 and then y1 into the
//! empty box and prints the normal form of boxYY.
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
const HP_TRIES: u64 = 256;
const RING_MAX: usize = 28;
const P: U256 = U256::from_be_hex("FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F");
const HALF_P: U256 = P.wrapping_sub(&U256::ONE).shr_vartime(1);
const POLL: u64 = 0;
const AMEND_CHOICE: u64 = 1;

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

/// zkKey i: the test key hash("cairn", i) mod n.
fn zk_key(i: u64) -> Scalar {
    scalar(&word_hash(&word(TAG_KEY), &word(&i.to_be_bytes())))
}

/// The word of a small number.
fn num(v: u64) -> Word {
    word(&v.to_be_bytes())
}

/// The Option of ecMul: None at the point at infinity.
fn ec_mul_some(p: &ProjectivePoint, k: &Scalar) -> Option<ProjectivePoint> {
    Some(*p * k).filter(|q| *q != ProjectivePoint::IDENTITY)
}

/// group_from_words: both words below p and y^2 = x^3 + 7, or None.
fn group_of(x: &Word, y: &Word) -> Option<ProjectivePoint> {
    let e = EncodedPoint::from_affine_coordinates(&FieldBytes::from(x.0), &FieldBytes::from(y.0), false);
    Option::<AffinePoint>::from(AffinePoint::from_encoded_point(&e)).map(ProjectivePoint::from)
}

/// The scalar of a word below n, or None.
fn scalar_below_n(w: &Word) -> Option<Scalar> {
    Scalar::from_repr(FieldBytes::from(w.0)).into()
}

/// (i + 1) mod n, or None at n = 0.
fn next(i: usize, n: usize) -> Option<usize> {
    i.checked_add(1).and_then(|k| k.checked_rem(n))
}

/// The ring of a zk call: 1 to RING_MAX keys on the curve, or None.
fn zk_ring(ring: &[ProjectivePoint]) -> Option<&[ProjectivePoint]> {
    let on_curve = |q: &ProjectivePoint| {
        let (x, y) = xy(q);
        group_of(&x, &y).is_some()
    };
    let ok = !ring.is_empty() && ring.len() <= RING_MAX && ring.iter().all(on_curve);
    Some(ring).filter(|_| ok)
}

/// H_p (blsag_hash_point): the first lift of hash(hash(x, y), i).
fn hash_point(q: &ProjectivePoint) -> Option<ProjectivePoint> {
    let (x, y) = xy(q);
    let h = word_hash(&x, &y);
    (0..HP_TRIES).find_map(|i| lift_x(&word_hash(&h, &num(i))))
}

/// blsag_digest: hash(x_0, y_0), then hash(hash(D, x_i), y_i).
fn ring_digest(ring: &[ProjectivePoint]) -> Option<Word> {
    ring.split_first().map(|(q0, rest)| {
        let (x0, y0) = xy(q0);
        rest.iter().fold(word_hash(&x0, &y0), |d, q| {
            let (x, y) = xy(q);
            chain(d, &[x, y])
        })
    })
}

/// The context of a challenge: the ring digest D, the poll id and the choice.
struct Ctx {
    d: Word,
    poll: Word,
    choice: Word,
}

/// The fold of hash over tag, D, poll id, choice, I, L and R.
fn challenge(ctx: &Ctx, img: &ProjectivePoint, lp: &ProjectivePoint, rp: &ProjectivePoint) -> Word {
    let ((ix, iy), (lx, ly), (rx, ry)) = (xy(img), xy(lp), xy(rp));
    chain(word(TAG_KEY), &[ctx.d, ctx.poll, ctx.choice, ix, iy, lx, ly, rx, ry])
}

/// Role 0 is the private alpha, role 1 a decoy response (mod n).
fn nonce(x: &Scalar, ctx: &Ctx, i: usize, role: u64) -> Scalar {
    let rest = [scalar_word(x), ctx.d, ctx.poll, ctx.choice, word(&i.to_be_bytes()), num(role)];
    scalar(&chain(word(TAG_KEY), &rest))
}

/// L = s G + c P, R = s H + c I, and the challenge of them.
fn link(ctx: &Ctx, img: &ProjectivePoint, q: &ProjectivePoint, h: &ProjectivePoint, s: &Scalar, c: &Word) -> Word {
    let c = scalar(c);
    let lp = ProjectivePoint::GENERATOR * s + *q * c;
    let rp = *h * s + *img * c;
    challenge(ctx, img, &lp, &rp)
}

/// The chain of blsag_sign from the signer position j.
fn sign_chain(ring: &[ProjectivePoint], hs: &[ProjectivePoint], x: &Scalar, j: usize, ctx: &Ctx) -> Option<Vec<Word>> {
    let n = ring.len();
    hs.get(j).and_then(|hj| {
        let img = *hj * x;
        let alpha = nonce(x, ctx, j, 0);
        let c_next = challenge(ctx, &img, &(ProjectivePoint::GENERATOR * alpha), &(*hj * alpha));
        let step = |(i, c): &(usize, Word)| {
            let s = nonce(x, ctx, *i, 1);
            next(*i, n).zip(ring.get(*i).zip(hs.get(*i))).map(|(k, (q, h))| (k, link(ctx, &img, q, h, &s, c)))
        };
        let cs: Vec<(usize, Word)> = std::iter::successors(next(j, n).map(|k| (k, c_next)), step).take(n).collect();
        let c_0 = cs.iter().find(|(i, _)| *i == 0).map(|(_, c)| *c);
        let s_j = cs.last().map(|(_, c)| alpha - scalar(c) * x);
        c_0.zip(s_j).map(|(c_0, s_j)| {
            let ss = (0..n).map(|i| if i == j { s_j } else { nonce(x, ctx, i, 1) });
            let (ix, iy) = xy(&img);
            std::iter::once(c_0).chain(ss.map(|s| scalar_word(&s))).chain([ix, iy]).collect()
        })
    })
}

/// zkSign (blsag_sign): c_0, s_0 to s_(n-1), I.x, I.y, or None.
fn zk_sign(ring: &[ProjectivePoint], x: &Scalar, poll: &Word, choice: &Word) -> Option<Vec<Word>> {
    let n = ring.len();
    let pj = ProjectivePoint::GENERATOR * x;
    let j = ring.iter().position(|q| *q == pj);
    let hs: Option<Vec<ProjectivePoint>> = ring.iter().map(hash_point).collect();
    let ok = 0 < n && n <= RING_MAX && *x != Scalar::ZERO;
    let ctx = ring_digest(ring).map(|d| Ctx { d, poll: *poll, choice: *choice });
    j.zip(hs).zip(ctx).filter(|_| ok).and_then(|((j, hs), ctx)| sign_chain(ring, &hs, x, j, &ctx))
}

/// blsag_verify: some Yes (accept), some No (reject) or None.
fn verify_chain(ring: &[ProjectivePoint], poll: &Word, choice: &Word, sig: &[Word]) -> Option<Flag> {
    let n = ring.len();
    let c0 = sig.first().copied();
    let img = sig.get(n + 1).zip(sig.get(n + 2)).map(|(x, y)| (*x, *y));
    let ctx = ring_digest(ring).map(|d| Ctx { d, poll: *poll, choice: *choice });
    let ss: Option<Vec<Scalar>> = sig.get(1..=n).and_then(|t| t.iter().map(scalar_below_n).collect());
    let close = |ip: ProjectivePoint, ss: Vec<Scalar>| {
        c0.zip(ctx.as_ref()).and_then(|(c0, ctx)| {
            ring.iter()
                .zip(&ss)
                .try_fold(c0, |c, (q, s)| hash_point(q).map(|h| link(ctx, &ip, q, &h, s, &c)))
                .map(|c| Flag::of(c == c0))
        })
    };
    img.and_then(|(ix, iy)| {
        if (ix, iy) == (num(0), num(0)) {
            Some(Flag::No)
        } else {
            group_of(&ix, &iy).and_then(|ip| ss.map_or(Some(Flag::No), |ss| close(ip, ss)))
        }
    })
}

/// zkVerify: a list of another length than n + 3 is flagNo.
fn zk_verify(ring: &[ProjectivePoint], poll: &Word, choice: &Word, sig: &[Word]) -> Option<Flag> {
    zk_ring(ring).and_then(|rg| {
        if sig.len() != rg.len() + 3 {
            Some(Flag::No)
        } else {
            verify_chain(rg, poll, choice, sig)
        }
    })
}

/// The values of Flag: a vote, and the verdict of zkVerify.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flag {
    Yes,
    No,
}

impl Flag {
    fn of(b: bool) -> Flag {
        if b { Flag::Yes } else { Flag::No }
    }
}

impl fmt::Display for Flag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Flag::Yes => "flagYes",
            Flag::No => "flagNo",
        })
    }
}

/// A sealed ballot: the vote (encEta v and its Bit proof) and the link tag.
#[derive(Clone, Copy)]
struct Ballot {
    vote: Flag,
    tag: Word,
}

/// mkAmend: the sealed ballot, the ring and the signature.
struct Amend {
    sealed: Ballot,
    ring: Vec<ProjectivePoint>,
    sig: Vec<Word>,
}

/// The polity of a covenant: the member x words.
struct Polity {
    members: Vec<Word>,
}

/// keyImage: the last two words of the signature, or None.
fn key_image(sg: &[Word]) -> Option<(Word, Word)> {
    sg.split_last().and_then(|(y, rest)| rest.last().map(|x| (*x, *y)))
}

/// amendTag: hash (hash I.x I.y) d.
fn amend_tag(d: &Word, sg: &[Word]) -> Option<Word> {
    key_image(sg).map(|(x, y)| word_hash(&word_hash(&x, &y), d))
}

/// mkBallot: the vote v and the tag t.
fn mk_ballot(v: Flag, t: Word) -> Ballot {
    Ballot { vote: v, tag: t }
}

/// mkAmend: the sealed ballot, the ring and the signature, or None.
fn mk_amend(v: Flag, rg: &[ProjectivePoint], sg: Vec<Word>, d: &Word) -> Option<Amend> {
    amend_tag(d, &sg).map(|t| Amend { sealed: mk_ballot(v, t), ring: rg.to_vec(), sig: sg })
}

/// ballotOf: zkSign on the ring with the key k, then mkAmend.
fn ballot_of(ring: &Option<Vec<ProjectivePoint>>, k: &Scalar, s: u64, v: Flag) -> Option<Amend> {
    ring.as_ref().and_then(|rg| {
        zk_sign(rg, k, &num(s), &num(AMEND_CHOICE)).and_then(|sg| mk_amend(v, rg, sg, &num(POLL)))
    })
}

/// isMemberKey: y at most (p - 1) / 2 and x a member.
fn is_member_key(members: &[Word], q: &ProjectivePoint) -> bool {
    let (x, y) = xy(q);
    y <= u256_word(&HALF_P) && members.contains(&x)
}

/// memberRing: each key of the ring is a member key.
fn member_ring(members: &[Word], rg: &[ProjectivePoint]) -> bool {
    rg.iter().all(|q| is_member_key(members, q))
}

/// amendOk: the ring, zkVerify and the link tag.
fn amend_ok(cov: &Polity, d: &Word, a: &Amend) -> bool {
    member_ring(&cov.members, &a.ring)
        && zk_verify(&a.ring, d, &num(AMEND_CHOICE), &a.sig) == Some(Flag::Yes)
        && amend_tag(d, &a.sig) == Some(a.sealed.tag)
}

/// tagUsed: a ballot of the box has the link tag t.
fn tag_used(t: &Word, ballots: &[Ballot]) -> bool {
    ballots.iter().any(|b| b.tag == *t)
}

/// castBallot: None at a used tag, else the box with b at the end.
fn cast_ballot(b: Ballot, ballots: &[Ballot]) -> Option<Vec<Ballot>> {
    if tag_used(&b.tag, ballots) {
        None
    } else {
        Some(ballots.iter().copied().chain(std::iter::once(b)).collect())
    }
}

/// castAmend: castBallot of the sealed ballot when amendOk holds.
fn cast_amend(cov: &Polity, d: &Word, a: &Amend, ballots: &[Ballot]) -> Option<Vec<Ballot>> {
    if amend_ok(cov, d, a) {
        cast_ballot(a.sealed, ballots)
    } else {
        None
    }
}

/// castIn: castAmend under covOld with the poll id.
fn cast_in(cov_old: &Option<Polity>, ob: Option<Vec<Ballot>>, oa: &Option<Amend>) -> Option<Vec<Ballot>> {
    cov_old.as_ref().and_then(|n| ob.and_then(|bx| oa.as_ref().and_then(|a| cast_amend(n, &num(POLL), a, &bx))))
}

/// The type text of Bit c.
fn bit_t(c: &str) -> String {
    format!("Sigma (v : Flag) (PathP (fun _ => Enc Flag) (encEta Flag v) {c})")
}

/// The type text of SealedBallot.
fn sealed_t() -> String {
    format!("(Sigma (c : Enc Flag) (Prod (Trunc1 ({})) U256))", bit_t("c"))
}

/// The normal form of mkBallot v t.
fn sealed_text(b: &Ballot) -> String {
    let v = b.vote;
    let enc = format!("(encEta Flag {v})");
    let proof = format!("(trunc1 ({}) (pack {v} (fun _ => encEta Flag {v})))", bit_t(&enc));
    format!("(pack {enc} (pair {proof} {}u))", b.tag)
}

/// The normal form of a box: fmMul of the box and fmEta of a ballot.
fn box_text(ballots: &[Ballot]) -> String {
    let t = sealed_t();
    ballots.iter().fold(format!("(fmUnit {t})"), |acc, b| {
        format!("(fmMul {t} {acc} (fmEta {t} {}))", sealed_text(b))
    })
}

fn main() {
    let g = ProjectivePoint::GENERATOR;
    let (k0, k1) = (zk_key(0), zk_key(1));
    let (p0, p1) = (ec_mul_some(&g, &k0), ec_mul_some(&g, &k1));
    let ring = p0.zip(p1).map(|(a, b)| vec![a, b]);
    let cov_old = p0.zip(p1).map(|(a, b)| Polity { members: vec![xy(&a).0, xy(&b).0] });
    let y0 = ballot_of(&ring, &k0, POLL, Flag::Yes);
    let y1 = ballot_of(&ring, &k1, POLL, Flag::Yes);
    let box_yy = cast_in(&cov_old, cast_in(&cov_old, Some(Vec::new()), &y0), &y1);
    println!("{}", box_yy.map_or("none".to_string(), |b| format!("some {}", box_text(&b))));
}
