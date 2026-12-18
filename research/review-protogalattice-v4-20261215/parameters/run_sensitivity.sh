#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
SAGE=${SAGE:-sage}
export DOT_SAGE=${DOT_SAGE:-/tmp/protogalattice-estimator-sage}
mkdir -p "$DOT_SAGE"
"$SAGE" -python "$ROOT/run_estimates.sage.py" --profile k3 --models core-classical,core-quantum --factor 2 --out raw-columns2.jsonl
"$SAGE" -python "$ROOT/run_estimates.sage.py" --profile k3 --models core-classical,core-quantum --depth 126384 --out raw-depth.jsonl
"$SAGE" -python "$ROOT/run_estimates.sage.py" --profile d2-k1 --models core-classical-gsa --out raw-shape.jsonl
"$SAGE" -python "$ROOT/run_estimates.sage.py" --profile k3 --models core-classical-gsa --out raw-shape.jsonl
