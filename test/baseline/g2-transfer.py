"""Python closure of g2-transfer.lang: trL2 and trFromBare."""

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


# --- BEGIN PART TR ---

TR_OK = 0
TR_REFUSED = 1
TR_RANGE = 2
TR_BAD_PROOF = 3
TR_BITS = 32
TRW_PROOF_LEN = 1053
TRW_M3_LEN = 7
TR_TAG = int.from_bytes(b"transfer", "big")
TR_Q_TAG = int.from_bytes(b"trq", "big")
TR_REST_TAG = int.from_bytes(b"trr", "big")
TR_NONCE_TAG = int.from_bytes(b"trw", "big")
TRW_CTX_TAG = int.from_bytes(b"trctx", "big")
TR_RAND_TAG = int.from_bytes(b"rand", "big")
TR_RAND_NONCE_TAG = int.from_bytes(b"randw", "big")
TR_OR_TAG = int.from_bytes(b"onehot", "big")
TR_OR_NONCE_TAG = int.from_bytes(b"onehotw", "big")


def tr_on_curve(p):
    return (
        p == INF or (
            0 <= p[0] < P and 0 <= p[1] < P
            and (p[1] * p[1] - p[0]**3 - 7) % P == 0
        )
    )


def tr_neg(p):
    return INF if p == INF else (p[0], (-p[1]) % P)


def tr_point_sub(a, b):
    return ec_add(a, tr_neg(b))


def tr_cipher_sub(a, b):
    return (tr_point_sub(a[0], b[0]), tr_point_sub(a[1], b[1]))


def tr_cipher_ok(ct):
    return all(map(tr_on_curve, ct))


def tr_flat(points):
    return tuple(w for p in points for w in p)


def trw_ctx(key_h, key_k, q_h, q_k, q_o):
    """C trw_ctx, binding H, K and the three Q ciphertexts in order."""
    return chain(TRW_CTX_TAG, *tr_flat((key_h, key_k) + q_h + q_k + q_o))


def tr_statement(key_h, key_k, key_o, com_h, com_k, q_h, q_k, q_o,
                 own_h):
    """The nine guest fields, validated as eval.c tk_statement validates."""
    points = (key_h, key_k, key_o, com_h, com_k)
    valid = all(map(tr_on_curve, points + q_h + q_k + q_o + own_h))
    return {
        "key_h": key_h, "key_k": key_k, "key_o": key_o,
        "com_h": com_h, "com_k": com_k, "q_h": q_h, "q_k": q_k,
        "q_o": q_o, "own_h": own_h,
        "ctx": trw_ctx(key_h, key_k, q_h, q_k, q_o),
    } if valid else None


def tr_check_statement(st):
    points = tuple(st[k] for k in ("key_h", "key_k", "key_o"))
    cts = tuple(st[k] for k in ("q_h", "q_k", "q_o", "own_h"))
    valid = all(map(tr_on_curve, points)) and all(map(tr_cipher_ok, cts))
    shared = st["q_h"][0] == st["q_k"][0] == st["q_o"][0]
    return TR_OK if valid and shared else TR_REFUSED


def tr_secret_chain(tag, x, ctx, pk, ct):
    return chain(tag, x, ctx, *tr_flat((pk,) + ct))


def tr_rand_challenge(pk, ct, m, a, b, ctx):
    return chain(TR_RAND_TAG, ctx, *tr_flat((pk,) + ct), m, *a, *b)


def tr_sig_rand_prove(pk, ct, m, r, ctx):
    """SigDleq (a, b, z), or None on a refused public point."""
    if not tr_on_curve(pk) or not tr_cipher_ok(ct):
        return None
    rr = r % N
    base = tr_secret_chain(TR_RAND_NONCE_TAG, rr, ctx, pk, ct)
    w = word_hash(base, m) % N
    a, b = ec_mul(G, w), ec_mul(pk, w)
    e = tr_rand_challenge(pk, ct, m, a, b, ctx)
    return (a, b, (w + e % N * rr) % N)


def tr_eq_holds(z, p, a, e, q):
    return ec_mul(p, z) == ec_add(a, ec_mul(q, e))


def tr_sig_rand_verify(pf, pk, ct, m, ctx):
    """Transfer result corresponding to C sig_rand_verify."""
    a, b, z = pf
    if not all(map(tr_on_curve, (pk,) + ct + (a, b))):
        return TR_REFUSED
    e = tr_rand_challenge(pk, ct, m, a, b, ctx)
    v = tr_point_sub(ct[1], ec_mul(G, m))
    valid = tr_eq_holds(z, G, a, e, ct[0])
    valid = valid and tr_eq_holds(z, pk, b, e, v)
    return TR_OK if valid else TR_BAD_PROOF


def tr_or_challenge(pk, ct, points, ctx, j):
    return chain(TR_OR_TAG, ctx, j, *tr_flat((pk,) + ct + points))


def tr_simulate(pk, c1, y, e, z):
    return (
        tr_point_sub(ec_mul(G, z), ec_mul(c1, e)),
        tr_point_sub(ec_mul(pk, z), ec_mul(y, e)),
    )


def tr_sig_or_prove(pk, ct, bit, r, ctx, j):
    """SigOr (a0, b0, a1, b1, e0, e1, z0, z1)."""
    if bit not in (0, 1) or not tr_on_curve(pk) or not tr_cipher_ok(ct):
        return None
    rr = r % N
    base = tr_secret_chain(TR_OR_NONCE_TAG, rr, ctx, pk, ct)
    base = word_hash(base, j)
    w = word_hash(base, 0) % N
    es = word_hash(base, 1)
    zs = word_hash(base, 2) % N
    real = (ec_mul(G, w), ec_mul(pk, w))
    y = tr_point_sub(ct[1], ec_mul(G, 1 - bit))
    sim = tr_simulate(pk, ct[0], y, es, zs)
    points = real + sim if bit == 0 else sim + real
    ch = tr_or_challenge(pk, ct, points, ctx, j)
    er = (ch - es) % TOP
    zr = (w + er % N * rr) % N
    return points + ((er, es, zr, zs) if bit == 0 else (es, er, zs, zr))


