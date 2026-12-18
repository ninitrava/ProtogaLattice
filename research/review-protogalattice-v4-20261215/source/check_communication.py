"""Check only Table 3's algebraic message sizes, not its security or RP sizes."""
import json
from math import comb
from pathlib import Path

root = Path(__file__).resolve().parent
paper = json.loads((root / "parameter-table.json").read_text())
checks = []
for row in paper["rows"]:
    t, k, d = row["log2_mN"] - 6, row["k"], row["degree"]
    bytes_per_ring = 64 * row["q_bits"] / 8
    fold = (t + comb(k + 1, 2) * comb(k + d - 2, d - 2)) * bytes_per_ring / 1024
    boot = (row["kappa"] + 1 + 3 * comb(d, d - 2)) * bytes_per_ring / 1024
    check = {
        "degree": d, "log2_mN": row["log2_mN"], "k": k,
        "fold_KiB_derived": fold, "fold_KiB_reported": row["fold_KiB"],
        "boot_KiB_derived": boot, "boot_KiB_reported": row["boot_KiB"],
        "agrees_to_0.05KiB": abs(fold - row["fold_KiB"]) <= 0.050001
        and abs(boot - row["boot_KiB"]) <= 0.050001,
    }
    checks.append(check)
assert all(c["agrees_to_0.05KiB"] for c in checks)
result = {
    "scope": "Algebraic Fold and Boot messages only; dense quotient encoding and bit-packed ring elements. "
    "This does not validate PGL-RP extension-field representation, security, or total protocol bytes.",
    "formula_fold_ring_elements": "t + binom(k+1,2)*binom(k+d-2,d-2)",
    "formula_boot_ring_elements": "kappa + 1 + 3*binom(d,d-2), for k_prime=2, with t0/e0 reconstructed",
    "results": checks,
}
(root / "communication-checks.json").write_text(json.dumps(result, indent=2) + "\n")
print("PASS: all 12 Fold and Boot rows agree within printed rounding; RP and total sizes not validated.")
