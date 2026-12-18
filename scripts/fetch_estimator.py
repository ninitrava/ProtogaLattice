#!/usr/bin/env python3
"""Fetch the explicitly pinned external estimator; does not execute it."""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'research/review-protogalattice-v4-20261215/parameters/lattice-estimator'
UPSTREAM = 'https://github.com/malb/lattice-estimator.git'
PIN = '67e4e7d7f658b572128c22698a0fb6226e1e8358'


def git(*args):
    return subprocess.check_output(['git', *args], text=True).strip()


def main():
    if DEST.exists():
        if not (DEST / '.git').is_dir():
            raise SystemExit(f'Refusing to overwrite existing non-checkout: {DEST}')
        if git('-C', str(DEST), 'rev-parse', 'HEAD') != PIN:
            raise SystemExit('Existing estimator is at another revision; preserve or move it explicitly.')
        if git('-C', str(DEST), 'status', '--porcelain'):
            raise SystemExit('Existing estimator has local changes; preserve them explicitly.')
    else:
        subprocess.run(['git', 'clone', '--no-checkout', UPSTREAM, str(DEST)], check=True)
        subprocess.run(['git', '-C', str(DEST), 'checkout', '--detach', PIN], check=True)
    if git('-C', str(DEST), 'rev-parse', 'HEAD') != PIN:
        raise SystemExit('Estimator revision verification failed.')
    print(f'Estimator ready at {PIN}')


if __name__ == '__main__':
    main()