def tr_sig_or_verify(pf, pk, ct, ctx, j):
    a0, b0, a1, b1, e0, e1, z0, z1 = pf
    if not all(map(tr_on_curve, (pk,) + ct + pf[:4])):
        return TR_REFUSED
    ch = tr_or_challenge(pk, ct, pf[:4], ctx, j)
    if (e0 + e1) % TOP != ch:
        return TR_BAD_PROOF
    d = tr_point_sub(ct[1], G)
    tests = ((z0, G, a0, e0, ct[0]), (z0, pk, b0, e0, ct[1]),
             (z1, G, a1, e1, ct[0]), (z1, pk, b1, e1, d))
    return TR_OK if all(tr_eq_holds(*t) for t in tests) else TR_BAD_PROOF


def tr_nonce(base, i):
    return word_hash(base, i) % N


def tr_range_rest(bits, ct):
    total = functools.reduce(
        lambda acc, bit: ct_add(ct_add(acc, acc), bit),
        reversed(bits[:-1]), bits[-1],
    )
    return tr_cipher_sub(ct, total)


def tr_range_build(pk, ct, v, r, base, ctx, n=TR_BITS):
    """(bit ciphertexts, OR proofs, sum DLEQ); low n bits, as C build."""
    if not 1 <= n <= 256:
        return None
    rs = tuple(tr_nonce(base, i) for i in range(n))
    bits = tuple(ct_enc(pk, (v >> i) & 1, rs[i]) for i in range(n))
    proofs = tuple(tr_sig_or_prove(pk, bits[i], (v >> i) & 1,
                                  rs[i], ctx, i) for i in range(n))
    if any(p is None for p in proofs):
        return None
    t = sum((1 << i) * rs[i] for i in range(n)) % N
    d = tr_range_rest(bits, ct)
    pf = tr_sig_rand_prove(pk, d, 0, (r - t) % N, ctx)
    return (bits, proofs, pf) if pf is not None else None


def tr_range_prove(pk, ct, v, r, base, ctx):
    return (tr_range_build(pk, ct, v, r, base, ctx)
            if 0 <= v < TWO_P else None)


def tr_range_check(pf, pk, ct, ctx, n):
    bits, proofs, total = pf
    if not 1 <= n <= 256 or len(bits) != n or len(proofs) != n:
        return TR_REFUSED
    if not tr_on_curve(pk) or not tr_cipher_ok(ct):
        return TR_REFUSED
    first = next((res for i, p in enumerate(proofs)
                  if (res := tr_sig_or_verify(p, pk, bits[i], ctx, i))
                  != TR_OK), TR_OK)
    if first != TR_OK:
        return first
    return tr_sig_rand_verify(total, pk, tr_range_rest(bits, ct), 0, ctx)


def tr_range_verify(pf, pk, ct, ctx):
    return tr_range_check(pf, pk, ct, ctx, TR_BITS)


def tr_same_part(st, i):
    other = "k" if i == 0 else "o"
    key = tr_point_sub(st["key_h"], st["key_" + other])
    ct = (st["q_h"][0],
          tr_point_sub(st["q_h"][1], st["q_" + other][1]))
    return (key, ct)


def tr_rest_part(st, rest):
    d = tr_cipher_sub(tr_cipher_sub(st["own_h"], st["q_h"]), rest)
    return (d[0], (st["key_h"], d[1]))


def tr_contexts(ctx):
    return tuple(word_hash(tag, ctx)
                 for tag in (TR_TAG, TR_Q_TAG, TR_REST_TAG))


def tr_transfer_build(st, q, r, mu, x_h, seed):
    if tr_check_statement(st) != TR_OK:
        return None
    sctx, qctx, rctx = tr_contexts(st["ctx"])
    base = chain(TR_NONCE_TAG, seed, st["ctx"], q, r, mu, x_h)
    same = tuple(tr_sig_rand_prove(*tr_same_part(st, i), 0, r, sctx)
                 for i in range(2))
    q_bits = tr_range_build(st["key_h"], st["q_h"], q, r,
                            word_hash(base, TR_Q_TAG), qctx)
    if any(p is None for p in same) or q_bits is None:
        return None
    t = tr_nonce(base, 0)
    rest = ct_enc(st["key_h"], (mu - q) % N, t)
    rest_key = tr_sig_rand_prove(*tr_rest_part(st, rest), 0, x_h, sctx)
    rest_bits = tr_range_build(st["key_h"], rest, (mu - q) % (2**64),
                               t, word_hash(base, TR_REST_TAG), rctx)
    valid = rest_key is not None and rest_bits is not None
    return (same, q_bits, rest, rest_key, rest_bits) if valid else None


def tr_transfer_prove(st, q, r, mu, x_h, seed):
    """C transfer_prove, returning a structured proof or None."""
    if not 0 <= q <= mu < TWO_P:
        return None
    return tr_transfer_build(st, q, r, mu, x_h, seed)


def tr_transfer_verify(pf, st):
    """C transfer_verify result: OK 0, REFUSED 1, BAD_PROOF 3."""
    result = tr_check_statement(st)
    if result != TR_OK:
        return result
    same, q_bits, rest, rest_key, rest_bits = pf
    sctx, qctx, rctx = tr_contexts(st["ctx"])
    first = next((res for i in range(2)
                  if (res := tr_sig_rand_verify(
                      same[i], *tr_same_part(st, i), 0, sctx)) != TR_OK),
                 TR_OK)
    if first != TR_OK:
        return first
    result = tr_range_verify(q_bits, st["key_h"], st["q_h"], qctx)
    if result != TR_OK:
        return result
    if not tr_cipher_ok(rest):
        return TR_REFUSED
    result = tr_sig_rand_verify(rest_key, *tr_rest_part(st, rest), 0, sctx)
    return (tr_range_verify(rest_bits, st["key_h"], rest, rctx)
            if result == TR_OK else result)


def trw_dleq_put(pf):
    return tr_flat(pf[:2]) + (pf[2],)


