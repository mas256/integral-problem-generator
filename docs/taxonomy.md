# 積分の問題：系統・細分類・難易度

<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->

規則版 `education-integral-1.0`。30系統・201細分類（Lv1〜5）と、Lv6の固定問題で扱う2分野。
スコアは主解法に登録した操作の重みの和に、数値コストと組み合わせの加点を足した値です。Lv1〜4の区間は漸化式の問題生成（規則版 education-2.0）と同じです。決め方は [difficulty.md](difficulty.md) にあります。

- 範囲：技巧的な式変形を身につけるための、積分の計算問題に絞る。不定積分を中心にし、定積分は、定積分でしか使えない技巧（x=a sinθ・x=a tanθ、対称性、区間の反転、積分の漸化式など）だけを扱う。積分の式だけで問題が完結しないもの（立式、極限、方程式、近似、証明）は扱わない。ただし、逆関数の定積分は、問題文で f(x) と f⁻¹(x) を定めて扱う。
- 組み合わせ：combo_bonus を持つ操作は、重み3以上の別の操作と同じ解法で使うと、その分を加える。単独の典型はLv3のまま、組み合わせると大きく難しくなることを表す。
- Lv5の条件：Lv5は、スコアが19以上で、主解法に部分積分（漸化式を含む）と置換（x=1/t、区間の反転、半角置換を含む）の両方があるものに限る。そうでないものはスコアが19以上でもLv4とする。
- 逆三角関数：逆三角関数の名前・記号は、問題文・途中式・答えのどこにも書かない。1/(a²+x²)・1/√(a²−x²) の形は、x=a tanθ・x=a sinθ と置いて値が求まる定積分にだけ使う。sin x・tan x の逆関数は、問題文で f(x) と定義域を示し、f⁻¹(x) と書く。
- 広義積分：広義積分は出題しない。被積分関数は閉区間の両端を含めて有限にする。置換すれば広義積分にならない問題は扱う。
- 誘導とヒント：問題文は「次の不定積分（定積分）を求めよ」と積分の式だけにし（定義域や、逆関数の定義は書く）、置き方などの誘導は書かない。t=tan(x/2)、t=x+√(x²+1)、t=x−1/x、x=(eᵗ−e^{−t})/2 のような思いつきにくい置換は、画面のヒントで段階的に示す。
- 三角関数：三角関数は sin・cos・tan だけを使う。逆数は 1/sin x・1/cos x・1/tan x と分数で書き、別の名前や記号を付けない。
- 書き方：双曲線関数は名前を使わず (eˣ+e^{−x})/2 のように指数関数で書く。

## 難易度の区間

| Lv | スコア | 目安 | 細分類数 |
| --- | --- | --- | ---: |
| 1 | 0〜3 | 公式を1つ当てはめる。指数−1など例外の確認を含む | 17 |
| 2 | 4〜7 | 式変形を1つ行ってから公式に帰着する | 32 |
| 3 | 8〜12 | 教科書の標準的な型。鍵となる手法を1つ使う | 57 |
| 4 | 13〜18 | 2段階の帰着。正規化や置換のあとに別の型を解く。スコアが19以上でも、部分積分と置換の両方を使うもの以外はここに入れる | 72 |
| 5 | 19〜32 | 部分積分と置換の両方を使い、部分分数・同型出現・割り算などをさらに重ねる3段階以上の複合 | 23 |

## 系統の一覧

| 大分類 | 系統 | 細分類 | Lv | Lean | 教科書（予定） |
| --- | --- | ---: | --- | --- | --- |
| 基本：公式 | `power_basic` べき関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式 |
| 基本：公式 | `elementary_basic` 指数・三角関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式・06 三角関数の積分 |
| 基本：公式 | `linear_inner` 一次式の合成 | 4 | 1 | P1 | 第5章 積分の計算／02 一次式の積分 |
| 微分公式の逆向き | `log_derivative` 分母とその微分（f'/f） | 4 | 1〜2 | P1 | 第6章 置換積分／02 分母とその微分 |
| 微分公式の逆向き | `product_rule_reverse` 積・商の微分の逆向き | 7 | 1〜4 | P1 | 第7章 部分積分（積の微分の逆向き） |
| 微分公式の逆向き | `exp_trig_cyclic` 指数×三角関数（同型出現） | 6 | 1〜5 | P1 | 第7章 部分積分／04 循環する積分 |
| 基本：式変形 | `expand_divide` 展開・分割・割り算 | 4 | 2 | P1 | 第5章 積分の計算／03 展開と割り算 |
| 基本：式変形 | `absolute_value` 絶対値を含む定積分 | 4 | 2〜3 | P2 | 第4章 積分／04 定積分と面積 |
| 三角関数 | `trig_identity` 次数下げ・積和 | 4 | 2〜3 | P1・P2 | 第5章 積分の計算／06 三角関数の積分 |
| 三角関数 | `trig_odd_power` 奇数乗・逆数の三角関数 | 13 | 2〜5 | P1・P2 | 第6章 置換積分／06 置換後の計算・第11章 置換と図形／02 三角関数の逆数 |
| 三角関数 | `half_angle` 半角置換 t=tan(x/2) | 7 | 4 | P1・P2 | 第11章 置換と図形／03 半角置換 |
| 置換積分 | `visible_composition` f(g(x))g'(x) の形 | 4 | 2 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 置換積分 | `substitution_rewrite` 置換して全体を書き直す | 10 | 2〜4 | P1・P2 | 第6章 置換積分／01 置換積分の公式・03 積分区間の変換・06 置換後の計算 |
| 部分積分 | `parts_single` 1回の部分積分 | 6 | 2 | P1 | 第7章 部分積分／01 部分積分の公式・02 因子の選び方 |
| 部分積分 | `parts_repeated` 部分積分の反復 | 4 | 3 | P1 | 第7章 部分積分／03 部分積分の反復 |
| 部分積分 | `parts_with_substitution` 置換と部分積分の併用 | 25 | 3〜5 | P1・P2 | 第7章 部分積分／05 置換との併用 |
| 有理関数 | `partial_fraction_linear` 部分分数（異なる一次因数） | 5 | 2〜3 | P1 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `partial_fraction_repeated` 部分分数（重複因数） | 2 | 3〜4 | P1 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `rational_quadratic_factor` 部分分数（既約二次因数） | 7 | 4 | P1・P2 | 第5章 積分の計算／04 部分分数・05 平方完成 |
| 有理関数 | `complete_square_tangent` 平方完成とtan置換 | 3 | 3 | P2 | 第5章 積分の計算／05 平方完成 |
| 根号・三角置換 | `sine_substitution` x=a sinθ（円の一部） | 6 | 3〜4 | P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `tangent_substitution` x=a tanθ | 5 | 3〜4 | P1・P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `root_substitution` 根号を含む式の置換 | 20 | 3〜5 | P1・P2 | 第6章 置換積分／04 逆関数による置換・第11章 置換と図形／06 根号を含む積分の別解 |
| 逆関数 | `inverse_function_integral` 逆関数の定積分 | 6 | 3〜4 | P3 | 第6章 置換積分／04 逆関数による置換 |
| 双曲線関数（指数関数で表す） | `exponential_hyperbolic` eˣ と e^{−x} の和・差 | 8 | 2〜5 | P1・P2 | 第11章 置換と図形／05 双曲線関数 |
| 定積分の対称性 | `parity` 偶関数・奇関数 | 3 | 2 | P2 | 第8章 定積分の対称性／01 偶関数と奇関数 |
| 定積分の対称性 | `periodicity` 周期性 | 2 | 3 | P2 | 第8章 定積分の対称性／04 周期性 |
| 定積分の対称性 | `interval_reversal` 区間の反転（King property） | 15 | 3〜5 | P2・P3 | 第8章 定積分の対称性／02 区間の反転・06 和が一になる関数・07 対称性の使い方 |
| 定積分の対称性 | `reciprocal_substitution` 逆数による置換 | 4 | 3〜4 | P3 | 第8章 定積分の対称性／05 逆数による置換 |
| 積分の漸化式 | `integral_reduction` 積分の漸化式 | 7 | 3〜5 | P2 | 第10章 積分と数列／04 積分と漸化式・05 ウォリスの公式 |

## Lv1（スコア 0〜3）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| べき関数の基本公式 | `power_basic/integer_power` 整数次の多項式 | 1 | 基本公式を当てはめる |  | $\int \left(3 x^{2} - 4 x + 1\right)\,dx=x^{3} - 2 x^{2} + x+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/sin_cos` 正弦・余弦 | 1 | 基本公式を当てはめる |  | $\int \left(2 \sin{\left(x \right)} - \cos{\left(x \right)}\right)\,dx=- \sin{\left(x \right)} - 2 \cos{\left(x \right)}+C$ |
| べき関数の基本公式 | `power_basic/negative_fractional` 負・分数の指数 | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \left(\sqrt{x} + \frac{1}{x^{3}}\right)\,dx=\frac{2 x^{\frac{3}{2}}}{3} - \frac{1}{2 x^{2}}+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/exp_base` 底がeでない指数関数 | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \left(2^{x} + e^{x}\right)\,dx=\frac{2^{x}}{\log{\left(2 \right)}} + e^{x}+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/reciprocal_cos_squared` 1/cos²x | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \frac{3}{\cos^{2}{\left(x \right)}}\,dx=3 \tan{\left(x \right)}+C$ |
| 一次式の合成 | `linear_inner/power_linear` 一次式のべき | 2 | 一次式の合成を戻す、基本公式を当てはめる |  | $\int \left(2 x + 1\right)^{5}\,dx=\frac{\left(2 x + 1\right)^{6}}{12}+C$ |
| 一次式の合成 | `linear_inner/exp_linear` 一次式の指数関数 | 2 | 一次式の合成を戻す、基本公式を当てはめる |  | $\int e^{3 x - 1}\,dx=\frac{e^{3 x - 1}}{3}+C$ |
| べき関数の基本公式 | `power_basic/reciprocal_exception` 指数−1の例外（対数になる項） | 3 | 展開・項の分割をする、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる |  | $\int \frac{x^{2} + 1}{x}\,dx=\frac{x^{2}}{2} + \log{\left(\left|{x}\right| \right)}+C$ |
| 一次式の合成 | `linear_inner/trig_linear` 一次式の三角関数 | 3 | 一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \sin{\left(2 x + \frac{\pi}{3} \right)}\,dx=- \frac{\cos{\left(2 x + \frac{\pi}{3} \right)}}{2}+C$ |
| 一次式の合成 | `linear_inner/log_linear` 一次式の逆数（絶対値つきの対数） | 3 | 一次式の合成を戻す、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる |  | $\int \frac{1}{2 x + 3}\,dx=\frac{\log{\left(\left|{2 x + 3}\right| \right)}}{2}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/x_derivative` (xf)' = f + xf' | 2 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(x \cos{\left(x \right)} + \sin{\left(x \right)}\right)\,dx=x \sin{\left(x \right)}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/exp_trig_sum` eˣ(f+f')（三角関数） | 2 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(\sin{\left(x \right)} + \cos{\left(x \right)}\right) e^{x}\,dx=e^{x} \sin{\left(x \right)}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/exp_sin` eˣ sin x | 2 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 部分積分を2回して同じ積分を解く（11） | $\int e^{x} \sin{\left(x \right)}\,dx=\frac{\left(\sin{\left(x \right)} - \cos{\left(x \right)}\right) e^{x}}{2}+C$ |
| 分母とその微分（f'/f） | `log_derivative/polynomial` 多項式の分母 | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{2 x + 1}{x^{2} + x + 1}\,dx=\log{\left(x^{2} + x + 1 \right)}+C$（途中式のまま $\log{\left(\left|{x^{2} + x + 1}\right| \right)}$ を最後に整理） |
| 分母とその微分（f'/f） | `log_derivative/tangent` tan x | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \tan{\left(x \right)}\,dx=- \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}+C$ |
| 分母とその微分（f'/f） | `log_derivative/exp_denominator` 指数関数の分母 | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{e^{x}}{e^{x} + 1}\,dx=\log{\left(e^{x} + 1 \right)}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/exp_log` eˣ(f+f')（対数） | 3 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +1） | 項を分けて片方を部分積分し、残りと打ち消す（6） | $\int \left(\log{\left(x \right)} + \frac{1}{x}\right) e^{x}\,dx=e^{x} \log{\left(x \right)}+C$ |

