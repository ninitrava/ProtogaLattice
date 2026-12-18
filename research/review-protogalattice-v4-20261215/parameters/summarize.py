#!/usr/bin/env python3
import json,csv
from pathlib import Path
HERE=Path(__file__).resolve().parent
rows=[]
for file in sorted(HERE.glob('raw-*.jsonl')):
 for line in file.read_text().splitlines():
  x=json.loads(line);v=x.get('results',{}).get('lattice',{});f=v.get('fields',{})
  rows.append(dict(source=file.name,profile=x['profile'],q_edge=x['q_edge'],q=x['q'],T=x['bounds']['T'],rank=x['rank'],Bsis=x['length_bound'],bound_multiplier=x['bound_multiplier'],model=x['model'],shape=x['shape'],m_attack=x['m_attack'],log2_rop=v.get('log2_rop'),beta=f.get('beta'),eta=f.get('eta'),d=f.get('d'),zeta=f.get('zeta'),prob=f.get('prob'),repetitions=f.get('repetitions'),memory_reported=v.get('memory_reported'),status=x['status'],error=x.get('error')))
if rows:
 with (HERE/'results.csv').open('w') as f:
  w=csv.DictWriter(f,fieldnames=rows[0]);w.writeheader();w.writerows(rows)
 print('rows',len(rows))
 for row in rows: print(row['source'],row['profile'],row['q_edge'],row['model'],row['m_attack'],row['log2_rop'],row['beta'],row['d'],row['status'])