def trw_or_put(pf):
    return tr_flat(pf[:4]) + pf[4:]


def trw_range_put(pf):
    bits, proofs, total = pf
    return (tuple(w for ct in bits for w in tr_flat(ct))
            + tuple(w for p in proofs for w in trw_or_put(p))
            + trw_dleq_put(total))


def trw_proof_put(pf):
    """1053 U256 words, in front/trwire.c put order."""
    same, q_bits, rest, rest_key, rest_bits = pf
    return (trw_dleq_put(same[0]) + trw_dleq_put(same[1])
            + trw_range_put(q_bits) + tr_flat(rest)
            + trw_dleq_put(rest_key) + trw_range_put(rest_bits))


def trw_points_get(words):
    return tuple((words[i], words[i + 1])
                 for i in range(0, len(words), 2))


def trw_dleq_get(words):
    return trw_points_get(words[:4]) + (words[4],)


def trw_or_get(words):
    return trw_points_get(words[:8]) + tuple(words[8:])


def trw_range_get(words):
    bits = tuple(trw_points_get(words[i:i + 4])
                 for i in range(0, 128, 4))
    proofs = tuple(trw_or_get(words[i:i + 12])
                   for i in range(128, 512, 12))
    return (bits, proofs, trw_dleq_get(words[512:517]))


def trw_range_points(pf):
    bits, proofs, total = pf
    return (tuple(p for ct in bits for p in ct)
            + tuple(p for proof in proofs for p in proof[:4])
            + total[:2])


def trw_proof_get(words):
    """Decode exact length and points; no proof validity check yet."""
    if len(words) != TRW_PROOF_LEN or any(u256(w) is None for w in words):
        return None
    words = tuple(words)
    same = (trw_dleq_get(words[:5]), trw_dleq_get(words[5:10]))
    qb = trw_range_get(words[10:527])
    rest = trw_points_get(words[527:531])
    rk = trw_dleq_get(words[531:536])
    rb = trw_range_get(words[536:])
    points = (same[0][:2] + same[1][:2] + trw_range_points(qb)
              + rest + rk[:2] + trw_range_points(rb))
    return (same, qb, rest, rk, rb) if all(map(tr_on_curve, points)) else None


def trw_m1_len(c, m):
    return m * (33 * 16 + 5) + c * 4 + c + c * (c + 1) * 5


def trw_m2_len(c):
    return 4 + c + c * 10 + 2 + 5


def tr_prove_words(st, q, mu, secrets):
    """Guest transferProve st q mu [r, x_h, seed], some words or None."""
    if len(secrets) != 3 or any(u256(w) is None for w in secrets):
        return None
    return bind(tr_transfer_prove(st, q, secrets[0], mu,
                                  secrets[1], secrets[2]), trw_proof_put)


def tr_verify_words(words, st):
    """Decode then run the TR check, None on bad wire or host refusal."""
    pf = trw_proof_get(words)
    if pf is None:
        return None
    result = tr_transfer_verify(pf, st)
    return None if result == TR_REFUSED else result


def tr_fixture_statement():
    h, k, o = tuple(ec_mul(G, x) for x in (11, 13, 17))
    cts = tuple(ct_enc(p, 5, 19) for p in (h, k, o))
    return tr_statement(h, k, o, claim_com(2, 1, 23),
                        claim_com(2, 1, 29), *cts, ct_enc(h, 50, 37))

# --- END PART TR ---

# --- BEGIN PART JR ---
JR_TAG = int.from_bytes(b"tranche-joint", "big")
JR_F_TAG = int.from_bytes(b"jrf", "big")
JR_Y_TAG = int.from_bytes(b"jry", "big")
JR_G_TAG = int.from_bytes(b"jrg", "big")
JR_NONCE_TAG = int.from_bytes(b"jrw", "big")


def jr_neg(p):
    return INF if p == INF else (p[0], -p[1] % P)


def jr_sub(a, b):
    return ec_add(a, jr_neg(b))


def jr_ct_sub(a, b):
    return (jr_sub(a[0], b[0]), jr_sub(a[1], b[1]))


def jr_on_curve(p):
    return p == INF or (0 <= p[0] < P and 0 <= p[1] < P
                        and (p[1] ** 2 - p[0] ** 3 - 7) % P == 0)


def jr_ct_on_curve(c):
    return all(map(jr_on_curve, c))


def jr_eq(z, b, a, e, p):
    return ec_mul(b, z) == ec_add(a, ec_mul(p, e))


def jr_sim(b, p, e, z):
    return jr_sub(ec_mul(b, z), ec_mul(p, e))


JR_OK = "JR_OK"
JR_REFUSED = "JR_REFUSED"
JR_BAD_PROOF = "JR_BAD_PROOF"
JR_CLOSED = "JR_CLOSED"
JR_AUTH_TAG = int.from_bytes(b"cairn-auth", "big")


def jr_flat(items):
    return tuple(w for item in items for w in item)


def jr_ct_words(ct):
    return ct[0] + ct[1]


def jr_dleq_words(pf):
    return pf[0] + pf[1] + (pf[2],)


def jr_dleq_get(w):
    return (w[:2], w[2:4], w[4])


def jr_sigma_or_words(pf):
    return jr_flat(pf[:4]) + pf[4:]


def jr_sigma_or_get(w):
    return tuple(w[i:i + 2] for i in range(0, 8, 2)) + w[8:12]


def jr_secret(tag, x, ctx, pk, ct):
    return chain(tag, x, ctx, *pk, *ct[0], *ct[1])


def jr_rand_challenge(pk, ct, m, a, b, ctx):
    return chain(int.from_bytes(b"rand", "big"), ctx, *pk,
                 *ct[0], *ct[1], m, *a, *b)


def jr_rand_prove(pk, ct, m, r, ctx):
    rr = r % N
    tag = int.from_bytes(b"randw", "big")
    w = word_hash(jr_secret(tag, rr, ctx, pk, ct), m) % N
    a, b = ec_mul(G, w), ec_mul(pk, w)
    e = jr_rand_challenge(pk, ct, m, a, b, ctx)
    return (a, b, (w + e % N * rr) % N)


