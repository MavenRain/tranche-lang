"""G3: three holders take one rent inflow (g3-distribute.lang, g3Dist).

The measure has three holdings of one unit each, supply 3. The holder keys
are 11 G, 12 G and 13 G on secp256k1 (holdOf with the nonces 37, 38 and
39). Each identity holds a claim commitment and a ring signature over the
ring of the two test keys. The covenant has policy 0 (wAll), so all of the
rent of 10u is distributed. The claim per unit is u = floor(10 * 2^32 / 3),
14316557653. The balance of each holding becomes u times its own
ciphertext, and the residual is 10 * 2^32 - 3 u = 1. The program prints
the normal form of g3Dist.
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
CT_ZERO = (INF, INF)
TAG_KEY = int.from_bytes(b"cairn", "big")
TAG_ATTEST = int.from_bytes(b"tranche-attest", "big")
TAG_G1 = int.from_bytes(b"tranche-g1", "big")
TAG_G2 = int.from_bytes(b"tranche-g2", "big")
TAG_H = int.from_bytes(b"tranche-h", "big")
HP_TRIES = 256
TWO_P = 2**32
LIM_A = 2**128
TOP = 2**256


def bind(v, f):
    """The bind of Option: None stays None."""
    return None if v is None else f(v)


def u256(v: int) -> typing.Optional[int]:
    """v when it is a U256 word, else None (the kit u256 ops)."""
    return v if 0 <= v < TOP else None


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


def lift_x(x: int) -> typing.Optional[Point]:
    """The point with this x and the smaller root y, or None."""
    rhs = (x * x * x + 7) % P
    y = pow(rhs, (P + 1) // 4, P)
    return (x, min(y, P - y)) if x < P and y * y % P == rhs else None


def tag_point(tag: int) -> typing.Optional[Point]:
    """The first lift of hash(tag, i) from i = 0 (claimcom_generator)."""
    lifts = (lift_x(word_hash(tag, i)) for i in range(HP_TRIES))
    return next((q for q in lifts if q is not None), None)


def com_term(acc: typing.Optional[Point], term) -> typing.Optional[Point]:
    """acc + k T, with T the generator of the tag of the term."""
    return bind(
        acc,
        lambda a: bind(
            tag_point(term[0]), lambda t: ec_add(a, ec_mul(t, term[1]))
        ),
    )


def claim_com(juris: int, status: int, r: int) -> typing.Optional[Point]:
    """claimCom: juris G1 + status G2 + (r mod n) H, None at r mod n = 0."""
    terms = ((TAG_G1, juris), (TAG_G2, status), (TAG_H, r % N))
    return None if r % N == 0 else functools.reduce(com_term, terms, INF)


def zk_key(i: int) -> int:
    """zkKey i: the test key hash("cairn", i) mod n."""
    return word_hash(TAG_KEY, i) % N


def challenge(d: int, m: int, q: Point) -> int:
    return chain(TAG_ATTEST, d, m, q[0], q[1])


def nonce(x: int, d: int, m: int, i: int, role: int) -> int:
    """Role 0 is the private alpha, role 1 a decoy response."""
    return chain(TAG_ATTEST, x, d, m, i, role) % N


def ring_sign(ring, x: int, key: Point, com: Point, j: int):
    """The chain of the ring signature from the signer index j."""
    n = len(ring)
    d = chain(*(w for q in ring for w in q))
    m = chain(key[0], key[1], com[0], com[1])
    alpha = nonce(x, d, m, j, 0)
    start = (((j + 1) % n, challenge(d, m, ec_mul(G, alpha))),)

    def step(acc, k):
        cs, ss = acc
        i = (j + k) % n
        s = nonce(x, d, m, i, 1)
        q = ec_add(ec_mul(G, s), ec_mul(ring[i], cs[-1][1]))
        return cs + (((i + 1) % n, challenge(d, m, q)),), ss + ((i, s),)

    cs, ss = functools.reduce(step, range(1, n), (start, ()))
    c = dict(cs)
    s = dict(ss + ((j, (alpha - c[j] % N * x) % N),))
    return (c[0],) + tuple(s[i] for i in range(n))


def attest_sign(ring, x: int, key: Point, com: Point):
    """attestSign: (c_0, s_0, ..., s_(n-1)), None when x G is not in ring."""
    pub = ec_mul(G, x)
    j = next((i for i, q in enumerate(ring) if q == pub), None)
    ok = 0 < x < N
    return bind(j if ok else None, lambda j: ring_sign(ring, x, key, com, j))


def ct_enc(p: Point, m: int, r: int):
    """ctEnc: (r G, m G + r P)."""
    return (ec_mul(G, r), ec_add(ec_mul(G, m), ec_mul(p, r)))


def ct_add(a, b):
    return (ec_add(a[0], b[0]), ec_add(a[1], b[1]))


def ct_scale(a, k: int):
    return (ec_mul(a[0], k), ec_mul(a[1], k))


K0 = zk_key(0)
RING = (ec_mul(G, K0), ec_mul(G, zk_key(1)))


def id_of(x: int, r: int):
    """idOf: (x G, claimCom 2 1 r, ring2, the ring signature by zkKey 0)."""
    key = ec_mul(G, x)
    return bind(
        claim_com(2, 1, r),
        lambda c: bind(
            attest_sign(RING, K0, key, c), lambda s: (key, c, RING, s)
        ),
    )


def w_apply(d: int, kind: str, a: int) -> int:
    """wApply (policyOf d): 0 is wAll, 1 is wRent, else wZero."""
    m = ((a, a if kind == "rent" else 0) + (0,))[min(d, 2)]
    return m if m <= a else a


def dist_bal(u: int, bag):
    """distBal: each bal gets bal + u own."""
    new = tuple(
        (h[0], h[1], h[2], ct_add(h[3], ct_scale(h[1], u))) for h in bag
    )
    return (True, new)


def dist_end(s, n: int, a: int, x: int, u: int, b):
    """distEnd: the new measure and (a - x) 2^P + (x 2^P - u supply)."""
    t = bind(
        u256(a - x),
        lambda k: bind(
            u256(u * s[1]),
            lambda r: bind(
                u256(x * TWO_P),
                lambda q: bind(
                    u256(q - r),
                    lambda z: bind(u256(k * TWO_P), lambda p: u256(p + z)),
                ),
            ),
        ),
    )
    full = (False, "full") if t is None else (True, ((b[1], s[1], n), t))
    return full if b[0] else (False, "outOfRange")


def dist_on(s, a: int, x: int):
    """distOn: n = distributed + x below limA, u = claim x s."""
    n = u256(s[2] + x)
    u = u256(x * TWO_P // s[1])
    ok = n is not None and n < LIM_A and u is not None
    return (
        dist_end(s, n, a, x, u, dist_bal(u, s[0])) if ok else (False, "full")
    )


def distribute(fate: typing.Optional[int], s, inflow):
    """distribute: (True, (measure, w)) or (False, the fail name)."""
    kind, a = inflow
    t = u256(a * TWO_P)
    ret = (False, "full") if t is None else (True, (s, t))
    on = fate is not None and s[1] != 0
    return dist_on(s, a, w_apply(fate, kind, a)) if on else ret


def prod(a: str, b: str) -> str:
    return f"(Prod {a} {b})"


CPOINT_T = prod("U256", "U256")
ID_T = prod(
    CPOINT_T, prod(CPOINT_T, prod(f"(List {CPOINT_T})", "(List U256)"))
)
HOLD_T = prod(ID_T, prod("Ct", prod("Ct", "Ct")))
OUT_T = prod(prod(f"(FreeMon {HOLD_T})", prod("Units", "U256")), "U256")


def word(w: int) -> str:
    return f"{w}u"


def pair(a: str, b: str) -> str:
    return f"(pair {a} {b})"


def point(q: Point) -> str:
    return pair(word(q[0]), word(q[1]))


def cons_list(items) -> str:
    return functools.reduce(
        lambda acc, it: f"(cons {it} {acc})", reversed(items), "nil"
    )


def ct(c) -> str:
    return f"(ctOf {point(c[0])} {point(c[1])})"


def ident(d) -> str:
    ring = cons_list(tuple(point(q) for q in d[2]))
    sig = cons_list(tuple(word(w) for w in d[3]))
    return pair(point(d[0]), pair(point(d[1]), pair(ring, sig)))


def holding(h) -> str:
    return pair(ident(h[0]), pair(ct(h[1]), pair(ct(h[2]), ct(h[3]))))


def bag(hs) -> str:
    """The FreeMon text: fmMul (fmEta h) of the rest, to fmUnit."""
    return (
        f"(fmMul {HOLD_T} (fmEta {HOLD_T} {holding(hs[0])}) {bag(hs[1:])})"
        if hs
        else f"(fmUnit {HOLD_T})"
    )


def show_except(e) -> str:
    v = e[1]
    body = pair(pair(bag(v[0][0]), pair(f"(unitsOf {v[0][1]})",
                                        word(v[0][2]))), word(v[1]))
    return f"(exEta {OUT_T} {body})" if e[0] else f"(exFail {OUT_T} {v})"


def show_option(v: typing.Optional[str]) -> str:
    return "none" if v is None else f"some {v}"


def hold_of(x: int, r: int, t: int):
    """holdOf: the identity, own and pub of 1 under nonce t, bal zero."""
    key = ec_mul(G, x)
    return bind(
        id_of(x, r),
        lambda d: (d, ct_enc(key, 1, t), ct_enc(G, 1, t), CT_ZERO),
    )


def bag3(a, b, c):
    """bag3 a b c 0u: fmCons a (fmCons b (fmCons c fmUnit)), supply 3."""
    return ((a, b, c), 3, 0)


g3_a = hold_of(11, 23, 37)
g3_b = hold_of(12, 24, 38)
g3_c = hold_of(13, 25, 39)
g3_m = bind(
    g3_a,
    lambda a: bind(g3_b, lambda b: bind(g3_c, lambda c: bag3(a, b, c))),
)
g3_dist = bind(g3_m, lambda m: distribute(0, m, ("rent", 10)))
print(show_option(bind(g3_dist, show_except)))
