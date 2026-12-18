#!/usr/bin/env python3
"""Check arithmetic/design choices in these documents, not protocol security."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def gadget(bound):
    if bound == 0:
        return []
    tau = 0
    while 3**tau < 2*bound+1:
        tau += 1
    prefix = [3**i for i in range(tau-1)]
    return prefix + [bound-sum(prefix)]


def check_gadgets():
    for bound in range(257):
        weights = gadget(bound)
        assert sum(weights) == bound
        values = {0}
        for weight in weights:
            values = {v+d*weight for v in values for d in (-1, 0, 1)}
        assert values == set(range(-bound, bound+1))
    return {"bounds_exhaustively_checked": [0, 256], "status": "passed"}


def check_boot_digits():
    cases = 0
    for base in range(2, 13):
        for arity in range(2, 5):
            cap = min(base**arity-1, 300)
            for value in range(-cap, cap+1):
                remainder = abs(value)
                digits = []
                for _ in range(arity):
                    remainder, digit = divmod(remainder, base)
                    digits.append((-1 if value < 0 else 1)*digit)
                assert remainder == 0
                assert all(abs(d) <= base-1 for d in digits)
                assert sum(d*base**j for j, d in enumerate(digits)) == value
                cases += 1
    return {"bases": [2, 12], "arities": [2, 4], "cases": cases, "status": "passed"}


def check_ledger():
    manifest = json.loads((HERE/'parameter-manifest.template.json').read_text())
    assert manifest['security_validated'] is False
    assert manifest['deployable'] is False
    assert all(v is None for v in manifest['missing_for_runtime'].values())
    ledger = manifest['derived_reference_ledger']
    T, b, k, kb, D = 48, 6912, 3, 2, 63192
    gamma = (2*kb-1)*T*(b-1)
    gp = T*gamma+(2*k-1)*T+1
    assert (b-1)**kb < gp+1 <= b**kb
    rho, rhob = (2*T)**k, (2*T)**kb
    ge = (2*k+1)*rho*gp
    gbe = 2*kb*gamma*(2*T)**(kb-1)*sum(b**j for j in range(kb))
    delta = T*(1+gamma+gp+k)
    B_D = D*delta
    terms = [2*rho*ge, 2*rhob*gbe, 4*rho*B_D+2*T*ge, 4*rhob*B_D+2*T*gbe]
    expected = {'gamma':gamma, 'gamma_prime_min':gp, 'rho':rho,
                'rho_boot':rhob, 'gamma_ext':ge,
                'gamma_boot_ext':gbe, 'B_sis':max(terms)}
    for key, value in expected.items():
        assert int(ledger[key]) == value, (key, ledger[key], value)
    assert len(gadget(gamma)) == 14
    assert len(gadget(gp)) == 17
    assert 2**5 >= 14+17
    return {'status':'passed', 'derived_values':expected,
            'Delta':delta, 'B_D':B_D, 'MSIS_terms':terms,
            'meaning':'Exact derived arithmetic only; no modulus or challenge sampler certified.'}


def check_storage():
    result = []
    for exponent in (27, 30):
        main = 2**exponent
        side = 32*main
        result.append({'log2_mN':exponent,
                       'main_16byte_GiB':main*16/2**30,
                       'side_16byte_GiB':side*16/2**30,
                       'side_8byte_GiB':side*8/2**30,
                       'packed_ternary_side_GiB':side*2/8/2**30,
                       'dense_Ahat_kappa54_16byte_TiB':side*54*16/2**40})
    return result


if __name__ == '__main__':
    result = {'scope':'Document design arithmetic; no protocol implementation or security theorem tested.',
              'gadget_coverage':check_gadgets(),
              'signed_bootstrap_digits':check_boot_digits(),
              'reference_bound_ledger':check_ledger(),
              'analytical_storage':check_storage()}
    (HERE/'design-checks.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result, indent=2))