def jr_rand_verify(pf, pk, ct, m, ctx):
    if not all(map(jr_on_curve, (pk,) + ct + pf[:2])):
        return JR_REFUSED
    a, b, z = pf
    e = jr_rand_challenge(pk, ct, m, a, b, ctx)
    good = (jr_eq(z, G, a, e, ct[0])
            and jr_eq(z, pk, b, e, jr_sub(ct[1], ec_mul(G, m))))
    return JR_OK if good else JR_BAD_PROOF


def jr_sigma_challenge(pk, ct, pf, ctx, slot):
    return chain(int.from_bytes(b"onehot", "big"), ctx, slot,
                 *pk, *ct[0], *ct[1], *jr_flat(pf[:4]))


def jr_sigma_or_prove(pk, ct, bit, r, ctx, slot):
    rr = r % N
    tag = int.from_bytes(b"onehotw", "big")
    base = word_hash(jr_secret(tag, rr, ctx, pk, ct), slot)
    w = word_hash(base, 0) % N
    es, zs = word_hash(base, 1), word_hash(base, 2) % N
    sim = 1 - bit
    ys = jr_sub(ct[1], ec_mul(G, sim))
    real_ab = (ec_mul(G, w), ec_mul(pk, w))
    sim_ab = (jr_sim(G, ct[0], es, zs), jr_sim(pk, ys, es, zs))
    ab = (real_ab, sim_ab) if bit == 0 else (sim_ab, real_ab)
    points = ab[0] + ab[1]
    ch = jr_sigma_challenge(pk, ct, points, ctx, slot)
    er = (ch - es) % TOP
    zr = (w + er % N * rr) % N
    ez = (er, es, zr, zs) if bit == 0 else (es, er, zs, zr)
    return points + ez


def jr_sigma_or_verify(pf, pk, ct, ctx, slot):
    if not all(map(jr_on_curve, (pk,) + ct + pf[:4])):
        return JR_REFUSED
    a0, b0, a1, b1, e0, e1, z0, z1 = pf
    ch = jr_sigma_challenge(pk, ct, pf, ctx, slot)
    good = ((e0 + e1) % TOP == ch
            and jr_eq(z0, G, a0, e0, ct[0])
            and jr_eq(z0, pk, b0, e0, ct[1])
            and jr_eq(z1, G, a1, e1, ct[0])
            and jr_eq(z1, pk, b1, e1, jr_sub(ct[1], G)))
    return JR_OK if good else JR_BAD_PROOF


def jr_nonce(base, i):
    return word_hash(base, i) % N


def jr_nonce_base(seed, ctx, x, y, cls):
    return chain(JR_NONCE_TAG, seed, ctx, x, y, cls)


def jr_caps(table):
    c = len(table["juris"])
    caps = tuple(sorted(set(table["cap"][a][b]
                            for a in range(c) for b in range(c)
                            if table["admit"][a][b] != 0)))
    return caps if (0 < c <= 8 and len(caps) <= 8
                    and all(0 <= v < TWO_P for v in caps)) else None


def jr_setup(table, st):
    caps = jr_caps(table)
    kh, kk = st["key_h"], st["key_k"]
    qh, qk = st["q_h"], st["q_k"]
    pts = (kh, kk, st["com_h"], st["com_k"]) + qh + qk
    if caps is None or not all(map(jr_on_curve, pts)) or qh[0] != qk[0]:
        return None
    mh = chain(JR_TAG, *kh, *kk, *kh) % N
    mk = chain(JR_TAG, *kh, *kk, *kk) % N
    j = ec_add(ec_mul(kh, mh), ec_mul(kk, mk))
    mu = (mh + mk) % N
    generators = tuple(map(tag_point, (TAG_G1, TAG_G2, TAG_H)))
    if mu == 0 or j == INF or None in generators:
        return None
    qj = (qh[0], ec_add(ec_mul(qh[1], mh), ec_mul(qk[1], mk)))
    return {"j": j, "mh": mh, "mk": mk, "mu": mu, "qj": qj,
            "caps": caps, "generators": generators,
            "cg": word_hash(JR_G_TAG, st["ctx"]),
            "cf": word_hash(JR_F_TAG, st["ctx"]),
            "cy": word_hash(JR_Y_TAG, st["ctx"])}


def jr_or_challenge(st, pf, ctx):
    words = tuple(w for i, branch in enumerate(st)
                  for j, atom in enumerate(branch)
                  for p in atom + pf[1][i][j][:2] for w in p)
    return chain(ctx, *words) % N


def jr_or_prove(st, real, secrets, base, ctx):
    k = len(st[0])

    def branch(i):
        d = sum(k if a == real else k + 1 for a in range(i))
        e = 0 if i == real else jr_nonce(base, d)
        start = d if i == real else d + 1

        def atom(j):
            b1, p1, b2, p2 = st[i][j]
            w = jr_nonce(base, start + j)
            return ((ec_mul(b1, w), ec_mul(b2, w), w) if i == real
                    else (jr_sim(b1, p1, e, w), jr_sim(b2, p2, e, w), w))

        return (e, tuple(atom(j) for j in range(k)))

    branches = tuple(branch(i) for i in range(len(st)))
    es, atoms = tuple(b[0] for b in branches), tuple(b[1] for b in branches)
    er = (jr_or_challenge(st, (es, atoms), ctx) - sum(es)) % N
    out_es = tuple(er if i == real else e for i, e in enumerate(es))
    out_atoms = tuple(
        tuple((a, b, (z + er * secrets[j]) % N)
              if i == real else (a, b, z)
              for j, (a, b, z) in enumerate(branch))
        for i, branch in enumerate(atoms))
    return (out_es, out_atoms)


def jr_or_verify(st, pf, ctx):
    es, atoms = pf
    pts = tuple(p for branch in atoms for a in branch for p in a[:2])
    if not all(map(jr_on_curve, pts)):
        return JR_REFUSED
    good = (all(0 <= e < N for e in es)
            and sum(es) % N == jr_or_challenge(st, pf, ctx)
            and all(jr_eq(z, b1, a, es[i], p1)
                    and jr_eq(z, b2, b, es[i], p2)
                    for i, branch in enumerate(st)
                    for (b1, p1, b2, p2), (a, b, z)
                    in zip(branch, atoms[i])))
    return JR_OK if good else JR_BAD_PROOF


