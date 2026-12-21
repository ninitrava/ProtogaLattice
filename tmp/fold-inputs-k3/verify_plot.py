from pathlib import Path
from statistics import median
import csv
from pypdf import PdfReader
import re
from hashlib import sha256
from math import isclose

bench=Path('benchmarks/fold-inputs/k3')
file=Path('output/pdf/fold-inputs-65536-k3.pdf')
pdf=PdfReader(file)
assert len(pdf.pages)==1
content=pdf.pages[0].extract_text()
for label in ['three fresh witnesses', 'the incoming accumulator', 'excludes the Fold output', '65,536', 'k = 3', '74-bit q', 'Rank 54', 'Input validation excluded']:
    assert label in content
with (bench/'trials.csv').open() as f:
    rows=list(csv.DictReader(f))
assert len(rows)==8
assert all((r['k'],r['m'],r['mN'])==('3','1024','65536') for r in rows)
assert all(int(r['validation_ns'])>0 for r in rows)
for i in range(4):
    a,b=rows[2*i:2*i+2]
    assert int(a['trial'])==i==int(b['trial'])
    assert (a['stage'],b['stage'])==('fold','rp_inputs')
    assert (int(a['message_bytes']),int(b['message_bytes']),int(b['rounds']))==(16816,84376,20)
    assert sum(int(b[k+'_ns']) for k in ('first','sumcheck','update')) == int(b['online_ns'])
with (bench/'summary.csv').open() as f:
    summary={s['metric']:s for s in csv.DictReader(f)}
def check(name, samples):
    for desc,fun in [('median',median),('minimum',min),('maximum',max)]:
        assert isclose(float(summary[name][desc]),fun(samples),rel_tol=1e-12), name
for key,metric,unit,fmt in [('online_ns','prove_s',1e9,'.3f'),('verify_ns','verify_ms',1e6,'.1f'),('message_bytes','bytes',1,',.0f')]:
    a = [int(x[key]) for x in rows[2::2]]
    b = [int(x[key]) for x in rows[3::2]]
    c = [x+y for x,y in zip(a,b)]
    for prefix, samples in [('fold',a),('rp',b),('total',c)]:
        check(prefix+'_'+metric,[v/unit for v in samples])
        assert format(median(samples)/unit,fmt) in content
        if key=='online_ns' and prefix != 'total':
            assert all(format(v/unit,fmt) in content for v in samples)
    factors = [z/x for z,x in zip(c,a)]
    assert format(median(factors),'.2f')+'×' in content
    check('factor_'+metric,factors)
    print(metric,'fold, proof, total, factor, amortized proof, amortized total:',median(a)/unit, median(b)/unit,median(c)/unit,median(factors),median(b)/unit/3,median(c)/unit/3)
for stage in ['first','sumcheck','update']:
    v=[int(x[stage+'_ns'])/1e9 for x in rows[3::2]]
    check(stage+'_s',v)
    check(stage+'_pct',[int(x[stage+'_ns'])*100/int(x['online_ns']) for x in rows[3::2]])
    for t in v + [median(v)]:
        assert f'{t:.3f}' in content
for stage,samples in [('fold',rows[2::2]),('rp',rows[3::2])]:
    check(stage+'_validation_s',[int(x['validation_ns'])/1e9 for x in samples])
print('All medians, extrema, labels and measurements in the chart agree with the trial log.')
for f in [bench/'README.md',bench.parent/'README.md',Path('README.md'),Path('docs/validation.md'),Path('docs/figure5.md')]:
    for link in re.findall(r'\]\(([^)]+)\)',f.read_text()):
        if not link.startswith(('http','#')):
            assert (f.parent/link).exists(),(f,link)
print('Verified changed document links.')
