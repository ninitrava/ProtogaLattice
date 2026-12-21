"""Check the paired Figure 2/5 measurements and render the two benchmark plots.

Run with Python 3, ReportLab and Poppler's pdftoppm. The input is the CSV
printed by the figure5_overhead example, including trial zero at each size.
"""
import argparse
import csv
import math
import subprocess
from collections import defaultdict
from pathlib import Path
from statistics import median, quantiles

import reportlab
from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen.canvas import Canvas


def read_trials(path):
    groups = defaultdict(dict)
    with path.open(newline="") as src:
        for record in csv.DictReader(src):
            stage = record.pop("stage")
            row = {name: int(x) for name, x in record.items()}
            key = row["m"], row["trial"]
            m = row["m"]
            if m < 2 or m & (m-1) or row["mN"] != 64*m or stage in groups[key]:
                raise ValueError(f"Bad shape or repeated observation at {key}")
            if row["first_k"] != row["trial"] % 2:
                raise ValueError(f"Unexpected run order at {key}")
            if stage != "fold":
                phases = ["validation_ns", "first_ns", "sumcheck_ns", "update_ns"]
                if row["prove_ns"] != sum(row[p] for p in phases):
                    raise ValueError(f"Phase totals disagree at {key}")
                # Each ring encoding is 8 + 16*N bytes. Message and vector
                # length prefixes are eight bytes each. G is sent in full.
                k = int(stage[-1])
                ell_hat = m.bit_length()-1 + 5
                rounds = ell_hat + 6
                rings = 37 + (3+k) + (4+k) + (ell_hat+1)
                expected = rings*1032 + 7*8 + rounds*(8+5*16)
                if expected != row["message_bytes"]:
                    raise ValueError(f"Unexpected RP message length at {key}")
            groups[key][stage] = row
    datasets = defaultdict(list)
    for (m, trial), g in sorted(groups.items()):
        if list(g) != ["fold", f"rp{trial%2}", f"rp{1-trial%2}"]:
            raise ValueError(f"Incomplete or unordered trial at {m}, {trial}")
        if trial == 0:
            continue
        if (m, 0) not in groups or trial != len(datasets[m])+1:
            raise ValueError(f"Missing warm-up or trial for m={m}")
        obs = {}
        for stage, record in g.items():
            fields = ["prove", "verify", "validation"]
            if stage != "fold":
                fields.extend(["first", "sumcheck", "update"])
            for field in fields:
                obs[f"{stage}_{field}_ms"] = record[f"{field}_ns"]/1e6
            obs[f"{stage}_online_ms"] = (record["prove_ns"]-record["validation_ns"])/1e6
            obs[f"{stage}_bytes"] = record["message_bytes"]
        for field in ("prove_ms", "verify_ms", "online_ms", "bytes"):
            baseline = obs[f"fold_{field}"]
            extra = obs[f"rp1_{field}"]
            obs[f"combined_{field}"] = baseline + extra
            obs[f"combined_{field}_factor"] = (baseline + extra) / baseline
        for field in ("prove_ms", "verify_ms", "online_ms", "bytes", "validation_ms",
                      "first_ms", "sumcheck_ms", "update_ms"):
            obs[f"fresh_{field}"] = obs[f"rp1_{field}"] - obs[f"rp0_{field}"]
        obs["rp1_validation_first_pct"] = (
            100 * (obs["rp1_validation_ms"] + obs["rp1_first_ms"]) / obs["rp1_prove_ms"]
        )
        datasets[m].append(obs)
    if not datasets or len({len(v) for v in datasets.values()}) != 1:
        raise ValueError("No complete balanced dataset")
    return datasets


def summarize(data, path):
    summary = []
    for m, obs in data.items():
        row = dict(m=m, mN=64*m, repetitions=len(obs))
        for name in obs[0]:
            values = [o[name] for o in obs]
            row[name] = median(values)
            if name in ("fresh_prove_ms", "fresh_verify_ms", "fresh_sumcheck_ms",
                        "rp1_prove_ms", "rp1_verify_ms"):
                low, _, high = quantiles(values, n=4, method="inclusive") if len(values)>1 else values*3
                row[name+"_q1"], row[name+"_q3"] = low, high
        summary.append(row)
    with path.open("w", newline="") as out:
        writer = csv.DictWriter(out, fieldnames=summary[0].keys())
        writer.writeheader()
        for row in summary:
            writer.writerow({k:round(v,6) for k,v in row.items()})
    return summary


# All coordinates are in points from the top left.
W, H = 880, 576
INK = "#162F46"
TEXT = "#43596B"
GRID = "#D5E0E5"
FOLD = "#334C85"
RP = "#008579"
DARK = "#006D62"
DOT = "#7D96BB"
ZERO = "#879CAC"
TINT = "#EFF7F6"