def jr_class_atom(com, table, cx, a):
    g1, g2, h = cx["generators"]
    p = jr_sub(jr_sub(com, ec_mul(g1, table["juris"][a])),
               ec_mul(g2, table["status"][a]))
    return (h, p, INF, INF)


def jr_zero_atom(ct, cx):
    return (G, ct[0], cx["j"], ct[1])


def jr_f_statement(m1, table, st, cx):
    gates, fs, _ = m1

    def branch(a):
        def atom(b):
            admitted = table["admit"][a][b] != 0
            cap = table["cap"][a][b]
            gate = (gates[cx["caps"].index(cap)][0][32]
                    if admitted else CT_ZERO)
            return jr_zero_atom(jr_ct_sub(fs[b], gate), cx)

        return (jr_class_atom(st["com_h"], table, cx, a),) + tuple(
            atom(b) for b in range(len(fs)))

    return tuple(branch(a) for a in range(len(fs)))


def jr_y_statement(m1, m2, table, st, cx):
    return tuple((jr_class_atom(st["com_k"], table, cx, b),
                  jr_zero_atom(jr_ct_sub(m2[0], f), cx))
                 for b, f in enumerate(m1[1]))


def jr_gate_cipher(gate, cx, cap):
    bits = gate[0]
    weighted = functools.reduce(
        lambda acc, i: ct_add(ct_add(acc, acc), bits[i]),
        range(31, -1, -1), bits[32])
    acc = ct_add(ct_scale(weighted, cx["mu"]), cx["qj"])
    k = cx["mu"] * (cap + TWO_P) % N
    return (acc[0], jr_sub(acc[1], ec_mul(G, k)))


def jr_make_share(y, key, mu, x, ctx):
    t = mu * x % N
    d = ec_mul(y[0], t)
    ct = (ec_mul(key, mu), d)
    return (d, jr_rand_prove(y[0], ct, 0, t, ctx))


def jr_check_share(d, pf, y, key, mu, ctx):
    if not jr_on_curve(d):
        return JR_REFUSED
    return jr_rand_verify(pf, y[0], (ec_mul(key, mu), d), 0, ctx)


def jr_first_result(results):
    return next((r for r in results if r != JR_OK), JR_OK)


def jr_check_m1(m1, table, st, cx):
    gates, fs, fp = m1

    def gate_result(j):
        gate = gates[j]
        res = jr_first_result(jr_sigma_or_verify(pf, cx["j"], ct,
                                                cx["cg"], j * 33 + i)
                              for i, (pf, ct)
                              in enumerate(zip(gate[1], gate[0])))
        return (res if res != JR_OK else jr_rand_verify(
            gate[2], cx["j"], jr_gate_cipher(gate, cx, cx["caps"][j]),
            0, cx["cg"]))

    res = jr_first_result(gate_result(j) for j in range(len(gates)))
    if res != JR_OK:
        return res
    if not all(map(jr_ct_on_curve, fs)):
        return JR_REFUSED
    return jr_or_verify(jr_f_statement(m1, table, st, cx), fp, cx["cf"])


def jr_check_m2(m1, m2, table, st, cx):
    y, yp, d, dp = m2
    if not jr_ct_on_curve(y):
        return JR_REFUSED
    res = jr_or_verify(jr_y_statement(m1, m2, table, st, cx), yp, cx["cy"])
    return (res if res != JR_OK else jr_check_share(
        d, dp, y, st["key_k"], cx["mk"], cx["cy"]))


def jr_or_words(pf):
    return pf[0] + jr_flat(jr_dleq_words(a)
                              for branch in pf[1] for a in branch)


def jr_or_get(w, n, k):
    return (w[:n], tuple(tuple(jr_dleq_get(
        w[n + (i * k + j) * 5:n + (i * k + j + 1) * 5])
        for j in range(k)) for i in range(n)))


def jr_gate_words(gate):
    return (jr_flat(map(jr_ct_words, gate[0]))
            + jr_flat(map(jr_sigma_or_words, gate[1]))
            + jr_dleq_words(gate[2]))


def jr_gate_get(w):
    bits = tuple((w[i:i + 2], w[i + 2:i + 4])
                 for i in range(0, 132, 4))
    proofs = tuple(jr_sigma_or_get(w[i:i + 12])
                   for i in range(132, 528, 12))
    return (bits, proofs, jr_dleq_get(w[528:533]))


def jr_m1_words(m1):
    return (jr_flat(map(jr_gate_words, m1[0]))
            + jr_flat(map(jr_ct_words, m1[1])) + jr_or_words(m1[2]))


def jr_m1_get(w, c, m):
    start = 533 * m
    fs = tuple((w[i:i + 2], w[i + 2:i + 4])
               for i in range(start, start + c * 4, 4))
    return (tuple(jr_gate_get(w[i:i + 533])
                  for i in range(0, start, 533)), fs,
            jr_or_get(w[start + c * 4:], c, c + 1))


def jr_m2_words(m2):
    return (jr_ct_words(m2[0]) + jr_or_words(m2[1]) + m2[2]
            + jr_dleq_words(m2[3]))


def jr_m2_get(w, c):
    end = 4 + c * 11
    return ((w[:2], w[2:4]), jr_or_get(w[4:end], c, 2),
            w[end:end + 2], jr_dleq_get(w[end + 2:end + 7]))


def jr_m3_words(m3):
    return m3[0] + jr_dleq_words(m3[1])


def jr_m3_get(w):
    return (w[:2], jr_dleq_get(w[2:]))


def jr_or_on_curve(pf):
    return all(jr_on_curve(p) for branch in pf[1]
               for atom in branch for p in atom[:2])


