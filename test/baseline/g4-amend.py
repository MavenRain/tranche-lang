"""G4: the box of two sealed yes ballots (g4-amend.lang, def boxYY).

The polity has the members p0 = (zkKey 0) G and p1 = (zkKey 1) G on
secp256k1 (the x words only). covOld is cov with the policy some 1. Each
member signs the poll id 0u with the choice word amendChoice (1u) on the
ring (p0, p1): zkSign gives the bLSAG list c_1, s_1 to s_n, I.x, I.y
(blsag.c). mkAmend makes the sealed ballot of the vote flagYes with the
link tag amendTag = hash (hash I.x I.y) d. castAmend checks each ring key
(a member x with y at most (p - 1) / 2), zkVerify and the link tag, and
castBallot refuses a used tag. The program casts y0 and then y1 into the
empty box and prints the normal form of boxYY.
"""
import functools
import hashlib
import typing

Point = typing.Tuple[int, int]

P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (
    0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
    0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8,
)
INF = (0, 0)
TAG_KEY = int.from_bytes(b"cairn", "big")
HP_TRIES = 256
RING_MAX = 28
HALF_P = (P - 1) // 2
POLL = 0
AMEND_CHOICE = 1
FLAG_YES = True


def bind(v, f):
    """The bind of Option: None stays None."""
    return None if v is None else f(v)


def word_hash(a: int, b: int) -> int:
    """SHA-256 of two big-endian 32-byte words, read as a big-endian word."""
    data = a.to_bytes(32, "big") + b.to_bytes(32, "big")
    return int.from_bytes(hashlib.sha256(data).digest(), "big")


def chain(*words: int) -> int:
    """The left fold of word_hash over the words."""
    return functools.reduce(word_hash, words[1:], words[0])


def slope(a: Point, b: Point) -> int:
    """The slope of the tangent at a (a = b) or of the chord a b."""
    return (
        3 * a[0] * a[0] * pow(2 * a[1], -1, P) % P
        if a == b
        else (b[1] - a[1]) * pow(b[0] - a[0], -1, P) % P
    )


def chord(a: Point, b: Point) -> Point:
    lam = slope(a, b)
    x = (lam * lam - a[0] - b[0]) % P
    return (x, (lam * (a[0] - x) - a[1]) % P)


def ec_add(a: Point, b: Point) -> Point:
    """ecAdd: a + b, with the words (0, 0) for the point at infinity."""
    match ():
        case () if a == INF:
            return b
        case () if b == INF:
            return a
        case () if a[0] == b[0] and (a[1] + b[1]) % P == 0:
            return INF
        case _:
            return chord(a, b)


def ec_mul(p: Point, k: int) -> Point:
    """ecMul: k p by double and add from the high bit."""
    return functools.reduce(
        lambda acc, bit: ec_add(ec_add(acc, acc), p if bit == "1" else INF),
        bin(k % N)[2:],
        INF,
    )


def ec_mul_some(p: Point, k: int) -> typing.Optional[Point]:
    """The Option of ecMul: None at the point at infinity."""
    q = ec_mul(p, k)
    return None if q == INF else q


