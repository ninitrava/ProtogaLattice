#!/usr/bin/env python3
"""Sequential, checked local runs. No fitted model and no extrapolation."""
import argparse
import csv
import datetime
import hashlib
import io
import json
import os
import platform
import re
import statistics
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def command(*args):
    result = subprocess.run(args, cwd=ROOT, text=True, capture_output=True)
    return result.stdout.strip() if result.returncode == 0 else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--widths", nargs="+", type=int, default=[16, 64, 256, 1024])
    parser.add_argument("--profiles", nargs="+", type=int, default=list(range(6)))
    parser.add_argument("--repetitions", type=int, default=3)
    parser.add_argument("--output", type=Path, default=ROOT / "benchmarks" / "measured")
    parser.add_argument("--timeout", type=int, default=600)
    args = parser.parse_args()
    if platform.system() != "Darwin":
        parser.error("this resource recorder uses macOS /usr/bin/time -l")
    if args.repetitions < 1 or any(n < 2 for n in args.widths) or any(p not in range(6) for p in args.profiles):
        parser.error("invalid repetitions, widths or R1CS profiles")
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if (out / "manifest.json").exists():
        parser.error("output already contains a run; choose a fresh --output directory")
    subprocess.run(["cargo", "build", "--release", "-p", "pgl-fold", "--example", "figure2_r1cs"], cwd=ROOT, check=True)
    sources = [ROOT / "Cargo.toml", ROOT / "Cargo.lock"]
    sources += sorted((ROOT / "crates").rglob("*.rs"))
    sources += sorted((ROOT / "crates").rglob("Cargo.toml"))
    hashes = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}
    manifest = {
        "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "upstream_commit": "3a103a1465986499cd8a0036871c34f81b1bd634",
        "source_sha256": hashes,
        "rustc": command("rustc", "--version"), "cargo": command("cargo", "--version"),
        "platform": platform.platform(), "machine": platform.machine(),
        "cpu": command("sysctl", "-n", "machdep.cpu.brand_string"),
        "physical_memory_bytes": command("sysctl", "-n", "hw.memsize"),
        "physical_cores": command("sysctl", "-n", "hw.physicalcpu"),
        "logical_cores": command("sysctl", "-n", "hw.logicalcpu"),
        "rustflags": os.environ.get("RUSTFLAGS", ""),
        "build": "Cargo release; no custom features; one proving thread; no CPU affinity",
        "widths": args.widths, "profiles": args.profiles,
        "measured_repetitions": args.repetitions, "warmups_per_process": 1,
        "randomness": "/dev/urandom; uniformly sampled public key coefficients and independent live challenges",
        "challenge_domains": "C64,3,48 and diagonal Fq4; d_prime=16",
        "measurement": "Instant wall-clock scopes; /usr/bin/time -l whole-process maximum resident set size in bytes",
        "full_paper_sizes_run": False, "extrapolation": False, "status": "running",
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    all_rows = []
    summary = []
    timings = ["input_validation_s", "folding_s", "total_prover_s", "verifier_s", "output_check_s", "sampler_setup_s"]
    for width in args.widths:
        for profile in args.profiles:
            name = f"profile-{profile}-m-{width}"
            invocation = ["/usr/bin/time", "-l", str(ROOT / "target/release/examples/figure2_r1cs"),
                          "--profile", str(profile), "--width", str(width),
                          "--repetitions", str(args.repetitions), "--max-key-mib", "512"]
            print(f"Running {name} ({args.repetitions} measured repetitions)", flush=True)
            completed = subprocess.run(invocation, cwd=ROOT, text=True, capture_output=True, timeout=args.timeout)
            (out / f"{name}.csv").write_text(completed.stdout)
            (out / f"{name}-resources.txt").write_text(completed.stderr)
            (out / f"{name}-command.json").write_text(json.dumps(invocation) + "\n")
            if completed.returncode:
                manifest.update(status="failed", failed_case=name, returncode=completed.returncode)
                (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
                raise RuntimeError(f"{name} failed: {completed.stderr}")
            rows = list(csv.DictReader(io.StringIO(completed.stdout)))
            if len(rows) != args.repetitions:
                raise RuntimeError("unexpected trial count")
            peak = re.search(r"(\d+)\s+maximum resident set size", completed.stderr)
            if not peak:
                raise RuntimeError("missing maximum resident set size")
            peak_bytes = int(peak.group(1))
            for row in rows:
                row["whole_process_peak_rss_bytes"] = peak_bytes
                all_rows.append(row)
            combined = out / "trials.csv"
            with combined.open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(all_rows[0]))
                writer.writeheader(); writer.writerows(all_rows)
            record = {key: rows[0][key] for key in ["profile", "target_log2_mN", "k", "q_bits", "kappa", "N", "m", "n", "raw_key_bytes"]}
            record["whole_process_peak_rss_bytes"] = peak_bytes
            for metric in timings:
                values = [float(row[metric]) for row in rows]
                for stat, fun in [("median", statistics.median), ("min", min), ("max", max)]:
                    record[f"{metric}_{stat}"] = fun(values)
            record["total_prover_per_fresh_s_median"] = record["total_prover_s_median"] / int(record["k"])
            summary.append(record)
            with (out / "summary.csv").open("w", newline="") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(summary[0]))
                writer.writeheader(); writer.writerows(summary)
            print(f"Completed {name}: total median {record['total_prover_s_median']:.3f}s; peak {peak_bytes / 2**20:.1f} MiB", flush=True)
    manifest.update(status="completed", completed_utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    main()
