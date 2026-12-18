#!/usr/bin/env python3
"""Exact checks for the supplied ProtogaLattice v4, not a security proof.

Standard library only. Run: python3 check_algebra.py
Polynomial certificates are over Z[Y_0,...,Y_{k-1},W_0,...,W_k].
"""
import json
import math
from pathlib import Path


def add(a, b, scale=1):
    c = a.copy()
    for mon, coef in b.items():
        c[mon] = c.get(mon, 0) + scale * coef
        if not c[mon]:
            del c[mon]
    return c


def mul(a, b):
    c = {}
    for x, u in a.items():
        for y, v in b.items():
            z = tuple(i+j for i, j in zip(x, y))
            c[z] = c.get(z, 0) + u*v
    return {m: v for m, v in c.items() if v}


def power(a, e):
    c = {(0,)*len(next(iter(a))): 1}
    for _ in range(e):
        c = mul(c, a)
    return c


def variable(i, n):
    e = [0]*n
    e[i] = 1
    return {tuple(e): 1}


def reduce_with_certificate(p, k):
    """Use Y_i*Y_j = Y_i - Z_ij, i<=j; preserve W variables."""
    todo, rem, quotient = p.copy(), {}, {}
    while todo:
        mon = max(todo, key=lambda x: (sum(x[:k]), x))
        coef = todo.pop(mon)
        indices = [i for i in range(k) for _ in range(mon[i])]
        if len(indices) < 2:
            rem = add(rem, {mon: coef})
            continue
        i, j = indices[:2]
        qmon = list(mon)
        qmon[i] -= 1
        qmon[j] -= 1
        quotient[(i, j)] = add(quotient.get((i, j), {}), {tuple(qmon): -coef})
        newmon = list(mon)
        newmon[j] -= 1
        todo = add(todo, {tuple(newmon): coef})
    return rem, quotient


def check_general_scalar_identity(k, degree):
    # W_j remain formal, so every scalar witness choice is covered by this identity.
    n = 2*k+1
    ys = [variable(i, n) for i in range(k)]
    ws = [variable(k+i, n) for i in range(k+1)]
    one = {(0,)*n: 1}
    cs = [ys[0]] + [add(ys[i], ys[i-1], -1) for i in range(1, k)] + [add(one, ys[-1], -1)]
    folded = {}
    interpolation = {}
    for c, w in zip(cs, ws):
        folded = add(folded, mul(c, w))
        interpolation = add(interpolation, mul(c, power(w, degree)))
    difference = add(power(folded, degree), interpolation, -1)
    remainder, quotients = reduce_with_certificate(difference, k)
    assert not remainder
    reconstruction = {}
    for (i, j), quotient in quotients.items():
        z = add(ys[i], mul(ys[i], ys[j]), -1)
        reconstruction = add(reconstruction, mul(quotient, z))
        assert all(sum(m[:k]) <= degree-2 for m in quotient)
    assert reconstruction == difference
    return {"k": k, "degree": degree, "identity_terms": len(difference), "certificate_terms": sum(map(len, quotients.values())), "residual": 0}


def challenge_capacity():
    # Coefficient-generating function (1+2x+2x^2+2x^3)^64.
    d = [1] + [0]*192
    for _ in range(64):
        e = [0]*193
        for i, count in enumerate(d):
            for j, mult in ((0, 1), (1, 2), (2, 2), (3, 2)):
                if i+j <= 192:
                    e[i+j] += mult*count
        d = e
    cumulative = [sum(d[:i+1]) for i in range(193)]
    count = cumulative[48]
    return {
        "N": 64, "coefficient_cap": 3, "operator_norm_budget": 48,
        "capacity_upper_bound_exact": count,
        "capacity_upper_bound_log2": math.log2(count),
        "theorem_certificate_limits": [
            {"t": t, "required_capacity_for_2^-128_single_degree_term": (2**t-1)*2**128,
             "best_possible_bits_for_single_degree_term": math.log2(count)-math.log2(2**t-1),
             "minimum_l1_budget_meeting_necessary_count": next(i for i, c in enumerate(cumulative) if c >= (2**t-1)*2**128)}
            for t in (21, 24)
        ],
        "interpretation": "Limits on the paper's stated upper-bound certificate, not an actual soundness-error lower bound or attack. Necessary counts ignore unit-difference restrictions and all other losses."
    }


