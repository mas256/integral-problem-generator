"""Prototype: closure of known integrals under substitution and parts."""
import sympy as sp, numpy as np, json, time, sys, warnings
from multiprocessing import Pool
warnings.filterwarnings("ignore")
x=sp.symbols("x"); E=sp.exp; L=sp.log; s,c,tn=sp.sin,sp.cos,sp.tan
Z=np.array([.71+.23j,1.13+.31j,.42+.17j,1.31+.11j,.93+.41j,.57+.05j])
def val(e):
    try:
        v=np.array(sp.lambdify(x,e,"numpy")(Z),dtype=complex)*np.ones(6)
        return v if np.all(np.isfinite(v)) and np.all(abs(v)>1e-9) else None
    except Exception: return None
def key(v):
    r=v/v[0]; return tuple(np.round(np.concatenate([r.real,r.imag]),6)+0.0)
# integral of g dt = G, cost, name
T=[(1/x,L(x)),(x,x**2/2),(x**2,x**3/3),(1/x**2,-1/x),(1/x**3,-1/(2*x**2)),(sp.sqrt(x),2*x**sp.Rational(3,2)/3),(1/sp.sqrt(x),2*sp.sqrt(x)),(sp.Integer(1),x),
 (E(x),E(x)),(E(-x),-E(-x)),(s(x),-c(x)),(c(x),s(x)),(1/c(x)**2,tn(x)),(1/s(x)**2,-c(x)/s(x)),
 (1/(x+1),L(x+1)),(1/(x+1)**2,-1/(x+1)),(1/(x+2)**2,-1/(x+2)),(1/(x**2-1),L((x-1)/(x+1))/2),(1/(x*(x+1)),L(x/(x+1))),(x/(x+1),x-L(x+1)),(x/(x**2+1),L(x**2+1)/2),(x/(x**2+1)**2,-1/(2*(x**2+1))),
 (1/(x*(x**2+1)),L(x)-L(x**2+1)/2),(x/(x+1)**2,L(x+1)+1/(x+1)),(1/sp.sqrt(x**2+1),L(x+sp.sqrt(x**2+1))),(x/sp.sqrt(x**2+1),sp.sqrt(x**2+1)),(1/sp.sqrt(x+1),2*sp.sqrt(x+1)),(x/sp.sqrt(x+1),2*(x-2)*sp.sqrt(x+1)/3),
 (tn(x),-L(c(x))),(tn(x)**2,tn(x)-x),(1/(1+E(x)),x-L(1+E(x))),(1/(x**2+1)**sp.Rational(3,2),x/sp.sqrt(x**2+1))]
PHI=[E(x),L(x),s(x),c(x),tn(x),sp.sqrt(x),x**2,1/x,x+1/x,x-1/x,x*E(x),x*L(x),x+L(x),E(x)+x,s(x)+c(x),s(x)-c(x),x/c(x),s(x)/x,L(x)/x,E(x)/x,x+tn(x),x*s(x)+c(x),s(x)-x*c(x),sp.sqrt(x**2+1),x+sp.sqrt(x**2+1),E(x)*s(x),E(x)*c(x),L(tn(x)),L(c(x)),1+E(x),x*tn(x),L(x)+s(x),x**2*E(x),c(x)+x*c(x)*0+x*s(x)*0+E(x)]
U=[x,x**2,L(x),L(x)**2,E(x),E(-x),s(x),c(x),tn(x),1/c(x),x/c(x),x/s(x),x*E(x),x+1,L(x+1),L(c(x)),L(s(x)),L(tn(x)),L(1+E(x)),L(x**2+1),sp.sqrt(x),sp.sqrt(x+1),1/x,x*s(x)+c(x),1/(x+1),L(x+sp.sqrt(x**2+1))]
def short(e):
    """the shortest of a few ways to write it"""
    out=[e]
    for f in (sp.together,lambda a:sp.cancel(sp.together(a)),lambda a:sp.factor(sp.together(a)),lambda a:sp.factor_terms(sp.expand(a)),
              lambda a:sp.factor(sp.cancel(sp.together(a.rewrite(sp.cos).subs(tn(x),s(x)/c(x))))),lambda a:sp.powsimp(sp.factor(sp.together(sp.expand(a))))):
        try: out.append(f(e))
        except Exception: pass
    return min(out,key=lambda a:(sp.count_ops(a),len(str(a))))