## Lv2（スコア 4〜7）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | `product_rule_reverse/exp_negative` e^{−x}(f'−f) | 4 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） | 項を分けて片方を部分積分し、残りと打ち消す（7） | $\int \left(- x^{2} + 2 x\right) e^{- x}\,dx=x^{2} e^{- x}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/quotient` 商の微分の逆向き | 4 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） |  | $\int \frac{x \cos{\left(x \right)} - \sin{\left(x \right)}}{x^{2}}\,dx=\frac{\sin{\left(x \right)}}{x}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/exp_cos_scaled` 係数つき e^{ax} cos bx | 4 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う（数値 +2） | 部分積分を2回して同じ積分を解く（13） | $\int e^{2 x} \cos{\left(3 x \right)}\,dx=\frac{\left(3 \sin{\left(3 x \right)} + 2 \cos{\left(3 x \right)}\right) e^{2 x}}{13}+C$ |
| 分母とその微分（f'/f） | `log_derivative/coefficient_adjust` 係数を合わせる | 5 | f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +2） |  | $\int \frac{x}{2 x^{2} + 6}\,dx=\frac{\log{\left(x^{2} + 3 \right)}}{4}+C$（途中式のまま $\frac{\log{\left(2 x^{2} + 6 \right)}}{4}$ を最後に整理） |
| 積・商の微分の逆向き | `product_rule_reverse/exp_rational_split` 分けてから eˣ(f+f') にする | 5 | 展開・項の分割をする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） | 1/(x+1)² を積分する側にして部分積分する（7） | $\int \frac{x e^{x}}{\left(x + 1\right)^{2}}\,dx=\frac{e^{x}}{x + 1}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/log_argument` sin(log x)（x=eᵗ と置く） | 7 | 置換して被積分関数全体を書き直す、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う（数値 +1） | 1を微分の形とみて部分積分を2回する（12） | $\int \sin{\left(\log{\left(x \right)} \right)}\,dx=\frac{x \left(\sin{\left(\log{\left(x \right)} \right)} - \cos{\left(\log{\left(x \right)} \right)}\right)}{2}+C$ |
| 展開・分割・割り算 | `expand_divide/root_expand` 根号を含む式を展開して分ける | 4 | 展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int \frac{\left(\sqrt{x} + 1\right)^{2}}{x}\,dx=4 \sqrt{x} + x + \log{\left(x \right)}+C$ |
| 展開・分割・割り算 | `expand_divide/exp_split` 指数関数の分数を分ける | 4 | 展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int \left(e^{2 x} + 1\right) e^{- x}\,dx=e^{x} - e^{- x}+C$ |
| 展開・分割・割り算 | `expand_divide/tan_square` tan²x を書き換える | 4 | sin²x+cos²x=1 で書き換える、基本公式を当てはめる |  | $\int \tan^{2}{\left(x \right)}\,dx=- x + \tan{\left(x \right)}+C$ |
| 展開・分割・割り算 | `expand_divide/polynomial_division` 割り算で帯分数式にする | 5 | 多項式の割り算をする、基本公式を当てはめる、一次式の合成を戻す（数値 +1） |  | $\int \frac{x^{2} + 1}{x + 1}\,dx=\frac{x^{2}}{2} - x + 2 \log{\left(\left|{x + 1}\right| \right)}+C$ |
| 絶対値を含む定積分 | `absolute_value/trig_split` 三角関数の符号で分ける | 5 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\pi} \left|{\cos{\left(x \right)}}\right|\,dx=2$ |
| 絶対値を含む定積分 | `absolute_value/exp_split` 指数関数と定数の大小で分ける | 6 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{2} \left|{e^{x} - e}\right|\,dx=\left(-1 + e\right)^{2}$ |
| 絶対値を含む定積分 | `absolute_value/polynomial_split` 二次式の符号で3区間に分ける | 7 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{3} \left|{x^{2} - 3 x + 2}\right|\,dx=\frac{11}{6}$ |
| 次数下げ・積和 | `trig_identity/power_reduction` 2乗の次数下げ | 5 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)}\,dx=\frac{x}{2} - \frac{\sin{\left(2 x \right)}}{4}+C$ |
| 次数下げ・積和 | `trig_identity/product_to_sum` 積を和に直す | 6 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \sin{\left(3 x \right)} \cos{\left(x \right)}\,dx=- \frac{\cos{\left(2 x \right)}}{4} - \frac{\cos{\left(4 x \right)}}{8}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/odd_power` sin³x | 7 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)}\,dx=\frac{\cos^{3}{\left(x \right)}}{3} - \cos{\left(x \right)}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/power_chain` べきの合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x \left(x^{2} + 1\right)^{3}\,dx=\frac{\left(x^{2} + 1\right)^{4}}{8}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/exp_chain` 指数の合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x e^{x^{2}}\,dx=\frac{e^{x^{2}}}{2}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/trig_chain` 三角関数の合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)} \cos{\left(x \right)}\,dx=\frac{\sin^{4}{\left(x \right)}}{4}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/log_chain` 対数の合成 | 5 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}^{2}}{x}\,dx=\frac{\log{\left(x \right)}^{3}}{3}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_quotient` 一次式のべきで割った式 | 7 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $\int \frac{x}{\left(x + 1\right)^{3}}\,dx=\frac{- 2 x - 1}{2 \left(x + 1\right)^{2}}+C$（途中式のまま $- \frac{1}{x + 1} + \frac{1}{2 \left(x + 1\right)^{2}}$ を最後に整理） |
| 1回の部分積分 | `parts_single/poly_exp` 一次式×指数関数 | 5 | 部分積分をする、基本公式を当てはめる |  | $\int x e^{x}\,dx=\left(x - 1\right) e^{x}+C$ |
| 1回の部分積分 | `parts_single/poly_trig` 一次式×三角関数 | 5 | 部分積分をする、基本公式を当てはめる |  | $\int x \cos{\left(x \right)}\,dx=x \sin{\left(x \right)} + \cos{\left(x \right)}+C$ |
| 1回の部分積分 | `parts_single/log_one` 1を微分の形とみる（log x） | 5 | 部分積分をする、基本公式を当てはめる |  | $\int \log{\left(x \right)}\,dx=x \log{\left(x \right)} - x+C$ |
| 1回の部分積分 | `parts_single/poly_log` 多項式×対数 | 6 | 部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int x \log{\left(x \right)}\,dx=\frac{x^{2} \log{\left(x \right)}}{2} - \frac{x^{2}}{4}+C$ |
| 1回の部分積分 | `parts_single/log_over_square` log x/x²（f'=1/x²） | 6 | 部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}}{x^{2}}\,dx=\frac{- \log{\left(x \right)} - 1}{x}+C$ |
| 1回の部分積分 | `parts_single/x_over_cos_squared` x/cos²x（f'=1/cos²x） | 7 | 部分積分をする、f'/f の公式（log|f|）を使う（数値 +1） |  | $\int \frac{x}{\cos^{2}{\left(x \right)}}\,dx=x \tan{\left(x \right)} + \log{\left(\cos{\left(x \right)} \right)}+C$（途中式のまま $x \tan{\left(x \right)} + \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/cancel_exception` 約分で一次式の逆数に退化 | 5 | 因数分解して約分する、一次式の合成を戻す、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる |  | $\int \frac{x - 1}{x^{2} - 1}\,dx=\log{\left(\left|{x + 1}\right| \right)}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/square_sum` ((eˣ+e^{−x})/2)² | 4 | 展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \left(\frac{e^{x}}{2} + \frac{e^{- x}}{2}\right)^{2}\,dx=\frac{x}{2} + \frac{e^{2 x}}{8} - \frac{e^{- 2 x}}{8}+C$ |
| 偶関数・奇関数 | `parity/odd_transcendental` 奇関数で計算せずに0 | 4 | 偶関数・奇関数を見分ける（数値 +1） |  | $\int_{- \pi}^{\pi} x^{2} \sin{\left(x \right)}\,dx=0$ |
| 偶関数・奇関数 | `parity/even_double` 超越関数を含む偶関数部分 | 5 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(x \cos{\left(x \right)} + \cos{\left(x \right)}\right)\,dx=2$ |
| 偶関数・奇関数 | `parity/mixed_parity` 奇関数部分を消し偶関数部分を2倍 | 6 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \left(x^{5} - 3 x^{3} + x^{2}\right)\,dx=\frac{16}{3}$ |

