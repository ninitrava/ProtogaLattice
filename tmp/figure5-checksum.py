from pathlib import Path
import hashlib
base = Path.cwd()
binary = Path('target/release/examples/figure5_overhead')
sources = [Path(p).resolve().relative_to(base) for p in binary.with_suffix('.d').read_text().split(': ',1)[1].split()]
assert all(p.stat().st_mtime <= binary.stat().st_mtime for p in sources)
sources += [Path('Cargo.lock'),Path('Cargo.toml'),*Path("crates").glob("*/Cargo.toml"),Path("scripts/plot_range_overhead.py"),*Path("benchmarks/range").glob("*.csv")]
with open('benchmarks/range/SHA256SUMS','w') as f:
 for p in sorted(sources):
  f.write(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p}\n")