def jr_m1_on_curve(m1):
    gates, fs, fp = m1
    return (all(jr_ct_on_curve(ct) for gate in gates for ct in gate[0])
            and all(jr_on_curve(p) for gate in gates
                    for pf in gate[1] for p in pf[:4])
            and all(jr_on_curve(p) for gate in gates for p in gate[2][:2])
            and all(map(jr_ct_on_curve, fs)) and jr_or_on_curve(fp))


def jr_m2_on_curve(m2):
    return (jr_ct_on_curve(m2[0]) and jr_or_on_curve(m2[1])
            and all(map(jr_on_curve, (m2[2],) + m2[3][:2])))


def jr_words_ok(words, size):
    return (words is not None and len(words) == size
            and all(isinstance(w, int) and 0 <= w < TOP for w in words))


def jr_send(table, st, q, r, a, r_h, seed):
    """jrSend host path: serialized M1, or None on refusal."""
    cx = jr_setup(table, st)
    c = len(table["juris"])
    if cx is None or not 0 <= q < TWO_P or not 0 <= a < c:
        return None
    base = jr_nonce_base(seed, st["ctx"], q, r, a)

    def gate(j):
        w = cx["caps"][j] + TWO_P - q
        ss = tuple(jr_nonce(base, j * 33 + i) for i in range(33))
        bits = tuple(ct_enc(cx["j"], (w >> i) & 1, ss[i])
                     for i in range(33))
        proofs = tuple(jr_sigma_or_prove(
            cx["j"], bits[i], (w >> i) & 1, ss[i], cx["cg"], j * 33 + i)
            for i in range(33))
        t = (cx["mu"] * sum((1 << i) * ss[i] for i in range(33)) + r) % N
        partial = (bits, proofs, None)
        total = jr_gate_cipher(partial, cx, cx["caps"][j])
        return (bits, proofs, jr_rand_prove(cx["j"], total, 0, t, cx["cg"]))

    gates = tuple(gate(j) for j in range(len(cx["caps"])))
    xs = tuple(jr_nonce(base, 512 + b) for b in range(c))

    def f_cipher(b):
        z = ct_enc(cx["j"], 0, xs[b])
        if table["admit"][a][b] == 0:
            return z
        j = cx["caps"].index(table["cap"][a][b])
        return ct_add(z, gates[j][0][32])

    fs = tuple(f_cipher(b) for b in range(c))
    partial = (gates, fs, None)
    fst = jr_f_statement(partial, table, st, cx)
    fp = jr_or_prove(fst, a, (r_h,) + xs, word_hash(base, JR_F_TAG),
                     cx["cf"])
    return jr_m1_words((gates, fs, fp))


def jr_select(table, st, words1, b, r_k, x_k, seed):
    """jrSelect host path: serialized M2, or None on refusal."""
    cx = jr_setup(table, st)
    c = len(table["juris"])
    if cx is None:
        return None
    size = 533 * len(cx["caps"]) + c * 4 + c + 5 * c * (c + 1)
    if not 0 <= b < c or not jr_words_ok(words1, size):
        return None
    m1 = jr_m1_get(words1, c, len(cx["caps"]))
    if not jr_m1_on_curve(m1) or jr_check_m1(m1, table, st, cx) != JR_OK:
        return None
    base = jr_nonce_base(seed, st["ctx"], r_k, x_k, b)
    x = jr_nonce(base, 0)
    y = ct_add(m1[1][b], ct_enc(cx["j"], 0, x))
    yst = jr_y_statement(m1, (y,), table, st, cx)
    yp = jr_or_prove(yst, b, (r_k, x), word_hash(base, JR_Y_TAG), cx["cy"])
    d, dp = jr_make_share(y, st["key_k"], cx["mk"], x_k, cx["cy"])
    return jr_m2_words((y, yp, d, dp))


def jr_decode_pair(table, st, words1, words2):
    cx = jr_setup(table, st)
    if cx is None:
        return None
    c, m = len(table["juris"]), len(cx["caps"])
    size1 = 533 * m + c * 4 + c + 5 * c * (c + 1)
    if not jr_words_ok(words1, size1) or not jr_words_ok(words2, 11 * c + 11):
        return None
    m1, m2 = jr_m1_get(words1, c, m), jr_m2_get(words2, c)
    return ((cx, m1, m2) if jr_m1_on_curve(m1) and jr_m2_on_curve(m2)
            else None)


def jr_outcome(m2, dh):
    return JR_OK if jr_sub(jr_sub(m2[0][1], dh), m2[2]) == G else JR_CLOSED


def jr_open(table, st, words1, words2, x_h):
    """jrOpen: M3 words when open, () when closed, or None on failure."""
    decoded = jr_decode_pair(table, st, words1, words2)
    if decoded is None:
        return None
    cx, m1, m2 = decoded
    checks = (lambda: jr_check_m1(m1, table, st, cx),
              lambda: jr_check_m2(m1, m2, table, st, cx))
    res = jr_first_result(check() for check in checks)
    if res != JR_OK:
        return None
    m3 = jr_make_share(m2[0], st["key_h"], cx["mh"], x_h, cx["cy"])
    return jr_m3_words(m3) if jr_outcome(m2, m3[0]) == JR_OK else ()


def jointr_verify(table, st, words1, words2, words3):
    """The C jointr_verify result, from canonical serialized messages."""
    decoded = jr_decode_pair(table, st, words1, words2)
    if decoded is None or not jr_words_ok(words3, 7):
        return JR_REFUSED
    cx, m1, m2 = decoded
    m3 = jr_m3_get(words3)
    if not all(map(jr_on_curve, (m3[0],) + m3[1][:2])):
        return JR_REFUSED
    checks = (lambda: jr_check_m1(m1, table, st, cx),
              lambda: jr_check_m2(m1, m2, table, st, cx),
              lambda: jr_check_share(m3[0], m3[1], m2[0], st["key_h"],
                                     cx["mh"], cx["cy"]))
    res = jr_first_result(check() for check in checks)
    return jr_outcome(m2, m3[0]) if res == JR_OK else res


def jrSend(table, a, st, q, secrets):
    return (jr_send(table, st, q, secrets[0], a, secrets[1], secrets[2])
            if jr_words_ok(secrets, 3) else None)