## Lv3（スコア 8〜12）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/squared` e^{ax}cos²x（次数下げの後に同型出現） | 8 | 次数下げ・積和の公式を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、基本公式を当てはめる（数値 +2） |  | $\int e^{x} \cos^{2}{\left(x \right)}\,dx=\frac{\left(2 \sin{\left(2 x \right)} + \cos{\left(2 x \right)} + 5\right) e^{x}}{10}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/times_x` x e^{ax}sin bx・x e^{ax}cos bx | 10 | 部分積分をする、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、展開・項の分割をする（数値 +1） |  | $\int x e^{x} \sin{\left(x \right)}\,dx=\frac{\left(x \sin{\left(x \right)} - x \cos{\left(x \right)} + \cos{\left(x \right)}\right) e^{x}}{2}+C$ |
| 絶対値を含む定積分 | `absolute_value/root_double_angle` √(1±sin2x)（2乗の形に直して絶対値で分ける） | 9 | sin²x+cos²x=1 で書き換える、絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\pi} \sqrt{1 - \sin{\left(2 x \right)}}\,dx=2 \sqrt{2}$ |
| 次数下げ・積和 | `trig_identity/orthogonal_square` (sin x+2sin 2x+3sin 3x)²（異なる角の積は0になる） | 8 | 展開・項の分割をする、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、端点を代入して値を整理する |  | $\int_{0}^{2 \pi} \left(\sin{\left(x \right)} + 2 \sin{\left(2 x \right)} + 3 \sin{\left(3 x \right)}\right)^{2}\,dx=14 \pi$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/mixed_odd` sinᵐx cosⁿx（一方が奇数） | 8 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、展開・項の分割をする、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)} \cos^{3}{\left(x \right)}\,dx=- \frac{\sin^{5}{\left(x \right)}}{5} + \frac{\sin^{3}{\left(x \right)}}{3}+C$ |
| 次数下げ・積和 | `trig_identity/fourth_power` 4乗の次数下げ（2回） | 9 | 次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる |  | $\int \cos^{4}{\left(x \right)}\,dx=\frac{3 x}{8} + \frac{\sin{\left(2 x \right)}}{4} + \frac{\sin{\left(4 x \right)}}{32}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/even_reciprocal` 1/(sinᵐx cosⁿx)（m, n は偶数、t=tan x） | 9 | sin²x+cos²x=1 で書き換える、t=tan x と置く（sin²x・cos²x の式）、展開・項の分割をする、基本公式を当てはめる |  | $\int \frac{1}{\sin^{4}{\left(x \right)}}\,dx=- \frac{1}{\tan{\left(x \right)}} - \frac{1}{3 \tan^{3}{\left(x \right)}}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_sin` 1/sin x | 11 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\sin{\left(x \right)}}\,dx=\frac{\log{\left(\frac{1 - \cos{\left(x \right)}}{\cos{\left(x \right)} + 1} \right)}}{2}+C$（途中式のまま $\frac{\log{\left(\left|{\cos{\left(x \right)} - 1}\right| \right)}}{2} - \frac{\log{\left(\left|{\cos{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_cos` 1/cos x | 11 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\cos{\left(x \right)}}\,dx=\frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{2}+C$（途中式のまま $- \frac{\log{\left(\left|{\sin{\left(x \right)} - 1}\right| \right)}}{2} + \frac{\log{\left(\left|{\sin{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 奇数乗・逆数の三角関数 | `trig_odd_power/conjugate` 1/(1+sin x)（共役を掛ける） | 11 | 分母の共役を掛ける、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\sin{\left(x \right)} + 1}\,dx=\tan{\left(x \right)} - \frac{1}{\cos{\left(x \right)}}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/conjugate_sum` sin²x/(1+sin x+cos x)（1を引いた式を掛ける） | 11 | 分母の共役を掛ける、sin²x+cos²x=1 で書き換える、展開・項の分割をする、f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sin^{2}{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\frac{\log{\left(\sin{\left(x \right)} + 1 \right)}}{2} - \frac{\sin{\left(x \right)}}{2} - \frac{\cos{\left(x \right)}}{2}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/tan_x_even` sin²x・cos²x の分母（t=tan x） | 12 | t=tan x と置く（sin²x・cos²x の式）、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\frac{\pi}{6}} \frac{1}{3 \sin^{2}{\left(x \right)} + \cos^{2}{\left(x \right)}}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_product` 一次式のべきとxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \left(2 x + 1\right)^{5}\,dx=\frac{\left(2 x + 1\right)^{7}}{28} - \frac{\left(2 x + 1\right)^{6}}{24}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_root` 一次式の根号とxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \sqrt{x + 1}\,dx=\frac{2 \left(x + 1\right)^{\frac{5}{2}}}{5} - \frac{2 \left(x + 1\right)^{\frac{3}{2}}}{3}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/exp_rational` t=eˣ で有理関数にする | 8 | 置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{e^{x} + 1}\,dx=x - \log{\left(e^{x} + 1 \right)}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/reciprocal_sum` (x²−1)/(x⁴+x²+1)（t=x+1/x と部分分数） | 11 | 展開・項の分割をする、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x^{2} - 1}{x^{4} + x^{2} + 1}\,dx=\frac{\log{\left(\frac{x^{2} - x + 1}{x^{2} + x + 1} \right)}}{2}+C$ |
| 部分積分の反復 | `parts_repeated/quadratic_exp` 二次式×指数関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} e^{x}\,dx=\left(x^{2} - 2 x + 2\right) e^{x}+C$ |
| 部分積分の反復 | `parts_repeated/quadratic_trig` 二次式×三角関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} \sin{\left(x \right)}\,dx=- x^{2} \cos{\left(x \right)} + 2 x \sin{\left(x \right)} + 2 \cos{\left(x \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_linear` x log(x+1)（割り算を伴う） | 8 | 部分積分をする、多項式の割り算をする、基本公式を当てはめる（数値 +1） |  | $\int x \log{\left(x + 1 \right)}\,dx=- \frac{x^{2}}{4} + \frac{x}{2} + \frac{\left(x^{2} - 1\right) \log{\left(x + 1 \right)}}{2}+C$ |
| 部分積分の反復 | `parts_repeated/log_square` (log x)² | 9 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる（数値 +1） |  | $\int \log{\left(x \right)}^{2}\,dx=x \log{\left(x \right)}^{2} - 2 x \log{\left(x \right)} + 2 x+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_linear_square` log x/(x+a)²（部分積分の後に部分分数） | 10 | 部分積分をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}}{\left(x + 1\right)^{2}}\,dx=\frac{x \log{\left(x \right)}}{x + 1} - \log{\left(x + 1 \right)}+C$（途中式のまま $\log{\left(x \right)} - \log{\left(x + 1 \right)} - \frac{\log{\left(x \right)}}{x + 1}$ を最後に整理） |
| 置換と部分積分の併用 | `parts_with_substitution/odd_power_exp` x³ e^{x²} | 10 | 置換して被積分関数全体を書き直す、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int x^{3} e^{x^{2}}\,dx=\frac{\left(x^{2} - 1\right) e^{x^{2}}}{2}+C$ |
| 部分積分の反復 | `parts_repeated/cubic_exp` 三次式×指数関数 | 11 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{3} e^{- x}\,dx=\left(- x^{3} - 3 x^{2} - 6 x - 6\right) e^{- x}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/exp_root` e^{√x} | 11 | 根号全体を置き換えて有理化する、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int e^{\sqrt{x}}\,dx=\left(2 \sqrt{x} - 2\right) e^{\sqrt{x}}+C$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/two_factors` 2つの一次因数 | 8 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +2） |  | $\int \frac{1}{\left(x - 1\right) \left(x + 2\right)}\,dx=\frac{\log{\left(\left|{\frac{x - 1}{x + 2}}\right| \right)}}{3}+C$（途中式のまま $\frac{\log{\left(\left|{x - 1}\right| \right)}}{3} - \frac{\log{\left(\left|{x + 2}\right| \right)}}{3}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/linear_numerator` 分子が一次式 | 9 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x + 5}{x^{2} + x - 2}\,dx=\log{\left(\frac{\left(x - 1\right)^{2}}{\left|{x + 2}\right|} \right)}+C$（途中式のまま $2 \log{\left(\left|{x - 1}\right| \right)} - \log{\left(\left|{x + 2}\right| \right)}$ を最後に整理） |
| 部分分数（重複因数） | `partial_fraction_repeated/high_power` 1/(xⁿ(x²−1))・1/(xⁿ(x²+1))（分子を書き換えて次数を下げる） | 9 | 重複因数を含む部分分数に分解する、f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{1}{x^{3} \left(x^{2} - 1\right)}\,dx=\frac{\log{\left(\left|{\frac{x^{2} - 1}{x^{2}}}\right| \right)}}{2} + \frac{1}{2 x^{2}}+C$（途中式のまま $- \log{\left(\left|{x}\right| \right)} + \frac{\log{\left(\left|{x^{2} - 1}\right| \right)}}{2} + \frac{1}{2 x^{2}}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/three_factors` 3つの一次因数 | 10 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +4） |  | $\int \frac{1}{x \left(x - 1\right) \left(x + 1\right)}\,dx=\frac{\log{\left(\left|{\frac{x^{2} - 1}{x^{2}}}\right| \right)}}{2}+C$（途中式のまま $- \log{\left(\left|{x}\right| \right)} + \frac{\log{\left(\left|{x - 1}\right| \right)}}{2} + \frac{\log{\left(\left|{x + 1}\right| \right)}}{2}$ を最後に整理） |
| 平方完成とtan置換 | `complete_square_tangent/monic_definite` x²の係数が1 | 10 | 平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{-1}^{0} \frac{1}{x^{2} + 2 x + 2}\,dx=\frac{\pi}{4}$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/division_then_fraction` 割り算のあと部分分数 | 11 | 多項式の割り算をする、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x^{3}}{x^{2} - 3 x + 2}\,dx=\frac{x^{2}}{2} + 3 x + \log{\left(\frac{\left(x - 2\right)^{8}}{\left|{x - 1}\right|} \right)}+C$（途中式のまま $\frac{x^{2}}{2} + 3 x + 8 \log{\left(\left|{x - 2}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)}$ を最後に整理） |
| 平方完成とtan置換 | `complete_square_tangent/nonmonic_definite` x²の係数が1でない | 11 | 平方完成する、一次式の合成を戻す、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{- \frac{1}{2}}^{0} \frac{1}{4 x^{2} + 4 x + 2}\,dx=\frac{\pi}{8}$ |
| 平方完成とtan置換 | `complete_square_tangent/numerator_split` 分子を f' と定数に分ける | 12 | 平方完成する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{-1}^{0} \frac{x + 2}{x^{2} + 2 x + 2}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| x=a sinθ（円の一部） | `sine_substitution/reciprocal_root` 1/√(a²−x²) | 8 | x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{1}{2}} \frac{1}{\sqrt{1 - x^{2}}}\,dx=\frac{\pi}{6}$ |
| x=a tanθ | `tangent_substitution/basic` 1/(1+x²) | 8 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{x^{2} + 1}\,dx=\frac{\pi}{4}$ |
| x=a sinθ（円の一部） | `sine_substitution/quarter_circle` √(a²−x²)（四分円） | 9 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{2} \sqrt{4 - x^{2}}\,dx=\pi$ |
| x=a tanθ | `tangent_substitution/scaled` 1/(x²+a²) | 9 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +2） |  | $\int_{0}^{\sqrt{3}} \frac{1}{x^{2} + 3}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| 根号を含む式の置換 | `root_substitution/root_ratio` t=√x で有理化 | 9 | 根号全体を置き換えて有理化する、多項式の割り算をする、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sqrt{x}}{\sqrt{x} + 1}\,dx=- 2 \sqrt{x} + x + 2 \log{\left(\sqrt{x} + 1 \right)}+C$ |
| x=a sinθ（円の一部） | `sine_substitution/complete_square_root` 平方完成して x−p=a sinθ | 10 | 平方完成する、x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{1}^{3} \frac{1}{\sqrt{- x^{2} + 4 x}}\,dx=\frac{\pi}{3}$ |
| x=a tanθ | `tangent_substitution/power_three_halves` 1/(1+x²)^{3/2}（x に戻す） | 10 | x=a tanθ と置く、基本公式を当てはめる、sin²x+cos²x=1 で書き換える（数値 +1） |  | $\int \frac{1}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{x}{\sqrt{x^{2} + 1}}+C$ |
| 根号を含む式の置換 | `root_substitution/ratio_power` 1/((1+x)ⁿ√(1−x²))（分数の根号にまとめる） | 10 | 根号全体を置き換えて有理化する、因数分解して約分する、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\sqrt{1 - x^{2}} \left(x + 1\right)^{3}}\,dx=\frac{\sqrt{1 - x^{2}} \left(- 2 x^{2} - 6 x - 7\right)}{15 \left(x + 1\right)^{3}}+C$ |
| x=a sinθ（円の一部） | `sine_substitution/partial_range` √(a²−x²)（扇形と三角形） | 11 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \sqrt{4 - x^{2}}\,dx=\frac{\sqrt{3}}{2} + \frac{\pi}{3}$ |
| x=a sinθ（円の一部） | `sine_substitution/root_quotient` √((x−a)/(b−x))（x=a+(b−a)sin²θ） | 11 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{5}{4}}^{\frac{3}{2}} \sqrt{\frac{x - 1}{2 - x}}\,dx=- \frac{1}{2} + \frac{\pi}{12} + \frac{\sqrt{3}}{4}$（ヒント：根号の中が 0 になる x と分母が 0 になる x を結ぶように、x=a+(b−a)sin²θ と置く） |
| x=a tanθ | `tangent_substitution/squared_denominator` 1/(1+x²)² | 11 | x=a tanθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{1}{4} + \frac{\pi}{8}$ |
| 根号を含む式の置換 | `root_substitution/linear_root_fraction` t=√(x+1) で部分分数へ | 11 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \sqrt{x + 1}}\,dx=\log{\left(\left|{\frac{\sqrt{x + 1} - 1}{\sqrt{x + 1} + 1}}\right| \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/exp_root_log` 1/√(eˣ+1)（t=√(eˣ+1) の後に部分分数） | 11 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\sqrt{e^{x} + 1}}\,dx=\log{\left(\frac{\sqrt{e^{x} + 1} - 1}{\sqrt{e^{x} + 1} + 1} \right)}+C$ |
| 逆関数の定積分 | `inverse_function_integral/inverse_pair` f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く） | 8 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う、端点を代入して値を整理する |  | $\int_0^1 e^{x^2}\,dx+\int_1^e \sqrt{\log x}\,dx$、値は $e$ |
| 逆関数の定積分 | `inverse_function_integral/polynomial_inverse` 三次関数の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、基本公式を当てはめる（数値 +1） |  | $f(x)=x^3+x$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{2} f^{-1}(x)\,dx$、値は $\frac{5}{4}$ |
| 逆関数の定積分 | `inverse_function_integral/sine_inverse` sin の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、端点を代入して値を整理する（数値 +1） |  | $f(x)=\sin x\ \left(-\frac{\pi}{2}\le x\le\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{\frac{1}{2}} f^{-1}(x)\,dx$、値は $-1 + \frac{\pi}{12} + \frac{\sqrt{3}}{2}$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/log_root_parts` log(x+√(x²+1))（f'=1） | 9 | 部分積分をする、f(g(x))g'(x) の形を見つける（数値 +2） |  | $\int \log{\left(x + \sqrt{x^{2} + 1} \right)}\,dx=x \log{\left(x + \sqrt{x^{2} + 1} \right)} - \sqrt{x^{2} + 1}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/reciprocal_sum_definite` 2/(eˣ+e^{−x})（t=eˣ のあと tan置換） | 12 | 置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\log{\left(\sqrt{3} \right)}} \frac{2}{e^{x} + e^{- x}}\,dx=\frac{\pi}{6}$ |
| 周期性 | `periodicity/shifted_period` 1周期ずれた区間 | 8 | 周期性で積分区間を移す、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{\pi}{3}}^{\frac{7 \pi}{3}} \sin^{2}{\left(x \right)}\,dx=\pi$ |
| 周期性 | `periodicity/many_periods` 複数周期の絶対値 | 8 | 周期性で積分区間を移す、絶対値の中の符号で区間を分ける、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{5 \pi} \left|{\sin{\left(x \right)}}\right|\,dx=10$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_exp` 1/(1+eˣ) の対称区間 | 8 | f(x)+f(−x) が一定になる組を作る、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \frac{1}{e^{x} + 1}\,dx=2$ |
| 逆数による置換 | `reciprocal_substitution/log_vanish` log x/(1+x²) が0になる | 9 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える |  | $\int_{\frac{1}{2}}^{2} \frac{\log{\left(x \right)}}{x^{2} + 1}\,dx=0$ |
| 区間の反転（King property） | `interval_reversal/x_times_trig_power` x sin³x（部分積分でも解ける） | 10 | 次数下げ・積和の公式を使う、部分積分をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） | x=π−t で x を外す（20） | $\int_{0}^{\pi} x \sin^{3}{\left(x \right)}\,dx=\frac{2 \pi}{3}$ |
| 区間の反転（King property） | `interval_reversal/complementary_trig` sinⁿ/(sinⁿ+cosⁿ) | 11 | x=a+b−t と置いて元の積分と比べる、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin^{3}{\left(x \right)} + \cos^{3}{\left(x \right)}}\,dx=\frac{\pi}{4}$ |
| 積分の漸化式 | `integral_reduction/beta_integer` (x−α)ᵐ(β−x)ⁿ（ベータ積分） | 9 | 展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +6） | x−1=2t と置き、部分積分で次数を移す（13） | $\int_{1}^{3} \left(3 - x\right)^{3} \left(x - 1\right)^{2}\,dx=\frac{16}{15}$ |

## Lv4（スコア 13〜18）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | `product_rule_reverse/hidden_quotient` x²/(x cos x−sin x)²（隠れた微分を見つけて部分積分） | 13 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う、部分積分をする、因数分解して約分する、sin²x+cos²x=1 で書き換える、基本公式を当てはめる（数値 +1） |  | $\int \frac{x^{2}}{\left(x \cos{\left(x \right)} - \sin{\left(x \right)}\right)^{2}}\,dx=\frac{x \sin{\left(x \right)} + \cos{\left(x \right)}}{x \cos{\left(x \right)} - \sin{\left(x \right)}}+C$（途中式のまま $\frac{x}{\left(x \cos{\left(x \right)} - \sin{\left(x \right)}\right) \sin{\left(x \right)}} - \frac{\cos{\left(x \right)}}{\sin{\left(x \right)}}$ を最後に整理） |
| 半角置換 t=tan(x/2) | `half_angle/log_value` 1/(1+sin x+cos x)（一次式の逆数になる） | 13 | t=tan(x/2) と置く、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\log{\left(\left|{\tan{\left(\frac{x}{2} \right)} + 1}\right| \right)}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/double_angle_tangent` tan x/(a−cos 2x)（2倍角の後に置換と部分分数） | 14 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う（数値 +1） |  | $\int \frac{\tan{\left(x \right)}}{3 - \cos{\left(2 x \right)}}\,dx=\frac{\log{\left(\frac{4 - 2 \cos^{2}{\left(x \right)}}{\cos^{2}{\left(x \right)}} \right)}}{8}+C$ |
| 半角置換 t=tan(x/2) | `half_angle/perfect_square` 分母が完全平方になる | 14 | t=tan(x/2) と置く、因数分解して約分する、一次式の合成を戻す（数値 +1） |  | $\int \frac{1}{4 \sin{\left(x \right)} + 3 \cos{\left(x \right)} + 5}\,dx=- \frac{1}{\tan{\left(\frac{x}{2} \right)} + 2}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_cube` 1/cos³x（t=sin x と重複因数の部分分数） | 15 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\cos^{3}{\left(x \right)}}\,dx=\frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{4} + \frac{\sin{\left(x \right)}}{2 \cos^{2}{\left(x \right)}}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_shifted` 1/(cos x(2+sin x))（部分分数3項） | 15 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +2） |  | $\int \frac{1}{\left(\sin{\left(x \right)} + 2\right) \cos{\left(x \right)}}\,dx=\frac{\log{\left(\frac{\left(\sin{\left(x \right)} + 1\right)^{3}}{\left(1 - \sin{\left(x \right)}\right) \left(\sin{\left(x \right)} + 2\right)^{2}} \right)}}{6}+C$ |
| 半角置換 t=tan(x/2) | `half_angle/shifted` 1/(5sin x+3)・1/(5cos x+3)（部分分数に続く） | 17 | t=tan(x/2) と置く、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{5 \sin{\left(x \right)} + 3}\,dx=\frac{\log{\left(\left|{\frac{3 \tan{\left(\frac{x}{2} \right)} + 1}{\tan{\left(\frac{x}{2} \right)} + 3}}\right| \right)}}{4}+C$ |
| 半角置換 t=tan(x/2) | `half_angle/two_factors` 1/(3sin x+4cos x)（部分分数に続く） | 18 | t=tan(x/2) と置く、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +2） |  | $\int \frac{1}{3 \sin{\left(x \right)} + 4 \cos{\left(x \right)}}\,dx=\frac{\log{\left(\left|{\frac{2 \tan{\left(\frac{x}{2} \right)} + 1}{\tan{\left(\frac{x}{2} \right)} - 2}}\right| \right)}}{5}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/double_angle` 1/(sin 2x+cos x)（2倍角の後に置換と部分分数） | 19 | 加法定理で被積分関数を変形する、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{1}{\sin{\left(2 x \right)} + \cos{\left(x \right)}}\,dx=- \frac{\log{\left(\frac{\left(1 - \sin{\left(x \right)}\right) \left(\sin{\left(x \right)} + 1\right)^{3}}{\left(2 \sin{\left(x \right)} + 1\right)^{4}} \right)}}{6}+C$ |
| 半角置換 t=tan(x/2) | `half_angle/with_tangent` tan置換に続く | 19 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\cos{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$ |
| 半角置換 t=tan(x/2) | `half_angle/reciprocal_product` 1/(sin x(1+sin x+cos x))（割り算と部分分数に続く） | 19 | t=tan(x/2) と置く、多項式の割り算をする、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\left(\sin{\left(x \right)} + \cos{\left(x \right)} + 1\right) \sin{\left(x \right)}}\,dx=\frac{\log{\left(\frac{\left|{\tan{\left(\frac{x}{2} \right)}}\right|}{\left(\tan{\left(\frac{x}{2} \right)} + 1\right)^{2}} \right)}}{2} + \frac{\tan{\left(\frac{x}{2} \right)}}{2}+C$ |
| 半角置換 t=tan(x/2) | `half_angle/sine_tangent` 1/(2+sin x)（平方完成とtan置換に続く） | 21 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\sin{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$ |
| 置換して全体を書き直す | `substitution_rewrite/reciprocal_difference` (x²+1)/(x⁴+1)（t=x−1/x） | 13 | 展開・項の分割をする、置換して被積分関数全体を書き直す、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{1}^{\frac{\sqrt{2}}{2} + \frac{\sqrt{6}}{2}} \frac{x^{2} + 1}{x^{4} + 1}\,dx=\frac{\sqrt{2} \pi}{8}$（ヒント：t=x−1/x とおく） |
| 置換して全体を書き直す | `substitution_rewrite/square_repeated` 1/(x(x²+a)²)（t=x² と重複因数の部分分数） | 13 | 置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \left(x^{2} + 1\right)^{2}}\,dx=\frac{\log{\left(\frac{x^{2}}{x^{2} + 1} \right)}}{2} + \frac{1}{2 x^{2} + 2}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/exp_repeated` 1/(eˣ+a)²（t=eˣ と重複因数の部分分数） | 13 | 置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\left(e^{x} + 1\right)^{2}}\,dx=x - \log{\left(e^{x} + 1 \right)} + \frac{1}{e^{x} + 1}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/hidden_exp_quotient` e^{sin²x} を含む分数（置換2回の後に商の微分の逆向き） | 13 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、置換して被積分関数全体を書き直す、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{\left(\cos^{2}{\left(x \right)} + 1\right) e^{\sin^{2}{\left(x \right)}} \cos{\left(x \right)}}{\sin^{5}{\left(x \right)}}\,dx=- \frac{e^{\sin^{2}{\left(x \right)}}}{2 \sin^{4}{\left(x \right)}}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/palindromic_root` (1+x²)/((1−x²)√(x⁴+ax²+1))（t=x−1/x の後に根号の置換） | 17 | 多項式の割り算をする、置換して被積分関数全体を書き直す、根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x^{2} + 1}{\left(1 - x^{2}\right) \sqrt{x^{4} + 1}}\,dx=\frac{\sqrt{2} \log{\left(\left|{\frac{\sqrt{2} x + \sqrt{x^{4} + 1}}{x^{2} - 1}}\right| \right)}}{2}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_linear_cube` log x/(x+a)³（部分積分の後に重複因数の部分分数） | 13 | 部分積分をする、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}}{\left(x + 1\right)^{3}}\,dx=\frac{\log{\left(\frac{x}{x + 1} \right)}}{2} + \frac{1}{2 x + 2} - \frac{\log{\left(x \right)}}{2 \left(x + 1\right)^{2}}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic_definite` log(1+x²)（tan置換に続く） | 14 | 部分積分をする、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \log{\left(x^{2} + 1 \right)}\,dx=-2 + \log{\left(2 \right)} + \frac{\pi}{2}$ |
| 置換と部分積分の併用 | `parts_with_substitution/exp_quotient_square` x eˣ/(eˣ+a)²（部分積分の後に置換と部分分数） | 14 | 部分積分をする、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x e^{x}}{\left(e^{x} + 1\right)^{2}}\,dx=\frac{x e^{x}}{e^{x} + 1} - \log{\left(e^{x} + 1 \right)}+C$（途中式のまま $x - \frac{x}{e^{x} + 1} - \log{\left(e^{x} + 1 \right)}$ を最後に整理） |
| 置換と部分積分の併用 | `parts_with_substitution/root_parts_twice` √x sin√x（置換の後に部分積分2回） | 14 | 根号全体を置き換えて有理化する、部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる（数値 +1） |  | $\int \sqrt{x} \sin{\left(\sqrt{x} \right)}\,dx=4 \sqrt{x} \sin{\left(\sqrt{x} \right)} + 2 \left(2 - x\right) \cos{\left(\sqrt{x} \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_exp` e^{−x}log(eˣ+a)（部分積分の後に置換と部分分数） | 14 | 部分積分をする、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int e^{- x} \log{\left(e^{x} + 1 \right)}\,dx=x - \left(1 + e^{- x}\right) \log{\left(e^{x} + 1 \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_quadratic_square` x log x/(x²+a)²（部分積分の後に x²+a を含む部分分数） | 17 | f(g(x))g'(x) の形を見つける、部分積分をする、既約二次因数を含む部分分数に分解する、f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +1） |  | $\int \frac{x \log{\left(x \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{x^{2} \log{\left(x \right)}}{2 x^{2} + 2} - \frac{\log{\left(x^{2} + 1 \right)}}{4}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_sine_over_cos_squared` log(1+sin x)/cos²x（部分積分の後に共役を掛ける） | 17 | 部分積分をする、多項式の割り算をする、分母の共役を掛ける、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(\sin{\left(x \right)} + 1 \right)}}{\cos^{2}{\left(x \right)}}\,dx=- x + \log{\left(\sin{\left(x \right)} + 1 \right)} \tan{\left(x \right)} + \tan{\left(x \right)} - \frac{1}{\cos{\left(x \right)}}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/trig_log_trig` cos x log|cos x|・sin x log|sin x|（部分積分の後に部分分数） | 17 | 部分積分をする、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \log{\left(\left|{\cos{\left(x \right)}}\right| \right)} \cos{\left(x \right)}\,dx=\frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{2} + \log{\left(\left|{\cos{\left(x \right)}}\right| \right)} \sin{\left(x \right)} - \sin{\left(x \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic_composed` cos x log(1+sin²x)（置換・部分積分・tan置換） | 18 | f(g(x))g'(x) の形を見つける、置換に合わせて積分区間を変える、部分積分をする、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \log{\left(\sin^{2}{\left(x \right)} + 1 \right)} \cos{\left(x \right)}\,dx=-2 + \log{\left(2 \right)} + \frac{\pi}{2}$ |
| 部分分数（重複因数） | `partial_fraction_repeated/squared_linear` 一次因数の2乗 | 13 | 異なる一次因数の部分分数に分解する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \left(x - 1\right)^{2}}\,dx=\log{\left(\left|{\frac{x}{x - 1}}\right| \right)} - \frac{1}{x - 1}+C$（途中式のまま $\log{\left(\left|{x}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)} - \frac{1}{x - 1}$ を最後に整理） |
| 部分分数（既約二次因数） | `rational_quadratic_factor/even_power` 1/(x²(x²+a²))（x² の部分分数とtan置換） | 15 | 既約二次因数を含む部分分数に分解する、基本公式を当てはめる、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{\sqrt{3}} \frac{1}{x^{2} \left(x^{2} + 1\right)}\,dx=- \frac{\sqrt{3}}{3} - \frac{\pi}{12} + 1$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/double_quadratic_log` 1/((x+1)²(x²+1))（部分分数と対数） | 16 | 重複因数を含む部分分数に分解する、既約二次因数を含む部分分数に分解する、一次式の合成を戻す、f'/f の公式（log|f|）を使う（数値 +1） |  | $\int \frac{1}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(\frac{\left(x + 1\right)^{2}}{x^{2} + 1} \right)}}{4} - \frac{1}{2 x + 2}+C$（途中式のまま $- \frac{\log{\left(x^{2} + 1 \right)}}{4} + \frac{\log{\left(\left|{x + 1}\right| \right)}}{2} - \frac{1}{2 x + 2}$ を最後に整理） |
| 部分分数（既約二次因数） | `rational_quadratic_factor/linear_quadratic` 一次因数と x²+1 | 19 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{2}{\left(x + 1\right) \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/divide_then_double` x⁴/((x+1)²(x²+1))（割り算の後に部分分数と対数） | 19 | 多項式の割り算をする、重複因数を含む部分分数に分解する、既約二次因数を含む部分分数に分解する、一次式の合成を戻す、f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +1） |  | $\int \frac{x^{4}}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=x - \frac{\log{\left(\left(x + 1\right)^{6} \left(x^{2} + 1\right) \right)}}{4} - \frac{1}{2 x + 2}+C$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/double_quadratic` x/((x+1)²(x²+1))（部分分数とtan置換） | 21 | 重複因数を含む部分分数に分解する、既約二次因数を含む部分分数に分解する、一次式の合成を戻す、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{x}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=- \frac{1}{4} + \frac{\pi}{8}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/cubic_sum` x³+1 の因数分解 | 22 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{1}{x^{3} + 1}\,dx=\frac{\log{\left(2 \right)}}{3} + \frac{\sqrt{3} \pi}{9}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/quartic` x⁴+1 を2つの二次式に分ける | 25 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +4） |  | $\int_{0}^{1} \frac{1}{x^{4} + 1}\,dx=\frac{\sqrt{2} \left(2 \log{\left(1 + \sqrt{2} \right)} + \pi\right)}{8}$ |
| x=a sinθ（円の一部） | `sine_substitution/x_squared_root` x²√(a²−x²) | 13 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う（数値 +1） |  | $\int_{0}^{1} x^{2} \sqrt{1 - x^{2}}\,dx=\frac{\pi}{16}$ |
| x=a tanθ | `tangent_substitution/square_times_root` 1/(x²√(x²+a²))（x に戻す） | 13 | x=a tanθ と置く、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x^{2} \sqrt{x^{2} + 1}}\,dx=- \frac{\sqrt{x^{2} + 1}}{x}+C$ |
| 根号を含む式の置換 | `root_substitution/euler` 1/√(x²+1) | 13 | t=x+√(x²+A) と置く、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる（数値 +1） |  | $\int \frac{1}{\sqrt{x^{2} + 1}}\,dx=\log{\left(x + \sqrt{x^{2} + 1} \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/exp_root_split` √(eˣ+1)（t=√(eˣ+1) の後に割り算と部分分数） | 13 | 根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \sqrt{e^{x} + 1}\,dx=2 \sqrt{e^{x} + 1} + \log{\left(\frac{\sqrt{e^{x} + 1} - 1}{\sqrt{e^{x} + 1} + 1} \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/root_over_x` √(x²+a²)/x（t=√(x²+a²) の後に割り算と部分分数） | 13 | 根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sqrt{x^{2} + 1}}{x}\,dx=\sqrt{x^{2} + 1} + \frac{\log{\left(\frac{\sqrt{x^{2} + 1} - 1}{\sqrt{x^{2} + 1} + 1} \right)}}{2}+C$ |
| 根号を含む式の置換 | `root_substitution/nested_root` √(√x+1)/x（二重の根号） | 13 | 根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sqrt{\sqrt{x} + 1}}{x}\,dx=4 \sqrt{\sqrt{x} + 1} + 2 \log{\left(\frac{\sqrt{\sqrt{x} + 1} - 1}{\sqrt{\sqrt{x} + 1} + 1} \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/exp_root_inverse` √(1−e^{−kx})（根号全体を t と置いた後に割り算と部分分数） | 13 | 根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \sqrt{1 - e^{- 2 x}}\,dx=x - \sqrt{1 - e^{- 2 x}} + \log{\left(\sqrt{1 - e^{- 2 x}} + 1 \right)}+C$（途中式のまま $- \sqrt{1 - e^{- 2 x}} + \frac{\log{\left(\frac{\sqrt{1 - e^{- 2 x}} + 1}{1 - \sqrt{1 - e^{- 2 x}}} \right)}}{2}$ を最後に整理） |
| 根号を含む式の置換 | `root_substitution/euler_power` √(x²+a)·(x+√(x²+a))^{1/n}（t=x+√(x²+a) でべきの和にする） | 13 | t=x+√(x²+A) と置く、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $\int \sqrt[3]{x + \sqrt{x^{2} + 1}} \sqrt{x^{2} + 1}\,dx=\frac{3 \left(x + \sqrt{x^{2} + 1}\right)^{\frac{7}{3}}}{28} + \frac{3 \sqrt[3]{x + \sqrt{x^{2} + 1}}}{2} - \frac{3}{20 \left(x + \sqrt{x^{2} + 1}\right)^{\frac{5}{3}}}+C$ |
| 根号を含む式の置換 | `root_substitution/exp_root_definite` √(eˣ−1)（t=√(eˣ−1)） | 14 | 根号全体を置き換えて有理化する、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\log{\left(2 \right)}} \sqrt{e^{x} - 1}\,dx=2 - \frac{\pi}{2}$ |
| 根号を含む式の置換 | `root_substitution/x_root_difference` 1/(x√(x²−a²))（t=√(x²−a²) の後にtan置換） | 14 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{2 \sqrt{3}}{3}}^{\sqrt{2}} \frac{1}{x \sqrt{x^{2} - 1}}\,dx=\frac{\pi}{12}$ |
| 根号を含む式の置換 | `root_substitution/root_of_quotient` √(x/(x+a))（分数の根号を置き換える） | 14 | 根号全体を置き換えて有理化する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sqrt{x}}{\sqrt{x + 1}}\,dx=\sqrt{x} \sqrt{x + 1} - \log{\left(\sqrt{x} + \sqrt{x + 1} \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/root_to_tangent` √x/(x+1)（t=√x の後にtan置換） | 15 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{\sqrt{x}}{x + 1}\,dx=2 - \frac{\pi}{2}$ |
| 根号を含む式の置換 | `root_substitution/root_square` √(x²+1)（x=(eᵗ−e^{−t})/2） | 16 | x=(eᵗ−e^{−t})/2 と置く、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる（数値 +1） | 部分積分で同じ積分を出し、t=x+√(x²+1) と置く（19） | $\int \sqrt{x^{2} + 1}\,dx=\frac{x \sqrt{x^{2} + 1}}{2} + \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{2}+C$ |
| 根号を含む式の置換 | `root_substitution/root_over_square` √(x²+a)/x²（部分積分の後に t=x+√(x²+a)） | 16 | 部分積分をする、t=x+√(x²+A) と置く、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sqrt{x^{2} + 1}}{x^{2}}\,dx=\log{\left(x + \sqrt{x^{2} + 1} \right)} - \frac{\sqrt{x^{2} + 1}}{x}+C$ |
| 根号を含む式の置換 | `root_substitution/square_root_product` x²√(x²+1)（x=(eᵗ−e^{−t})/2） | 19 | x=(eᵗ−e^{−t})/2 と置く、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う（数値 +2） |  | $\int x^{2} \sqrt{x^{2} + 1}\,dx=\frac{x \sqrt{x^{2} + 1} \left(2 x^{2} + 1\right)}{8} - \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{8}+C$ |
| 逆関数の定積分 | `inverse_function_integral/tangent_inverse` tan の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、f'/f の公式（log|f|）を使う、端点を代入して値を整理する（数値 +1） |  | $f(x)=\tan x\ \left(-\frac{\pi}{2}< x<\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{1} f^{-1}(x)\,dx$、値は $- \frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 逆関数の定積分 | `inverse_function_integral/exp_product_inverse` xeˣ の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、部分積分を繰り返す（追加1回ごと）（数値 +1） |  | $f(x)=xe^x\ (x\ge 0)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{e} f^{-1}(x)\,dx$、値は $-1 + e$ |
| 逆関数の定積分 | `inverse_function_integral/exponential_inverse` (eˣ−e^{−x})/2 の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $f(x)=\frac{e^x-e^{-x}}{2}$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{\frac{3}{4}} f^{-1}(x)\,dx$、値は $- \frac{1}{4} + \frac{3 \log{\left(2 \right)}}{4}$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/palindromic_root` (e^{2x}−1)/√(e^{4x}+ae^{3x}+be^{2x}+aeˣ+1)（t=eˣ+e^{−x} の後に平方完成） | 18 | 置換して被積分関数全体を書き直す、平方完成する、t=x+√(x²+A) と置く、基本公式を当てはめる（数値 +1） |  | $\int \frac{e^{2 x} - 1}{\sqrt{e^{4 x} + 4 e^{3 x} + 10 e^{2 x} + 4 e^{x} + 1}}\,dx=- x + \log{\left(\sqrt{e^{4 x} + 4 e^{3 x} + 10 e^{2 x} + 4 e^{x} + 1} + e^{2 x} + 2 e^{x} + 1 \right)}+C$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_trig` sin²x・cos²x と 1/(1+eˣ)（次数下げに続く） | 16 | f(x)+f(−x) が一定になる組を作る、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \frac{\cos^{2}{\left(x \right)}}{e^{x} + 1}\,dx=\frac{\pi}{4}$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_tangent` 1/((1+eˣ)(x²+a²))（tan置換に続く） | 18 | f(x)+f(−x) が一定になる組を作る、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{-1}^{1} \frac{1}{\left(x^{2} + 1\right) \left(e^{x} + 1\right)}\,dx=\frac{\pi}{4}$ |
| 逆数による置換 | `reciprocal_substitution/difference_cos` cos(x−ab/x)（逆数の置換で導関数を作る） | 18 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{1}^{2} \cos{\left(x - \frac{2}{x} \right)}\,dx=\sin{\left(1 \right)}$（ヒント：上端と下端の積を k として x=k/t と置き、できる式と足す） |
| 区間の反転（King property） | `interval_reversal/king_log` log(1+tan x) | 19 | x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{4}} \log{\left(\tan{\left(x \right)} + 1 \right)}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 区間の反転（King property） | `interval_reversal/x_over_sine` x/(1+sin x)（反転と半角の公式） | 19 | x=a+b−t と置いて元の積分と比べる、次数下げ・積和の公式を使う、一次式の合成を戻す、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x}{\sin{\left(x \right)} + 1}\,dx=\pi$ |
| 区間の反転（King property） | `interval_reversal/complementary_cubic` sin³x/(sin x+cos x)（反転して約分） | 20 | x=a+b−t と置いて元の積分と比べる、因数分解して約分する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=- \frac{1}{4} + \frac{\pi}{4}$ |
| 逆数による置換 | `reciprocal_substitution/rational_pair` x³ を含む分母の組 | 22 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{\frac{\sqrt{3}}{3}}^{\sqrt{3}} \frac{1}{\left(x^{2} + 1\right) \left(x^{3} + 1\right)}\,dx=\frac{\pi}{12}$ |
| 区間の反転（King property） | `interval_reversal/x_weighted_log` x sin x/(a²−cos²x)（反転・置換・部分分数） | 23 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{4 - \cos^{2}{\left(x \right)}}\,dx=\frac{\pi \log{\left(3 \right)}}{4}$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_root` sin^{2n}x√(1+cos x)/(1+eˣ)（半角の公式と置換に続く） | 23 | f(x)+f(−x) が一定になる組を作る、偶関数・奇関数を見分ける、次数下げ・積和の公式を使う、置換して被積分関数全体を書き直す、展開・項の分割をする、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{- \pi}^{\pi} \frac{\sqrt{\cos{\left(x \right)} + 1} \sin^{2}{\left(x \right)}}{e^{x} + 1}\,dx=\frac{16 \sqrt{2}}{15}$（ヒント：x=−t と置いてできる式と足し、1+cos x を半角の公式で書き換える） |
| 区間の反転（King property） | `interval_reversal/king_log_rational` log(1+x)/(1+x²)（tan置換のあと反転） | 24 | x=a tanθ と置く、置換に合わせて積分区間を変える、x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{\log{\left(x + 1 \right)}}{x^{2} + 1}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 区間の反転（King property） | `interval_reversal/half_sine_root` sin(x/2)√(sin x)（反転して和を作り u=sin(x/2)−cos(x/2)） | 24 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、x=a sinθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \sin{\left(\frac{x}{2} \right)} \sqrt{\sin{\left(x \right)}}\,dx=\frac{\pi}{2}$（ヒント：x=π−t と置いてできる式と足し、u=sin(x/2)−cos(x/2) と置く） |
| 逆数による置換 | `reciprocal_substitution/difference_square` 1/((x−ab/x)²+d²)（逆数の置換の後に tan 置換） | 24 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、置換して被積分関数全体を書き直す、x=a tanθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{1}^{2} \frac{1}{\left(x - \frac{2}{x}\right)^{2} + 1}\,dx=\frac{\pi}{4}$（ヒント：上端と下端の積を k として x=k/t と置き、できる式と足す） |
| 区間の反転（King property） | `interval_reversal/x_weighted` x sin x/(1+cos²x) | 25 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{2}}{4}$ |
| 区間の反転（King property） | `interval_reversal/cubic_weight` (3π−2x)x²·f(sin x)（反転して3次式を定数にする） | 25 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、x=a tanθ と置く、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x^{2} \left(- 2 x + 3 \pi\right) \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{4}}{4}$（ヒント：x=π−t と置いてできる式と足し、x の多項式の部分だけを計算する） |
| 積分の漸化式 | `integral_reduction/tan_power` tanⁿx（Tₙ+Tₙ₋₂） | 13 | 積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、sin²x+cos²x=1 で書き換える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{4}} \tan^{6}{\left(x \right)}\,dx=\frac{13}{15} - \frac{\pi}{4}$ |
| 積分の漸化式 | `integral_reduction/wallis_even` sinⁿx（偶数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \sin^{6}{\left(x \right)}\,dx=\frac{5 \pi}{32}$ |
| 積分の漸化式 | `integral_reduction/wallis_odd` cosⁿx（奇数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \cos^{7}{\left(x \right)}\,dx=\frac{16}{35}$ |
| 積分の漸化式 | `integral_reduction/poly_exp_n` xⁿeˣ（Iₙ=e−nIₙ₋₁） | 15 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{1} x^{4} e^{x}\,dx=-24 + 9 e$ |
| 積分の漸化式 | `integral_reduction/one_plus_trig` (1+sin x)ⁿ・(1+cos x)ⁿ（半角の公式の後に漸化式） | 17 | 次数下げ・積和の公式を使う、部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(\sin{\left(x \right)} + 1\right)^{3}\,dx=\frac{5 \pi}{2}$（ヒント：1+cos x=2cos²(x/2) を使う。sin x は cos(π/2−x) と書く） |

## Lv5（スコア 19〜32）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/square_after_substitution` √x e^{√x}sin√x・(log x)²sin(log x)（置換の後に同型出現と部分積分2回） | 19 | 置換して被積分関数全体を書き直す、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、部分積分をする、部分積分を繰り返す（追加1回ごと）、展開・項の分割をする（数値 +1） |  | $\int \sqrt{x} e^{\sqrt{x}} \sin{\left(\sqrt{x} \right)}\,dx=\left(\left(x - 1\right) \sin{\left(\sqrt{x} \right)} - \left(- 2 \sqrt{x} + x + 1\right) \cos{\left(\sqrt{x} \right)}\right) e^{\sqrt{x}}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/square_over_cube` sin²x/cos³x（部分積分の後に置換と部分分数） | 20 | f(g(x))g'(x) の形を見つける、部分積分をする、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{\sin^{2}{\left(x \right)}}{\cos^{3}{\left(x \right)}}\,dx=- \frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{4} + \frac{\sin{\left(x \right)}}{2 \cos^{2}{\left(x \right)}}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/x_sine_over_cos_squared` x sin x/cos²x（部分積分の後に 1/cos x の積分） | 19 | f(g(x))g'(x) の形を見つける、部分積分をする、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する（数値 +1） |  | $\int \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)}}\,dx=\frac{x}{\cos{\left(x \right)}} + \frac{\log{\left(\frac{1 - \sin{\left(x \right)}}{\sin{\left(x \right)} + 1} \right)}}{2}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_exp_over_square` e^{−2x}log(eˣ+a)（部分積分の後に置換と重複因数の部分分数） | 19 | 一次式の合成を戻す、部分積分をする、置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +1） |  | $\int 2 e^{- 2 x} \log{\left(e^{x} + 1 \right)}\,dx=- x + \log{\left(e^{x} + 1 \right)} - e^{- x} - e^{- 2 x} \log{\left(e^{x} + 1 \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic_over_fourth` log(x²+a²)/x⁴（部分積分・分数式の分解・tan置換） | 19 | 部分積分をする、既約二次因数を含む部分分数に分解する、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{\sqrt{3}} \frac{3 \log{\left(x^{2} + 1 \right)}}{x^{4}}\,dx=- \frac{2 \sqrt{3}}{3} - \frac{\pi}{6} + \left(1 - \frac{2 \sqrt{3}}{9}\right) \log{\left(2 \right)} + 2$ |
| 置換と部分積分の併用 | `parts_with_substitution/x_exp_over_root` x eˣ/√(eˣ+1)（部分積分の後に根号の置換と部分分数） | 20 | f(g(x))g'(x) の形を見つける、部分積分をする、根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x e^{x}}{\sqrt{e^{x} + 1}}\,dx=2 \left(x - 2\right) \sqrt{e^{x} + 1} - 2 \log{\left(\frac{\sqrt{e^{x} + 1} - 1}{\sqrt{e^{x} + 1} + 1} \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_root` x log x/√(x²+a²)（部分積分の後に根号の置換と部分分数） | 20 | f(g(x))g'(x) の形を見つける、部分積分をする、根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x \log{\left(x \right)}}{\sqrt{x^{2} + 1}}\,dx=\sqrt{x^{2} + 1} \log{\left(x \right)} - \sqrt{x^{2} + 1} - \frac{\log{\left(\frac{\sqrt{x^{2} + 1} - 1}{\sqrt{x^{2} + 1} + 1} \right)}}{2}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/x_exp_over_cube` x eˣ/(eˣ+a)³（部分積分の後に置換と重複因数の部分分数） | 20 | f(g(x))g'(x) の形を見つける、部分積分をする、置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{2 x e^{x}}{\left(e^{x} + 1\right)^{3}}\,dx=x - \frac{x}{\left(e^{x} + 1\right)^{2}} - \log{\left(e^{x} + 1 \right)} + \frac{1}{e^{x} + 1}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_two_roots` log(√x+√(x+a))（部分積分の後に分数の根号の置換と部分分数） | 20 | 部分積分をする、分母の共役を掛ける、根号全体を置き換えて有理化する、重複因数を含む部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int 2 \log{\left(\sqrt{x} + \sqrt{x + 1} \right)}\,dx=- \sqrt{x} \sqrt{x + 1} + \left(2 x + 1\right) \log{\left(\sqrt{x} + \sqrt{x + 1} \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_root_over_square` log(√(x+1)+1)/x²（根号の置換・部分積分・重複因数の部分分数） | 21 | 根号全体を置き換えて有理化する、f(g(x))g'(x) の形を見つける、部分積分をする、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(\sqrt{x + 1} + 1 \right)}}{x^{2}}\,dx=\frac{\log{\left(\frac{\sqrt{x + 1} - 1}{\sqrt{x + 1} + 1} \right)}}{4} + \frac{1}{2 \sqrt{x + 1} + 2} - \frac{\log{\left(\sqrt{x + 1} + 1 \right)}}{x}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/x_exp_times_root` x eˣ√(eˣ+a)（部分積分の後に根号の置換・割り算・部分分数） | 21 | f(g(x))g'(x) の形を見つける、部分積分をする、根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +2） |  | $\int 3 x \sqrt{e^{x} + 1} e^{x}\,dx=2 x \left(e^{x} + 1\right)^{\frac{3}{2}} - \frac{4 \left(e^{x} + 1\right)^{\frac{3}{2}}}{3} - 4 \sqrt{e^{x} + 1} - 2 \log{\left(\frac{\sqrt{e^{x} + 1} - 1}{\sqrt{e^{x} + 1} + 1} \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/cube_log_over_root` x³log x/(x²+a²)^{3/2}（置換・部分積分・もう一度置換して部分分数） | 22 | 根号全体を置き換えて有理化する、部分積分をする、根号全体を置き換えて有理化する、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{x^{3} \log{\left(x \right)}}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=- \sqrt{x^{2} + 1} - \log{\left(\frac{\sqrt{x^{2} + 1} - 1}{\sqrt{x^{2} + 1} + 1} \right)} + \frac{\left(x^{2} + 2\right) \log{\left(x \right)}}{\sqrt{x^{2} + 1}}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/x_sine_over_cos_fourth` x sin x/cos⁴x（部分積分の後に 1/cos³x の積分） | 22 | f(g(x))g'(x) の形を見つける、部分積分をする、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{3 x \sin{\left(x \right)}}{\cos^{4}{\left(x \right)}}\,dx=\frac{x}{\cos^{3}{\left(x \right)}} - \frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{4} - \frac{\sin{\left(x \right)}}{2 \cos^{2}{\left(x \right)}}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_square_root` log x/(x²√(x²+a))（x=1/t・部分積分2回・t=x+√(x²+a)） | 23 | 置換して被積分関数全体を書き直す、部分積分をする、部分積分を繰り返す（追加1回ごと）、t=x+√(x²+A) と置く、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}}{x^{2} \sqrt{x^{2} + 1}}\,dx=\log{\left(x + \sqrt{x^{2} + 1} \right)} - \frac{\sqrt{x^{2} + 1} \left(\log{\left(x \right)} + 1\right)}{x}+C$ |
| 根号を含む式の置換 | `root_substitution/root_conjugate` 1/(1+√(x²+1))（共役・部分積分・t=x+√(x²+1)） | 19 | 分母の共役を掛ける、部分積分をする、t=x+√(x²+A) と置く、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{\sqrt{x^{2} + 1} + 1}\,dx=- \frac{x}{\sqrt{x^{2} + 1} + 1} + \log{\left(x + \sqrt{x^{2} + 1} \right)}+C$ |
| 根号を含む式の置換 | `root_substitution/quadratic_over_root` (x²+bx+c)/√(x²+a)（割り算・t=x+√(x²+a)・同型出現） | 23 | 多項式の割り算をする、t=x+√(x²+A) と置く、部分積分をする、もとの積分が再び現れる等式を解く、f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{x^{2} - x + 1}{\sqrt{x^{2} + 1}}\,dx=\frac{\left(x - 2\right) \sqrt{x^{2} + 1}}{2} + \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{2}+C$ |
| 根号を含む式の置換 | `root_substitution/composed_root` eˣ√(e^{2x}+a)・cos x√(sin²x+a)（置換・同型出現・もう一度置換） | 24 | 置換して被積分関数全体を書き直す、部分積分をする、もとの積分が再び現れる等式を解く、t=x+√(x²+A) と置く、基本公式を当てはめる（数値 +1） |  | $\int \sqrt{e^{2 x} + 1} e^{x}\,dx=\frac{\sqrt{e^{2 x} + 1} e^{x}}{2} + \frac{\log{\left(\sqrt{e^{2 x} + 1} + e^{x} \right)}}{2}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/log_root_over_fourth` log(x+√(x²+a²))/x⁴（部分積分の後に根号の置換と重複因数の部分分数） | 21 | f(g(x))g'(x) の形を見つける、部分積分をする、根号全体を置き換えて有理化する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{6 \log{\left(x + \sqrt{x^{2} + 1} \right)}}{x^{4}}\,dx=- \frac{\log{\left(\frac{\sqrt{x^{2} + 1} - 1}{\sqrt{x^{2} + 1} + 1} \right)}}{2} - \frac{\sqrt{x^{2} + 1}}{x^{2}} - \frac{2 \log{\left(x + \sqrt{x^{2} + 1} \right)}}{x^{3}}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/x_log_root_squared` x(log(x+√(x²+a)))²（指数関数に直して部分積分2回） | 21 | t=x+√(x²+A) と置く、展開・項の分割をする、部分積分をする、部分積分を繰り返す（追加1回ごと）、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う（数値 +1） |  | $\int x \log{\left(x + \sqrt{x^{2} + 1} \right)}^{2}\,dx=\frac{x^{2}}{4} - \frac{x \sqrt{x^{2} + 1} \log{\left(x + \sqrt{x^{2} + 1} \right)}}{2} + \frac{\left(2 x^{2} + 1\right) \log{\left(x + \sqrt{x^{2} + 1} \right)}^{2}}{4}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/x_log_root` x log(x+√(x²+1))（部分積分2回と t=x+√(x²+1)） | 22 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、もとの積分が再び現れる等式を解く、t=x+√(x²+A) と置く（数値 +1） |  | $\int x \log{\left(x + \sqrt{x^{2} + 1} \right)}\,dx=- \frac{x \sqrt{x^{2} + 1}}{4} + \frac{\left(2 x^{2} + 1\right) \log{\left(x + \sqrt{x^{2} + 1} \right)}}{4}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/cube_log_root` x³log(x+√(x²+a))（部分積分3回と t=x+√(x²+a)） | 25 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、もとの積分が再び現れる等式を解く、部分積分を繰り返す（追加1回ごと）、t=x+√(x²+A) と置く（数値 +1） |  | $\int x^{3} \log{\left(x + \sqrt{x^{2} + 1} \right)}\,dx=- \frac{x \sqrt{x^{2} + 1} \left(2 x^{2} - 3\right)}{32} + \frac{\left(8 x^{4} - 3\right) \log{\left(x + \sqrt{x^{2} + 1} \right)}}{32}+C$ |
| 区間の反転（King property） | `interval_reversal/log_rational_square` x²log(x+1)/(x²+1)²（部分積分の後に区間の反転） | 25 | 部分積分をする、x=a+b−t と置いて元の積分と比べる、x=a tanθ と置く、展開・項の分割をする、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{x^{2} \log{\left(x + 1 \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=- \frac{3 \log{\left(2 \right)}}{8} + \frac{\pi \log{\left(2 \right)}}{16} + \frac{\pi}{16}$（ヒント：x/(x²+1)² を積分する側にして部分積分し、残った積分で x=(1−t)/(1+t) と置く） |
| 積分の漸化式 | `integral_reduction/power_root` xᵏ√(xᵐ⁻²−x²ᵐ⁻²)（x^{m/2}=sinθ の後に漸化式） | 20 | 因数分解して約分する、x=a sinθ と置く、sin²x+cos²x=1 で書き換える、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} x^{3} \sqrt{- x^{4} + x}\,dx=\frac{\pi}{24}$（ヒント：根号の中から x の累乗をくくり出し、根号に残る 1−xᵐ を sinθ で表す） |

## Lv6（固定問題で扱う分野）

| ID | 分野 | 教科書（予定） | 生成しない理由 |
| --- | --- | --- | --- |
| `beta_integral` | ベータ積分（整数指数） | 第10章 積分と数列／06 ベータ積分 | 二変数の漸化式と対称性を組み合わせる。実数指数は広義積分になるため扱わない |
| `parameter_differentiation` | 定数について微分して積分を求める | 第12章 近似と広義積分（発展） | 微分と積分の順序の交換を問題文で認めて使う。発想が登録した操作で表せない |

## 網羅の確認

よくある置換・部分積分・出題と、教科書（微積分の体系的解説）の第4〜12章の小節を、どの細分類が扱うかの対応です。生成しないものは Lv6 の固定問題か、扱わない範囲に対応させます。検査で、全ての項目に登録済みの対応先があることを確かめます。

### よくある置換

| 項目 | 細分類（Lv） |
| --- | --- |
| t=ax+b（一次式） | `substitution_rewrite/linear_product` 置換して全体を書き直す：一次式のべきとxの積（3）<br>`substitution_rewrite/linear_quotient` 置換して全体を書き直す：一次式のべきで割った式（2） |
| t=g(x)（f(g(x))g'(x) の形） | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（2）<br>`visible_composition/exp_chain` f(g(x))g'(x) の形：指数の合成（2）<br>`visible_composition/trig_chain` f(g(x))g'(x) の形：三角関数の合成（2）<br>`visible_composition/log_chain` f(g(x))g'(x) の形：対数の合成（2） |
| t=x² | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（3）<br>`substitution_rewrite/square_repeated` 置換して全体を書き直す：1/(x(x²+a)²)（t=x² と重複因数の部分分数）（4） |
| t=√(ax+b) | `substitution_rewrite/linear_root` 置換して全体を書き直す：一次式の根号とxの積（3）<br>`root_substitution/linear_root_fraction` 根号を含む式の置換：t=√(x+1) で部分分数へ（3）<br>`parts_with_substitution/log_root_over_square` 置換と部分積分の併用：log(√(x+1)+1)/x²（根号の置換・部分積分・重複因数の部分分数）（5） |
| t=√x | `root_substitution/root_ratio` 根号を含む式の置換：t=√x で有理化（3）<br>`parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（3） |
| t=eˣ | `substitution_rewrite/exp_rational` 置換して全体を書き直す：t=eˣ で有理関数にする（3）<br>`substitution_rewrite/exp_repeated` 置換して全体を書き直す：1/(eˣ+a)²（t=eˣ と重複因数の部分分数）（4） |
| t=√(eˣ−1) | `root_substitution/exp_root_definite` 根号を含む式の置換：√(eˣ−1)（t=√(eˣ−1)）（4） |
| x=eᵗ（log の中身） | `exp_trig_cyclic/log_argument` 指数×三角関数（同型出現）：sin(log x)（x=eᵗ と置く）（2） |
| t=sin x・t=cos x（奇数乗） | `trig_odd_power/odd_power` 奇数乗・逆数の三角関数：sin³x（2）<br>`trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（3）<br>`trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（3） |
| t=tan x（sin²x・cos²x の式） | `trig_odd_power/tan_x_even` 奇数乗・逆数の三角関数：sin²x・cos²x の分母（t=tan x）（3）<br>`trig_odd_power/even_reciprocal` 奇数乗・逆数の三角関数：1/(sinᵐx cosⁿx)（m, n は偶数、t=tan x）（3） |
| t=tan(x/2) | `half_angle/log_value` 半角置換 t=tan(x/2)：1/(1+sin x+cos x)（一次式の逆数になる）（4）<br>`half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（4）<br>`half_angle/two_factors` 半角置換 t=tan(x/2)：1/(3sin x+4cos x)（部分分数に続く）（4）<br>`half_angle/reciprocal_product` 半角置換 t=tan(x/2)：1/(sin x(1+sin x+cos x))（割り算と部分分数に続く）（4）<br>`half_angle/shifted` 半角置換 t=tan(x/2)：1/(5sin x+3)・1/(5cos x+3)（部分分数に続く）（4） |
| x=a sinθ | `sine_substitution/reciprocal_root` x=a sinθ（円の一部）：1/√(a²−x²)（3）<br>`sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3）<br>`sine_substitution/x_squared_root` x=a sinθ（円の一部）：x²√(a²−x²)（4）<br>`sine_substitution/complete_square_root` x=a sinθ（円の一部）：平方完成して x−p=a sinθ（3） |
| x=a tanθ | `tangent_substitution/basic` x=a tanθ：1/(1+x²)（3）<br>`tangent_substitution/squared_denominator` x=a tanθ：1/(1+x²)²（3）<br>`complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（3）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（4）<br>`tangent_substitution/square_times_root` x=a tanθ：1/(x²√(x²+a²))（x に戻す）（4） |
| x=−t（偶関数・奇関数） | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（2）<br>`interval_reversal/sum_to_one_exp` 区間の反転（King property）：1/(1+eˣ) の対称区間（3） |
| x=a+b−t（区間の反転） | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`interval_reversal/king_log` 区間の反転（King property）：log(1+tan x)（4）<br>`interval_reversal/x_weighted` 区間の反転（King property）：x sin x/(1+cos²x)（4）<br>`interval_reversal/cubic_weight` 区間の反転（King property）：(3π−2x)x²·f(sin x)（反転して3次式を定数にする）（4）<br>`interval_reversal/half_sine_root` 区間の反転（King property）：sin(x/2)√(sin x)（反転して和を作り u=sin(x/2)−cos(x/2)）（4）<br>`interval_reversal/log_rational_square` 区間の反転（King property）：x²log(x+1)/(x²+1)²（部分積分の後に区間の反転）（5） |
| x=1/t（逆数） | `reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3）<br>`reciprocal_substitution/rational_pair` 逆数による置換：x³ を含む分母の組（4）<br>`reciprocal_substitution/difference_cos` 逆数による置換：cos(x−ab/x)（逆数の置換で導関数を作る）（4）<br>`reciprocal_substitution/difference_square` 逆数による置換：1/((x−ab/x)²+d²)（逆数の置換の後に tan 置換）（4） |
| t=x−1/x | `substitution_rewrite/reciprocal_difference` 置換して全体を書き直す：(x²+1)/(x⁴+1)（t=x−1/x）（4）<br>`substitution_rewrite/palindromic_root` 置換して全体を書き直す：(1+x²)/((1−x²)√(x⁴+ax²+1))（t=x−1/x の後に根号の置換）（4） |
| t=x+√(x²+1) | `root_substitution/euler` 根号を含む式の置換：1/√(x²+1)（4）<br>`root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4）<br>`root_substitution/root_over_square` 根号を含む式の置換：√(x²+a)/x²（部分積分の後に t=x+√(x²+a)）（4）<br>`root_substitution/root_conjugate` 根号を含む式の置換：1/(1+√(x²+1))（共役・部分積分・t=x+√(x²+1)）（5）<br>`root_substitution/euler_power` 根号を含む式の置換：√(x²+a)·(x+√(x²+a))^{1/n}（t=x+√(x²+a) でべきの和にする）（4）<br>`root_substitution/quadratic_over_root` 根号を含む式の置換：(x²+bx+c)/√(x²+a)（割り算・t=x+√(x²+a)・同型出現）（5） |
| x=(eᵗ−e^{−t})/2 | `root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4）<br>`root_substitution/square_root_product` 根号を含む式の置換：x²√(x²+1)（x=(eᵗ−e^{−t})/2）（4） |
| x=a cosθ（x=a sinθ と同じ扱い） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3） |
| t=√(x²+a²) | `root_substitution/root_over_x` 根号を含む式の置換：√(x²+a²)/x（t=√(x²+a²) の後に割り算と部分分数）（4） |
| t=√(x/(x+a))・二重の根号 | `root_substitution/root_of_quotient` 根号を含む式の置換：√(x/(x+a))（分数の根号を置き換える）（4）<br>`root_substitution/nested_root` 根号を含む式の置換：√(√x+1)/x（二重の根号）（4） |
| x=f(t)（逆関数） | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3）<br>`inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（4）<br>`inverse_function_integral/inverse_pair` 逆関数の定積分：f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く）（3） |
| x=a+(b−a)sin²θ | `sine_substitution/root_quotient` x=a sinθ（円の一部）：√((x−a)/(b−x))（x=a+(b−a)sin²θ）（3） |
| t=√((1−x)/(1+x)) | `root_substitution/ratio_power` 根号を含む式の置換：1/((1+x)ⁿ√(1−x²))（分数の根号にまとめる）（3） |
| t=eˣ+e^{−x}・t=eˣ−e^{−x} | `exponential_hyperbolic/palindromic_root` eˣ と e^{−x} の和・差：(e^{2x}−1)/√(e^{4x}+ae^{3x}+be^{2x}+aeˣ+1)（t=eˣ+e^{−x} の後に平方完成）（4） |

### 部分積分の f' の選び方

| 項目 | 細分類（Lv） |
| --- | --- |
| f'=1（相手が log x） | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（2）<br>`parts_repeated/log_square` 部分積分の反復：(log x)²（3） |
| f'=1（相手が log(1+x²)） | `parts_with_substitution/log_quadratic_definite` 置換と部分積分の併用：log(1+x²)（tan置換に続く）（4） |
| f'=eˣ（相手が多項式） | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（2）<br>`parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（3）<br>`parts_repeated/cubic_exp` 部分積分の反復：三次式×指数関数（3） |
| f'=sin x・cos x（相手が多項式） | `parts_single/poly_trig` 1回の部分積分：一次式×三角関数（2）<br>`parts_repeated/quadratic_trig` 部分積分の反復：二次式×三角関数（3） |
| f'=xⁿ（相手が log x） | `parts_single/poly_log` 1回の部分積分：多項式×対数（2）<br>`parts_with_substitution/log_linear` 置換と部分積分の併用：x log(x+1)（割り算を伴う）（3） |
| f'=1/x²（相手が log x） | `parts_single/log_over_square` 1回の部分積分：log x/x²（f'=1/x²）（2） |
| f'=1/cos²x（相手が x） | `parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（2） |
| f'=xe^{x²}（置換と併用） | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（3） |
| f'=eˣ と三角関数（同型出現、別解） | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1） |
| f'=sin x と sinⁿ⁻¹x（積分の漸化式） | `integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（4） |
| 積の微分の逆向き（部分積分を使わない公式） | `product_rule_reverse/exp_log` 積・商の微分の逆向き：eˣ(f+f')（対数）（1）<br>`product_rule_reverse/exp_rational_split` 積・商の微分の逆向き：分けてから eˣ(f+f') にする（2） |
| f'=1（相手が log(x+√(x²+1))） | `exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（3） |
| f'=1/(x+a)²・1/(x+a)³（相手が log x） | `parts_with_substitution/log_over_linear_square` 置換と部分積分の併用：log x/(x+a)²（部分積分の後に部分分数）（3）<br>`parts_with_substitution/log_over_linear_cube` 置換と部分積分の併用：log x/(x+a)³（部分積分の後に重複因数の部分分数）（4） |
| f'=x/(x²+a)²（相手が log x） | `parts_with_substitution/log_over_quadratic_square` 置換と部分積分の併用：x log x/(x²+a)²（部分積分の後に x²+a を含む部分分数）（4） |
| f'=sin x/cos²x（相手が x） | `parts_with_substitution/x_sine_over_cos_squared` 置換と部分積分の併用：x sin x/cos²x（部分積分の後に 1/cos x の積分）（5） |
| f'=1/cos²x（相手が log(1+sin x)） | `parts_with_substitution/log_sine_over_cos_squared` 置換と部分積分の併用：log(1+sin x)/cos²x（部分積分の後に共役を掛ける）（4） |
| f'=eˣ/√(eˣ+1)・e^{−x} | `parts_with_substitution/x_exp_over_root` 置換と部分積分の併用：x eˣ/√(eˣ+1)（部分積分の後に根号の置換と部分分数）（5）<br>`parts_with_substitution/log_over_exp` 置換と部分積分の併用：e^{−x}log(eˣ+a)（部分積分の後に置換と部分分数）（4） |
| f'=1/x²（相手が √(x²+a)） | `root_substitution/root_over_square` 根号を含む式の置換：√(x²+a)/x²（部分積分の後に t=x+√(x²+a)）（4） |
| f'=cos x・sin x（相手が log|cos x|・log|sin x|） | `parts_with_substitution/trig_log_trig` 置換と部分積分の併用：cos x log|cos x|・sin x log|sin x|（部分積分の後に部分分数）（4） |
| f'=e^{ax}sin bx（相手が x） | `exp_trig_cyclic/times_x` 指数×三角関数（同型出現）：x e^{ax}sin bx・x e^{ax}cos bx（3） |
| f'=(1/g)' の形を見つける | `product_rule_reverse/hidden_quotient` 積・商の微分の逆向き：x²/(x cos x−sin x)²（隠れた微分を見つけて部分積分）（4） |

### よくある出題

| 項目 | 細分類（Lv） |
| --- | --- |
| 絶対値を含む定積分 | `absolute_value/polynomial_split` 絶対値を含む定積分：二次式の符号で3区間に分ける（2） |
| 積分の漸化式 | `integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（4）<br>`integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（4）<br>`integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（4） |
| 対称性（偶奇・周期・反転・逆数） | `parity/mixed_parity` 偶関数・奇関数：奇関数部分を消し偶関数部分を2倍（2）<br>`periodicity/many_periods` 周期性：複数周期の絶対値（3）<br>`interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3） |
| 逆関数の定積分 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/inverse_pair` 逆関数の定積分：f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く）（3） |

### 教科書の小節との対応

| 項目 | 細分類（Lv） |
| --- | --- |
| 4-01 定積分の定義 | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 4-02 積分可能性 | `excluded:theory` 扱わない：積分可能性・原始関数の存在の証明（—） |
| 4-03 定積分の性質 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—）<br>`excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—） |
| 4-04 定積分と面積 | `absolute_value/polynomial_split` 絶対値を含む定積分：二次式の符号で3区間に分ける（2） |
| 4-05 微積分の基本定理 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—） |
| 4-06 原始関数と不定積分 | `power_basic/integer_power` べき関数の基本公式：整数次の多項式（1） |
| 4-07 積分の微分 | `excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—）<br>`excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 4-08 積分方程式 | `excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—） |
| 5-01 基本公式 | `power_basic/negative_fractional` べき関数の基本公式：負・分数の指数（1）<br>`elementary_basic/exp_base` 指数・三角関数の基本公式：底がeでない指数関数（1） |
| 5-02 一次式の積分 | `linear_inner/power_linear` 一次式の合成：一次式のべき（1） |
| 5-03 展開と割り算 | `expand_divide/polynomial_division` 展開・分割・割り算：割り算で帯分数式にする（2） |
| 5-04 部分分数 | `partial_fraction_linear/two_factors` 部分分数（異なる一次因数）：2つの一次因数（3）<br>`partial_fraction_repeated/squared_linear` 部分分数（重複因数）：一次因数の2乗（4）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（4） |
| 5-05 平方完成 | `complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（3） |
| 5-06 三角関数の積分 | `trig_identity/power_reduction` 次数下げ・積和：2乗の次数下げ（2）<br>`trig_identity/product_to_sum` 次数下げ・積和：積を和に直す（2） |
| 6-01 置換積分の公式 | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（2）<br>`substitution_rewrite/linear_product` 置換して全体を書き直す：一次式のべきとxの積（3） |
| 6-02 分母とその微分 | `log_derivative/polynomial` 分母とその微分（f'/f）：多項式の分母（1） |
| 6-03 積分区間の変換 | `substitution_rewrite/linear_quotient` 置換して全体を書き直す：一次式のべきで割った式（2） |
| 6-04 逆関数による置換 | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3） |
| 6-05 三角置換（図形と置換） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3）<br>`tangent_substitution/basic` x=a tanθ：1/(1+x²)（3） |
| 6-06 置換後の計算 | `trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（3） |
| 7-01 部分積分の公式 | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（2） |
| 7-02 因子の選び方 | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（2）<br>`parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（2） |
| 7-03 部分積分の反復 | `parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（3） |
| 7-04 循環する積分 | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1） |
| 7-05 置換との併用 | `parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（3） |
| 7-06 根号を含む積分 | `root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4） |
| 7-07 定積分の部分積分 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—） |
| 7-08 加速度と位置 | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 8-01 偶関数と奇関数 | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（2） |
| 8-02 区間の反転 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3） |
| 8-03 正弦と余弦 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`integral_reduction/wallis_odd` 積分の漸化式：cosⁿx（奇数次）（4） |
| 8-04 周期性 | `periodicity/shifted_period` 周期性：1周期ずれた区間（3） |
| 8-05 逆数による置換 | `reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3） |
| 8-06 和が一になる関数 | `interval_reversal/sum_to_one_exp` 区間の反転（King property）：1/(1+eˣ) の対称区間（3） |
| 8-07 対称性の使い方 | `interval_reversal/king_log` 区間の反転（King property）：log(1+tan x)（4）<br>`interval_reversal/x_weighted` 区間の反転（King property）：x sin x/(1+cos²x)（4） |
| 9-01 面積（積分変数の選択） | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-02 断面積と体積 | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-03 回転体（重なり・円筒分割） | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-04 曲線の長さ（媒介変数表示） | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-05 位置と道のり | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-06 平均値 | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-07 重心 | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 9-08 パップス＝ギュルダンの定理（回転面の面積） | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 10-01 区分求積法 | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 10-02 和と積分の比較 | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 10-03 積分の不等式 | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 10-04 積分と漸化式 | `integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（4）<br>`integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（4） |
| 10-05 ウォリスの公式 | `integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（4）<br>`excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 10-06 ベータ積分 | `integral_reduction/beta_integer` 積分の漸化式：(x−α)ᵐ(β−x)ⁿ（ベータ積分）（3）<br>`lv6:beta_integral` Lv6：ベータ積分（整数指数）（6） |
| 11-01 逆三角関数 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（4） |
| 11-02 三角関数の逆数 | `trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（3）<br>`trig_odd_power/reciprocal_cos` 奇数乗・逆数の三角関数：1/cos x（3） |
| 11-03 半角置換 | `half_angle/log_value` 半角置換 t=tan(x/2)：1/(1+sin x+cos x)（一次式の逆数になる）（4） |
| 11-04 円の媒介変数表示 | `half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（4）<br>`sine_substitution/partial_range` x=a sinθ（円の一部）：√(a²−x²)（扇形と三角形）（3） |
| 11-05 双曲線関数 | `exponential_hyperbolic/square_sum` eˣ と e^{−x} の和・差：((eˣ+e^{−x})/2)²（2）<br>`exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（3）<br>`inverse_function_integral/exponential_inverse` 逆関数の定積分：(eˣ−e^{−x})/2 の逆関数（4） |
| 11-06 根号を含む積分の別解 | `root_substitution/euler` 根号を含む式の置換：1/√(x²+1)（4）<br>`root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4） |
| 12-01 テイラーの公式 | `excluded:approximation` 扱わない：近似（台形公式・シンプソン公式・誤差・テイラーの公式）（—） |
| 12-02 台形公式とシンプソン公式 | `excluded:approximation` 扱わない：近似（台形公式・シンプソン公式・誤差・テイラーの公式）（—） |
| 12-03 ロピタルの定理（積分を含む極限） | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 12-04 広義積分 | `excluded:improper` 扱わない：広義積分（—） |
| 12-05 収束の判定 | `excluded:improper` 扱わない：広義積分（—） |
| 12-06 原始関数の存在と表示 | `excluded:theory` 扱わない：積分可能性・原始関数の存在の証明（—） |
| 3-08 微分方程式 | `excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—） |

## 扱わない範囲

| ID | 内容 | 理由 |
| --- | --- | --- |
| `inverse_trig_names` | 逆三角関数の名前・記号を使う問題 | 高校の範囲外の記号。値が求まる定積分は x=a tanθ・x=a sinθ で扱う |
| `reciprocal_trig_names` | sin・cos・tan の逆数に付けた別の名前・記号を使う問題 | 三角関数は sin・cos・tan だけを使い、逆数は分数で書く |
| `improper` | 広義積分 | 置換で広義積分にならないものは扱う |
| `theory` | 積分可能性・原始関数の存在の証明 | 計算問題として出題しない（教科書の本文で扱う） |
| `application` | 積分の応用（面積・体積・長さ・運動・平均値・重心） | 立式が中心で、式変形の練習にならない |
| `approximation` | 近似（台形公式・シンプソン公式・誤差・テイラーの公式） | 公式への代入や評価が中心で、式変形の練習にならない |
| `limit_and_inequality` | 区分求積法・積分を含む極限・積分の不等式 | 極限や評価が中心で、積分の式だけで完結しない |
| `equation` | 積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小 | 関数や定数を決める問題で、積分の式だけで完結しない |
| `guided` | 誘導つきの問題・一般の n について示す問題 | 誘導の代わりにヒントを使う。ウォリス積分・ベータ関数型は、次数を具体的な数にして出す |
| `plain_definite` | 原始関数に端点を代入するだけの定積分 | 不定積分で同じ技巧を練習できる |

## 操作の重み

| ID | 操作 | 重み | 組み合わせの加点 | 主解法で使う細分類 |
| --- | --- | ---: | ---: | ---: |
| `definite_eval` | 端点を代入して値を整理する | 1 |  | 46 |
| `exception_check` | 例外や符号（指数−1・約分・絶対値）を確かめる | 1 |  | 4 |
| `expand` | 展開・項の分割をする | 1 |  | 25 |
| `formula` | 基本公式を当てはめる | 1 |  | 129 |
| `interval_transform` | 置換に合わせて積分区間を変える | 1 |  | 41 |
| `linear_inner` | 一次式の合成を戻す | 1 |  | 37 |
| `complete_square` | 平方完成する | 2 |  | 8 |
| `divide` | 多項式の割り算をする | 2 |  | 21 |
| `exp_trig_formula` | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 2 |  | 6 |
| `factor_cancel` | 因数分解して約分する | 2 |  | 6 |
| `hyperbolic_identity` | (eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う | 2 |  | 3 |
| `log_derivative` | f'/f の公式（log|f|）を使う | 2 |  | 18 |
| `reduction_apply` | 積分の漸化式を具体的なnまで適用する | 2 |  | 6 |
| `reverse_product` | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 2 |  | 9 |
| `abs_split` | 絶対値の中の符号で区間を分ける | 3 |  | 5 |
| `addition_formula` | 加法定理で被積分関数を変形する | 3 |  | 4 |
| `by_parts_repeat` | 部分積分を繰り返す（追加1回ごと） | 3 |  | 11 |
| `composition` | f(g(x))g'(x) の形を見つける | 3 |  | 25 |
| `conjugate` | 分母の共役を掛ける | 3 |  | 5 |
| `parity` | 偶関数・奇関数を見分ける | 3 |  | 4 |
| `periodicity` | 周期性で積分区間を移す | 3 |  | 2 |
| `trig_pythagorean` | sin²x+cos²x=1 で書き換える | 3 |  | 23 |
| `trig_reduce` | 次数下げ・積和の公式を使う | 3 |  | 16 |
| `by_parts` | 部分積分をする | 4 |  | 59 |
| `by_parts_cyclic` | もとの積分が再び現れる等式を解く | 4 |  | 4 |
| `inverse_substitution` | x=f(t) と置いて逆関数を外す | 4 |  | 6 |
| `partial_fraction` | 異なる一次因数の部分分数に分解する | 4 |  | 36 |
| `substitution` | 置換して被積分関数全体を書き直す | 4 |  | 35 |
| `tan_x_substitution` | t=tan x と置く（sin²x・cos²x の式） | 4 |  | 2 |
| `root_substitution` | 根号全体を置き換えて有理化する | 5 |  | 22 |
| `sin_substitution` | x=a sinθ と置く | 5 |  | 8 |
| `tan_substitution` | x=a tanθ と置く | 5 |  | 31 |
| `partial_fraction_repeated` | 重複因数を含む部分分数に分解する | 6 |  | 16 |
| `quadratic_factor` | 既約二次因数を含む部分分数に分解する | 6 |  | 9 |
| `reduction_formula` | 積分の漸化式を導く | 6 |  | 6 |
| `sum_to_one` | f(x)+f(−x) が一定になる組を作る | 6 | 5 | 4 |
| `reciprocal_substitution` | x=1/t と置いて元の積分と比べる | 8 | 5 | 4 |
| `interval_reversal` | x=a+b−t と置いて元の積分と比べる | 9 | 5 | 10 |
| `euler_substitution` | t=x+√(x²+A) と置く | 10 |  | 11 |
| `half_angle` | t=tan(x/2) と置く | 10 |  | 7 |
| `hyperbolic_substitution` | x=(eᵗ−e^{−t})/2 と置く | 10 |  | 2 |

## Leanの検証区分

| 区分 | 内容 |
| --- | --- |
| P1 | 原始関数：答えの導関数が被積分関数に一致することを、定義域の上で証明する |
| P2 | 定積分の値：微積分の基本定理と連続性で証明し、値の簡約まで確かめる |
| P3 | 初等的な原始関数を使わない定積分：置換・区間の反転などの補題で値を証明する |