def extraction_check():
    p = 101
    witnesses = [7, 9, 3, 11]
    ys = [2, 4, 6]
    ys2 = [8, 10, 12]
    k = len(ys)
    def fold(y):
        return (witnesses[-1] + sum(y[j]*(witnesses[j]-witnesses[j+1]) for j in range(k))) % p
    base = fold(ys)
    deltas = []
    for j in range(k):
        yp = ys.copy()
        yp[j] = ys2[j]
        z = (ys[j]-ys2[j]) % p
        deltas.append((base-fold(yp))*pow(z, -1, p) % p)
    recovered = [0]*(k+1)
    recovered[k] = (base-sum(y*d for y, d in zip(ys, deltas))) % p
    for j in reversed(range(k)):
        recovered[j] = (recovered[j+1]+deltas[j]) % p
    assert recovered == witnesses
    return {"field": p, "witnesses": witnesses, "recovered": recovered, "status": "pass; algebraic reference only"}


def boot_identity():
    # f(X)=X^2, k'=2, w0=-2,w1=3,b=7, D=(1,b+1).
    a, c, b = -2, 3, 7
    d0, d1 = 1, b+1
    p = -(a-c)**2*d0*(1-d0)-2*(a-c)*c*d0*(1-d1)-c*c*d1*(1-d1)
    rhs = a*a + b*c*c + p
    assert (a+b*c)**2 == rhs
    return {"w0": a, "w1": c, "b": b, "D": [d0, d1], "correction": p, "lhs": (a+b*c)**2, "rhs": rhs, "positive_correction_sign": True}


def depth_bound():
    # Backward extraction at boundary j: (2D-j)*Delta.
    checked = 0
    for T in (1, 48):
        for k in (1, 2, 3):
            for kp in (2, 3):
                rho, rhop = (2*T)**k, (2*T)**kp
                for D in (1, 10, 63192):
                    # Corollary 2's max mixed term covers 8T*B' for B'<=2 B_D.
                    assert 4*max(rho, rhop) >= 16*T
                    for j in (1, D):
                        assert (2*D-j) <= 2*D
                        assert (2*D-j+1) == (2*D-(j-1))
                    checked += 1
    return {"integer_sanity_cases": checked, "reverse_bound": "B_j=(2D-j)*Delta", "maximum": "B_0=2D*Delta", "status": "compatible with Corollary 2 factor 4; proof accounting, not an independent composition theorem"}


def small_challenge_counterexample():
    # f(w)=w, A=7, q=101; only valid fresh witness is zero, but t1=7.
    # Choose F=K=0 and old accumulator (t0,e)=(0,0). With y=1 the
    # invalid fresh input is discarded and the output witness zero is valid.
    q, A, t1 = 101, 7, 7
    assert A != 0 and t1 != 0
    accepts = []
    for y in (0, 1):
        tstar = (1-y)*t1 % q
        wstar = (1-y) % q
        estar = 0
        accepts.append(A*wstar % q == tstar and wstar == estar)
    assert accepts == [False, True]
    return {"q": q, "A": A, "C": [0, 1], "f": "f(w)=w", "fresh_commitment": t1,
            "valid_fresh_witness_exists": False, "accepting_outputs": sum(accepts), "challenges": 2,
            "scope": "Counterexample to unqualified challenge-set hypothesis of Theorem 2; not an attack on an instantiated large challenge set."}


def main():
    result = {
        "description": "Exact v4 algebra and soundness-budget checks; no complete protocol implementation or security theorem.",
        "symbolic_certificates": [check_general_scalar_identity(k, d) for k in (1, 2, 3) for d in (1, 2, 3, 5)],
        "coordinate_extraction": extraction_check(),
        "bootstrap": boot_identity(),
        "binary_power_rerandomization": {"t_values": [1, 2, 3, 4, 5], "distinct_subset_sums": all(len({sum(2**i for i in range(t) if mask >> i & 1) for mask in range(2**t)}) == 2**t for t in range(1, 6))},
        "challenge_capacity": challenge_capacity(),
        "reverse_depth_accounting": depth_bound(),
        "small_challenge_hypothesis_counterexample": small_challenge_counterexample(),
    }
    data = json.dumps(result, indent=2)
    Path(__file__).with_name("algebra-results.json").write_text(data + "\n")
    print(data)


if __name__ == "__main__":
    main()
