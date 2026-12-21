"""Plot the measured standalone Fold input batch, with validation excluded."""
import argparse
import csv
from pathlib import Path
from statistics import median
import subprocess

import reportlab
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas


# Section 6.1 R1CS profiles, indexed by fresh-witness count.
PROFILES = {1: (70, 37), 2: (70, 38), 3: (74, 54)}


def read_data(path):
    with path.open(newline="") as src:
        rows = list(csv.DictReader(src))
    expected = [(i, s) for i in range(4) for s in ("fold", "rp_inputs")]
    if [(int(r["trial"]), r["stage"]) for r in rows] != expected:
        raise ValueError("Expected one warm-up and three paired trials")
    # The archived k=1 run predates the arity column.
    arity = int(rows[0].get("k", 1))
    if arity not in PROFILES:
        raise ValueError("Unsupported Fold arity")
    _, rank = PROFILES[arity]
    ring_bytes = 8 + 64 * 16
    # Ten F coefficients and k(k+1)/2 constant quotients for the quadratic fixture.
    quotients = arity * (arity + 1) // 2
    fold_bytes = 16 + 10 * ring_bytes + quotients * (24 + 8 * arity + ring_bytes)
    # Commitment, old and new evaluations, and the 15 coefficients of G.
    rings = rank + (arity + 2) + (arity + 3) + 15
    rp_bytes = rings * ring_bytes + 7 * 8 + 20 * (8 + 5 * 16)
    data = []
    for fold, rp in zip(rows[::2], rows[1::2]):
        for row in (fold, rp):
            if (int(row.get("k", 1)), int(row["m"]), int(row["mN"])) != (arity, 1024, 65536):
                raise ValueError("Unexpected workload")
        if int(rp["message_bytes"]) != rp_bytes or int(rp["rounds"]) != 20:
            raise ValueError("Unexpected input-only proof size or round count")
        if int(fold["message_bytes"]) != fold_bytes:
            raise ValueError("Unexpected Fold payload")
        phases = ("first", "sumcheck", "update")
        if int(rp["online_ns"]) != sum(int(rp[k + "_ns"]) for k in phases):
            raise ValueError("Inconsistent prover phase measurements")
        if int(fold["trial"]) == 0:
            continue
        sample = {}
        for name, key, scale in (("prove_s", "online_ns", 1e9),
                                 ("verify_ms", "verify_ns", 1e6),
                                 ("bytes", "message_bytes", 1)):
            a, b = int(fold[key]) / scale, int(rp[key]) / scale
            sample["fold_" + name] = a
            sample["rp_" + name] = b
            sample["total_" + name] = a + b
            sample["factor_" + name] = (a + b) / a
        for phase in phases:
            sample[phase + "_s"] = int(rp[phase + "_ns"]) / 1e9
            sample[phase + "_pct"] = 100 * int(rp[phase + "_ns"]) / int(rp["online_ns"])
        for name, row in (("fold", fold), ("rp", rp)):
            sample[name + "_validation_s"] = int(row["validation_ns"]) / 1e9
        data.append(sample)
    return arity, data


def write_summary(path, trials):
    stats = {k: median(r[k] for r in trials) for k in trials[0]}
    with path.open("w", newline="") as out:
        writer = csv.writer(out)
        writer.writerow(["metric", "median", "minimum", "maximum"])
        for key, value in stats.items():
            samples = [r[key] for r in trials]
            writer.writerow([key, value, min(samples), max(samples)])
    return stats


INK, NOTE, GRID = "#162F46", "#465F72", "#D5E0E5"
FOLD, RP, TOTAL = "#384F91", "#007E72", "#20374C"
W, H = 880, 546


