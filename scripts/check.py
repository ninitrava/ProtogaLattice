#!/usr/bin/env python3
"""Run existing exact checks in a disposable copy and validate this package."""
import ast
import csv
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
REVIEW = 'research/review-protogalattice-v4-20261215'
EMBEDDING = 'research/superneo-pgl-embedding-20261216'
CHECKS = [
    f'{REVIEW}/review/check_algebra.py',
    f'{REVIEW}/implementation/check_design.py',
    f'{REVIEW}/source/check_communication.py',
    f'{EMBEDDING}/integration/check_integration.py',
    f'{REVIEW}/parameters/derive_parameters.py',
    f'{REVIEW}/parameters/summarize.py',
]


def check_links():
    count = 0
    for path in ROOT.rglob('*.md'):
        if '.git' in path.parts or 'lattice-estimator' in path.parts:
            continue
        for target in re.findall(r'\]\(([^\n]+?)\)', path.read_text()):
            target = target.strip().strip('<>')
            if re.match(r'[A-Za-z][A-Za-z0-9+.-]*:', target) or target.startswith('#'):
                continue
            target = unquote(target.split('#', 1)[0])
            if not (path.parent / target).exists():
                raise AssertionError(f'Broken local link in {path.relative_to(ROOT)}: {target}')
            count += 1
    print(f'PASS local document links ({count})', flush=True)


def check_evidence():
    params = ROOT / REVIEW / 'parameters'
    with (params / 'results.csv').open(newline='') as stream:
        rows = list(csv.DictReader(stream))
    records = [json.loads(line) for path in sorted(params.glob('raw-*.jsonl'))
               for line in path.read_text().splitlines() if line.strip()]
    if len(rows) != 33 or len(records) != 33:
        raise AssertionError('The recorded audit must contain exactly 33 runs.')
    if any(row['status'] != 'complete' for row in rows + records):
        raise AssertionError('The recorded estimator results contain an incomplete run.')
    pin = '67e4e7d7f658b572128c22698a0fb6226e1e8358'
    if any(record['commit'] != pin for record in records):
        raise AssertionError('An estimator record does not match the pinned revision.')
    print('PASS recorded estimator provenance (33 completed runs)', flush=True)


def main():
    check_links()
    check_evidence()
    for path in ROOT.rglob('*.py'):
        if '.git' not in path.parts and 'lattice-estimator' not in path.parts:
            ast.parse(path.read_text(), filename=str(path.relative_to(ROOT)))
    with tempfile.TemporaryDirectory(prefix='pgl-check-') as temporary:
        copy = Path(temporary)
        shutil.copytree(ROOT / 'research', copy / 'research',
                        ignore=shutil.ignore_patterns('lattice-estimator', '__pycache__'))
        for script in CHECKS:
            result = subprocess.run([sys.executable, str(copy / script)], cwd=copy,
                                    capture_output=True, text=True)
            if result.returncode:
                print(result.stdout, end='')
                print(result.stderr, end='', file=sys.stderr)
                raise SystemExit(f'FAIL {script}')
            print(f'PASS {script}', flush=True)
        for relative in (f'{REVIEW}/parameters/results.csv',
                         f'{REVIEW}/parameters/parameter-records.json'):
            if (ROOT / relative).read_bytes() != (copy / relative).read_bytes():
                raise AssertionError(f'Regenerated evidence differs: {relative}')
    print('All checks passed. Algebra and packaging only; no protocol security certification.')


if __name__ == '__main__':
    main()
