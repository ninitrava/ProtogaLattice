#!/usr/bin/env sage -python
"""Reproducible, conditional generic SIS submatrix estimates; see report.md."""
import argparse,json,math,sys,time,platform,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE/'lattice-estimator'))
from sage.all import ZZ, RR, oo, previous_prime, next_prime, version, log
from estimator import SIS
from estimator.reduction import RC,ADPS16
PIN='67e4e7d7f658b572128c22698a0fb6226e1e8358'
PROFILES=[('d2-k1',2,1,46,37,70),('d2-k2',2,2,47,38,70),('d5-k1',5,1,48,38,70),('d5-k2',5,2,48,38,70),('k3',2,3,48,54,74)]
def bounds(k,T,depth=None):
 b=3*T*T;g=3*T*(b-1);gp=T*g+(2*k-1)*T+1
 assert (b-1)**2<gp+1<=b*b
 ge=(2*k+1)*(2*T)**k*gp;gpe=4*g*(2*T)*(b+1)
 M=max(2*(2*T)**k*ge,2*(2*T)**2*gpe)
 delta=T*(g+gp+k+1)
 D0=min((M-2*T*ge)//(4*(2*T)**k*delta),(M-2*T*gpe)//(4*(2*T)**2*delta))
 D=D0 if depth is None else depth
 B=max(M,4*(2*T)**k*D*delta+2*T*ge,4*(2*T)**2*D*delta+2*T*gpe)
 return dict(T=T,b=b,gamma=g,gamma_prime=gp,gamma_ext=ge,gamma_prime_ext=gpe,Delta=delta,D0=D0,depth=D,Bsis=B)
def prime(bits,edge):
 q=previous_prime(ZZ(2)**bits) if edge=='high' else next_prime(ZZ(2)**(bits-1))
 while q%64!=33: q=previous_prime(q) if edge=='high' else next_prime(q)
 return q

def main():
 ap=argparse.ArgumentParser();ap.add_argument('--profile',default='all');ap.add_argument('--models',default='core-classical,core-quantum,matzov');ap.add_argument('--factor',type=int,default=4);ap.add_argument('--edge',default='high',choices=['high','low']);ap.add_argument('--bound-factor',type=int,default=1);ap.add_argument('--depth',type=int);ap.add_argument('--out',default='raw-estimates.jsonl');args=ap.parse_args()
 commit=subprocess.check_output(['git','-C',str(HERE/'lattice-estimator'),'rev-parse','HEAD'],text=True).strip();assert commit==PIN,commit
 models={'core-classical':(RC.ADPS16,'lgsa'),'core-quantum':(ADPS16(mode='quantum'),'lgsa'),'matzov':(RC.MATZOV,'gsa'),'core-classical-gsa':(RC.ADPS16,'gsa')}
 for name,degree,k,T,rank,bits in PROFILES:
  if args.profile!='all' and name!=args.profile:continue
  bd=bounds(k,T,args.depth);q=prime(bits,args.edge);N=64;n=rank*N;m_attack=args.factor*n;B=bd['Bsis']*args.bound_factor
  for model in args.models.split(','):
   red,shape=models[model]
   rec={'profile':name,'degree':degree,'k':k,'rank':rank,'modulus_bits':bits,'q':str(q),'q_edge':args.edge,'q_is_representative':True,'bounds':bd,'bound_multiplier':args.bound_factor,'N':N,'n_scalar':n,'m_scalar_actual_by_witness_exponent':{'27':2**32,'30':2**35},'m_attack':m_attack,'norm':'infinity','length_bound':str(B),'model':model,'shape':shape,'commit':commit,'sage':version(),'python':platform.python_version(),'platform':platform.platform(),'assumption':'generic coefficient-expanded SIS heuristic; structure not assessed'}
   t=time.time()
   try:
    p=SIS.Parameters(n=n,q=q,m=m_attack,length_bound=ZZ(B),norm=oo,tag=name)
    results=SIS.estimate(p,red_cost_model=red,red_shape_model=shape,catch_exceptions=False,quiet=True)
    costs={}
    for attack,res in results.items():
     costs[attack]={'raw':repr(res),'fields':{key:str(value) for key,value in res.items() if key!='problem'},'log2_rop':float(log(res['rop'],2)) if res['rop']!=oo else None,'memory_reported':'mem' in res,'core_svp_0_292_beta':0.292*int(res['beta']),'core_svp_0_265_beta':0.265*int(res['beta'])}
    rec['results']=costs;rec['status']='complete'
   except Exception as e:rec['status']='error';rec['error']=repr(e)
   rec['elapsed_seconds']=time.time()-t
   line=json.dumps(rec,sort_keys=True)
   with open(HERE/args.out,'a') as f:f.write(line+'\n')
   print(line,flush=True)
if __name__=='__main__':main()
