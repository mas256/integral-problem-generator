"""reads the displayed TeX and checks every equality numerically"""
import re,sympy as sp
from scipy.integrate import quad
X,T,TH,I,U=sp.symbols("x t theta I u"); V=dict(x=X,t=T,theta=TH,u=U)
TOK=re.compile(r"\\[a-zA-Z]+|\\[{},! ]|[0-9]+|[a-zA-Z]|\S")
SKIP={r"\,",r"\!",r"\ ",r"\left",r"\right",r"\displaystyle"}
class P:
    def __init__(s,t): s.k=[a for a in TOK.findall(t) if a not in SKIP]; s.i=0; s.C=False
    def pk(s,j=0): return s.k[s.i+j] if s.i+j<len(s.k) else None
    def nx(s): a=s.k[s.i]; s.i+=1; return a
    def eat(s,a):
        b=s.nx(); assert b==a,(a,b,s.k[max(0,s.i-6):s.i+3])
    def sum(s):
        v=0; sg=1
        if s.pk() in("+","-"): sg=-1 if s.nx()=="-" else 1
        v=sg*s.prod()
        while s.pk() in("+","-"): sg=-1 if s.nx()=="-" else 1; v=v+sg*s.prod()
        return v
    def diffl(s): return s.pk()=="d" and s.pk(1) in("x","t","u",r"\theta")
    def prod(s):
        v=sp.Integer(1); n=0
        while s.pk() is not None and s.pk() not in("+","-","=",")","}",r"\}","|","]") and not s.diffl():
            if s.pk()==r"\cdot": s.nx(); continue
            v=v*s.power(); n+=1
        assert n,s.k[max(0,s.i-5):s.i+3]
        return v
    def grp(s):
        if s.pk()=="{": s.nx(); v=s.sum(); s.eat("}"); return v
        a=s.nx()
        if a.isdigit():
            if len(a)>1: s.i-=1; s.k[s.i]=a[1:]
            return sp.Integer(a[0])
        if a==r"\pi": return sp.pi
        if a=="e": return sp.E
        return V[a.strip("\\")]
    def var(s,v): return U if U in v.free_symbols else T if T in v.free_symbols else X
    def post(s,v):
        while s.pk() in("^","'"):
            if s.nx()=="'": v=sp.diff(v,s.var(v))
            else: v=v**s.grp()
        return v
    def bracket(s,o):
        c={"(":")",r"\{":r"\}","|":"|"}[o]; v=s.sum(); s.eat(c); return v
    def arg(s):
        a=s.pk()
        if a and a.isdigit():
            v=sp.Integer(s.nx())
            if s.pk() in("x","t"): v*=s.power()
            return v
        return s.power()
    def power(s):
        a=s.nx()
        if a in("(",r"\{","|"): return s.post(s.bracket(a))
        if a=="{": v=s.sum(); s.eat("}"); return s.post(v)
        if a=="[":
            F=s.sum(); s.eat("]"); s.eat("_"); lo=s.grp(); s.eat("^"); hi=s.grp(); v=s.var(F); return F.subs(v,hi)-F.subs(v,lo)
        if a==r"\frac": n=s.grp(); return s.post(n/s.grp())
        if a==r"\sqrt": return s.post(sp.sqrt(s.grp()))
        if a in(r"\sin",r"\cos",r"\tan",r"\log"):
            e=None
            if s.pk()=="^": s.nx(); e=s.grp()
            v=getattr(sp,a[1:])(s.arg()); return v if e is None else v**e
        if a==r"\int":
            lo=hi=None
            if s.pk()=="_": s.nx(); lo=s.grp(); s.eat("^"); hi=s.grp()
            f=s.sum(); assert s.diffl(),s.k[s.i-3:s.i+3]; s.nx(); v=V[s.nx().strip("\\")]
            if lo is None: return sp.Integral(f,v)
            return sp.Float(quad(sp.lambdify(v,f,"mpmath"),float(lo),float(hi),epsabs=1e-12)[0],15)
        if a.isdigit(): return s.post(sp.Integer(a))
        if a=="e": return s.post(sp.E)
        if a=="C": s.C=True; return sp.Integer(0)
        if a=="I": return I
        if a==r"\pi": return sp.pi
        return s.post(V[a.strip("\\")])
def parse(t):
    p=P(t); v=p.sum(); assert p.i==len(p.k),("rest",p.k[p.i:]); return sp.sympify(v),p.C
def split(t):
    d=0; out=[""]
    for ch in t:
        if ch=="{": d+=1
        if ch=="}": d-=1
        if ch=="=" and d==0: out.append("")
        else: out[-1]+=ch
    return out
class Check:
    def __init__(s,ans=None): s.ans=ans; s.fw={}; s.inv={}; s.n=0
    def let(s,v,e): (s.fw if v is not X else s.inv)[v]=e
    def pts(s):
        for x0 in (.83,1.37,.41):
            p={X:sp.Float(x0,30)}; r={X:sp.Integer(1)}
            for v,e in s.fw.items(): p[v]=e.subs(p).evalf(30); r[v]=sum(sp.diff(e,w).subs(p)*r[w] for w in list(r)).evalf(30)
            if X in s.inv and TH in s.inv[X].free_symbols:
                p[TH]=sp.atan(p[X]).evalf(30); r[TH]=1/(1+p[X]**2)
            yield p,r
    def num(s,e,p):
        if s.ans is not None: e=e.subs(I,s.ans)
        return complex(e.subs(p).evalf(20))
    def d(s,e,p,r): return sum(s.num(sp.diff(e,v),p)*complex(r[v]) for v in r if v in e.free_symbols or v in {w for q in e.atoms(sp.Integral) for w in q.variables})
    def same(s,a,b):
        s.n+=1; (ea,ca),(eb,cb)=a,b; der=ca or cb or ea.has(sp.Integral) or eb.has(sp.Integral)
        ok=lambda u,v:abs(u-v)<=1e-8*(1+abs(u))
        for p,r in s.pts():
            if not der and ok(s.num(ea,p),s.num(eb,p)): continue
            if der or ea.has(sp.log): 
                if ok(s.d(ea,p,r),s.d(eb,p,r)): continue
            return False
        return True
