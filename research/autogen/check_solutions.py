"""checks every displayed equality of candidates2.txt, and overlap with the bank and the first 30"""
import sys,re,json,subprocess,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H); sys.argv=["x",H]
from texeq import *; from multiprocessing import Pool
def load():
    out=[]
    for b in open(H+"/candidates2.txt").read().split("\n# ") :
        L=b.lstrip("# ").strip().split("\n"); i,lv,ty=[a.strip() for a in L[0].split("|")]; q=L[1]
        out.append(dict(id=i,lv=int(lv),type=ty,q=q,key=L[2],steps=[[a.strip().replace("@",q) for a in l.split("::",1)] for l in L[3:]]))
    return out
def one(p):
    bad=[]; n=0; qv=parse(p["q"])[0]; definite=not qv.has(sp.Integral)
    ck=Check(parse(split(p["steps"][-1][1])[-1])[0] if definite else None)
    if definite and not ck.same((qv,False),(ck.ans,False)): bad.append("answer")
    last=None
    for text,tex in p["steps"]:
        fs=re.findall(r"\$([^$]*)\$",text)
        for f in fs:
            try:
                s=split(f)
                if len(s)<2 or s==["x","-t"]: continue
                if definite and s[0] in("x","dx"): continue
                if s[0] in("t","x","u") and not (s[0]=="x" and T in ck.fw and "e^t" not in s[1] and "t^2" not in s[1]):
                    e=parse(s[1])[0]
                    if s[0] in "tu": ck.let(V[s[0]],e); continue
                    if TH in e.free_symbols: ck.let(X,e); continue
                if s[0].startswith("u"): continue  # u du = t dt: seen in the next equality
                if re.match(r"d(t|x)$",s[0]):
                    m=re.match(r"(.*?)(\\,)?d(x|t|\\theta)$",s[1]); lhs=T if s[0]=="dt" else X; w=V[m[3].strip("\\")]; c=parse(m[1])[0]; ck.n+=1
                    for q,r in ck.pts():
                        if abs(complex(r[lhs])-ck.num(c,q)*complex(r[w]))>1e-8: bad.append(f); break
                    continue
                ps=[parse(a) for a in s]
                for a,b in zip(ps,ps[1:]):
                    if not ck.same(a,b): bad.append(f)
            except Exception as e: bad.append(("PARSE",f,repr(e)[:150]))
        try:
            s=split(tex); ps=[last if a=="" else parse(a) for a in s]
            for a,b in zip(ps,ps[1:]):
                if not ck.same(a,b): bad.append(tex)
            last=ps[-1]
        except Exception as e: bad.append(("PARSE",tex,repr(e)[:150]))
    if not definite and not ck.same((qv,False),(last[0],True)): bad.append("final answer")
    return p["id"],ck.n,bad
def f_of(p):
    k=P(p["q"]); k.eat(r"\int")
    if k.pk()=="_": k.nx();k.grp();k.nx();k.grp()
    return k.sum()
if __name__=="__main__":
    from sift import keys,bank; D=load(); print(len(D),len({p["id"] for p in D})); import collections; print(sorted(collections.Counter(p["lv"] for p in D).items()))
    with Pool(4) as pool:
        R=pool.map(one,D,chunksize=2); print("equalities",sum(r[1] for r in R)); [print("BAD",r[0],r[2]) for r in R if r[2]]
        fs={}
        for l in subprocess.run([H+"/../../target/release/integral-cli","claims"],capture_output=True,text=True,check=True).stdout.splitlines():
            l=json.loads(l)
            for q in l["claims"]:
                if q.get("v")=="x" and "f" in q and "InverseOf" not in q["f"]: fs.setdefault(q["f"],l["family"]+"/"+l["variant"])
        fl=sorted(fs); ks=pool.map(bank,fl,chunksize=30)
    have={k:fs[f] for f,r in zip(fl,ks) for k in r}
    import candidates as data
    env=dict(x=X,S=sp.sin(X),C=sp.cos(X),X=sp.exp(X),L=sp.log(X),exp=sp.exp,log=sp.log,sqrt=sp.sqrt,pi=sp.pi,Rational=sp.Rational)
    for p in data.P:
        f=p["f"]; f=eval("("+f[4:-1]+")",env)[0] if f.startswith("DEF") else eval(f,env)
        for k in keys(f): have.setdefault(k,"first30/"+p["id"])
    seen={}
    for p in D:
        for k in keys(f_of(p)):
            if k in have: print("HAVE",p["id"],p["lv"],have[k]); break
            if k in seen and seen[k]!=p["id"]: print("TWICE",p["id"],seen[k]); break
            seen[k]=p["id"]