def size(e): return int(sp.count_ops(e))
def do_short(a):
    f,F,p,k=a
    try:
        f2=short(f); F2=short(F)
        v,w=val(f2),val(f)
        if v is None or w is None or not np.allclose(v,w,rtol=1e-6): f2=f
        return f2,F2,p,k
    except Exception: return None
class K:
    def __init__(k): k.d={}; k.e=[]
    def add(k,f,F,path,cost):
        v=val(f)
        if v is None: return
        h=key(v); old=k.d.get(h)
        if old is None or cost<k.e[old][3]:
            e=(f,F,path,cost,v)
            if old is None: k.d[h]=len(k.e); k.e.append(e)
            else: k.e[old]=e
    def look(k,v):
        i=k.d.get(key(v)); return None if i is None else k.e[i]
def subst(entries):
    out=[]
    for f,F,p,k,_ in entries:
        if not f.has(x): continue
        for ph in PHI:
            out.append((f.subs(x,ph)*sp.diff(ph,x),F.subs(x,ph),[["sub",str(ph),str(f)]]+p,k+(2 if ph in PHI[:8] else 3)))
    return out
def integ(kb,e,v):
    """known integral of e, whole or term by term"""
    hit=kb.look(v)
    if hit: return sp.nsimplify(complex(v[0]/hit[4][0]).real,rational=True,tolerance=1e-9)*hit[1],hit[3],[hit[2]]
    ex=sp.expand(e)
    if not ex.is_Add or len(ex.args)>3: return None
    tot,cost,ps=0,0,[]
    for a in ex.args:
        w=val(a)
        if w is None: return None
        h=kb.look(w)
        if not h: return None
        r=complex(w[0]/h[4][0]); 
        if abs(r.imag)>1e-9: return None
        tot+=sp.nsimplify(r.real,rational=True,tolerance=1e-9)*h[1]; cost=max(cost,h[3]); ps.append(h[2])
    return tot,cost+1,ps
def parts(kb,entries):
    dU=[(u,sp.diff(u,x),val(u),val(sp.diff(u,x))) for u in U]; out=[]
    for f,F,p,k,v in entries:
        G=val(F)
        for sh in (0,1):
            if G is None: continue
            Fs=F+sh; Gs=G+sh
            for u,du,uv,dv in dU:
                if uv is None or dv is None: continue
                y=dv*Gs
                if not np.all(np.isfinite(y)) or np.min(abs(y))<1e-9: continue
                r=integ(kb,du*Fs,y)
                if r: out.append((u*f,u*Fs-r[0],[["parts",str(u),str(f),str(Fs)]]+p+[q for z in r[2] for q in z],k+r[1]+2+sh))
    return out
if __name__=="__main__":
    t0=time.time(); st={}
    pool=Pool(4)
    def absorb(kb,cand,fm,Fm,tag):
        cand=[a for a in cand if size(a[0])<60 and size(a[1])<60]
        n=len(cand); new=[]
        for a in pool.imap_unordered(do_short,cand,chunksize=20):
            if a and size(a[0])<=fm and size(a[1])<=Fm: new.append(a)
        b=len(kb.e)
        for a in new: kb.add(*a)
        st[tag]=dict(made=n,short=len(new),kinds=len(kb.e)-b,sec=round(time.time()-t0)); print(tag,st[tag],flush=True)
    kb=K()
    for g,G in T: kb.add(g,G,[["table",str(g)]],1)
    base=list(kb.e)
    absorb(kb,parts(kb,base),16,18,"parts(table)")
    lay1=list(kb.e)
    absorb(kb,subst(lay1),18,18,"subst")
    absorb(kb,parts(kb,kb.e),18,18,"parts(all)")
    json.dump([dict(f=str(a[0]),F=str(a[1]),path=a[2],cost=a[3]) for a in kb.e],open(sys.argv[1],"w"),ensure_ascii=False)
    print(len(kb.e),"integrals",round(time.time()-t0),"s")