def draw(path, arity, trials, stats):
    bits, rank = PROFILES[arity]
    fresh = {1: "one fresh witness", 2: "two fresh witnesses", 3: "three fresh witnesses"}[arity]
    fonts = Path(reportlab.__file__).parent / "fonts"
    for face, filename in (("Body", "Vera.ttf"), ("Strong", "VeraBd.ttf")):
        pdfmetrics.registerFont(TTFont(face, str(fonts / filename)))
    c = Canvas(str(path), pagesize=(W, H), invariant=1)
    c.setTitle("ProtogaLattice | Range proof for 65,536 coefficients per input")
    c.setAuthor("ProtogaLattice benchmarks")

    def label(x, y, value, size=11, color=INK, bold=False, right=False):
        face = "Strong" if bold else "Body"
        c.setFont(face, size)
        c.setFillColor(HexColor(color))
        width = pdfmetrics.stringWidth(value, face, size)
        if right:
            x -= width
        if x < 0 or x + width > W:
            raise ValueError(f"Text outside page: {value}")
        c.drawString(x, H - y, value)

    def rect(x, top, width, height, color):
        c.setFillColor(HexColor(color))
        c.rect(x, H - top - height, width, height, stroke=0, fill=1)

    label(30, 34, "Range-proof overhead for a single Fold step", 21, bold=True)
    label(30, 57, f"The batch checks {fresh} and the incoming accumulator. It excludes the Fold output.", 12, NOTE)
    label(30, 82, f"65,536 coefficients per input    /    m = 1,024    /    N = 64    /    k = {arity}", 10.7, INK, True)
    label(W-30, 82, f"ProtogaLattice    /    {bits}-bit q    /    Rank {rank}", 10.5, NOTE, right=True)
    rect(30, 96, W-60, 0.8, GRID)

    rows = (("Fold alone", "fold", FOLD), ("Range proof", "rp", RP), ("Fold + proof", "total", TOTAL))
    for j, (name, _, color) in enumerate(rows):
        label(30, 158 + 37*j, name, 11.6, color, True)
    rect(30, 253, W-60, 31, "#EFF5F8")
    label(37, 273, "Total / Fold", 11.1, INK, True)
    for x, field, title, fmt in ((157, "prove_s", "Prover time (s)", ".3f"),
                                 (393, "verify_ms", "Verifier replay (ms)", ".1f"),
                                 (629, "bytes", "Prover messages (bytes)", ",.0f")):
        label(x, 123, title, 12.1, bold=True)
        for j, (_, prefix, color) in enumerate(rows):
            v = stats[f"{prefix}_{field}"]
            width = 151 * v / stats["total_" + field]
            rect(x, 144 + 37*j, width, 17, color)
            label(x + 212, 157 + 37*j, format(v, fmt), 11.2, color, True, True)
        label(x + 212, 273, f"{stats['factor_' + field]:.2f}×", 11.6, INK, True, True)

    label(30, 318, "Prover time by trial (s)", 13.2, bold=True)
    label(W-30, 318, "Input validation excluded", 11, NOTE, right=True)
    cols = ((36, "Trial", None), (193, "Fold", "fold_prove_s"), (355, "First message", "first_s"),
            (495, "Sumcheck", "sumcheck_s"), (637, "Side update", "update_s"),
            (841, "Range proof total", "rp_prove_s"))
    for x, title, key in cols:
        label(x, 345, title, 10.6, NOTE, True, key is not None)
    rect(30, 352, W-60, 0.6, GRID)
    for i, record in enumerate(trials + [stats]):
        yy = 371 + 23*i
        last = i == len(trials)
        if last:
            rect(30, yy-15.5, W-60, 22, "#ECF7F5")
        label(36, yy, "Median" if last else str(i+1), 10.9, INK, last)
        for x, _, key in cols[1:]:
            label(x, yy, f"{record[key]:.3f}", 10.9, RP if key == "rp_prove_s" else INK, last, True)
    rect(30, 462, W-60, 0.6, GRID)
    label(30, 483, "Bars show medians after one warm-up. Totals and ratios are computed per trial before taking medians.", 10.3, NOTE)
    label(30, 502, "The first message includes ternary packing, the digit commitment, evaluations and encoding the public context.", 10.3, NOTE)
    label(30, 521, "Apple M4 Pro, single thread. Setup and output checks are excluded. Bytes count encoded prover messages only.", 10.3, NOTE)
    c.showPage()
    c.save()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path, default=Path("benchmarks/fold-inputs/trials.csv"))
    parser.add_argument("--out", type=Path, default=Path("output/pdf"))
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    arity, trials = read_data(args.input)
    stats = write_summary(args.input.with_name("summary.csv"), trials)
    suffix = "" if arity == 1 else f"-k{arity}"
    pdf = args.out / f"fold-inputs-65536{suffix}.pdf"
    draw(pdf, arity, trials, stats)
    subprocess.run(["pdftoppm", "-r", "144", "-png", "-singlefile", str(pdf),
                    str(pdf.with_suffix(""))], check=True)