def lift_x(x: int) -> typing.Optional[Point]:
    """The point with this x and the smaller root y, or None."""
    rhs = (x * x * x + 7) % P
    y = pow(rhs, (P + 1) // 4, P)
    return (x, min(y, P - y)) if x < P and y * y % P == rhs else None


def on_curve(q: Point) -> bool:
    """group_from_words: both words below p and y^2 = x^3 + 7."""
    return q[0] < P and q[1] < P and (q[1] ** 2 - q[0] ** 3 - 7) % P == 0


def zk_key(i: int) -> int:
    """zkKey i: the test key hash("cairn", i) mod n."""
    return word_hash(TAG_KEY, i) % N


def zk_ring(ring) -> typing.Optional[tuple]:
    """The ring of a zk call: 1 to RING_MAX keys on the curve, or None."""
    ok = 0 < len(ring) <= RING_MAX and all(on_curve(q) for q in ring)
    return ring if ok else None


def hash_point(q: Point) -> typing.Optional[Point]:
    """H_p (blsag_hash_point): the first lift of hash(hash(x, y), i)."""
    h = word_hash(q[0], q[1])
    lifts = (lift_x(word_hash(h, i)) for i in range(HP_TRIES))
    return next((t for t in lifts if t is not None), None)


def ring_digest(ring) -> int:
    """blsag_digest: hash(x_0, y_0), then hash(hash(D, x_i), y_i)."""
    return functools.reduce(
        lambda d, q: chain(d, q[0], q[1]), ring[1:], word_hash(*ring[0])
    )


def challenge(ctx, img: Point, lp: Point, rp: Point) -> int:
    """The fold of hash over tag, D, poll id, choice, I, L and R."""
    return chain(TAG_KEY, *ctx, *img, *lp, *rp)


def nonce(x: int, ctx, i: int, role: int) -> int:
    """Role 0 is the private alpha, role 1 a decoy response (mod n)."""
    return chain(TAG_KEY, x, *ctx, i, role) % N


def link(ctx, img: Point, q: Point, h: Point, s: int, c: int) -> int:
    """L = s G + c P, R = s H + c I, and the challenge of them."""
    lp = ec_add(ec_mul(G, s), ec_mul(q, c))
    rp = ec_add(ec_mul(h, s), ec_mul(img, c))
    return challenge(ctx, img, lp, rp)


def sign_chain(ring, hs, x: int, j: int, ctx) -> tuple:
    """The chain of blsag_sign from the signer position j."""
    n = len(ring)
    img = ec_mul(hs[j], x)
    alpha = nonce(x, ctx, j, 0)
    c_next = challenge(ctx, img, ec_mul(G, alpha), ec_mul(hs[j], alpha))

    def step(acc, k):
        cs, ss = acc
        i = (j + k) % n
        s = nonce(x, ctx, i, 1)
        c = link(ctx, img, ring[i], hs[i], s, cs[-1][1])
        return (cs + (((i + 1) % n, c),), ss + ((i, s),))

    start = ((((j + 1) % n, c_next),), ())
    cs, ss = functools.reduce(step, range(1, n), start)
    s_j = (alpha - cs[-1][1] % N * x) % N
    s_of = dict(ss + ((j, s_j),))
    return (dict(cs)[0],) + tuple(s_of[i] for i in range(n)) + img


def zk_sign(ring, x: int, poll: int, choice: int) -> typing.Optional[tuple]:
    """zkSign (blsag_sign): c_1, s_1 to s_n, I.x, I.y, or None."""
    n = len(ring)
    pj = ec_mul(G, x)
    j = ring.index(pj) if pj in ring else n
    hs = tuple(hash_point(q) for q in ring)
    ok = 0 < n <= RING_MAX and 0 < x < N and j < n and None not in hs
    return (
        sign_chain(ring, hs, x, j, (ring_digest(ring), poll, choice))
        if ok
        else None
    )


def verify_chain(ring, poll: int, choice: int, sig) -> typing.Optional[bool]:
    """blsag_verify: True (accept), False (reject) or None."""
    n = len(ring)
    img = sig[n + 1:]
    ctx = (ring_digest(ring), poll, choice)

    def step(c, i):
        return bind(
            c,
            lambda w: bind(
                hash_point(ring[i]),
                lambda h: link(ctx, img, ring[i], h, sig[1 + i], w),
            ),
        )

    match ():
        case () if img == INF:
            return False
        case () if not on_curve(img):
            return None
        case () if any(s >= N for s in sig[1:n + 1]):
            return False
        case _:
            end = functools.reduce(step, range(n), sig[0])
            return bind(end, lambda c: c == sig[0])


def zk_verify(ring, poll: int, choice: int, sig) -> typing.Optional[bool]:
    """zkVerify: a list of another length than n + 3 is False."""
    return bind(
        zk_ring(ring),
        lambda rg: (
            False
            if len(sig) != len(rg) + 3
            else verify_chain(rg, poll, choice, sig)
        ),
    )


def key_image(sg) -> typing.Optional[Point]:
    """keyImage: the last two words of the signature, or None."""
    return tuple(sg[-2:]) if len(sg) >= 2 else None


def amend_tag(d: int, sg) -> typing.Optional[int]:
    """amendTag: hash (hash I.x I.y) d."""
    return bind(key_image(sg), lambda i: word_hash(word_hash(*i), d))


def mk_ballot(v: bool, t: int):
    """mkBallot: the vote v (encEta v and its Bit proof) and the tag t."""
    return (v, t)


def mk_amend(v: bool, rg, sg, d: int):
    """mkAmend: the sealed ballot, the ring and the signature, or None."""
    return bind(amend_tag(d, sg), lambda t: (mk_ballot(v, t), rg, sg))


def ballot_of(ring, k: int, s: int, v: bool):
    """ballotOf: zkSign on the ring with the key k, then mkAmend."""
    return bind(
        ring,
        lambda rg: bind(
            zk_sign(rg, k, s, AMEND_CHOICE),
            lambda sg: mk_amend(v, rg, sg, POLL),
        ),
    )


def is_member_key(members, q: Point) -> bool:
    """isMemberKey: y at most (p - 1) / 2 and x a member."""
    return q[1] <= HALF_P and q[0] in members


def member_ring(members, rg) -> bool:
    """memberRing: each key of the ring is a member key."""
    return all(is_member_key(members, q) for q in rg)


def amend_ok(cov, d: int, a) -> bool:
    """amendOk: the ring, zkVerify and the link tag."""
    sealed, rg, sg = a
    return (
        member_ring(cov[0], rg)
        and zk_verify(rg, d, AMEND_CHOICE, sg) is True
        and amend_tag(d, sg) == sealed[1]
    )


def tag_used(t: int, box) -> bool:
    """tagUsed: a ballot of the box has the link tag t."""
    return any(b[1] == t for b in box)


def cast_ballot(members, b, box):
    """castBallot: None at a used tag, else the box with b at the end."""
    return None if tag_used(b[1], box) else box + (b,)


def cast_amend(cov, d: int, a, box):
    """castAmend: castBallot of the sealed ballot when amendOk holds."""
    return cast_ballot(cov[0], a[0], box) if amend_ok(cov, d, a) else None


def cast_in(ob, oa):
    """castIn: castAmend under covOld with the poll id."""
    return bind(
        COV_OLD,
        lambda n: bind(
            ob, lambda box: bind(oa, lambda a: cast_amend(n, POLL, a, box))
        ),
    )


K0 = zk_key(0)
K1 = zk_key(1)
P0 = ec_mul_some(G, K0)
P1 = ec_mul_some(G, K1)
RING = bind(P0, lambda a: bind(P1, lambda b: (a, b)))
COV = bind(P0, lambda a: bind(P1, lambda b: ((a[0], b[0]), None)))
COV_OLD = bind(COV, lambda n: (n[0], 1))
BOX0 = ()
Y0 = ballot_of(RING, K0, POLL, FLAG_YES)
Y1 = ballot_of(RING, K1, POLL, FLAG_YES)
BOX_YY = cast_in(cast_in(BOX0, Y0), Y1)


def bit_t(c: str) -> str:
    """The type text of Bit c."""
    return f"Sigma (v : Flag) (PathP (fun _ => Enc Flag) (encEta Flag v) {c})"


SEALED_T = f"(Sigma (c : Enc Flag) (Prod (Trunc1 ({bit_t('c')})) U256))"


def flag(v: bool) -> str:
    return "flagYes" if v else "flagNo"


def sealed_text(b) -> str:
    """The normal form of mkBallot v t."""
    v = flag(b[0])
    enc = f"(encEta Flag {v})"
    proof = f"(trunc1 ({bit_t(enc)}) (pack {v} (fun _ => encEta Flag {v})))"
    return f"(pack {enc} (pair {proof} {b[1]}u))"


def box_text(box) -> str:
    """The normal form of a box: fmMul of the box and fmEta of a ballot."""
    return functools.reduce(
        lambda acc, b: (
            f"(fmMul {SEALED_T} {acc} (fmEta {SEALED_T} {sealed_text(b)}))"
        ),
        box,
        f"(fmUnit {SEALED_T})",
    )


def show_option(v: typing.Optional[str]) -> str:
    return "none" if v is None else f"some {v}"


def main() -> None:
    print(show_option(bind(BOX_YY, box_text)))


if __name__ == "__main__":
    main()
