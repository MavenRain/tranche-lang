"""G5: the treasury keeps each inflow (g5-treasury.lang, g5DistD, g5Tr).

covN has the policy none, so fateOf covN is impossible (g5Impossible).
Under impossible, distribute is distRet: the measure does not change and
the treasury keeps a * 2^P of an inflow a (P = 32). The debreu branch of
distribute (G1 and G3) is not in the closure of the two defs, and no host
call is. g5M is makeMeasure with no holding, supply 100 and distributed 0u.
g5DistD distributes a rent inflow of 100u and gives distributed, 0u. g5Tr
is the treasury fold over a rent inflow of 100u and then a sale inflow of
7u, and gives the sum, 107 * 2^32. The program prints the normal forms of
g5DistD and g5Tr, in that order.
"""
import functools
import typing

TWO_P = 2**32
TOP = 2**256
MAX_HOLDERS = 1024


def bind(v, f):
    """The bind of Option: None stays None."""
    return None if v is None else f(v)


def u256(v: int) -> typing.Optional[int]:
    """v when it is a U256 word, else None (the kit u256 ops)."""
    return v if 0 <= v < TOP else None


def ex_bind(e, k):
    """exBind: k of the value of exEta, and exFail stays."""
    return k(e[1]) if e[0] else e


def or_fail(name: str, v):
    """orFail: exEta of some v, else exFail name."""
    return (False, name) if v is None else (True, v)


def make_measure(m, u: int, w: int):
    """makeMeasure: (holders, supply, distributed), full above 1024."""
    return (True, (m, u, w)) if len(m) <= MAX_HOLDERS else (False, "full")


def dist_ret(s, inflow):
    """distRet: the measure s and a 2^P, or full when it is not a U256."""
    return or_fail("full", bind(u256(inflow[1] * TWO_P), lambda t: (s, t)))


def ty_step(p, inflow):
    """tyStep: distribute the inflow, then add its U256 to the sum."""
    return ex_bind(
        dist_ret(p[0], inflow),
        lambda q: or_fail(
            "full", bind(u256(p[1] + q[1]), lambda t: (q[0], t))
        ),
    )


def treasury(s, inflows):
    """treasury: the steps in the ledger order from (s, 0u); a fail stays."""
    return functools.reduce(
        lambda e, i: ex_bind(e, lambda p: ty_step(p, i)),
        inflows,
        (True, (s, 0)),
    )


def show_except(e) -> str:
    """The normal form of an Except U256."""
    return f"exEta U256 {e[1]}u" if e[0] else f"exFail U256 {e[1]}"


g5_m = make_measure((), 100, 0)
g5_dist_d = ex_bind(
    g5_m,
    lambda s: ex_bind(dist_ret(s, ("rent", 100)), lambda r: (True, r[0][2])),
)
g5_tr = ex_bind(
    g5_m,
    lambda s: ex_bind(
        treasury(s, (("rent", 100), ("sale", 7))), lambda r: (True, r[1])
    ),
)
print(show_except(g5_dist_d))
print(show_except(g5_tr))