def text(x, y, value, size=11, color=INK, bold=False, align="left"):
    face = "Strong" if bold else "Body"
    c.setFont(face, size)
    c.setFillColor(HexColor(color))
    width = pdfmetrics.stringWidth(value, face, size)
    x -= {"left":0, "center":0.5, "right":1}[align]*width
    if x < 0 or x+width > W:
        raise ValueError(f"Text outside page: {value}")
    c.drawString(x, H-y, value)


def rule(x, y, end, color=GRID, weight=0.65):
    c.setStrokeColor(HexColor(color))
    c.setLineWidth(weight)
    c.line(x, H-y, end, H-y)


def box(x, y, width, height, color):
    c.setFillColor(HexColor(color))
    c.rect(x, H-y-height, width, height, stroke=0, fill=1)


def scale(lo, hi):
    if hi <= lo:
        return [-1, 0, 1]
    target = (hi-lo)/4.3
    order = 10**math.floor(math.log10(target))
    step = next(s*order for s in (1,1.5,2,2.5,3,4,5,6,8,10) if s*order >= target)
    return [i*step for i in range(math.floor(lo/step), math.ceil(hi/step)+1)]


def axes(x, title, low, high, rows, delta=False):
    left, right, top, bottom = x+41, x+385, 148, 322
    text(x, 122, title, 13.5, bold=True)
    ticks = scale(low,high)
    def y(v):
        return bottom - (v-ticks[0])/(ticks[-1]-ticks[0])*(bottom-top)
    for tick in ticks:
        rule(left, y(tick), right, ZERO if tick == 0 else GRID, 1 if tick == 0 else 0.6)
        text(left-10,y(tick)+3.6,f"{tick:g}",10,TEXT,align="right")
    centers = [left+(j+0.5)*(right-left)/len(rows) for j in range(len(rows))]
    for pos,row in zip(centers,rows):
        text(pos,bottom+17,f"{row['mN']:,}",10.5,align="center")
    if delta:
        text(x, bottom+17, "mN", 9.5, TEXT)
        text(x, bottom+35, "Med.", 9.5, DARK, True)
    else:
        text((left+right)/2,bottom+37,"Coefficients per witness (mN)",10.5,TEXT,align="center")
    return centers, y


def top(title, subtitle):
    text(32,34,title,20.5,bold=True)
    text(32,56,subtitle,11.3,TEXT)


def stacks(rows):
    top("Cost of adding the batched range proof to Fold",
        "ProtogaLattice   /   One fresh witness, the incoming accumulator and the output of Fold")
    for x, name, color in [(32,"Fold alone",FOLD), (162,"Added range proof",RP)]:
        box(x,74,13,10,color)
        text(x+20,83,name,10.7)
    text(W-32,83,"Apple M4 Pro    /    70-bit q    /    N = 64    /    Rank 37",10.5,TEXT,align="right")
    for x, label, key, divisor, precision in [
        (32,"Prover time (s)","prove_ms",1000,3),
        (462,"Verifier replay time (ms)","verify_ms",1,1),
    ]:
        heights = [(row["fold_"+key]+row["rp1_"+key])/divisor for row in rows]
        centers,y = axes(x, label, 0, max(heights)*1.07, rows)
        for pos,row,h in zip(centers,rows,heights):
            base = row["fold_"+key]/divisor
            extra = row["rp1_"+key]/divisor
            box(pos-19,y(base),38,y(0)-y(base),FOLD)
            box(pos-19,y(h),38,y(base)-y(h),RP)
            box(pos-23,y(h)-16,46,12,"#FFFFFF")
            text(pos,y(h)-7,f"+{extra:.{precision}f}",10,DARK,True,"center")
    last = rows[-1]
    text(32,388, f"Breakdown at {last['mN']:,} coefficients per witness",13.5,bold=True)
    columns = [476,663,836]
    for x, label in zip(columns, ["Prover (ms)", "Verifier (ms)", "Messages (bytes)"]):
        text(x,408,label,10,TEXT,True,"right")
    rule(32,414,W-32)
    for i,(name,stage) in enumerate([
        ("Fold alone","fold"),
        ("Range proof for both accumulators","rp0"),
        ("Range proof including the fresh witness","rp1"),
        ("Fresh witness, paired change [Q1, Q3]","fresh")
    ]):
        yy = 430 + i*21
        highlight = stage=="fresh"
        if highlight:
            box(32,yy-14,W-64,20,TINT)
        color = DARK if highlight else INK
        text(40,yy,name,10.5,color,highlight)
        for column,field in zip(columns,["prove_ms","verify_ms","bytes"]):
            key = stage+"_"+field
            v = last[key]
            if field == "bytes":
                fmt = f"{v:+,.0f}" if highlight else f"{v:,.0f}"
            elif highlight:
                fmt = f"{v:+.1f}  [{last[key+'_q1']:+.1f}, {last[key+'_q3']:+.1f}]"
            else:
                fmt = f"{v:,.2f}"
            text(column,yy,fmt,10.7,color,highlight,"right")
    rule(32,512,W-32)
    text(32,532,f"Bars stack separate medians of {last['repetitions']} trials per size. The paired change is the median within-trial difference and its quartiles.",10,TEXT)
    text(32,550,"Prover times include input validation. Message sizes use the reference encoding. Setup and final opening checks are excluded.",10,TEXT)
    c.showPage()


