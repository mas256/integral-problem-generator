import sys,json,time,random,itertools,collections,subprocess
CLI=__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"../../target/release/integral-cli")
sys.path.insert(0,sys.argv[1])
from gen import *
from sift import P,ops,keys,bank
from multiprocessing import Pool
TR=(sp.sin,sp.cos,sp.tan)
def natural(f):
    """no function inside a function except a few usual ones, at most two kinds, small exponents"""
    kinds=set()
    for a in f.atoms(sp.Function):
        g=a.args[0]; kinds.add("tri" if isinstance(a,TR) else type(a).__name__)
        if isinstance(a,TR) and not (g/x).is_number: return False
        if isinstance(a,sp.exp) and not ((g/x).is_number or g in TRIG or g==1/x): return False
        if isinstance(a,sp.log) and (g.has(sp.log) or g.has(sp.exp) and ops(g)>2 or ops(g)>3): return False
    rad=[a for a in f.atoms(sp.Pow) if a.exp.is_number and not a.exp.is_integer]
    if any(r.base.has(sp.Function) and ops(r.base)>3 or r.exp.q>2 for r in rad): return False
    if any(a.exp.is_Rational and abs(a.exp)>(5 if a.base==x else 3) for a in f.atoms(sp.Pow) if a.exp.is_number): return False
    nums=[abs(n) for n in f.atoms(sp.Rational)]
    if any(n>6 for n in nums) or any(n.q>1 for n in f.atoms(sp.Rational) if n!=sp.Rational(1,2) and n!=-sp.Rational(1,2) and n!=sp.Rational(3,2) and n!=-sp.Rational(3,2)): return False
    n,d=sp.fraction(sp.together(f)); 
    if d.is_polynomial(x) and n.is_polynomial(x) and d.is_Pow | (d==x): return False   # splitting into powers is enough
    return len(kinds)+bool(rad)<=2 and bool(kinds or rad or d.has(x))
TRIG=[sp.sin(x),sp.cos(x),sp.tan(x)]
def visible(f,ph):
    """some part of the integrand differs from the inner function by constants"""
    dv=val(sp.diff(ph,x)); 
    if dv is None: return True
    kd=key(dv); seen=set()
    for w in sp.preorder_traversal(f):
        if not w.has(x) or w==x: continue
        c=[w]
        if (w.is_Add or w.is_Mul) and len(w.args)<=5:
            for r in range(2,len(w.args)): c+= [w.func(*q) for q in itertools.combinations(w.args,r)]
        for q in c:
            if q in seen: continue
            seen.add(q); v=val(sp.diff(q,x))
            if v is not None and key(v)==kd: return True
            if q.is_Pow and q.exp.is_number and (v:=val(sp.diff(q.base,x))) is not None and key(v)==kd: return True
    return False
def forms(f):
    out={f}; g=f.subs(tn(x),s(x)/c(x)); C=sp.Symbol("C")
    def add(h):
        try: out.add(h)
        except Exception: pass
    for h in (f,g):
        for t in (lambda a:sp.cancel(sp.together(a)),lambda a:sp.factor(sp.cancel(sp.together(a)))):
            try: add(t(h))
            except Exception: pass
    for h in list(out):
        n,d=sp.fraction(sp.together(h))
        for tr in (lambda a:a,sp.expand,lambda a:sp.expand(a).subs({s(x)**2:1-c(x)**2}),lambda a:sp.expand(sp.expand(a).subs({c(x)**2:1-s(x)**2})),lambda a:sp.fu(a) if a.has(sp.sin,sp.cos) and ops(a)<14 else a):
            for tn2 in (lambda a:a,sp.factor):
                try: add(tn2(tr(n))/tr(d))
                except Exception: pass
    v=val(f); res=[]
    for h in out:
        w=val(h)
        if w is not None and np.allclose(w,v,rtol=1e-6): res.append(h)
    return sorted(res,key=lambda a:(ops(a),str(a)))[:8]
def work(d):
    f,F=P(d["f"]),P(d["F"]); subs=[p for p in d["path"] if p[0] in("sub",)]
    if ops(F)>12 : return None
    pick=None; vis=None
    for h in forms(f):
        if ops(h)>16 or not natural(h): continue
        if subs:
            if visible(h,P(subs[0][1])): vis=vis or h; continue
        elif d["path"][0][0]=="table": continue
        pick=h; break
    if pick is None and vis is None: return None
    if pick is None: d["class"]="visible"; pick=vis
    else: d["class"]="hidden" if subs else "parts"
    d["show"]=str(pick); d["tex"]=sp.latex(pick,ln_notation=False); d["Ftex"]=sp.latex(F); d["old"]=d["k"] in HAVE or any(q in HAVE for q in keys(pick)); return d
HAVE=set()
def init(h): HAVE.update(h)
if __name__=="__main__":
    t0=time.time(); D=json.load(open(sys.argv[1]+"/out.json"))
    lines=subprocess.run([CLI,"claims"],capture_output=True,text=True,check=True).stdout.splitlines()
    fs={c["f"] for l in lines for c in json.loads(l)["claims"] if c.get("v")=="x" and "f" in c and "InverseOf" not in c["f"]}
    with Pool(4) as p: have={k for r in p.imap_unordered(bank,sorted(fs),chunksize=30) for k in r}
    for d in D: d["k"]=None
    with Pool(4,init,(have,)) as p: R=[r for r in p.imap_unordered(work,D,chunksize=10) if r]
    print(len(D),"->",len(R),round(time.time()-t0),"s")
    print(collections.Counter((r["class"],"bank" if r["old"] else "new") for r in R))
    json.dump(R,open(sys.argv[1]+"/hid.json","w"),ensure_ascii=False)
    random.seed(7); Q=[r for r in R if not r["old"] and r["class"]!="visible"]
    for r in random.sample(Q,min(60,len(Q))): print(r["class"][0],r["cost"],r["show"],"|",r["F"],"|",r["path"][0][1])