def jrSelect(table, b, st, m1, secrets):
    return (jr_select(table, st, m1, b, secrets[0], secrets[1], secrets[2])
            if jr_words_ok(secrets, 3) else None)


def jrOpen(table, st, m1, m2, secrets):
    return (jr_open(table, st, m1, m2, secrets[0])
            if jr_words_ok(secrets, 1) else None)


def schnorr_verify(px, sig, head, e):
    """frost.c verification of (rx,z) and message (head,e)."""
    if not jr_words_ok(sig, 2) or not jr_words_ok((px, head, e), 3):
        return "AUTH_REFUSED"
    rx, z = sig
    p, r = lift_x(px), lift_x(rx)
    if not 0 <= z < N or p is None or r is None:
        return "AUTH_REFUSED"
    c = chain(JR_AUTH_TAG, px, rx, head, e) % N
    return ("AUTH_OK" if ec_mul(G, z) == ec_add(r, ec_mul(p, c))
            else "AUTH_BAD_SIG")


def jr_schnorr_sign(x, head, e, k):
    """A deterministic test signer, normalizing to smaller-root points."""
    pub, nonce_point = ec_mul(G, x), ec_mul(G, k)
    secret = x % N if pub == lift_x(pub[0]) else -x % N
    nonce_scalar = k % N if nonce_point == lift_x(nonce_point[0]) else -k % N
    c = chain(JR_AUTH_TAG, pub[0], nonce_point[0], head, e) % N
    return (nonce_point[0], (nonce_scalar + c * secret) % N)
# --- END PART JR ---


# --- BEGIN GUEST CLOSURE ---
K0 = zk_key(0)
RING = (ec_mul(G, K0), ec_mul(G, zk_key(1)))
NIL_PROOF = ((), (), (), ())
TAG_TRANSFER = int.from_bytes(b"tranche-transfer", "big")
SIG_GOOD = (
    0x6A03CF6D9FAD0D9353AA809E4D0F3FF5E655AF314EDEDAF5C3EDDA4B6C18AE8F,
    0xD84F9B49757CC5BE7B461F35BB26528476865ED3F55A4A8AD851B05E8A19185C,
)
SIG_NIL = (
    0xE8C4B7791A89528519EA87F22A6BA9F1CE02B2F2D92C817E1F235814CF0DD173,
    0x7EBD587A750312BC5865FA39D7FE685ACB69E44577F0DFEDC5901D1A9A8CFD04,
)


def id_of(x: int, r: int):
    """idOf: (x G, claimCom 2 1 r, ring2, the ring signature by zkKey 0)."""
    key = ec_mul(G, x)
    return bind(
        claim_com(2, 1, r),
        lambda c: bind(
            attest_sign(RING, K0, key, c), lambda s: (key, c, RING, s)
        ),
    )


def bare_of(x, r):
    return bind(claim_com(2, 1, r), lambda c: (ec_mul(G, x), c, RING, ()))


def attest_verify(ring, key, com, sig):
    """The closed attestVerify path, including the signature length check."""
    if not 1 <= len(ring) <= 28:
        return None
    if not all(tr_on_curve(p) and p != INF for p in ring):
        return None
    if not tr_on_curve(key) or not tr_on_curve(com):
        return None
    if len(sig) != len(ring) + 1:
        return False
    if any(u256(w) is None for w in sig):
        return None
    if any(s >= N for s in sig[1:]):
        return False
    d = chain(*tr_flat(ring))
    m = chain(*key, *com)
    end = functools.reduce(
        lambda c, ps: challenge(
            d, m, ec_add(ec_mul(G, ps[1]), ec_mul(ps[0], c))
        ),
        zip(ring, sig[1:]),
        sig[0],
    )
    return end == sig[0]


def attested(cov, ident):
    valid = attest_verify(ident[2], ident[0], ident[1], ident[3])
    ring_in = all(p in cov["issuers"] for p in ident[2])
    return (True, ident) if valid and ring_in else (False, "badAttest")


def ex_bind(e, f):
    return f(e[1]) if e[0] else e


def r_rule(h, k):
    return 100 if h == (2, 1) and k == (2, 1) else None


def table_rows():
    claims = tuple((j, s) for j in (1, 2, 3) for s in (0, 1))
    return tuple((h, k, r_rule(h, k)) for h in claims for k in claims
                 if r_rule(h, k) is not None)


def rows_table(rows):
    classes = tuple(dict.fromkeys(c for row in rows for c in row[:2]))
    caps = {(h, k): cap for h, k, cap in rows}
    return {
        "juris": tuple(c[0] for c in classes),
        "status": tuple(c[1] for c in classes),
        "admit": tuple(tuple((h, k) in caps for k in classes)
                       for h in classes),
        "cap": tuple(tuple(caps.get((h, k), 0) for k in classes)
                     for h in classes),
    }


def covenant():
    return {"polity": ((), 1, 1, 1, 0, 0), "issuers": RING,
            "key_open": ec_mul(G, 17), "rows": table_rows(),
            "policy": None, "pay_cfg": (0, 0)}


def make_holding(ident, own, pub):
    return (ident, own, pub, CT_ZERO)


def hold_h():
    return bind(id_of(11, 23), lambda d: make_holding(
        d, ct_enc(ec_mul(G, 11), 50, 37),
        ct_enc(ec_mul(G, 17), 50, 37)))


def q_all():
    return tuple(ct_enc(ec_mul(G, x), 5, 19) for x in (11, 13, 17))


def make_measure(hs, supply, distributed):
    if len(hs) >= 2**64:
        return (False, "overflow")
    if len(hs) > 1024:
        return (False, "full")
    return (True, (hs, supply, distributed))


def g_chain(table, st):
    return bind(jrSend(table, 0, st, 5, (19, 23, 31)), lambda m1: bind(
        jrSelect(table, 0, st, m1, (29, 13, 41)), lambda m2: bind(
            jrOpen(table, st, m1, m2, (11,)), lambda m3: bind(
                tr_prove_words(st, 5, 50, (19, 11, 43)),
                lambda pf: (pf, m1, m2, m3)))))