def paired(data, rows):
    top("Marginal cost of one fresh witness",
        "Each pair uses the same two accumulators and key. The only change in the range statement is the fresh input.")
    c.setFillColor(HexColor(DOT))
    c.circle(38,H-79,3.1,stroke=0,fill=1)
    text(51,83,"One paired difference",10.7)
    rule(227,79,249,DARK,3.5)
    text(258,83,"Median",10.7)
    text(W-32,83,"Difference = time with one fresh witness minus time with none.",10.3,TEXT,align="right")
    for x,label,key in [(32,"Prover difference (ms)","fresh_prove_ms"), (462,"Verifier difference (ms)","fresh_verify_ms")]:
        values = [[o[key] for o in group] for group in data.values()]
        lo = min(0,min(map(min,values)))
        hi = max(0,max(map(max,values)))
        centers,y = axes(x,label,lo*1.03,hi*1.04,rows,delta=True)
        for pos,vs in zip(centers,values):
            for j,v in enumerate(vs):
                shift = ((j+.5)/len(vs)-.5)*52
                c.setFillColor(HexColor(DOT))
                c.circle(pos+shift,H-y(v),2.1,stroke=0,fill=1)
            rule(pos-27,y(median(vs)),pos+27,DARK,1.9)
            text(pos,357,f"{median(vs):+.1f}",10.5,DARK,True,"center")
    text(32,390,"Prover phases for the full range proof (ms)",13.5,bold=True)
    cols = [(40,"Coefficients","mN"),(269,"Validation","rp1_validation_ms"),(460,"First message","rp1_first_ms"),
            (634,"Sumcheck","rp1_sumcheck_ms"),(835,"Side update","rp1_update_ms")]
    for x,label,_ in cols:
        text(x,412,label,10,TEXT,True,"left" if x==40 else "right")
    rule(32,418,W-32)
    for i,row in enumerate(rows):
        yy = 433+i*17
        for x,_,key in cols:
            text(x,yy,f"{row[key]:,}" if key=="mN" else f"{row[key]:,.2f}",10.4,INK,False,"left" if x==40 else "right")
    rule(32,512,W-32)
    text(32,532,"Negative differences reflect timing variability. All measured trials are shown. The phase table reports separate medians.",10,TEXT)
    text(32,550,"The first message includes packing, the digit commitment, evaluations at the incoming point and transcript binding.",10,TEXT)
    c.showPage()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path, nargs="+", default=[
        Path("benchmarks/range/trials.csv"), Path("benchmarks/range/trials-reverse.csv")
    ])
    parser.add_argument("--out", type=Path, default=Path("output/pdf"))
    args = parser.parse_args()
    args.out.mkdir(parents=True,exist_ok=True)
    data = read_trials(args.input[0])
    for path in args.input[1:]:
        run = read_trials(path)
        if run.keys() != data.keys():
            raise ValueError("Runs cover different widths")
        for m in data:
            data[m].extend(run[m])
    if len(data) > 5:
        raise ValueError("The two-panel format supports at most five sizes")
    rows = summarize(data, args.input[0].with_name("summary.csv"))
    fonts = Path(reportlab.__file__).parent / "fonts"
    for face,file in [("Body","Vera.ttf"), ("Strong","VeraBd.ttf")]:
        pdfmetrics.registerFont(TTFont(face,str(fonts/file)))
    pdf = args.out / "range-overhead.pdf"
    c = Canvas(str(pdf), pagesize=(W,H), invariant=1)
    c.setTitle("ProtogaLattice | Batched range proof overhead")
    c.setAuthor("ProtogaLattice benchmarks")
    stacks(rows)
    paired(data,rows)
    c.save()
    for i,stem in enumerate(["range-overhead","fresh-witness"],1):
        subprocess.run(["pdftoppm","-r","144","-png","-f",str(i),"-l",str(i),"-singlefile",str(pdf),str(args.out/stem)],check=True)
