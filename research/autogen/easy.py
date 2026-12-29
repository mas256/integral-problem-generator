import sys,json,time,itertools,collections
CLI=__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"../../target/release/integral-cli")
sys.path.insert(0,sys.argv[1])
from gen import *
from sift import P,ops
from multiprocessing import Pool
G0=[g for g,_ in T]+[x*E(x),L(x),x*L(x),L(x)/x,L(x)/x**2,x*s(x),x*c(x),x*E(-x),x**2*E(x),x**3,x**4,x**-4,(x**2-1)**-2*x,(x+1)*x,1/(x-1),1/(x-1)**2,1/(x+2),x**sp.Rational(3,2),x**-sp.Rational(3,2),1/(x**2-1)*x,c(2*x),s(2*x),E(2*x),E(3*x)]
def easy(f):
    f=sp.powsimp(f); v=val(f)
    ex=sp.expand(f); BASE={key(val(a*1)) for a in G0 if val(a) is not None}|{key(val(g.subs(x,k*x))) for g in G0[8:14] for k in (2,3)}|{key(val(1/s(2*x)))}
    KNOWN=BASE|{key(val(q)) for q in (1/s(x),1/c(x),c(x)/s(x),s(x)**2,c(x)**2,s(x)*c(x),1/(x*L(x)))}
    ts=[val(a) for a in ex.args] if ex.is_Add else [v]
    if all(t is not None and key(t) in KNOWN for t in ts): return "terms"
    # polynomial or log/exp times powers only: textbook parts
    fs={a for a in f.atoms(sp.Function)}
    if len(ts)<=4 and all(isinstance(a,sp.exp) and (a.args[0]/x).is_number for a in fs) and sp.simplify(f/sp.exp(sp.Wild("w")*x)) is not None:
        for k in (1,2,3,-1,-2,-3):
            if sp.expand(f*E(-k*x)).is_polynomial(x): return "basic parts"
    if fs=={L(x)} and all(sp.expand(a.subs(L(x),1)).is_Pow or a.subs(L(x),1).as_coeff_Mul()[1].is_Pow or a.subs(L(x),1).as_coeff_Mul()[1] in (x,1) for a in (ex.args if ex.is_Add else [ex])): return "basic parts"
    if sp.fraction(sp.together(f))[0].is_polynomial(x) and sp.fraction(sp.together(f))[1].is_polynomial(x): return None
    seen=set()
    for w in sp.preorder_traversal(f):
        if not w.has(x) or w==f: continue
        c_=[w]
        if (w.is_Add or w.is_Mul) and len(w.args)<=5:
            for r in range(2,len(w.args)): c_+=[w.func(*q) for q in itertools.combinations(w.args,r)]
        c_+= [a.base for a in c_ if a.is_Pow]
        for q in c_:
            for q in (q,sp.expand(q)):
                if q in seen or q==x or not q.has(x): continue
                seen.add(q); vq=val(q); dq=val(sp.diff(q,x))
                if vq is None or dq is None: continue
                r=v/dq
                for g in G0:
                    try: y=np.array(sp.lambdify(x,g,"numpy")(vq),dtype=complex)*np.ones(6)
                    except Exception: continue
                    if np.all(np.isfinite(y)) and np.min(abs(y))>1e-9:
                        z=r/y
                        if np.allclose(z,z[0],rtol=1e-6): return "u="+str(q)
    return None
def go(r):
    try: r["easy"]=easy(P(r["show"]))
    except Exception as e: r["easy"]="err "+str(e)[:40]
    return r
if __name__=="__main__":
    t0=time.time(); R=[r for r in json.load(open(sys.argv[1]+"/hid.json")) if not r["old"] and r["class"]!="visible"]
    with Pool(4) as p: R=p.map(go,R,chunksize=4)
    print(len(R),collections.Counter((r["easy"] or "none").split("=")[0][:12] for r in R),round(time.time()-t0),"s")
    Q=sorted([r for r in R if not r["easy"]],key=lambda r:(r["path"][0][1],ops(P(r["show"]))))
    json.dump(Q,open(sys.argv[1]+"/good.json","w"),ensure_ascii=False)
    for i,r in enumerate(Q): print(i,r["class"][0]+str(r["cost"]),r["show"],"|",r["F"])