def words_digest(a, words):
    """eval.c:892-893 folds the last word first; hash takes (acc,word)."""
    return functools.reduce(word_hash, reversed(words), a)


def tr_proof_digest(proof):
    return functools.reduce(words_digest, proof, 0)


def tr_digest(st):
    points = tuple(st[k] for k in
                   ("key_h", "key_k", "key_o", "com_h", "com_k"))
    ciphers = tuple(st[k] for k in ("q_h", "q_k", "q_o", "own_h"))
    words = tr_flat(points) + tuple(w for c in ciphers for p in c for w in p)
    return functools.reduce(word_hash, words, TAG_TRANSFER)


def tr_own(s, key):
    return functools.reduce(
        lambda b, h: (True, h[1]) if h[0][0] == key else b,
        s[0], (False, "badProof"))


def tr_st(cov, t, own):
    f, k, q, proof, rx, z = t
    return {
        "key_h": f[0], "key_k": k[0], "key_o": cov["key_open"],
        "com_h": f[1], "com_k": k[1], "q_h": q[0], "q_k": q[1],
        "q_o": q[2], "own_h": own,
    }


def safe_ct_add(a, b):
    return ct_add(a, b) if tr_cipher_ok(a) and tr_cipher_ok(b) else None


def safe_ct_sub(a, b):
    return tr_cipher_sub(a, b) if tr_cipher_ok(a) and tr_cipher_ok(b) else None


def ct_move(fo, fi, c, a, b):
    return bind(safe_ct_sub(c, a) if fo else c,
                lambda d: safe_ct_add(d, b) if fi else d)


def tr_put(fo, fi, q, h, bag):
    updated = bind(ct_move(fo, fi, h[1], q[0], q[1]), lambda own: bind(
        ct_move(fo, fi, h[2], q[2], q[2]),
        lambda pub: (bag[0], ((h[0], own, pub, h[3]),) + bag[1])))
    return (False, bag[1]) if updated is None else updated


def tr_bag(kf, kt, q, hs):
    return functools.reduce(
        lambda bag, h: tr_put(h[0][0] == kf, h[0][0] == kt, q, h, bag),
        reversed(hs), (True, ()))


def tr_new(s, key):
    return not any(h[0][0] == key for h in s[0])


def tr_room(s, key):
    return len(s[0]) < 1024 if tr_new(s, key) else True


def tr_end(s, ident, q, bag):
    if not bag[0]:
        return (False, "outOfRange")
    new = ((make_holding(ident, q[1], q[2]),)
           if tr_new(s, ident[0]) else ())
    return make_measure(bag[1] + new, s[1], s[2])


def transfer_verify(table, st, proof):
    host_st = tr_statement(*(st[k] for k in (
        "key_h", "key_k", "key_o", "com_h", "com_k", "q_h", "q_k",
        "q_o", "own_h")))
    if host_st is None:
        return None
    tr = tr_verify_words(proof[0], host_st)
    jr = jointr_verify(table, host_st, *proof[1:])
    return (None if tr is None or jr == JR_REFUSED
            else tr == TR_OK and jr == JR_OK)


def tr_check(cov, s, t, st):
    f, k, q, proof, rx, z = t
    if schnorr_verify(f[0][0], (rx, z), tr_digest(st),
                      tr_proof_digest(proof)) != "AUTH_OK":
        return (False, "badSig")
    if not tr_room(s, k[0]):
        return (False, "full")
    valid = transfer_verify(rows_table(cov["rows"]), st, proof)
    return (tr_end(s, k, q, tr_bag(f[0], k[0], q, s[0]))
            if valid else (False, "badProof"))


def transfer(cov, s, t):
    return ex_bind(attested(cov, t[0]), lambda f: ex_bind(
        attested(cov, t[1]), lambda k: ex_bind(
            tr_own(s, f[0]), lambda own: tr_check(cov, s, t,
                                                 tr_st(cov, t, own)))))


def pub_sum(s):
    """The evaluated fmChain of public ciphertext additions."""
    result = functools.reduce(
        lambda c, h: bind(c, lambda a: safe_ct_add(a, h[2])), s[0], CT_ZERO)
    return (False, "badProof") if result is None else (True, result)


def l2_result(s, r):
    return ex_bind(pub_sum(s), lambda a: ex_bind(pub_sum(r), lambda b: (
        True, 0 if a[0] == b[0] and a[1] == b[1] and s[1] == r[1] else 2)))


def tr_l2(cov, h, f, k, q, proof, sig=SIG_GOOD):
    return ex_bind(make_measure((h,), 100, 0), lambda s: ex_bind(
        transfer(cov, s, (f, k, q, proof, *sig)), lambda r: l2_result(s, r)))


def tr_run(cov, h, f, k, q, proof, sig):
    return ex_bind(make_measure((h,), 100, 0), lambda s: ex_bind(
        transfer(cov, s, (f, k, q, proof, *sig)), lambda r: (True, len(r[0]))))


def show_option(v: typing.Optional[str]) -> str:
    return "none" if v is None else f"some {v}"


def show_nat_except(e):
    return f"(exEta Nat {e[1]})" if e[0] else f"(exFail Nat {e[1]})"


def fixture():
    cov = covenant()
    return (cov, hold_h(), id_of(11, 23), id_of(13, 29), q_all(),
            tr_fixture_statement())


def main():
    cov, h, f, k, q, st = fixture()
    chain_proof = g_chain(rows_table(cov["rows"]), st)
    proof = NIL_PROOF if chain_proof is None else chain_proof
    good = bind(h, lambda holding: bind(f, lambda sender: bind(
        k, lambda receiver: show_nat_except(
            tr_l2(cov, holding, sender, receiver, q, proof)))))
    bare = bind(h, lambda holding: bind(bare_of(11, 23), lambda sender: bind(
        k, lambda receiver: show_nat_except(
            tr_run(cov, holding, sender, receiver, q, NIL_PROOF, SIG_NIL)))))
    print(show_option(good))
    print(show_option(bare))


if __name__ == "__main__":
    main()
