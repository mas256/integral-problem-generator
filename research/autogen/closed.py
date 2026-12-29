"""Prototype 2: types that stay solvable whatever is put in."""
import sys,json,time,itertools,collections,subprocess
CLI=__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)),"../../target/release/integral-cli")
sys.path.insert(0,sys.argv[1] if len(sys.argv)>1 else ".")
from gen import *; from sift import bank,keys; from easy import easy
from multiprocessing import Pool
sp_=sp.S; R=sp.Rational
o=lambda e:int(sp.count_ops(e))
def tidy(e):
    """a numerator or a denominator as a person writes it"""
    c_=[e]
    for t in (sp.expand,lambda a:sp.expand(sp.expand(a).subs(s(x)**2,1-c(x)**2)),lambda a:sp.expand(sp.expand(a).subs(c(x)**2,1-s(x)**2)),lambda a:sp.powsimp(sp.expand(a))):
        try: c_.append(t(e))
        except Exception: pass
    c_+= [sp.factor(a) for a in list(c_)]
    return min(c_,key=lambda a:(o(a),str(a)))
def show(e):
    n,d=sp.fraction(sp.cancel(sp.together(e.subs(tn(x),s(x)/c(x)))))
    n2,d2=tidy(n),sp.factor(d); 
    n1,d1=sp.fraction(sp.together(e)); a=tidy(n1)/d1
    b=n2/tidy(d2) if not d2.is_Pow and not d2.is_Mul else n2/d2
    return min([a,b],key=lambda q:(o(q),str(q)))
tr=lambda e: tidy(e)
PU=[x,x**2,s(x),c(x),E(x),L(x),x+1,sp_(1),s(x)+c(x),1+s(x),1+c(x),x*L(x),x*E(x),1+E(x),sp.sqrt(x),x**2+1,1/x]
ll=lambda a:L(a)
def T1():
    for u,v in itertools.permutations(PU,2):
        W=tr(sp.diff(u,x)*v-u*sp.diff(v,x))
        if W==0 or o(W)>6: continue
        for a in (1,2,-1):
            yield "Q",(u,v),W/(u+a*v)**2,(-1/(u/v+a)),f"t=u/v,(t+{a})^-2"
            yield "Q",(u,v),W/(u*(u+a*v)),ll(u/(u+a*v))/a,f"t=u/v,1/t(t+{a})"
            yield "Q",(u,v),W/(v*(u+a*v)),ll((u+a*v)/v),f"t=u/v,1/(t+{a})"
        yield "Q",(u,v),W/(u**2-v**2),ll((u-v)/(u+v))/2,"1/(t^2-1)"
        yield "Q",(u,v),W*u/(v*(u**2+v**2)),ll(1+u**2/v**2)/2,"t/(t^2+1)"
        yield "Q",(u,v),W*u/v**3,(u/v)**2/2,"t"
        yield "Q",(u,v),W*v/(u**2+v**2)**R(3,2),u/sp.sqrt(u**2+v**2),"(t^2+1)^-3/2"
        yield "Q",(u,v),W/(v*sp.sqrt(u**2+v**2)),ll((u+sp.sqrt(u**2+v**2))/v),"(t^2+1)^-1/2"
        yield "Q",(u,v),W*u/(v*(u+v)**2),ll((u+v)/v)+v/(u+v),"t/(t+1)^2"
        if v not in (sp_(1),): yield "Q",(u,v),W/v**2*ll(u/v),(u/v)*(ll(u/v)-1),"log t"
