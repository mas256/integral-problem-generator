# id, kind, my Lv, integrand TeX, key idea, steps (text, TeX), f, F ; checks: (f, A, g) means int f = A + int g
P=[]
def add(id,lv,q,key,steps,f,F,checks=()): P.append(dict(id=id,lv=lv,q=q,key=key,steps=steps,f=f,F=F,checks=checks))
I=r"\int "
def fr(a,b): return r"\frac{%s}{%s}"%(a,b)
s,c=r"\sin x",r"\cos x"
add("xcos-plus-sin",5,r"\int\frac{x^2+2}{(x\cos x+\sin x)^2}\,dx","分母が2乗なので、分数の微分から来たとみて、1つを微分した形にして部分積分する",[
("分母の中身を分母にもつ分数を微分してみると",r"\left(\frac{x^2}{x\cos x+\sin x}\right)'=\frac{x(x^2+2)\sin x}{(x\cos x+\sin x)^2}"),
("これを使って部分積分すると",r"\int\frac{1}{x\sin x}\left(\frac{x^2}{x\cos x+\sin x}\right)'dx=\frac{x}{\sin x(x\cos x+\sin x)}-\int\left(\frac{1}{x\sin x}\right)'\frac{x^2}{x\cos x+\sin x}\,dx"),
(r"$\left(\frac{1}{x\sin x}\right)'=-\frac{x\cos x+\sin x}{x^2\sin^2x}$ なので、分母の式が約分されて",r"=\frac{x}{\sin x(x\cos x+\sin x)}+\int\frac{1}{\sin^2x}\,dx=\frac{x}{\sin x(x\cos x+\sin x)}-\frac{\cos x}{\sin x}+C"),
("通分してまとめると",r"=\frac{x\sin x-\cos x}{x\cos x+\sin x}+C")],
"(x**2+2)/(x*C+S)**2","(x*S-C)/(x*C+S)",[("(x**2+2)/(x*C+S)**2","x/(S*(x*C+S))","1/S**2"),("(x**2+2)/(x*C+S)**2-diff(x**2/(x*C+S),x)/(x*S)","0","0")])
add("double-x-cos",5,r"\int\frac{4x^2-1}{(2x\cos x-\sin x)^2}\,dx","分母が2乗なので、分数の微分から来たとみて、1つを微分した形にして部分積分する",[
("分母の中身を分母にもつ分数を微分してみると",r"\left(\frac{\sqrt x}{2x\cos x-\sin x}\right)'=\frac{(4x^2-1)\sin x}{2\sqrt x(2x\cos x-\sin x)^2}"),
("これを使って部分積分すると",r"\int\frac{2\sqrt x}{\sin x}\left(\frac{\sqrt x}{2x\cos x-\sin x}\right)'dx=\frac{2x}{\sin x(2x\cos x-\sin x)}-\int\left(\frac{2\sqrt x}{\sin x}\right)'\frac{\sqrt x}{2x\cos x-\sin x}\,dx"),
(r"$\left(\frac{2\sqrt x}{\sin x}\right)'=-\frac{2x\cos x-\sin x}{\sqrt x\sin^2x}$ なので、分母の式が約分されて",r"=\frac{2x}{\sin x(2x\cos x-\sin x)}+\int\frac{1}{\sin^2x}\,dx=\frac{2x}{\sin x(2x\cos x-\sin x)}-\frac{\cos x}{\sin x}+C"),
("通分してまとめると",r"=\frac{2x\sin x+\cos x}{2x\cos x-\sin x}+C")],
"(4*x**2-1)/(2*x*C-S)**2","(2*x*S+C)/(2*x*C-S)",[("(4*x**2-1)/(2*x*C-S)**2","2*x/(S*(2*x*C-S))","1/S**2"),("(4*x**2-1)/(2*x*C-S)**2-diff(sqrt(x)/(2*x*C-S),x)*2*sqrt(x)/S","0","0")])
add("x-plus-sin",4,r"\int\frac{x(x+\sin x)}{(x\sin x+\cos x+1)^2}\,dx","分母の中身を微分して、それを分子に作り、部分積分する",[
(r"$(x\sin x+\cos x+1)'=x\cos x$ なので",r"\left(\frac{1}{x\sin x+\cos x+1}\right)'=-\frac{x\cos x}{(x\sin x+\cos x+1)^2}"),
("これを使って部分積分すると",r"-\int\frac{x+\sin x}{\cos x}\left(\frac{1}{x\sin x+\cos x+1}\right)'dx=-\frac{x+\sin x}{\cos x(x\sin x+\cos x+1)}+\int\left(\frac{x+\sin x}{\cos x}\right)'\frac{1}{x\sin x+\cos x+1}\,dx"),
(r"$\left(\frac{x+\sin x}{\cos x}\right)'=\frac{x\sin x+\cos x+1}{\cos^2x}$ なので、約分されて",r"=-\frac{x+\sin x}{\cos x(x\sin x+\cos x+1)}+\tan x+C"),
("通分してまとめると",r"=\frac{\sin x-x\cos x}{x\sin x+\cos x+1}+C")],
"x*(x+S)/(x*S+C+1)**2","(S-x*C)/(x*S+C+1)",[("x*(x+S)/(x*S+C+1)**2","-(x+S)/(C*(x*S+C+1))","1/C**2")])
add("x-plus-sincos",4,r"\int\frac{2x\sin x\cos x}{(x+\sin x\cos x)^2}\,dx","分母の中身を微分して、それを分子に作り、部分積分する",[
(r"$(x+\sin x\cos x)'=1+\cos^2x-\sin^2x=2\cos^2x$ なので",r"\left(\frac{1}{x+\sin x\cos x}\right)'=-\frac{2\cos^2x}{(x+\sin x\cos x)^2}"),
("これを使って部分積分すると",r"-\int x\tan x\left(\frac{1}{x+\sin x\cos x}\right)'dx=-\frac{x\tan x}{x+\sin x\cos x}+\int\frac{(x\tan x)'}{x+\sin x\cos x}\,dx"),
(r"$(x\tan x)'=\tan x+\frac{x}{\cos^2x}=\frac{x+\sin x\cos x}{\cos^2x}$ なので、約分されて",r"=-\frac{x\tan x}{x+\sin x\cos x}+\tan x+C"),
("通分してまとめると",r"=\frac{\sin^2x}{x+\sin x\cos x}+C")],
"2*x*S*C/(x+S*C)**2","S**2/(x+S*C)",[("2*x*S*C/(x+S*C)**2","-x*S/C/(x+S*C)","1/C**2")])
add("one-plus-sin",4,r"\int\frac{\sin x(1+\sin x)}{(x\cos x-\sin x-1)^2}\,dx","分母の中身を微分して、それを分子に作り、部分積分する",[
(r"$(x\cos x-\sin x-1)'=-x\sin x$ なので",r"\left(\frac{1}{x\cos x-\sin x-1}\right)'=\frac{x\sin x}{(x\cos x-\sin x-1)^2}"),
("これを使って部分積分すると",r"\int\frac{1+\sin x}{x}\left(\frac{1}{x\cos x-\sin x-1}\right)'dx=\frac{1+\sin x}{x(x\cos x-\sin x-1)}-\int\left(\frac{1+\sin x}{x}\right)'\frac{1}{x\cos x-\sin x-1}\,dx"),
(r"$\left(\frac{1+\sin x}{x}\right)'=\frac{x\cos x-\sin x-1}{x^2}$ なので、約分されて",r"=\frac{1+\sin x}{x(x\cos x-\sin x-1)}+\frac1x+C"),
("通分してまとめると",r"=\frac{\cos x}{x\cos x-\sin x-1}+C")],
"S*(1+S)/(x*C-S-1)**2","C/(x*C-S-1)",[("S*(1+S)/(x*C-S-1)**2","(1+S)/(x*(x*C-S-1))","-1/x**2")])
add("exp-cancel",4,r"\int\frac{e^x(e^x+1)}{(xe^x-e^x-1)^2}\,dx","分母の中身を微分して、それを分子に作り、部分積分する",[
(r"$(xe^x-e^x-1)'=xe^x$ なので",r"\left(\frac{1}{xe^x-e^x-1}\right)'=-\frac{xe^x}{(xe^x-e^x-1)^2}"),
("これを使って部分積分すると",r"-\int\frac{e^x+1}{x}\left(\frac{1}{xe^x-e^x-1}\right)'dx=-\frac{e^x+1}{x(xe^x-e^x-1)}+\int\left(\frac{e^x+1}{x}\right)'\frac{1}{xe^x-e^x-1}\,dx"),
(r"$\left(\frac{e^x+1}{x}\right)'=\frac{xe^x-e^x-1}{x^2}$ なので、約分されて",r"=-\frac{e^x+1}{x(xe^x-e^x-1)}-\frac1x+C"),
("通分してまとめると",r"=-\frac{e^x}{xe^x-e^x-1}+C")],
"X*(X+1)/(x*X-X-1)**2","-X/(x*X-X-1)",[("X*(X+1)/(x*X-X-1)**2","-(X+1)/(x*(x*X-X-1))","1/x**2")])
add("exp-over-square",3,r"\int\frac{x^2e^{-2x}}{(x-1)^2}\,dx",r"$\frac{1}{(x-1)^2}$ を積分する側にすると、残りの分母が約分できる",[
(r"$\frac{1}{(x-1)^2}$ を積分する側にして部分積分すると",r"\int\frac{x^2e^{-2x}}{(x-1)^2}\,dx=-\frac{x^2e^{-2x}}{x-1}+\int\frac{(x^2e^{-2x})'}{x-1}\,dx"),
(r"$(x^2e^{-2x})'=-2x(x-1)e^{-2x}$ なので、約分されて",r"=-\frac{x^2e^{-2x}}{x-1}-\int2xe^{-2x}\,dx"),
("もう一度部分積分すると",r"=-\frac{x^2e^{-2x}}{x-1}+xe^{-2x}+\frac12e^{-2x}+C"),
("まとめると",r"=-\frac{(x+1)e^{-2x}}{2(x-1)}+C")],
"x**2*exp(-2*x)/(x-1)**2","-(x+1)*exp(-2*x)/(2*(x-1))",[("x**2*exp(-2*x)/(x-1)**2","-x**2*exp(-2*x)/(x-1)","-2*x*exp(-2*x)")])
add("log-square",3,r"\int\frac{\log x}{x^2(1-\log x)^2}\,dx","分母を1つの2乗とみて、中身を微分する",[
("分母を1つの2乗にまとめると",r"\int\frac{\log x}{x^2(1-\log x)^2}\,dx=\int\frac{\log x}{(x-x\log x)^2}\,dx"),
(r"$t=x-x\log x$ とおくと $dt=-\log x\,dx$ なので",r"=-\int\frac{1}{t^2}\,dt=\frac1t+C"),
(r"$x$ に戻すと",r"=\frac{1}{x(1-\log x)}+C")],
"L/(x**2*(1-L)**2)","1/(x*(1-L))")
add("exp-sin-half",3,r"\int\frac{(1+\sin x\cos x)e^{\sin x}}{1+\cos x}\,dx",r"$e^{\sin x}$ の微分が $e^{\sin x}\cos x$ であることから、積の微分の形に分ける",[
("分子を分けると",r"\frac{(1+\sin x\cos x)e^{\sin x}}{1+\cos x}=\frac{1}{1+\cos x}\cdot e^{\sin x}+\frac{\sin x}{1+\cos x}\cdot e^{\sin x}\cos x"),
(r"$\left(\frac{\sin x}{1+\cos x}\right)'=\frac{1}{1+\cos x}$ なので、積の微分の形になって",r"=\left(\frac{\sin x}{1+\cos x}\cdot e^{\sin x}\right)'"),
("したがって",r"\int\frac{(1+\sin x\cos x)e^{\sin x}}{1+\cos x}\,dx=\frac{e^{\sin x}\sin x}{1+\cos x}+C")],
"(1+S*C)*exp(S)/(1+C)","exp(S)*S/(1+C)")
add("exp-sin-square",4,r"\int\frac{e^{\sin x}\sin^2x}{1+\sin x}\,dx",r"$\sin^2x=1-\cos^2x$ と分けて、$e^{\sin x}$ の微分 $e^{\sin x}\cos x$ を作る",[
(r"$\sin^2x=1-\cos^2x$ なので",r"\frac{e^{\sin x}\sin^2x}{1+\sin x}=\frac{1}{1+\sin x}\cdot e^{\sin x}-\frac{\cos x}{1+\sin x}\cdot e^{\sin x}\cos x"),
(r"$\left(\frac{\cos x}{1+\sin x}\right)'=-\frac{1}{1+\sin x}$ なので、積の微分の形になって",r"=-\left(\frac{\cos x}{1+\sin x}\cdot e^{\sin x}\right)'"),
("したがって",r"\int\frac{e^{\sin x}\sin^2x}{1+\sin x}\,dx=-\frac{e^{\sin x}\cos x}{1+\sin x}+C")],
"exp(S)*S**2/(1+S)","-exp(S)*C/(1+S)")
add("exp-sin-cos-sum",3,r"\int\frac{e^x\sin x}{(\sin x+\cos x)^2}\,dx","分子を、分母の中身とその微分の差で表す",[
(r"$2\sin x=(\sin x+\cos x)-(\cos x-\sin x)$ なので",r"\frac{e^x\sin x}{(\sin x+\cos x)^2}=\frac12\left\{\frac{e^x}{\sin x+\cos x}-\frac{e^x(\cos x-\sin x)}{(\sin x+\cos x)^2}\right\}"),
("商の微分の形になって",r"=\frac12\left(\frac{e^x}{\sin x+\cos x}\right)'"),
("したがって",r"\int\frac{e^x\sin x}{(\sin x+\cos x)^2}\,dx=\frac{e^x}{2(\sin x+\cos x)}+C")],
"X*S/(S+C)**2","X/(2*(S+C))")
add("exp-over-log",2,r"\int\frac{(x\log x-1)e^x}{x(\log x)^2}\,dx",r"$e^x(f(x)+f'(x))$ の形に分ける",[
("分子を分けると",r"\frac{(x\log x-1)e^x}{x(\log x)^2}=\left\{\frac{1}{\log x}-\frac{1}{x(\log x)^2}\right\}e^x"),
(r"$\left(\frac{1}{\log x}\right)'=-\frac{1}{x(\log x)^2}$ なので",r"\int\frac{(x\log x-1)e^x}{x(\log x)^2}\,dx=\frac{e^x}{\log x}+C")],
"(x*L-1)*X/(x*L**2)","X/L")
add("exp-reciprocal",3,r"\int(2x-1)e^{\frac1x}\,dx",r"$e^{\frac1x}$ の微分に出る $-\frac{1}{x^2}$ を打ち消す式を掛けて考える",[
(r"$\left(e^{\frac1x}\right)'=-\frac{1}{x^2}e^{\frac1x}$ なので",r"(2x-1)e^{\frac1x}=(x^2)'e^{\frac1x}+x^2\left(e^{\frac1x}\right)'"),
("積の微分の形なので",r"\int(2x-1)e^{\frac1x}\,dx=x^2e^{\frac1x}+C")],
"(2*x-1)*exp(1/x)","x**2*exp(1/x)")
add("exp-root",2,r"\int\frac{(x^2+x+1)e^x}{\sqrt{x^2+1}}\,dx",r"$e^x(f(x)+f'(x))$ の形に分ける",[
("分子を分けると",r"\frac{(x^2+x+1)e^x}{\sqrt{x^2+1}}=\left(\sqrt{x^2+1}+\frac{x}{\sqrt{x^2+1}}\right)e^x"),
(r"$\left(\sqrt{x^2+1}\right)'=\frac{x}{\sqrt{x^2+1}}$ なので",r"\int\frac{(x^2+x+1)e^x}{\sqrt{x^2+1}}\,dx=\sqrt{x^2+1}\,e^x+C")],
"(x**2+x+1)*X/sqrt(x**2+1)","sqrt(x**2+1)*X")
add("exp-tan",3,r"\int\frac{(\sin x+\cos^3x)e^{\tan x}}{\cos^2x}\,dx",r"$e^{\tan x}$ の微分が $\frac{e^{\tan x}}{\cos^2x}$ であることから、積の微分の形に分ける",[
("分子を分けると",r"\frac{(\sin x+\cos^3x)e^{\tan x}}{\cos^2x}=\sin x\cdot\frac{e^{\tan x}}{\cos^2x}+\cos x\cdot e^{\tan x}"),
(r"$\left(e^{\tan x}\right)'=\frac{e^{\tan x}}{\cos^2x}$ なので",r"\int\frac{(\sin x+\cos^3x)e^{\tan x}}{\cos^2x}\,dx=e^{\tan x}\sin x+C")],
"(S+C**3)*exp(S/C)/C**2","exp(S/C)*S")
add("xlogx-quotient",3,r"\int\frac{1-x}{(x\log x+1)^2}\,dx","分子を、分母の中身とその微分で表して商の微分の形にする",[
(r"$(x\log x+1)'=\log x+1$ なので、分子は",r"1-x=(x\log x+1)-x(\log x+1)"),
("商の微分の形になって",r"\frac{1-x}{(x\log x+1)^2}=\left(\frac{x}{x\log x+1}\right)'"),
("したがって",r"\int\frac{1-x}{(x\log x+1)^2}\,dx=\frac{x}{x\log x+1}+C")],
"(1-x)/(x*L+1)**2","x/(x*L+1)")
add("x-tan-quotient",4,r"\int\frac{x-\sin x\cos x}{(x\cos x+\sin x)^2}\,dx",r"分母と分子を $\cos^2x$ で割り、$x+\tan x$ を1つのまとまりとみる",[
(r"分母と分子を $\cos^2x$ で割ると",r"\frac{x-\sin x\cos x}{(x\cos x+\sin x)^2}=\frac{\frac{x}{\cos^2x}-\tan x}{(x+\tan x)^2}"),
(r"$(x+\tan x)'=1+\frac{1}{\cos^2x}$ なので、分子は",r"\frac{x}{\cos^2x}-\tan x=x\left(1+\frac{1}{\cos^2x}\right)-(x+\tan x)"),
("商の微分の形になって",r"\int\frac{x-\sin x\cos x}{(x\cos x+\sin x)^2}\,dx=-\frac{x}{x+\tan x}+C"),
("まとめると",r"=-\frac{x\cos x}{x\cos x+\sin x}+C")],
"(x-S*C)/(x*C+S)**2","-x*C/(x*C+S)")
add("even-exp-sin",3,r"\int_{-1}^{1}\frac{x^2}{1+e^{\sin x}}\,dx",r"$x$ を $-x$ に置き換えた式と足す",[
(r"求める積分を $I$ とし、$x=-t$ とおくと",r"I=\int_{-1}^{1}\frac{t^2}{1+e^{-\sin t}}\,dt=\int_{-1}^{1}\frac{t^2e^{\sin t}}{1+e^{\sin t}}\,dt"),
("もとの式と足すと",r"2I=\int_{-1}^{1}x^2\,dx=\frac23"),
("したがって",r"I=\frac13")],
"DEF(x**2/(1+exp(S)),-1,1)","1/3")
add("even-exp-tan",3,r"\int_{-\frac{\pi}{3}}^{\frac{\pi}{3}}\frac{1}{\cos^2x\,(1+e^{x\cos x})}\,dx",r"$x$ を $-x$ に置き換えた式と足す",[
(r"求める積分を $I$ とし、$x=-t$ とおくと",r"I=\int_{-\frac{\pi}{3}}^{\frac{\pi}{3}}\frac{1}{\cos^2t\,(1+e^{-t\cos t})}\,dt=\int_{-\frac{\pi}{3}}^{\frac{\pi}{3}}\frac{e^{t\cos t}}{\cos^2t\,(1+e^{t\cos t})}\,dt"),
("もとの式と足すと",r"2I=\int_{-\frac{\pi}{3}}^{\frac{\pi}{3}}\frac{1}{\cos^2x}\,dx=2\sqrt3"),
("したがって",r"I=\sqrt3")],
"DEF(1/(C**2*(1+exp(x*C))),-pi/3,pi/3)","sqrt(3)")
add("denominator-minus",3,r"\int\frac{\sin x}{e^x+\sin x+\cos x}\,dx","分子を、分母とその微分で表す",[
(r"分母を微分すると $e^x+\cos x-\sin x$ なので",r"2\sin x=(e^x+\sin x+\cos x)-(e^x+\cos x-\sin x)"),
("これで割ると",r"\frac{\sin x}{e^x+\sin x+\cos x}=\frac12\left(1-\frac{e^x+\cos x-\sin x}{e^x+\sin x+\cos x}\right)"),
("したがって",r"\int\frac{\sin x}{e^x+\sin x+\cos x}\,dx=\frac{x-\log|e^x+\sin x+\cos x|}{2}+C")],
"S/(X+S+C)","(x-log(X+S+C))/2")
add("root-x-exp",4,r"\int\frac{(1-x)e^{2x}}{(x^2+e^{2x})^{\frac32}}\,dx",r"根号の中から $e^{2x}$ をくくり出し、$\frac{x}{e^x}$ のまとまりを作る",[
(r"$x^2+e^{2x}$ から $e^{2x}$ をくくり出すと",r"\frac{(1-x)e^{2x}}{(x^2+e^{2x})^{\frac32}}=\frac{(1-x)e^{-x}}{(x^2e^{-2x}+1)^{\frac32}}"),
(r"$t=xe^{-x}$ とおくと $dt=(1-x)e^{-x}\,dx$ なので",r"\int\frac{(1-x)e^{2x}}{(x^2+e^{2x})^{\frac32}}\,dx=\int\frac{1}{(t^2+1)^{\frac32}}\,dt"),
(r"$t=\tan\theta$ とおくと",r"=\int\cos\theta\,d\theta=\sin\theta+C=\frac{t}{\sqrt{t^2+1}}+C"),
(r"$x$ に戻すと",r"=\frac{x}{\sqrt{x^2+e^{2x}}}+C")],
"(1-x)*exp(2*x)/(x**2+exp(2*x))**Rational(3,2)","x/sqrt(x**2+exp(2*x))")
add("x-over-cos",4,r"\int\frac{x\sin x+\cos x}{(x+2\cos x)^2}\,dx",r"分母と分子を $\cos^2x$ で割り、$\frac{x}{\cos x}$ のまとまりを作る",[
(r"分母と分子を $\cos^2x$ で割ると",r"\frac{x\sin x+\cos x}{(x+2\cos x)^2}=\frac{1}{\left(\frac{x}{\cos x}+2\right)^2}\cdot\frac{x\sin x+\cos x}{\cos^2x}"),
(r"$t=\frac{x}{\cos x}$ とおくと $dt=\frac{x\sin x+\cos x}{\cos^2x}\,dx$ なので",r"\int\frac{x\sin x+\cos x}{(x+2\cos x)^2}\,dx=\int\frac{1}{(t+2)^2}\,dt=-\frac{1}{t+2}+C"),
(r"$x$ に戻すと",r"=-\frac{\cos x}{x+2\cos x}+C")],
"(x*S+C)/(x+2*C)**2","-C/(x+2*C)")
add("sin-over-x",3,r"\int\frac{x\cos x-\sin x}{x(x+\sin x)}\,dx",r"分母と分子を $x^2$ で割り、$\frac{\sin x}{x}$ のまとまりを作る",[
(r"分母と分子を $x^2$ で割ると",r"\frac{x\cos x-\sin x}{x(x+\sin x)}=\frac{1}{1+\frac{\sin x}{x}}\cdot\frac{x\cos x-\sin x}{x^2}"),
(r"$t=\frac{\sin x}{x}$ とおくと $dt=\frac{x\cos x-\sin x}{x^2}\,dx$ なので",r"\int\frac{x\cos x-\sin x}{x(x+\sin x)}\,dx=\int\frac{1}{1+t}\,dt=\log|1+t|+C"),
(r"$x$ に戻すと",r"=\log\left|1+\frac{\sin x}{x}\right|+C")],
"(x*C-S)/(x*(x+S))","log(1+S/x)")
add("root-divide",4,r"\int\frac{x-1}{\sqrt x\,(x-\sqrt x+1)^2}\,dx",r"$\sqrt x$ を文字でおいたあと、分母と分子を割って $t+\frac1t$ のまとまりを作る",[
(r"$t=\sqrt x$ とおくと $x=t^2$、$dx=2t\,dt$ なので",r"\int\frac{x-1}{\sqrt x\,(x-\sqrt x+1)^2}\,dx=\int\frac{2(t^2-1)}{(t^2-t+1)^2}\,dt"),
(r"分母と分子を $t^2$ で割ると",r"=\int\frac{2}{\left(t+\frac1t-1\right)^2}\left(1-\frac{1}{t^2}\right)dt"),
(r"$u=t+\frac1t$ とおくと $du=\left(1-\frac{1}{t^2}\right)dt$ なので",r"=\int\frac{2}{(u-1)^2}\,du=-\frac{2}{u-1}+C"),
(r"$x$ に戻すと",r"=-\frac{2\sqrt x}{x-\sqrt x+1}+C")],
"(x-1)/(sqrt(x)*(x-sqrt(x)+1)**2)","-2*sqrt(x)/(x-sqrt(x)+1)")
add("log-over-square",4,r"\int\frac{x^2+1-2x^2\log x}{x(x^2+1+\log x)^2}\,dx",r"分母の中身を $x^2+1$ で割り、$\frac{\log x}{x^2+1}$ のまとまりを作る",[
(r"分母と分子を $(x^2+1)^2$ で割ると",r"\frac{x^2+1-2x^2\log x}{x(x^2+1+\log x)^2}=\frac{1}{\left(1+\frac{\log x}{x^2+1}\right)^2}\cdot\frac{x^2+1-2x^2\log x}{x(x^2+1)^2}"),
(r"$t=\frac{\log x}{x^2+1}$ とおくと $dt=\frac{x^2+1-2x^2\log x}{x(x^2+1)^2}\,dx$ なので",r"\int\frac{x^2+1-2x^2\log x}{x(x^2+1+\log x)^2}\,dx=\int\frac{1}{(1+t)^2}\,dt=-\frac{1}{1+t}+C"),
(r"$x$ に戻すと",r"=-\frac{x^2+1}{x^2+1+\log x}+C")],
"(x**2+1-2*x**2*L)/(x*(x**2+1+L)**2)","-(x**2+1)/(x**2+1+L)")
add("x-over-exp",4,r"\int\frac{x(1+e^x-xe^x)}{(1+e^x)^3}\,dx",r"$\frac{x}{1+e^x}$ の微分が分子にあることを見つける",[
(r"$\frac{x}{1+e^x}$ を微分すると",r"\left(\frac{x}{1+e^x}\right)'=\frac{1+e^x-xe^x}{(1+e^x)^2}"),
(r"$t=\frac{x}{1+e^x}$ とおくと",r"\int\frac{x(1+e^x-xe^x)}{(1+e^x)^3}\,dx=\int t\,dt=\frac{t^2}{2}+C"),
(r"$x$ に戻すと",r"=\frac{x^2}{2(1+e^x)^2}+C")],
"x*(1+X-x*X)/(1+X)**3","x**2/(2*(1+X)**2)")
add("cos-over-x",4,r"\int\frac{(x\sin x+\cos x)\cos x}{x(x^2+\cos^2x)}\,dx",r"分母と分子を割って、$\frac{\cos x}{x}$ のまとまりを作る",[
(r"$\frac{\cos x}{x}$ とその微分 $-\frac{x\sin x+\cos x}{x^2}$ が出るように変形すると",r"\frac{(x\sin x+\cos x)\cos x}{x(x^2+\cos^2x)}=\frac{\frac{\cos x}{x}}{1+\frac{\cos^2x}{x^2}}\cdot\frac{x\sin x+\cos x}{x^2}"),
(r"$t=\frac{\cos x}{x}$ とおくと",r"\int\frac{(x\sin x+\cos x)\cos x}{x(x^2+\cos^2x)}\,dx=-\int\frac{t}{1+t^2}\,dt=-\frac12\log(1+t^2)+C"),
(r"$x$ に戻すと",r"=-\frac12\log\left(1+\frac{\cos^2x}{x^2}\right)+C")],
"(x*S+C)*C/(x*(x**2+C**2))","-log(1+C**2/x**2)/2")
add("log-over-sin",4,r"\int\frac{x\log x\cos x-\sin x}{x\sin x(\log x+\sin x)}\,dx",r"$\frac{\log x}{\sin x}$ の微分が分子にあることを見つける",[
(r"$\frac{\log x}{\sin x}$ を微分すると",r"\left(\frac{\log x}{\sin x}\right)'=-\frac{x\log x\cos x-\sin x}{x\sin^2x}"),
(r"$t=\frac{\log x}{\sin x}$ とおくと、もとの分母は $x\sin^2x(t+1)$ なので",r"\int\frac{x\log x\cos x-\sin x}{x\sin x(\log x+\sin x)}\,dx=-\int\frac{1}{t+1}\,dt=-\log|t+1|+C"),
(r"$x$ に戻すと",r"=\log\left|\frac{\sin x}{\log x+\sin x}\right|+C")],
"(x*L*C-S)/(x*S*(L+S))","log(S/(L+S))")
add("log-root",5,r"\int\frac{1-\log x}{x\sqrt{x^2+(\log x)^2}}\,dx",r"根号の中から $x^2$ をくくり出し、$\frac{\log x}{x}$ のまとまりを作る",[
(r"$x>0$ なので、根号の中から $x^2$ をくくり出すと",r"\frac{1-\log x}{x\sqrt{x^2+(\log x)^2}}=\frac{1}{\sqrt{1+\left(\frac{\log x}{x}\right)^2}}\cdot\frac{1-\log x}{x^2}"),
(r"$t=\frac{\log x}{x}$ とおくと $dt=\frac{1-\log x}{x^2}\,dx$ なので",r"\int\frac{1-\log x}{x\sqrt{x^2+(\log x)^2}}\,dx=\int\frac{1}{\sqrt{1+t^2}}\,dt=\log\left(t+\sqrt{1+t^2}\right)+C"),
(r"$x$ に戻すと",r"=\log\frac{\log x+\sqrt{x^2+(\log x)^2}}{x}+C")],
"(1-L)/(x*sqrt(x**2+L**2))","log((L+sqrt(x**2+L**2))/x)")
add("exp-over-quadratic",4,r"\int\frac{(x-1)^2e^x}{(x^2+1)(x^2+1+e^x)}\,dx",r"$\frac{e^x}{x^2+1}$ の微分に $(x-1)^2$ が出ることを見つける",[
(r"$\frac{e^x}{x^2+1}$ を微分すると",r"\left(\frac{e^x}{x^2+1}\right)'=\frac{(x^2+1)e^x-2xe^x}{(x^2+1)^2}=\frac{(x-1)^2e^x}{(x^2+1)^2}"),
(r"$t=\frac{e^x}{x^2+1}$ とおくと、$x^2+1+e^x=(x^2+1)(1+t)$ なので",r"\int\frac{(x-1)^2e^x}{(x^2+1)(x^2+1+e^x)}\,dx=\int\frac{1}{1+t}\,dt=\log|1+t|+C"),
(r"$x$ に戻すと",r"=\log\left(1+\frac{e^x}{x^2+1}\right)+C")],
"(x-1)**2*X/((x**2+1)*(x**2+1+X))","log(1+X/(x**2+1))")
