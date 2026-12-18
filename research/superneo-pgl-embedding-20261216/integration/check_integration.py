#!/usr/bin/env python3
"""Exact small-ring tests for packing and an explicitly conditional orbit lift.

These are algebraic checks, not a PGL implementation or a security proof.
"""
import json
import random
from pathlib import Path

q, N = 17, 4
zero = (0,)*N
one = (1,)+(0,)*(N-1)
group = tuple(range(1,2*N,2))
rng = random.Random(20261216)


def add(a,b):
    return tuple((x+y)%q for x,y in zip(a,b))


def neg(a):
    return tuple(-x%q for x in a)


def scale(a,c):
    return tuple(c*x%q for x in a)


def mul(a,b):
    c=[0]*N
    for i,x in enumerate(a):
        if not x:
            continue
        for j,y in enumerate(b):
            degree=i+j
            c[degree%N]+=((-1)**(degree//N))*x*y
    return tuple(x%q for x in c)


def monomial(exponent):
    exponent %= 2*N
    c=[0]*N
    c[exponent%N]=1 if exponent<N else q-1
    return tuple(c)


def sigma(a,g):
    result=[0]*N
    for i,x in enumerate(a):
        exponent=(g*i)%(2*N)
        result[exponent%N]=(x if exponent<N else -x)%q
    return tuple(result)


def trans(a):
    return (a[0],)+tuple(-a[N-i]%q for i in range(1,N))


def pack(z):
    assert len(z)%N==0
    return [tuple(x%q for x in z[j:j+N]) for j in range(0,len(z),N)]


def dot_ring(a,b):
    out=zero
    for x,y in zip(a,b):
        out=add(out,mul(x,y))
    return out


def orbit(w):
    return [[sigma(x,g) for x in w] for g in group]


def coordinate(U,block,index):
    total=zero
    for gi,g in enumerate(group):
        total=add(total,mul(sigma(monomial(-index),g),U[gi][block]))
    return scale(total,pow(N,-1,q))


def lift_polynomial(U):
    z=[coordinate(U,0,j) for j in range(N)]
    equations=[add(mul(z[0],z[1]),neg(z[2])),
               add(mul(z[3],z[3]),neg(z[3]))]
    # Pack the two output field equations into distinct coefficient positions.
    return add(equations[0],mul(monomial(1),equations[1]))


def run():
    cases = 250 if N == 4 else 20
    blocks = 2 if N == 4 else 1
    for _ in range(cases):
        a=[rng.randrange(q) for _ in range(blocks*N)]
        z=[rng.randrange(q) for _ in range(blocks*N)]
        abar=[trans(block) for block in pack(a)]
        w=pack(z)
        assert dot_ring(abar,w)[0]==sum(x*y for x,y in zip(a,z))%q
        U=orbit(w)
        for b in range(blocks):
            for r in range(N):
                assert coordinate(U,b,r)==scale(one,z[b*N+r])
        rho=tuple(rng.randrange(q) for _ in range(N))
        v=[tuple(rng.randrange(q) for _ in range(N)) for _ in range(blocks)]
        folded=[add(wj,mul(rho,vj)) for wj,vj in zip(w,v)]
        assert dot_ring(abar,folded)==add(dot_ring(abar,w),mul(rho,dot_ring(abar,v)))
        for g in group:
            assert sigma(mul(w[0],v[0]),g)==mul(sigma(w[0],g),sigma(v[0],g))
            assert sigma(sigma(w[0],g),pow(g,-1,2*N))==w[0]
        # Derived-key collision reduction: use an exact commutativity kernel
        # (A1,-A0), not a claim that this vector has cryptographically small norm.
        key=[tuple(rng.randrange(q) for _ in range(N)) for _ in range(2)]
        g=group[rng.randrange(len(group))]
        derived=[sigma(a,g) for a in key]
        kernel=[derived[1],neg(derived[0])]
        assert dot_ring(derived,kernel)==zero
        inverse=[sigma(v,pow(g,-1,2*N)) for v in kernel]
        assert dot_ring(key,inverse)==zero
        norm=lambda vv:max(abs(x if x<=q//2 else x-q) for v in vv for x in v)
        assert norm(kernel)==norm(inverse)
    valid=[1,q-1,q-1,1]+[0]*(N-4)
    invalid=[1,q-1,0,1]+[0]*(N-4)
    assert lift_polynomial(orbit(pack(valid)))==zero
    assert lift_polynomial(orbit(pack(invalid)))!=zero
    # PGL uses one common ring coefficient on every enlarged witness block.
    U=orbit(pack(valid))
    rho=monomial(1)
    common_fold=[[mul(rho,u) for u in block] for block in U]
    true_orbit=orbit([mul(rho,w) for w in pack(valid)])
    assert common_fold!=true_orbit
    # Hence an accumulator cannot reconstruct all orbit commitments from one.
    ct_counterexample=mul(monomial(1),monomial(N-1))[0]
    assert ct_counterexample==q-1
    # A fully split component distinguishes ct from ordinary Rq-polynomials:
    # x=2 is a root of X^4+1 mod17. v=X-2 vanishes there, but ct(v)=-2.
    crt=None
    if N == 4:
        assert (2**N+1)%q==0
        v=add(monomial(1),scale(one,-2))
        assert sum(c*2**i for i,c in enumerate(v))%q==0
        assert v[0]==q-2
        crt={'root':2,'v_coefficients':v,'v_at_root':0,'ct_v':v[0]}
    return {
      'scope':'Exact algebra only; no cryptographic security or integrated protocol tested.',
      'ring':{'q':q,'N':N,'polynomial':f'X^{N}+1'},
      'random_cases':cases,
      'packing_inner_product_identity':'passed',
      'full_ring_evaluation_homomorphism':'passed',
      'automorphism_coordinate_projection':'passed',
      'automorphism_composition_and_multiplication':'passed',
      'derived_key_kernel_reduction_and_norm_preservation':'passed',
      'orbit_lift_valid_and_invalid_field_relations':'passed',
      'common_ring_fold_leaves_orbit_subspace':'verified',
      'ct_non_Rq_linearity':{'ct_X_times_XpowNminus1':ct_counterexample,'ct_X':0,'ct_XpowNminus1':0},
      'CRT_obstruction_for_ct_as_Rq_polynomial':crt
    }


if __name__=='__main__':
    result={'cases':[run()]}
    q, N = 97, 64
    zero = (0,)*N
    one = (1,)+(0,)*(N-1)
    group = tuple(range(1,2*N,2))
    result['cases'].append(run())
    Path(__file__).with_name('algebra-results.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