INV2={x:-1/x,s(x):-c(x)/s(x),c(x):tn(x),E(x):-E(-2*x)/2,x+1:-1/(x+1),sp_(1):x,s(x)+c(x):-c(x)/(s(x)+c(x)),1+s(x):None,sp.sqrt(x):L(x),1+c(x):None}
def T2():
    for v,I in INV2.items():
        if I is None: continue
        for u in PU+[x*s(x),x*c(x),x**3,x+s(x),E(x)*s(x),E(x)*c(x),x**2+2,x-1]:
            D=tr(sp.diff(u,x)*v-u*sp.diff(v,x)); 
            if D==0 or not D.has(x): continue
            for k in (1,):
                f=sp.cancel(u*tr(sp.diff(D,x))/v)/D**2
                yield "W",(u,v),f,-u/(v*D)+I,"parts with 1/(u'v-uv')"
def T3():
    for w in (x,-x,s(x),x**2,1/x,x+1/x,x-1/x,tn(x),sp.sqrt(x),x*L(x),c(x),2*x):
        for u in (x,1/x,L(x),s(x),c(x),tn(x),1/(x+1),x+1/x,s(x)/x,L(x)/x,x*L(x),1/L(x),x/(x+1),1/(s(x)+c(x)),s(x)/(1+c(x)),1/c(x),x/c(x),sp.sqrt(x),x**2,1/(1+E(x)),c(x)/(1+s(x)),sp.sqrt(x**2+1),1/(1+s(x)),x*s(x),L(x)+1/x):
            yield "E",(u,w),show(tr(sp.fraction(sp.together(sp.diff(u,x)+sp.diff(w,x)*u))[0])/sp.fraction(sp.together(sp.diff(u,x)+sp.diff(w,x)*u))[1])*E(w),u*E(w),"e^w(u'+w'u)"
H=[(1/s(x),L((1-c(x))/s(x))),(1/c(x),L((1+s(x))/c(x))),(1/s(x)**2,-c(x)/s(x)),(1/c(x)**2,tn(x)),(1/(x+1),L(x+1)),(1/(x+1)**2,-1/(x+1)),(x/(x**2+1),L(x**2+1)/2),(1/sp.sqrt(x**2+1),L(x+sp.sqrt(x**2+1))),(E(x)/(1+E(x)),L(1+E(x))),(1/(1+E(x)),x-L(1+E(x))),(sp_(1),x),(1/x,L(x)),(1/x**2,-1/x),(s(x),-c(x)),(c(x),s(x)),(E(x),E(x)),(E(-x),-E(-x)),(1/(1+c(x)),s(x)/(1+c(x))),(1/(x**2+1)**R(3,2),x/sp.sqrt(x**2+1))]
def T4():
    for r in (L(x),x,x+L(x),L(s(x)),L(c(x)),L(tn(x)),L(x+1),L(x+sp.sqrt(x**2+1)),x*L(x),tn(x),L(1+E(x)),L(x)**2,sp.sqrt(x),x-s(x),x+s(x),x+c(x),1/L(x),L(1+s(x))):
        rp=sp.diff(r,x)
        for h,Hh in H:
            G=sp.cancel(sp.together((h/rp).subs(tn(x),s(x)/c(x)))); g=sp.diff(G,x)
            if g==0 or o(G)>8: continue
            yield "P",(r,h),show(g)*r,G*r-Hh,"r (h/r')'"
def T5():
    for D in (s(x)+c(x),s(x)+2*c(x),x+s(x),E(x)+x,E(x)+s(x),x*s(x)+c(x),x+L(x),E(x)+E(-x),x*E(x)+1,L(x)+1/x,1+s(x)+c(x),x+c(x),E(x)+c(x),x*L(x)+1,x+tn(x),s(x)-x*c(x),E(x)+L(x),x**2+s(x),E(-x)+x):
        d=sp.diff(D,x)
        for a,b in ((1,1),(1,-1),(2,1),(1,2),(1,-2),(2,-1),(3,1),(3,-1)):
            yield "L",(D,),tr(a*D+b*d)/D,a*x+b*ll(D),f"N={a}D+{b}D'"
        for a,b in ((1,1),(1,-1),(2,1)): yield "L2",(D,),(tr(D-x*d))/D**2,x/D,"(x/D)'"
