import sys,json,subprocess,collections,random,time
CLI=__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"../../target/release/integral-cli")
sys.path.insert(0,sys.argv[1])
from gen import *
import sympy as sp
from multiprocessing import Pool
xr=sp.symbols("x",real=True)
ops=lambda e:int(sp.count_ops(e))
def P(t): return sp.sympify(t,locals={"x":x})
P1=[.31+.21j,.77+.13j]
def check(d):
    f,F=P(d["f"]),P(d["F"])
    a=sp.lambdify(x,f,"numpy"); b=sp.lambdify(x,sp.diff(F,x),"numpy")
    try: d["ok"]=bool(all(abs(a(z)-b(z))<1e-7*(1+abs(a(z))) for z in P1))
    except Exception: d["ok"]=False
    # real values on a few points of (0,3)?
    g=sp.lambdify(x,f,"numpy"); n=0
    for p in np.linspace(.13,2.9,24):
        try:
            v=complex(g(complex(p)));  n+= abs(v.imag)<1e-9 and abs(v)<1e6
        except Exception: pass
    d["real"]=n>=8
    d["fs"],d["Fs"]=ops(f),ops(F)
    # is the derivative of the inner function in plain sight?
    subs=[p for p in d["path"] if p[0]=="sub"]
    d["kinds"]=[p[0] for p in d["path"]]
    d["hidden"]=False
    if subs:
        ph=P(subs[0][1]); d["hidden"]=not f.has(ph) 
    # easy route: some part u of the integrand with f/u' a function of u
    best=None
    for u in sorted({w for w in sp.preorder_traversal(f) if w.has(x) and w!=x and not w.is_number and w!=f},key=ops)[:14]:
        try:
            q=sp.cancel(sp.together((f/sp.diff(u,x)).rewrite(sp.cos))) if f.has(tn) else sp.cancel(sp.together(f/sp.diff(u,x)))
            T_=sp.Symbol("T"); r=q.subs(u,T_)
            if not r.has(x): best=str(u); break
        except Exception: pass
    d["direct"]=best
    fr=f.atoms(sp.Function)|{a for a in f.atoms(sp.Pow) if not a.exp.is_integer}
    d["zoo"]=len(fr)
    return d
SH=[(1,0),(1,1),(1,-1),(2,0),(sp.Rational(1,2),0),(-1,0)]
def keys(f):
    o=[]
    for a,b in SH:
        v=val(f.subs(x,a*x+b))
        if v is not None:o.append(key(v))
    return o
def bank(t):
    env={"Integer":sp.Integer,"Rational":sp.Rational,"x":x,"exp":sp.exp,"log":sp.log,"Abs":lambda a:a,"sin":sp.sin,"cos":sp.cos,"tan":sp.tan,"pi":sp.pi,"E":sp.E,"sqrt":sp.sqrt}
    try: return keys(eval(t,env))[:1]
    except Exception: return []
if __name__=="__main__":
    t0=time.time(); D=json.load(open(sys.argv[1]+"/out.json"))
    lines=subprocess.run([CLI,"claims"],capture_output=True,text=True,check=True).stdout.splitlines()
    fs={c["f"] for l in lines for c in json.loads(l)["claims"] if c.get("v")=="x" and "f" in c and "InverseOf" not in c["f"]}
    with Pool(4) as p:
        have={k for r in p.imap_unordered(bank,sorted(fs),chunksize=30) for k in r}
        print(len(fs),"bank integrands",len(have),"keys",round(time.time()-t0),flush=True)
        D=p.map(check,D,chunksize=20); ks=p.map(keys,[P(d["f"]) for d in D],chunksize=20)
    for d,k in zip(D,ks): d["old"]=any(q in have for q in k)
    C=collections.OrderedDict(); rest=D; print("all",len(rest))
    for n,t in [("correct",lambda d:d["ok"]),("real",lambda d:d["real"]),("integrand<=14 ops, answer<=12",lambda d:d["fs"]<=14 and d["Fs"]<=12),("at most 2 kinds of function",lambda d:d["zoo"]<=2),("no plain substitution",lambda d:not d["direct"]),("new",lambda d:not d["old"])]:
        rest=[d for d in rest if t(d)]; print(n,len(rest))
    print("already in the bank",sum(d["old"] for d in D),round(time.time()-t0),"s")
    json.dump(rest,open(sys.argv[1]+"/kept.json","w"),ensure_ascii=False)