def T6():
    ev=[(x**2,x**3/3),(c(x),s(x)),(x*s(x),s(x)-x*c(x)),(1/sp.sqrt(x**2+1),L(x+sp.sqrt(x**2+1))),(s(x)**2,x/2-s(x)*c(x)/2),(1/c(x)**2,tn(x)),(1/(1+c(x)),s(x)/(1+c(x))),(x**2*c(x),(x**2-2)*s(x)+2*x*c(x)),(sp.sqrt(1+c(x)),2*s(x)/sp.sqrt(1+c(x))),(1/(4-x**2),L((2+x)/(2-x))/4)]
    for e,I in ev:
        for od in (x,s(x),x**3,tn(x),x*c(x),x+s(x)): yield "K",(e,od),e/(1+E(od)),I,"even/(1+e^odd)"
def fin(a):
    k,uv,f,F,note=a
    try:
        g=show(f) if k in("Q","W","L","L2") else f
        v0,v1=val(f),val(g)
        if v0 is None: return None
        if v1 is None or not np.allclose(v0,v1,rtol=1e-6): g=f
        # the answer, checked by differentiating
        if k!="K":
            dv=val(sp.diff(F,x))
            if dv is None or not np.allclose(dv,v0,rtol=1e-6): return ("bad",k,str(uv),str(f))
            F=min([F,show(F) if not F.has(sp.log) else F]+([sp.expand(F)] if F.has(sp.log) else []),key=lambda q:(o(q),str(q)))
        h=sp.lambdify(x,g,"numpy"); n=0
        for p in np.linspace(.13,2.9,24):
            try: z=complex(h(complex(p))); n+=abs(z.imag)<1e-9 and abs(z)<1e6
            except Exception: pass
        return dict(type=k,uv=[str(q) for q in uv],show=str(g),F=str(F),note=note,real=bool(n>=6),fs=o(g),Fs=o(F),keys=[key(val(g))],easy=easy(g) if k!="K" else None,
            allk=keys(g) if k!="K" else [],tex=sp.latex(g),Ftex=sp.latex(F))
    except Exception as e: return None
if __name__=="__main__":
    t0=time.time(); C=[a for t in (T1,T2,T3,T4,T5,T6) for a in t()]; print("made",len(C),collections.Counter(a[0] for a in C),round(time.time()-t0),"s",flush=True)
    lines=subprocess.run([CLI,"claims"],capture_output=True,text=True,check=True).stdout.splitlines()
    fs={c_["f"] for l in lines for c_ in json.loads(l)["claims"] if c_.get("v")=="x" and "f" in c_ and "InverseOf" not in c_["f"]}
    with Pool(4) as p:
        have={k for r in p.imap_unordered(bank,sorted(fs),chunksize=30) for k in r}
        D=p.map(fin,C,chunksize=8)
    bad=[d for d in D if isinstance(d,tuple)]; D=[d for d in D if isinstance(d,dict)]
    print("answers that failed the check",len(bad),bad[:5]); print("checked",len(D),round(time.time()-t0),"s")
    def step(n,t):
        global D
        D=[d for d in D if t(d)]; print(n,len(D),dict(collections.Counter(d["type"] for d in D)))
    seen=set(); U=[]
    for d in sorted(D,key=lambda d:d["fs"]):
        k=tuple(d["keys"][0])
        if k in seen: continue
        seen.add(k); U.append(d)
    D=U; step("different",lambda d:True); step("real",lambda d:d["real"])
    step("short (integrand<=16, answer<=12)",lambda d:d["fs"]<=16 and d["Fs"]<=12)
    for d in D: d["old"]=any(tuple(k) in have for k in d["allk"])
    step("no easier way",lambda d:not d["easy"]); step("not in the bank",lambda d:not d["old"])
    json.dump([{k:v for k,v in d.items() if k not in("keys","allk")} for d in D],open(sys.argv[1]+"/types.json","w"),ensure_ascii=False); print(round(time.time()-t0),"s")
