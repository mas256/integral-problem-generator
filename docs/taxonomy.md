# 積分の問題：系統・細分類・難易度

<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->

規則版 `education-integral-3.2`。45系統・299細分類（Lv1〜5）と、Lv6の固定問題で扱う2分野。
点数は変形の見つけにくさだけを表し、計算の量や係数の大きさは入れない。点数は主解法の操作の重みの和（組み合わせの加点を含む）。重みと区切りは、入試の積分を級に分けた公開の問題集「積分ガチャ」の級に合わせて決めた。Lv1 は初級と中級の一部、Lv2 は中級の一部と上級の一部、Lv3 は上級の一部、Lv4 は上級の中でも特に技巧的なもの、Lv5 はそれらを上回る最難関。別解があるときは、点数の最も低い解法で決める。
決め方は [difficulty.md](difficulty.md) にあります。

- 範囲：技巧的な式変形を身につけるための、積分の計算問題に絞る。不定積分を中心にし、定積分は、定積分でしか使えない技巧（x=a sinθ・x=a tanθ、対称性、区間の反転、積分の漸化式など）だけを扱う。積分の式だけで問題が完結しないもの（立式、極限、方程式、近似、証明）は扱わない。ただし、逆関数の定積分は、問題文で f(x) と f⁻¹(x) を定めて扱う。
- 組み合わせ：combo_bonus を持つ操作は、重み3以上の別の操作と同じ解法で使うと、その分を加える。単独で使うより、ほかの技巧と組み合わせると大きく難しくなることを表す。
- Lv4の条件：Lv4とLv5は、鍵になる変形（key の操作）を1つ以上含むものに限る。含まないものはスコアが15以上でもLv3とする。
- Lv5の条件：Lv5は、スコアが20以上で、鍵になる変形に加えて、部分積分（漸化式と積の微分の逆向きを含む）と置換（隠れた導関数、x=1/t、区間の反転、半角置換を含む）の両方がある解法に限る。満たさないものは、条件を満たす段まで1つずつ下げる。
- 解法の選び方：最初に見せる解法は、気づきやすさで選ぶ。同じくらいなら短い方にする。点数の低い順に並べ、作った人の比較で気づきやすいと決めた解法（first）を先頭に置く。係数によって使える解法が違うときは、使える問題だけに付ける（only）。展開し切るだけの解法（brute）は、その問題で練習したい変形を使わないので、最後に置き、難易度の計算には入れない。
- 答え：答えが短くまとまる係数だけを出題する。
- 逆三角関数：逆三角関数の名前・記号は、問題文・途中式・答えのどこにも書かない。1/(a²+x²)・1/√(a²−x²) の形は、x=a tanθ・x=a sinθ と置いて値が求まる定積分にだけ使う。sin x・tan x の逆関数は、問題文で f(x) と定義域を示し、f⁻¹(x) と書く。
- 広義積分：広義積分は出題しない。被積分関数は閉区間の両端を含めて有限にする。置換すれば広義積分にならない問題は扱う。
- 誘導とヒント：問題文は「次の不定積分（定積分）を求めよ」と積分の式だけにし（定義域や、逆関数の定義は書く）、置き方などの誘導は書かない。t=tan(x/2)、t=x+√(x²+1)、t=x−1/x、x=(eᵗ−e^{−t})/2 のような思いつきにくい置換は、画面のヒントで段階的に示す。
- 三角関数：三角関数は sin・cos・tan だけを使う。逆数は 1/sin x・1/cos x・1/tan x と分数で書き、別の名前や記号を付けない。
- 書き方：双曲線関数は名前を使わず (eˣ+e^{−x})/2 のように指数関数で書く。

## 難易度の区間

| Lv | スコア | 目安 | 細分類数 |
| --- | --- | --- | ---: |
| 1 | 0〜6 | 基本の公式と、見てすぐわかる置換・部分積分 | 69 |
| 2 | 7〜10 | 定番の手法の組み合わせ、または小さな工夫が1つ | 77 |
| 3 | 11〜14 | 有名な技巧を1つ使う | 67 |
| 4 | 15〜19 | 見抜きにくい技巧を使う。または技巧を重ねる | 60 |
| 5 | 20〜99 | 見抜きにくい技巧に、部分積分と置換を重ねる | 26 |

## 系統の一覧

| 大分類 | 系統 | 細分類 | Lv | Lean | 教科書（予定） |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | `log_derivative` 分母とその微分（f'/f） | 4 | 1 | P1 | 第6章 置換積分／02 分母とその微分 |
| 積・商の微分の逆向き | `product_rule_reverse` 積・商の微分の逆向き | 9 | 1〜5 | P1 | 第7章 部分積分（積の微分の逆向き） |
| 積・商の微分の逆向き | `exp_trig_cyclic` 指数×三角関数（同型出現） | 4 | 1〜3 | P1 | 第7章 部分積分／04 循環する積分 |
| 積・商の微分の逆向き | `exp_product` eᵍ を含む積の微分の逆向き（g は x の式） | 10 | 2〜4 | P1 | 第7章 部分積分（積の微分の逆向き） |
| 基本：式変形 | `expand_divide` 展開・分割・割り算 | 6 | 1 | P1 | 第5章 積分の計算／03 展開と割り算 |
| 基本：式変形 | `absolute_value` 絶対値を含む定積分 | 1 | 2 | P2 | 第4章 積分／04 定積分と面積 |
| 三角関数 | `trig_identity` 次数下げ・積和 | 6 | 1〜2 | P1・P2 | 第5章 積分の計算／06 三角関数の積分 |
| 三角関数 | `trig_odd_power` 奇数乗・逆数の三角関数 | 11 | 1〜4 | P1・P2 | 第6章 置換積分／06 置換後の計算・第11章 置換と図形／02 三角関数の逆数 |
| 三角関数 | `half_angle` 半角置換 t=tan(x/2) | 4 | 2〜3 | P1・P2 | 第11章 置換と図形／03 半角置換 |
| 三角関数 | `trig_rewrite` 恒等式で形を変える | 10 | 1〜4 | P1 | 第5章 積分の計算／06 三角関数の積分 |
| 三角関数 | `one_variable_trig` 三角関数の式を1つの文字の式に戻す | 17 | 2〜4 | P1 | 第6章 置換積分／06 置換後の計算 |
| 置換積分 | `visible_composition` f(g(x))g'(x) の形 | 4 | 1 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 置換積分 | `substitution_rewrite` 置換して全体を書き直す | 7 | 1〜4 | P1・P2 | 第6章 置換積分／01 置換積分の公式・03 積分区間の変換・06 置換後の計算 |
| 置換積分 | `exp_form` eˣ の式 | 3 | 1〜2 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 置換積分 | `reciprocal_form` x+1/x・x−1/x の置換 | 6 | 3〜4 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 部分積分 | `parts_single` 1回の部分積分 | 6 | 1 | P1 | 第7章 部分積分／01 部分積分の公式・02 因子の選び方 |
| 部分積分 | `parts_repeated` 部分積分の反復 | 4 | 1 | P1 | 第7章 部分積分／03 部分積分の反復 |
| 部分積分 | `parts_with_substitution` 置換と部分積分の併用 | 10 | 2〜3 | P1・P2 | 第7章 部分積分／05 置換との併用 |
| 部分積分 | `cancel_by_parts` 部分積分で打ち消す | 1 | 4 | P1 | 第7章 部分積分／04 循環する積分 |
| 部分積分 | `parts_design` 積分する側を工夫する部分積分 | 8 | 2〜4 | P1 | 第7章 部分積分／01 部分積分の公式・02 因子の選び方 |
| 部分積分 | `parts_hidden` 隠れた形と部分積分 | 16 | 2〜5 | P1・P2・P3 | 第7章 部分積分／05 置換との併用 |
| 部分積分 | `substitution_parts` 置換と部分積分の組み合わせ | 15 | 2〜5 | P1 | 第7章 部分積分／05 置換との併用 |
| 有理関数 | `partial_fraction_linear` 部分分数（異なる一次因数） | 4 | 1〜2 | P1 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `partial_fraction_repeated` 部分分数（重複因数） | 2 | 2 | P1 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `rational_quadratic_factor` 部分分数（既約二次因数） | 4 | 2〜3 | P2 | 第5章 積分の計算／04 部分分数・05 平方完成 |
| 有理関数 | `complete_square_tangent` 平方完成とtan置換 | 2 | 1〜2 | P2 | 第5章 積分の計算／05 平方完成 |
| 根号・三角置換 | `sine_substitution` x=a sinθ（円の一部） | 6 | 1〜3 | P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `tangent_substitution` x=a tanθ | 3 | 1 | P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `root_substitution` 根号を含む式の置換 | 11 | 1〜4 | P1・P2 | 第6章 置換積分／04 逆関数による置換・第11章 置換と図形／06 根号を含む積分の別解 |
| 根号・三角置換 | `root_of_square` 根号の中を平方の形にする | 5 | 1〜4 | P1 | 第11章 置換と図形／06 根号を含む積分の別解 |
| 逆関数 | `inverse_function_integral` 逆関数の定積分 | 6 | 3 | P3 | 第6章 置換積分／04 逆関数による置換 |
| 双曲線関数（指数関数で表す） | `exponential_hyperbolic` eˣ と e^{−x} の和・差 | 2 | 2 | P1・P2 | 第11章 置換と図形／05 双曲線関数 |
| 定積分の対称性 | `parity` 偶関数・奇関数 | 3 | 1 | P2 | 第8章 定積分の対称性／01 偶関数と奇関数 |
| 定積分の対称性 | `periodicity` 周期性 | 2 | 2 | P2 | 第8章 定積分の対称性／04 周期性 |
| 定積分の対称性 | `interval_reversal` 区間の反転（King property） | 22 | 1〜5 | P2・P3 | 第8章 定積分の対称性／02 区間の反転・06 和が一になる関数・07 対称性の使い方 |
| 定積分の対称性 | `reciprocal_substitution` 逆数による置換 | 7 | 3〜5 | P3 | 第8章 定積分の対称性／05 逆数による置換 |
| 積分の漸化式 | `integral_reduction` 積分の漸化式 | 7 | 2〜4 | P2 | 第10章 積分と数列／04 積分と漸化式・05 ウォリスの公式 |
| 導関数を作る | `scale_fraction` 分母と分子を割って導関数を作る | 5 | 2〜4 | P1 | 第6章 置換積分／02 分母とその微分 |
| 導関数を作る | `scale_radical` 根号からくくり出して導関数を作る | 11 | 3〜4 | P1 | 第11章 置換と図形／06 根号を含む積分の別解 |
| 導関数を作る | `scale_trig_exp` cos²x や eˣ でそろえて導関数を作る | 6 | 1〜2 | P1 | 第6章 置換積分／02 分母とその微分 |
| 足して引く・組にする | `add_subtract` 足して引く・相方と組にする | 6 | 2 | P1・P2 | 第5章 積分の計算／03 展開と割り算 |
| 足して引く・組にする | `angle_difference` 角の差を作る | 3 | 3〜4 | P1 | 第5章 積分の計算／06 三角関数の積分 |
| 隠れた導関数 | `hidden_derivative` 隠れた関数とその導関数 | 11 | 3〜5 | P1・P2 | 第6章 置換積分／01 置換積分の公式 |
| 隠れた導関数 | `function_power` xˣ などの微分の逆向き | 1 | 2 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 隠れた導関数 | `hidden_rule_substitution` 商・積の微分が隠れた置換 | 8 | 3〜4 | P1 | 第6章 置換積分／02 分母とその微分 |

## Lv1（スコア 0〜6）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 分母とその微分（f'/f） | 01-01 `log_derivative/polynomial` 多項式の分母 | 2 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{2 x + 1}{x^{2} + x + 1}\,dx=\log{\left(x^{2} + x + 1 \right)}+C$（途中式のまま $\log{\left(\left|{x^{2} + x + 1}\right| \right)}$ を最後に整理） |
| 分母とその微分（f'/f） | 01-02 `log_derivative/tangent` tan x | 2 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \tan{\left(x \right)}\,dx=- \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}+C$ |
| 分母とその微分（f'/f） | 01-03 `log_derivative/exp_denominator` 指数関数の分母 | 2 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{e^{x}}{e^{x} + 1}\,dx=\log{\left(e^{x} + 1 \right)}+C$ |
| 分母とその微分（f'/f） | 01-04 `log_derivative/coefficient_adjust` 係数を合わせる | 2 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{x}{2 x^{2} + 6}\,dx=\frac{\log{\left(x^{2} + 3 \right)}}{4}+C$（途中式のまま $\frac{\log{\left(2 x^{2} + 6 \right)}}{4}$ を最後に整理） |
| 指数×三角関数（同型出現） | 03-01 `exp_trig_cyclic/exp_sin` eˣ sin x | 4 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 部分積分を2回して同じ積分を解く（10） | $\int e^{x} \sin{\left(x \right)}\,dx=\frac{\left(\sin{\left(x \right)} - \cos{\left(x \right)}\right) e^{x}}{2}+C$ |
| 指数×三角関数（同型出現） | 03-02 `exp_trig_cyclic/exp_cos_scaled` 係数つき e^{ax} cos bx | 4 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 部分積分を2回して同じ積分を解く（10） | $\int e^{2 x} \cos{\left(3 x \right)}\,dx=\frac{\left(3 \sin{\left(3 x \right)} + 2 \cos{\left(3 x \right)}\right) e^{2 x}}{13}+C$ |
| 積・商の微分の逆向き | 02-01 `product_rule_reverse/x_derivative` (xf)' = f + xf' | 5 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(x \cos{\left(x \right)} + \sin{\left(x \right)}\right)\,dx=x \sin{\left(x \right)}+C$ |
| 積・商の微分の逆向き | 02-02 `product_rule_reverse/exp_trig_sum` eˣ(f+f')（三角関数） | 5 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(\sin{\left(x \right)} + \cos{\left(x \right)}\right) e^{x}\,dx=e^{x} \sin{\left(x \right)}+C$ |
| 積・商の微分の逆向き | 02-03 `product_rule_reverse/exp_log` eˣ(f+f')（対数） | 5 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(\log{\left(x \right)} + \frac{1}{x}\right) e^{x}\,dx=e^{x} \log{\left(x \right)}+C$ |
| 積・商の微分の逆向き | 02-04 `product_rule_reverse/exp_negative` e^{−x}(f'−f) | 5 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(- x^{2} + 2 x\right) e^{- x}\,dx=x^{2} e^{- x}+C$ |
| 積・商の微分の逆向き | 02-05 `product_rule_reverse/quotient` 商の微分の逆向き | 6 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{x \cos{\left(x \right)} - \sin{\left(x \right)}}{x^{2}}\,dx=\frac{\sin{\left(x \right)}}{x}+C$ |
| 展開・分割・割り算 | 04-01 `expand_divide/root_expand` 根号を含む式を展開して分ける | 1 | 展開・項の分割をする、基本公式を当てはめる |  | $\int \frac{\left(\sqrt{x} + 1\right)^{2}}{x}\,dx=4 \sqrt{x} + x + \log{\left(x \right)}+C$ |
| 展開・分割・割り算 | 04-02 `expand_divide/exp_split` 指数関数の分数を分ける | 1 | 展開・項の分割をする、基本公式を当てはめる |  | $\int \left(e^{2 x} + 1\right) e^{- x}\,dx=e^{x} - e^{- x}+C$ |
| 展開・分割・割り算 | 04-04 `expand_divide/polynomial_division` 割り算で帯分数式にする | 1 | 多項式の割り算をする、基本公式を当てはめる、一次式の合成を戻す |  | $\int \frac{x^{2} + 1}{x + 1}\,dx=\frac{x^{2}}{2} - x + 2 \log{\left(\left|{x + 1}\right| \right)}+C$ |
| 展開・分割・割り算 | 04-05 `expand_divide/split_over_x` 分子を展開して x で割る | 1 | 展開・項の分割をする |  | $\int \frac{\left(x + 1\right)^{2}}{x}\,dx=\frac{x^{2}}{2} + 2 x + \log{\left(\left|{x}\right| \right)}+C$ |
| 展開・分割・割り算 | 04-06 `expand_divide/factor_then_cancel` 因数分解して約分する | 1 | 因数分解して約分する |  | $\int \frac{x^{3} + 1}{x + 1}\,dx=\frac{x^{3}}{3} - \frac{x^{2}}{2} + x+C$ |
| 展開・分割・割り算 | 04-03 `expand_divide/tan_square` tan²x を書き換える | 2 | sin²x+cos²x=1 で書き換える、基本公式を当てはめる |  | $\int \tan^{2}{\left(x \right)}\,dx=- x + \tan{\left(x \right)}+C$ |
| 次数下げ・積和 | 06-01 `trig_identity/power_reduction` 2乗の次数下げ | 2 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)}\,dx=\frac{x}{2} - \frac{\sin{\left(2 x \right)}}{4}+C$ |
| 次数下げ・積和 | 06-02 `trig_identity/product_to_sum` 積を和に直す | 2 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる | 2倍角の公式で f(g(x))g'(x) の形にする（7。角がちょうど2倍のときは、これが主解法） | $\int \sin{\left(3 x \right)} \cos{\left(x \right)}\,dx=- \frac{\cos{\left(2 x \right)}}{4} - \frac{\cos{\left(4 x \right)}}{8}+C$ |
| 次数下げ・積和 | 06-04 `trig_identity/half_angle_reciprocal` 1/(1±cos x)（半角の公式） | 2 | 次数下げ・積和の公式を使う |  | $\int \frac{1}{\cos{\left(x \right)} + 1}\,dx=\tan{\left(\frac{x}{2} \right)}+C$ |
| 次数下げ・積和 | 06-05 `trig_identity/square_of_sum` (sin x±cos x)² | 3 | 展開・項の分割をする、sin²x+cos²x=1 で書き換える |  | $\int \left(\sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}\,dx=x - \frac{\cos{\left(2 x \right)}}{2}+C$ |
| 次数下げ・積和 | 06-06 `trig_identity/cancel_factor` sin²x+cos²x=1 で約分する | 3 | sin²x+cos²x=1 で書き換える、因数分解して約分する |  | $\int \frac{\sin^{2}{\left(x \right)}}{1 - \cos{\left(x \right)}}\,dx=x + \sin{\left(x \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-01 `trig_odd_power/odd_power` sin³x | 4 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)}\,dx=\frac{\cos^{3}{\left(x \right)}}{3} - \cos{\left(x \right)}+C$ |
| 恒等式で形を変える | 39-02 `trig_rewrite/double_angle_factor` cos 2x を因数分解して約分する | 4 | 加法定理で被積分関数を変形する、因数分解して約分する |  | $\int \frac{\cos{\left(2 x \right)}}{- \sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=\sin{\left(x \right)} - \cos{\left(x \right)}+C$ |
| 恒等式で形を変える | 39-03 `trig_rewrite/factor_multiple_angle` 倍角の式を因数分解して約分する | 4 | 加法定理で被積分関数を変形する、因数分解して約分する |  | $\int \frac{\cos{\left(x \right)} - \cos{\left(2 x \right)}}{1 - \cos{\left(x \right)}}\,dx=x + 2 \sin{\left(x \right)}+C$ |
| 恒等式で形を変える | 39-10 `trig_rewrite/tangent_fraction` (1+tan x)/(1−tan x) の形 | 4 | sin²x+cos²x=1 で書き換える、f'/f の公式（log|f|）を使う |  | $\int \frac{\tan{\left(x \right)} + 1}{1 - \tan{\left(x \right)}}\,dx=- \log{\left(\left|{\sin{\left(x \right)} - \cos{\left(x \right)}}\right| \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-02 `trig_odd_power/mixed_odd` sinᵐx cosⁿx（一方が奇数） | 5 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、展開・項の分割をする、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)} \cos^{3}{\left(x \right)}\,dx=- \frac{\sin^{5}{\left(x \right)}}{5} + \frac{\sin^{3}{\left(x \right)}}{3}+C$ |
| 恒等式で形を変える | 39-06 `trig_rewrite/tangent_combined` tan x と 1/tan x の式をまとめる | 5 | 加法定理で被積分関数を変形する、次数下げ・積和の公式を使う |  | $\int \frac{\cos{\left(4 x \right)} + 1}{- \tan{\left(x \right)} + \frac{1}{\tan{\left(x \right)}}}\,dx=- \frac{\cos{\left(4 x \right)}}{8}+C$ |
| 恒等式で形を変える | 39-08 `trig_rewrite/multiple_angle_ratio` sin nx/sin x・cos nx/cos x の形 | 5 | 加法定理で被積分関数を変形する、次数下げ・積和の公式を使う |  | $\int \frac{\sin{\left(3 x \right)}}{\sin{\left(x \right)}}\,dx=x + \sin{\left(2 x \right)}+C$ |
| 恒等式で形を変える | 39-09 `trig_rewrite/one_as_sum` 分子の1を sin²x+cos²x に直す | 5 | sin²x+cos²x=1 で書き換える、展開・項の分割をする、f'/f の公式（log|f|）を使う | 2倍角の公式で分母を sin 2x にする（11。1/(sin x cos x) のときだけ） | $\int \frac{1}{\sin{\left(x \right)} \cos{\left(x \right)}}\,dx=\log{\left(\left|{\tan{\left(x \right)}}\right| \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-03 `trig_odd_power/reciprocal_sin` 1/sin x | 6 | sin²x+cos²x=1 で書き換える、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\sin{\left(x \right)}}\,dx=\frac{\log{\left(\frac{1 - \cos{\left(x \right)}}{\cos{\left(x \right)} + 1} \right)}}{2}+C$（途中式のまま $\frac{\log{\left(\left|{\cos{\left(x \right)} - 1}\right| \right)}}{2} - \frac{\log{\left(\left|{\cos{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 奇数乗・逆数の三角関数 | 07-04 `trig_odd_power/reciprocal_cos` 1/cos x | 6 | sin²x+cos²x=1 で書き換える、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\cos{\left(x \right)}}\,dx=\frac{\log{\left(\frac{\sin{\left(x \right)} + 1}{1 - \sin{\left(x \right)}} \right)}}{2}+C$（途中式のまま $- \frac{\log{\left(\left|{\sin{\left(x \right)} - 1}\right| \right)}}{2} + \frac{\log{\left(\left|{\sin{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 恒等式で形を変える | 39-01 `trig_rewrite/double_angle_chain` 2倍角の公式をくり返す積 | 6 | 加法定理で被積分関数を変形する、加法定理で被積分関数を変形する |  | $\int \sin{\left(x \right)} \cos{\left(x \right)} \cos{\left(2 x \right)} \cos{\left(4 x \right)}\,dx=- \frac{\cos{\left(8 x \right)}}{64}+C$ |
| f(g(x))g'(x) の形 | 09-01 `visible_composition/power_chain` べきの合成 | 2 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x \left(x^{2} + 1\right)^{3}\,dx=\frac{\left(x^{2} + 1\right)^{4}}{8}+C$ |
| f(g(x))g'(x) の形 | 09-02 `visible_composition/exp_chain` 指数の合成 | 2 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x e^{x^{2}}\,dx=\frac{e^{x^{2}}}{2}+C$ |
| f(g(x))g'(x) の形 | 09-03 `visible_composition/trig_chain` 三角関数の合成 | 2 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)} \cos{\left(x \right)}\,dx=\frac{\sin^{4}{\left(x \right)}}{4}+C$ |
| f(g(x))g'(x) の形 | 09-04 `visible_composition/log_chain` 対数の合成 | 2 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \frac{\log{\left(x \right)}^{2}}{x}\,dx=\frac{\log{\left(x \right)}^{3}}{3}+C$ |
| 置換して全体を書き直す | 10-01 `substitution_rewrite/linear_product` x(x+a)ⁿ | 5 | 置換して被積分関数全体を書き直す、展開・項の分割をする |  | $\int x \left(x + 1\right)^{3}\,dx=\frac{\left(x + 1\right)^{4} \left(4 x - 1\right)}{20}+C$（途中式のまま $\frac{\left(x + 1\right)^{5}}{5} - \frac{\left(x + 1\right)^{4}}{4}$ を最後に整理） |
| 置換して全体を書き直す | 10-02 `substitution_rewrite/linear_root` x√(x+a)・x/√(x+a) | 5 | 根号全体を置き換えて有理化する、展開・項の分割をする | t=x+a と置く（5） | $\int x \sqrt{x + 1}\,dx=\frac{2 \left(x + 1\right)^{\frac{5}{2}}}{5} - \frac{2 \left(x + 1\right)^{\frac{3}{2}}}{3}+C$ |
| 置換して全体を書き直す | 10-03 `substitution_rewrite/linear_quotient` 一次式のべきで割った式 | 5 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる |  | $\int \frac{x}{\left(x + 1\right)^{3}}\,dx=\frac{- 2 x - 1}{2 \left(x + 1\right)^{2}}+C$（途中式のまま $- \frac{1}{x + 1} + \frac{1}{2 \left(x + 1\right)^{2}}$ を最後に整理） |
| eˣ の式 | 42-01 `exp_form/poly_divide` e^{2x}・e^{3x} を分子にもつ分数式 | 5 | 置換して被積分関数全体を書き直す、多項式の割り算をする |  | $\int \frac{e^{2 x} + e^{x}}{e^{x} + 2}\,dx=e^{x} - \log{\left(e^{x} + 2 \right)}+C$ |
| 1回の部分積分 | 11-01 `parts_single/poly_exp` 一次式×指数関数 | 4 | 部分積分をする、基本公式を当てはめる |  | $\int x e^{x}\,dx=\left(x - 1\right) e^{x}+C$ |
| 1回の部分積分 | 11-02 `parts_single/poly_trig` 一次式×三角関数 | 4 | 部分積分をする、基本公式を当てはめる |  | $\int x \cos{\left(x \right)}\,dx=x \sin{\left(x \right)} + \cos{\left(x \right)}+C$ |
| 1回の部分積分 | 11-03 `parts_single/log_one` 1を微分の形とみる（log x） | 4 | 部分積分をする、基本公式を当てはめる |  | $\int \log{\left(x \right)}\,dx=x \log{\left(x \right)} - x+C$ |
| 1回の部分積分 | 11-04 `parts_single/poly_log` 多項式×対数 | 4 | 部分積分をする、基本公式を当てはめる |  | $\int x \log{\left(x \right)}\,dx=\frac{x^{2} \log{\left(x \right)}}{2} - \frac{x^{2}}{4}+C$ |
| 1回の部分積分 | 11-05 `parts_single/log_over_square` log x/x²（f'=1/x²） | 4 | 部分積分をする、基本公式を当てはめる |  | $\int \frac{\log{\left(x \right)}}{x^{2}}\,dx=\frac{- \log{\left(x \right)} - 1}{x}+C$ |
| 1回の部分積分 | 11-06 `parts_single/x_over_cos_squared` x/cos²x（f'=1/cos²x） | 6 | 部分積分をする、f'/f の公式（log|f|）を使う |  | $\int \frac{x}{\cos^{2}{\left(x \right)}}\,dx=x \tan{\left(x \right)} + \log{\left(\cos{\left(x \right)} \right)}+C$（途中式のまま $x \tan{\left(x \right)} + \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}$ を最後に整理） |
| 部分積分の反復 | 12-01 `parts_repeated/quadratic_exp` 二次式×指数関数 | 6 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} e^{x}\,dx=\left(x^{2} - 2 x + 2\right) e^{x}+C$ |
| 部分積分の反復 | 12-02 `parts_repeated/quadratic_trig` 二次式×三角関数 | 6 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} \sin{\left(x \right)}\,dx=- x^{2} \cos{\left(x \right)} + 2 x \sin{\left(x \right)} + 2 \cos{\left(x \right)}+C$ |
| 部分積分の反復 | 12-03 `parts_repeated/log_square` (log x)² | 6 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int \log{\left(x \right)}^{2}\,dx=x \log{\left(x \right)}^{2} - 2 x \log{\left(x \right)} + 2 x+C$ |
| 部分積分の反復 | 12-04 `parts_repeated/cubic_exp` 三次式×指数関数 | 6 | 部分積分をする、部分積分を繰り返す（追加1回ごと） |  | $\int x^{3} e^{- x}\,dx=\left(- x^{3} - 3 x^{2} - 6 x - 6\right) e^{- x}+C$ |
| 部分分数（異なる一次因数） | 14-01 `partial_fraction_linear/cancel_exception` 約分で一次式の逆数に退化 | 1 | 因数分解して約分する、一次式の合成を戻す、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる |  | $\int \frac{x - 1}{x^{2} - 1}\,dx=\log{\left(\left|{x + 1}\right| \right)}+C$ |
| 部分分数（異なる一次因数） | 14-02 `partial_fraction_linear/two_factors` 2つの一次因数 | 4 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる |  | $\int \frac{1}{\left(x - 1\right) \left(x + 2\right)}\,dx=\frac{\log{\left(\left|{\frac{x - 1}{x + 2}}\right| \right)}}{3}+C$（途中式のまま $\frac{\log{\left(\left|{x - 1}\right| \right)}}{3} - \frac{\log{\left(\left|{x + 2}\right| \right)}}{3}$ を最後に整理） |
| 部分分数（異なる一次因数） | 14-03 `partial_fraction_linear/linear_numerator` 分子が一次式 | 4 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる |  | $\int \frac{x + 5}{x^{2} + x - 2}\,dx=\log{\left(\frac{\left(x - 1\right)^{2}}{\left|{x + 2}\right|} \right)}+C$（途中式のまま $2 \log{\left(\left|{x - 1}\right| \right)} - \log{\left(\left|{x + 2}\right| \right)}$ を最後に整理） |
| 平方完成とtan置換 | 19-01 `complete_square_tangent/monic_definite` x²の係数が1 | 5 | 平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{-1}^{0} \frac{1}{x^{2} + 2 x + 2}\,dx=\frac{\pi}{4}$ |
| x=a sinθ（円の一部） | 17-01 `sine_substitution/reciprocal_root` 1/√(a²−x²) | 3 | x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{0}^{\frac{1}{2}} \frac{1}{\sqrt{1 - x^{2}}}\,dx=\frac{\pi}{6}$ |
| x=a tanθ | 18-01 `tangent_substitution/basic` 1/(1+x²) | 3 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{0}^{1} \frac{1}{x^{2} + 1}\,dx=\frac{\pi}{4}$ |
| x=a tanθ | 18-02 `tangent_substitution/scaled` 1/(x²+a²) | 3 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{0}^{\sqrt{3}} \frac{1}{x^{2} + 3}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| 根号の中を平方の形にする | 40-01 `root_of_square/conjugate_roots` 1/(√(x+a)+√(x+b))（分母の有理化） | 4 | 分母の共役を掛ける |  | $\int \frac{1}{\sqrt{x} + \sqrt{x + 1}}\,dx=- \frac{2 x^{\frac{3}{2}}}{3} + \frac{2 \left(x + 1\right)^{\frac{3}{2}}}{3}+C$ |
| x=a sinθ（円の一部） | 17-02 `sine_substitution/quarter_circle` √(a²−x²)（四分円） | 5 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{2} \sqrt{4 - x^{2}}\,dx=\pi$ |
| x=a sinθ（円の一部） | 17-03 `sine_substitution/partial_range` √(a²−x²)（扇形と三角形） | 5 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{1} \sqrt{4 - x^{2}}\,dx=\frac{\sqrt{3}}{2} + \frac{\pi}{3}$ |
| x=a sinθ（円の一部） | 17-04 `sine_substitution/complete_square_root` 平方完成して x−p=a sinθ | 5 | 平方完成する、x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{1}^{3} \frac{1}{\sqrt{- x^{2} + 4 x}}\,dx=\frac{\pi}{3}$ |
| x=a tanθ | 18-03 `tangent_substitution/squared_denominator` 1/(1+x²)² | 5 | x=a tanθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{1}{4} + \frac{\pi}{8}$ |
| 根号を含む式の置換 | 20-01 `root_substitution/root_ratio` t=√x で有理化 | 5 | 根号全体を置き換えて有理化する、多項式の割り算をする、基本公式を当てはめる |  | $\int \frac{\sqrt{x}}{\sqrt{x} + 1}\,dx=- 2 \sqrt{x} + x + 2 \log{\left(\sqrt{x} + 1 \right)}+C$ |
| 偶関数・奇関数 | 23-01 `parity/odd_transcendental` 奇関数で計算せずに0 | 4 | 偶関数・奇関数を見分ける |  | $\int_{- \pi}^{\pi} x^{2} \sin{\left(x \right)}\,dx=0$ |
| 偶関数・奇関数 | 23-02 `parity/mixed_parity` 奇関数部分を消し偶関数部分を2倍 | 4 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{-2}^{2} \left(x^{5} - 3 x^{3} + x^{2}\right)\,dx=\frac{16}{3}$ |
| 偶関数・奇関数 | 23-03 `parity/even_double` 超越関数を含む偶関数部分 | 4 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(x \cos{\left(x \right)} + \cos{\left(x \right)}\right)\,dx=2$ |
| 区間の反転（King property） | 25-21 `interval_reversal/power_swap` x(1−x)ⁿ（t=1−x と置く） | 5 | 置換して被積分関数全体を書き直す、展開・項の分割をする |  | $\int_{0}^{1} x \left(1 - x\right)^{5}\,dx=\frac{1}{42}$ |
| cos²x や eˣ でそろえて導関数を作る | 30-04 `scale_trig_exp/double_angle_quotient` sin 2x/(a sin²x+b cos²x) | 5 | 加法定理で被積分関数を変形する、f'/f の公式（log|f|）を使う |  | $\int \frac{\sin{\left(2 x \right)}}{2 \sin^{2}{\left(x \right)} + \cos^{2}{\left(x \right)}}\,dx=\log{\left(2 \sin^{2}{\left(x \right)} + \cos^{2}{\left(x \right)} \right)}+C$ |

## Lv2（スコア 7〜10）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | 02-06 `product_rule_reverse/exp_rational_split` 分けてから eˣ(f+f') にする | 7 | 展開・項の分割をする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 1/(x+1)² を積分する側にして部分積分する（7） | $\int \frac{x e^{x}}{\left(x + 1\right)^{2}}\,dx=\frac{e^{x}}{x + 1}+C$ |
| 指数×三角関数（同型出現） | 03-03 `exp_trig_cyclic/log_argument` sin(log x)（x=eᵗ と置く） | 8 | 置換して被積分関数全体を書き直す、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 1を微分の形とみて部分積分を2回する（10） | $\int \sin{\left(\log{\left(x \right)} \right)}\,dx=\frac{x \left(\sin{\left(\log{\left(x \right)} \right)} - \cos{\left(\log{\left(x \right)} \right)}\right)}{2}+C$ |
| 積・商の微分の逆向き | 02-08 `product_rule_reverse/half_angle_pair` (x±sin x)/(1±cos x) の形（半角に直す） | 9 | 次数下げ・積和の公式を使う、展開・項の分割をする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{x + \sin{\left(x \right)}}{\cos{\left(x \right)} + 1}\,dx=x \tan{\left(\frac{x}{2} \right)}+C$ |
| 積・商の微分の逆向き | 02-09 `product_rule_reverse/multiple_angle_power` sin((n+1)x)sinⁿ⁻¹x の形 | 9 | 加法定理で被積分関数を変形する、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 2倍角の公式を使い、t=sin²x（または cos²x）と置く（8。sin 4x と sin²x か cos²x の積のときは、これが主解法） | $\int \sin^{2}{\left(x \right)} \sin{\left(4 x \right)}\,dx=\frac{\sin^{3}{\left(x \right)} \sin{\left(3 x \right)}}{3}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-02 `exp_product/trigonometric` 指数関数×三角関数（h と導関数に分ける） | 9 | sin²x+cos²x=1 で書き換える、展開・項の分割をする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{\left(\sin{\left(x \right)} \cos{\left(x \right)} + 1\right) e^{x}}{\cos^{2}{\left(x \right)}}\,dx=e^{x} \tan{\left(x \right)}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-04 `exp_product/square_exponent` e の x² 乗を含む積の微分の逆向き | 9 | 展開・項の分割をする、f(g(x))g'(x) の形を見つける、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(2 x^{2} + 1\right) e^{x^{2}}\,dx=x e^{x^{2}}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-09 `exp_product/log_variable` h(log x)+h'(log x) の形 | 10 | 置換して被積分関数全体を書き直す、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(\log{\left(\log{\left(x \right)} \right)} + \frac{1}{\log{\left(x \right)}}\right)\,dx=x \log{\left(\log{\left(x \right)} \right)}+C$ |
| 絶対値を含む定積分 | 05-01 `absolute_value/root_double_angle` √(1±sin2x)（2乗の形に直して絶対値で分ける） | 10 | 根号や分母の中を平方の形にする、絶対値の中の符号で区間を分ける、端点を代入して値を整理する |  | $\int_{0}^{\pi} \sqrt{1 - \sin{\left(2 x \right)}}\,dx=2 \sqrt{2}$（ヒント：根号の中を $(\sin x \pm \cos x)^{2}$ の形にして、絶対値の符号で区間を分ける） |
| 三角関数の式を1つの文字の式に戻す | 41-04 `one_variable_trig/tan_homog_direct` 分母が cos x と (sin x+a cos x) の積 | 7 | t=tan x と置く（sin²x・cos²x の式）、一次式の合成を戻す |  | $\int \frac{1}{\left(\sin{\left(x \right)} + 2 \cos{\left(x \right)}\right) \cos{\left(x \right)}}\,dx=\log{\left(\left|{\tan{\left(x \right)} + 2}\right| \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-05 `trig_odd_power/conjugate` 1/(1+sin x)（共役を掛ける） | 8 | 分母の共役を掛ける、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \frac{1}{\sin{\left(x \right)} + 1}\,dx=\tan{\left(x \right)} - \frac{1}{\cos{\left(x \right)}}+C$ |
| 恒等式で形を変える | 39-05 `trig_rewrite/power_identity` sin と cos の累乗の和を恒等式でまとめる | 8 | 因数分解と sin²x+cos²x=1 で式をまとめる、展開・項の分割をする、sin²x+cos²x=1 で書き換える |  | $\int \frac{\sin^{6}{\left(x \right)} + \cos^{6}{\left(x \right)}}{\sin^{2}{\left(x \right)} \cos^{2}{\left(x \right)}}\,dx=- 3 x + \tan{\left(x \right)} - \frac{1}{\tan{\left(x \right)}}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-05 `one_variable_trig/tan_homog_divide` sin x/(cos²x (sin x+a cos x)) | 8 | t=tan x と置く（sin²x・cos²x の式）、多項式の割り算をする |  | $\int \frac{\sin{\left(x \right)}}{\left(\sin{\left(x \right)} - \cos{\left(x \right)}\right) \cos^{2}{\left(x \right)}}\,dx=\log{\left(\left|{\tan{\left(x \right)} - 1}\right| \right)} + \tan{\left(x \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-10 `one_variable_trig/tan_over_cos` tan x と cos x の式の商 | 8 | 置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{\tan{\left(x \right)}}{\cos{\left(x \right)} + 1}\,dx=\log{\left(\left|{\frac{\cos{\left(x \right)} + 1}{\cos{\left(x \right)}}}\right| \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-14 `one_variable_trig/sin_double_divide` sin 2x/(a+cos x)（割り算する） | 8 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、多項式の割り算をする |  | $\int \frac{\sin{\left(2 x \right)}}{\cos{\left(x \right)} + 1}\,dx=2 \log{\left(\cos{\left(x \right)} + 1 \right)} - 2 \cos{\left(x \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-16 `one_variable_trig/triple_angle` cos 3x と sin x の式の商 | 8 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、多項式の割り算をする |  | $\int \frac{\cos{\left(3 x \right)}}{\sin{\left(x \right)}}\,dx=\log{\left(\left|{\sin{\left(x \right)}}\right| \right)} - 2 \sin^{2}{\left(x \right)}+C$ |
| 次数下げ・積和 | 06-03 `trig_identity/orthogonal_square` (sin x+2sin 2x+3sin 3x)²（異なる角の積は0になる） | 9 | 展開・項の分割をする、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、1周期の積分で0になる項を見分ける、端点を代入して値を整理する |  | $\int_{0}^{2 \pi} \left(\sin{\left(x \right)} + 2 \sin{\left(2 x \right)} + 3 \sin{\left(3 x \right)}\right)^{2}\,dx=14 \pi$ |
| 半角置換 t=tan(x/2) | 08-01 `half_angle/log_value` 1/(1+sin x+cos x)（一次式の逆数になる） | 9 | t=tan(x/2) と置く、一次式の合成を戻す、基本公式を当てはめる |  | $\int \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\log{\left(\left|{\tan{\left(\frac{x}{2} \right)} + 1}\right| \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-01 `one_variable_trig/tan_poly_direct` tan x の多項式を分子にもつ形（分子に tan x の微分が含まれる） | 9 | 因数分解と sin²x+cos²x=1 で式をまとめる、f(g(x))g'(x) の形を見つける、f'/f の公式（log|f|）を使う |  | $\int \frac{\tan^{3}{\left(x \right)} + \tan{\left(x \right)}}{\tan^{2}{\left(x \right)} + 4}\,dx=\frac{\log{\left(\tan^{2}{\left(x \right)} + 4 \right)}}{2}+C$ |
| 奇数乗・逆数の三角関数 | 07-06 `trig_odd_power/tan_x_even` sin²x・cos²x の分母（t=tan x） | 10 | t=tan x と置く（sin²x・cos²x の式）、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{\frac{\pi}{6}} \frac{1}{3 \sin^{2}{\left(x \right)} + \cos^{2}{\left(x \right)}}\,dx=\frac{\sqrt{3} \pi}{12}$（ヒント：分母・分子を $\cos^{2} x$ で割り、$t=\tan x$ と置く） |
| 奇数乗・逆数の三角関数 | 07-07 `trig_odd_power/even_reciprocal` 1/(sinᵐx cosⁿx)（m, n は偶数、t=tan x） | 10 | sin²x+cos²x=1 で書き換える、t=tan x と置く（sin²x・cos²x の式）、展開・項の分割をする、基本公式を当てはめる |  | $\int \frac{1}{\sin^{4}{\left(x \right)}}\,dx=- \frac{1}{\tan{\left(x \right)}} - \frac{1}{3 \tan^{3}{\left(x \right)}}+C$ |
| 半角置換 t=tan(x/2) | 08-04 `half_angle/perfect_square` 分母が完全平方になる | 10 | t=tan(x/2) と置く、因数分解して約分する、一次式の合成を戻す |  | $\int \frac{1}{4 \sin{\left(x \right)} + 3 \cos{\left(x \right)} + 5}\,dx=- \frac{1}{\tan{\left(\frac{x}{2} \right)} + 2}+C$ |
| 恒等式で形を変える | 39-04 `trig_rewrite/one_plus_double` 1±sin 2x を平方の形にする | 10 | 根号や分母の中を平方の形にする、f(g(x))g'(x) の形を見つける |  | $\int \frac{- \sin{\left(x \right)} + \cos{\left(x \right)}}{\sin{\left(2 x \right)} + 1}\,dx=- \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)}}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-11 `one_variable_trig/tan_over_sin` tan x と sin x の式の商 | 10 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する | cos²x で割り、t=tan x と置く（9。分母が sin²x の式のときは、これが主解法） | $\int \frac{\tan{\left(x \right)}}{\sin^{2}{\left(x \right)} + 2}\,dx=\frac{\log{\left(\frac{\sin^{2}{\left(x \right)} + 2}{\cos^{2}{\left(x \right)}} \right)}}{6}+C$ |
| eˣ の式 | 42-02 `exp_form/balance_direct` eˣ と e^{−x} が分母にある形（分母が平方になる） | 7 | 式の中から x や eˣ の累乗をくくり出す、因数分解して約分する、置換して被積分関数全体を書き直す |  | $\int \frac{1}{e^{x} + 2 + e^{- x}}\,dx=- \frac{1}{e^{x} + 1}+C$ |
| 置換して全体を書き直す | 10-04 `substitution_rewrite/exp_rational` t=eˣ で有理関数にする | 8 | 置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{e^{x} + 1}\,dx=x - \log{\left(e^{x} + 1 \right)}+C$ |
| eˣ の式 | 42-03 `exp_form/balance_partial` eˣ と e^{−x} が分母にある形（部分分数に分ける） | 10 | 式の中から x や eˣ の累乗をくくり出す、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{e^{x} + 3 + 2 e^{- x}}\,dx=\log{\left(\frac{e^{x} + 1}{e^{x} + 2} \right)}+C$ |
| 置換と部分積分の併用 | 13-01 `parts_with_substitution/log_linear` x log(x+a) | 8 | 置換して被積分関数全体を書き直す、部分積分をする | 積分する側に定数を足して部分積分する（8） | $\int x \log{\left(x + 2 \right)}\,dx=- \frac{x^{2}}{4} + x + \left(\frac{x^{2}}{2} - 2\right) \log{\left(x + 2 \right)}+C$ |
| 置換と部分積分の併用 | 13-02 `parts_with_substitution/log_over_linear_square` log x/(x+a)² | 8 | 部分積分をする、異なる一次因数の部分分数に分解する | 積分する側に定数を足して部分積分する（8） | $\int \frac{\log{\left(x \right)}}{\left(x + 1\right)^{2}}\,dx=\frac{x \log{\left(x \right)}}{x + 1} - \log{\left(x + 1 \right)}+C$（途中式のまま $\log{\left(x \right)} - \log{\left(x + 1 \right)} - \frac{\log{\left(x \right)}}{x + 1}$ を最後に整理） |
| 置換と部分積分の併用 | 13-03 `parts_with_substitution/odd_power_exp` x³ e^{x²} | 8 | 置換して被積分関数全体を書き直す、部分積分をする、基本公式を当てはめる |  | $\int x^{3} e^{x^{2}}\,dx=\frac{\left(x^{2} - 1\right) e^{x^{2}}}{2}+C$ |
| 置換と部分積分の併用 | 13-04 `parts_with_substitution/exp_root` e^{√x} | 8 | 根号全体を置き換えて有理化する、部分積分をする、基本公式を当てはめる |  | $\int e^{\sqrt{x}}\,dx=\left(2 \sqrt{x} - 2\right) e^{\sqrt{x}}+C$ |
| 置換と部分積分の併用 | 13-05 `parts_with_substitution/log_quadratic_definite` log(1+x²)（tan置換に続く） | 8 | 部分積分をする、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \log{\left(x^{2} + 1 \right)}\,dx=-2 + \log{\left(2 \right)} + \frac{\pi}{2}$（ヒント：$1=(x)'$ とみて部分積分し、残った分数式で $x=\tan\theta$ と置く） |
| 置換と部分積分の併用 | 13-07 `parts_with_substitution/log_over_exp` e⁻ˣ log(eˣ+a) | 8 | 置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する | 積分する側に定数を足して部分積分する（8） | $\int e^{- x} \log{\left(e^{x} + 1 \right)}\,dx=x - \left(1 + e^{- x}\right) \log{\left(e^{x} + 1 \right)}+C$ |
| 積分する側を工夫する部分積分 | 37-01 `parts_design/constant_of_integration` log(g(x)) と、g(x) の導関数に近い式の積 | 8 | 部分積分をする、積分する側に都合のよい定数を足す | log の中の式を t と置いて部分積分する（8。log の中に √ があるときは、これが主解法）<br>log の中の式を t と置いて部分積分する（8。log の中が x²+1、1+cos x、1+sin x のときだけ） | $\int \log{\left(\sqrt{x} + 1 \right)}\,dx=\sqrt{x} - \frac{x}{2} + \left(x - 1\right) \log{\left(\sqrt{x} + 1 \right)}+C$ |
| 積分する側を工夫する部分積分 | 37-02 `parts_design/log_ratio` x log|(x+a)/(x−a) | 8 | 部分積分をする、積分する側に都合のよい定数を足す |  | $\int x \log{\left(\left|{\frac{x + 1}{x - 1}}\right| \right)}\,dx=x + \left(\frac{x^{2}}{2} - \frac{1}{2}\right) \log{\left(\left|{\frac{x + 1}{x - 1}}\right| \right)}+C$ |
| 積分する側を工夫する部分積分 | 37-03 `parts_design/log_power_over` log(xⁿ+a)/xⁿ⁺¹ | 8 | 部分積分をする、異なる一次因数の部分分数に分解する | 積分する側に定数を足して部分積分する（8） | $\int \frac{\log{\left(x + 1 \right)}}{x^{2}}\,dx=\log{\left(x \right)} + \frac{\left(- x - 1\right) \log{\left(x + 1 \right)}}{x}+C$ |
| 積分する側を工夫する部分積分 | 37-04 `parts_design/log_trig` log(sin x)/cos²x の形 | 8 | 部分積分をする、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける |  | $\int \frac{\log{\left(\sin{\left(x \right)} \right)}}{\cos^{2}{\left(x \right)}}\,dx=- x + \log{\left(\sin{\left(x \right)} \right)} \tan{\left(x \right)}+C$ |
| 積分する側を工夫する部分積分 | 37-06 `parts_design/x_times_derivative` x×（三角関数の分数の導関数） | 8 | f(g(x))g'(x) の形を見つける、次数下げ・積和の公式を使う、部分積分をする |  | $\int \frac{x \sin{\left(x \right)}}{\left(\cos{\left(x \right)} + 1\right)^{2}}\,dx=\frac{x}{\cos{\left(x \right)} + 1} - \tan{\left(\frac{x}{2} \right)}+C$ |
| 置換と部分積分の組み合わせ | 45-01 `substitution_parts/exp_direct` e^{eˣ} と eˣ の式の積 | 8 | 置換して被積分関数全体を書き直す、部分積分をする |  | $\int e^{2 x + e^{x}}\,dx=\left(e^{x} - 1\right) e^{e^{x}}+C$ |
| 隠れた形と部分積分 | 38-13 `parts_hidden/king_square_trig` x² sin²x cos x | 10 | 部分積分をする、x=a+b−t と置いて元の積分と比べる、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける（組み合わせ +5） | 次数を下げて、部分積分を2回する（10） | $\int_{0}^{\pi} x^{2} \sin^{2}{\left(x \right)} \cos{\left(x \right)}\,dx=- \frac{4 \pi}{9}$ |
| 平方完成とtan置換 | 19-02 `complete_square_tangent/numerator_split` 分子を f' と定数に分ける | 7 | 平方完成する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\int_{-1}^{0} \frac{x + 2}{x^{2} + 2 x + 2}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$（ヒント：分子を分母の導関数の定数倍と定数に分け、定数の項は分母を平方完成する） |
| 部分分数（重複因数） | 15-02 `partial_fraction_repeated/high_power` 1/(xⁿ(x²−1))・1/(xⁿ(x²+1))（分子を書き換えて次数を下げる） | 8 | 足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う |  | $\int \frac{1}{x^{3} \left(x^{2} - 1\right)}\,dx=\frac{\log{\left(\left|{\frac{x^{2} - 1}{x^{2}}}\right| \right)}}{2} + \frac{1}{2 x^{2}}+C$（途中式のまま $- \log{\left(\left|{x}\right| \right)} + \frac{\log{\left(\left|{x^{2} - 1}\right| \right)}}{2} + \frac{1}{2 x^{2}}$ を最後に整理） |
| 部分分数（既約二次因数） | 16-03 `rational_quadratic_factor/even_power` 1/(x²(x²+a²))（x² の部分分数とtan置換） | 9 | 足して引いて、分子を分母や導関数にそろえる、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{1}^{\sqrt{3}} \frac{1}{x^{2} \left(x^{2} + 1\right)}\,dx=- \frac{\sqrt{3}}{3} - \frac{\pi}{12} + 1$（ヒント：分子の1を $(x^{2}+a^{2})-x^{2}$ とみて、2つの分数に分ける） |
| 部分分数（異なる一次因数） | 14-04 `partial_fraction_linear/three_factors` 3つの一次因数（差に分ける） | 10 | 足して引いて、分子を分母や導関数にそろえる、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{x \left(x + 1\right) \left(x + 2\right)}\,dx=\frac{\log{\left(\left|{\frac{x \left(x + 2\right)}{\left(x + 1\right)^{2}}}\right| \right)}}{2}+C$ |
| 部分分数（重複因数） | 15-01 `partial_fraction_repeated/squared_linear` 一次因数の2乗（分子を差で書く） | 10 | 足して引いて、分子を分母や導関数にそろえる、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{x^{2} \left(x - 1\right)}\,dx=\log{\left(\left|{\frac{x - 1}{x}}\right| \right)} + \frac{1}{x}+C$ |
| 部分分数（既約二次因数） | 16-01 `rational_quadratic_factor/linear_quadratic` 一次因数と x²+1 | 10 | 分母に二次式を含む部分分数に分解する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える | 相方の積分と組にして和と差を作る（12） | $\int_{0}^{1} \frac{1}{\left(x + 1\right) \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(2 \right)}}{4} + \frac{\pi}{8}$ |
| 部分分数（既約二次因数） | 16-04 `rational_quadratic_factor/double_quadratic` x/((x+1)²(x²+1))（差に分ける） | 10 | 足して引いて、分子を分母や導関数にそろえる、展開・項の分割をする、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{1} \frac{x}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=- \frac{1}{4} + \frac{\pi}{8}$ |
| x=a sinθ（円の一部） | 17-05 `sine_substitution/x_squared_root` x²√(a²−x²) | 7 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う |  | $\int_{0}^{1} x^{2} \sqrt{1 - x^{2}}\,dx=\frac{\pi}{16}$（ヒント：$x=a\sin\theta$ と置き、次数下げをする） |
| 根号を含む式の置換 | 20-07 `root_substitution/x_root_difference` 1/(x√(x²−a²))（t=√(x²−a²) の後にtan置換） | 7 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{\frac{2 \sqrt{3}}{3}}^{\sqrt{2}} \frac{1}{x \sqrt{x^{2} - 1}}\,dx=\frac{\pi}{12}$（ヒント：根号全体を $t$ と置き、続けて $t=\tan\theta$ と置く） |
| 根号の中を平方の形にする | 40-05 `root_of_square/reciprocal_nested` 二重根号の逆数 | 7 | 根号全体を置き換えて有理化する、平方完成する、多項式の割り算をする | 二重根号を外してから t=√(x−1) と置く（13） | $\int \frac{1}{\sqrt{x + 2 \sqrt{x - 1}}}\,dx=2 \sqrt{x - 1} - 2 \log{\left(\sqrt{x - 1} + 1 \right)}+C$ |
| 根号を含む式の置換 | 20-02 `root_substitution/linear_root_fraction` t=√(x+1) で部分分数へ | 8 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる |  | $\int \frac{1}{x \sqrt{x + 1}}\,dx=\log{\left(\left|{\frac{\sqrt{x + 1} - 1}{\sqrt{x + 1} + 1}}\right| \right)}+C$ |
| 根号を含む式の置換 | 20-03 `root_substitution/exp_root_definite` √(eˣ−1)（t=√(eˣ−1)） | 8 | 根号全体を置き換えて有理化する、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{\log{\left(2 \right)}} \sqrt{e^{x} - 1}\,dx=2 - \frac{\pi}{2}$（ヒント：根号全体を $t$ と置き、$x$ を $t$ で表して $dx$ を書き直す） |
| 根号を含む式の置換 | 20-06 `root_substitution/root_to_tangent` √x/(x+1)（t=√x の後にtan置換） | 8 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{\sqrt{x}}{x + 1}\,dx=2 - \frac{\pi}{2}$（ヒント：$t=\sqrt{x}$ と置き、割り算をしてから $t=\tan\theta$ と置く） |
| 根号を含む式の置換 | 20-08 `root_substitution/exp_root_log` 1/√(eˣ+1)（t=√(eˣ+1) の後に部分分数） | 8 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる |  | $\int \frac{1}{\sqrt{e^{x} + 1}}\,dx=\log{\left(\frac{\sqrt{e^{x} + 1} - 1}{\sqrt{e^{x} + 1} + 1} \right)}+C$ |
| 根号の中を平方の形にする | 40-03 `root_of_square/nested` 二重根号を外す | 8 | 根号や分母の中を平方の形にする | t=√(x−1) と置く（7。根号の中が x+2√(x−1) のときは、これが主解法） | $\int \sqrt{x + 2 \sqrt{x - 1}}\,dx=x + \frac{2 \left(x - 1\right)^{\frac{3}{2}}}{3}+C$ |
| 根号を含む式の置換 | 20-09 `root_substitution/root_of_quotient` √(x/(x+a))（分数の根号を置き換える） | 9 | 根号全体を置き換えて有理化する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる |  | $\int \frac{\sqrt{x}}{\sqrt{x + 1}}\,dx=\sqrt{x} \sqrt{x + 1} - \log{\left(\sqrt{x} + \sqrt{x + 1} \right)}+C$ |
| 根号の中を平方の形にする | 40-02 `root_of_square/arc_form` 1+u² が平方になる根号 | 9 | 根号や分母の中を平方の形にする、展開・項の分割をする |  | $\int \sqrt{\left(x^{2} - \frac{1}{4 x^{2}}\right)^{2} + 1}\,dx=\frac{x^{3}}{3} - \frac{1}{4 x}+C$ |
| eˣ と e^{−x} の和・差 | 22-01 `exponential_hyperbolic/reciprocal_sum_definite` 2/(eˣ+e^{−x})（t=eˣ のあと tan置換） | 7 | 置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{\log{\left(\sqrt{3} \right)}} \frac{2}{e^{x} + e^{- x}}\,dx=\frac{\pi}{6}$（ヒント：分母・分子に $e^{x}$ を掛けて $t=e^{x}$ と置く） |
| eˣ と e^{−x} の和・差 | 22-02 `exponential_hyperbolic/log_root_parts` log(x+√(x²+1))（f'=1） | 7 | 部分積分をする、展開・項の分割をする、f(g(x))g'(x) の形を見つける |  | $\int \log{\left(x + \sqrt{x^{2} + 1} \right)}\,dx=x \log{\left(x + \sqrt{x^{2} + 1} \right)} - \sqrt{x^{2} + 1}+C$ |
| 周期性 | 24-01 `periodicity/shifted_period` 1周期ずれた区間 | 7 | 周期性で積分区間を移す、次数下げ・積和の公式を使う、端点を代入して値を整理する |  | $\int_{\frac{\pi}{3}}^{\frac{7 \pi}{3}} \sin^{2}{\left(x \right)}\,dx=\pi$ |
| 周期性 | 24-02 `periodicity/many_periods` 複数周期の絶対値 | 7 | 周期性で積分区間を移す、絶対値の中の符号で区間を分ける、端点を代入して値を整理する |  | $\int_{0}^{5 \pi} \left|{\sin{\left(x \right)}}\right|\,dx=10$ |
| 積分の漸化式 | 27-05 `integral_reduction/beta_integer` (x−α)ᵐ(β−x)ⁿ（ベータ積分） | 7 | 足して引いて、分子を分母や導関数にそろえる、展開・項の分割をする、端点を代入して値を整理する | x−1=2t と置き、部分積分で次数を移す（10） | $\int_{1}^{3} \left(3 - x\right)^{3} \left(x - 1\right)^{2}\,dx=\frac{16}{15}$ |
| 積分の漸化式 | 27-01 `integral_reduction/tan_power` tanⁿx（Tₙ+Tₙ₋₂） | 9 | 積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、sin²x+cos²x=1 で書き換える、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{4}} \tan^{3}{\left(x \right)}\,dx=\frac{1}{2} - \frac{\log{\left(2 \right)}}{2}$（ヒント：指数を $n$ とした積分どうしの漸化式を、$\tan^{2} x+1=\frac{1}{\cos^{2} x}$ を使って作る） |
| cos²x や eˣ でそろえて導関数を作る | 30-01 `scale_trig_exp/tangent_power` sinⁿx/cosⁿ⁺²x（tan x の累乗） | 7 | t=tan x と置く（sin²x・cos²x の式） |  | $\int \frac{\sin^{2}{\left(x \right)}}{\cos^{4}{\left(x \right)}}\,dx=\frac{\tan^{3}{\left(x \right)}}{3}+C$ |
| cos²x や eˣ でそろえて導関数を作る | 30-03 `scale_trig_exp/square_of_sum` 1/(a sin x+b cos x)² | 9 | t=tan x と置く（sin²x・cos²x の式）、f(g(x))g'(x) の形を見つける |  | $\int \frac{1}{\left(\sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}}\,dx=- \frac{1}{\tan{\left(x \right)} + 1}+C$ |
| 分母と分子を割って導関数を作る | 28-01 `scale_fraction/power_denominator` 1/(x(xⁿ+a))（xⁿ⁺¹ で割る） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f'/f の公式（log|f|）を使う |  | $\int \frac{1}{x \left(x^{3} + 1\right)}\,dx=\frac{\log{\left(\frac{x^{2} \left|{x}\right|}{\left|{x^{3} + 1}\right|} \right)}}{3}+C$（途中式のまま $- \frac{\log{\left(\left|{1 + \frac{1}{x^{3}}}\right| \right)}}{3}$ を最後に整理） |
| 分母と分子を割って導関数を作る | 28-02 `scale_fraction/ratio_power` (x+a)ᵐ/(x+b)ᵐ⁺²（比をまとめる） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける | t=x+b と置いて展開する（5。展開し切る解法なので、難易度には数えない） | $\int \frac{\left(x + 1\right)^{3}}{\left(x + 2\right)^{5}}\,dx=\frac{\left(x + 1\right)^{4}}{4 \left(x + 2\right)^{4}}+C$ |
| 分母と分子を割って導関数を作る | 28-05 `scale_fraction/numerator_match` ((n−1)xⁿ−a)/(xⁿ⁺¹+ax)（x² で割る） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f'/f の公式（log|f|）を使う |  | $\int \frac{2 x^{3} - 1}{x^{4} + x}\,dx=\log{\left(\left|{\frac{x^{3} + 1}{x}}\right| \right)}+C$（途中式のまま $\log{\left(\left|{x^{2} + \frac{1}{x}}\right| \right)}$ を最後に整理） |
| cos²x や eˣ でそろえて導関数を作る | 30-02 `scale_trig_exp/root_tangent` 根号を含む三角関数の式（cos²x でそろえる） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける |  | $\int \frac{\sqrt{\tan{\left(x \right)}}}{\sin{\left(x \right)} \cos{\left(x \right)}}\,dx=2 \sqrt{\tan{\left(x \right)}}+C$ |
| cos²x や eˣ でそろえて導関数を作る | 30-05 `scale_trig_exp/exp_symmetric` 指数関数の分数（対称な形にそろえる） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f'/f の公式（log|f|）を使う |  | $\int \frac{e^{2 x} - 1}{e^{2 x} + 1}\,dx=\log{\left(e^{x} + e^{- x} \right)}+C$ |
| cos²x や eˣ でそろえて導関数を作る | 30-06 `scale_trig_exp/exp_sum_square` 1/(aeˣ+be⁻ˣ)²（e²ˣ を掛ける） | 10 | 掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける |  | $\int \frac{1}{\left(e^{x} + e^{- x}\right)^{2}}\,dx=- \frac{1}{2 e^{2 x} + 2}+C$ |
| 足して引く・相方と組にする | 31-01 `add_subtract/exp_denominator` 分子に分母の形を足して引く（eˣ を含む分母） | 8 | 足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う |  | $\int \frac{x}{x + e^{x} + 1}\,dx=x - \log{\left(\left|{x + e^{x} + 1}\right| \right)}+C$ |
| 足して引く・相方と組にする | 31-02 `add_subtract/one_minus_power` (a−xⁿ)/(x(xⁿ+a)) | 8 | 足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う |  | $\int \frac{1 - x^{3}}{x \left(x^{3} + 1\right)}\,dx=\log{\left(\left|{x}\right| \right)} - \frac{2 \log{\left(\left|{x^{3} + 1}\right| \right)}}{3}+C$ |
| 足して引く・相方と組にする | 31-03 `add_subtract/sine_cosine_fraction` sin x と cos x の分数（分母と導関数に分ける） | 8 | 足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う |  | $\int \frac{2 \cos{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=x + \log{\left(\left|{\sin{\left(x \right)} + \cos{\left(x \right)}}\right| \right)}+C$ |
| 足して引く・相方と組にする | 31-04 `add_subtract/sine_over_sum` sin x/(sin x+cos x)（相方の積分と組にする） | 9 | 相方の積分と組にする、f'/f の公式（log|f|）を使う |  | $\int \frac{\sin{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=\frac{x}{2} - \frac{\log{\left(\left|{\sin{\left(x \right)} + \cos{\left(x \right)}}\right| \right)}}{2}+C$ |
| 足して引く・相方と組にする | 31-05 `add_subtract/quartic_over_quadratic` (1±x)⁴/(x²+1) | 9 | 足して引いて、分子を分母や導関数にそろえる、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{1} \frac{\left(1 - x\right)^{4}}{x^{2} + 1}\,dx=\frac{10}{3} - \pi$ |
| 足して引く・相方と組にする | 31-06 `add_subtract/famous_pi` x⁴(1−x)⁴/(x²+1) | 10 | 多項式の割り算をする、足して引いて、分子を分母や導関数にそろえる、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{1} \frac{x^{4} \left(1 - x\right)^{4}}{x^{2} + 1}\,dx=\frac{22}{7} - \pi$ |
| xˣ などの微分の逆向き | 34-01 `function_power/self_power` xˣ などの微分の逆向き | 10 | f(x) の g(x) 乗を、e の g(x) log f(x) 乗と書く、f(g(x))g'(x) の形を見つける |  | $\int \left(\log{\left(x \right)} + 1\right) e^{x \log{\left(x \right)}}\,dx=e^{x \log{\left(x \right)}}+C$ |

## Lv3（スコア 11〜14）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-05 `exp_product/times_x` 指数が x を含む式の x 倍の微分の逆向き | 11 | 展開・項の分割をする、式の中から x や eˣ の累乗をくくり出す、f(g(x))g'(x) の形を見つける、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(x + 1 - \frac{1}{x}\right) e^{x + \frac{1}{x}}\,dx=x e^{x + \frac{1}{x}}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-01 `exp_product/rational` eˣ×有理関数（h+h' の形にする） | 12 | 足して引いて、分子を分母や導関数にそろえる、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{\left(x^{2} + 1\right) e^{x}}{\left(x + 1\right)^{2}}\,dx=\frac{\left(x - 1\right) e^{x}}{x + 1}+C$ |
| 指数×三角関数（同型出現） | 03-04 `exp_trig_cyclic/times_x` x e^{ax}sin bx・x e^{ax}cos bx | 13 | 部分積分をする、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、展開・項の分割をする |  | $\int x e^{x} \sin{\left(x \right)}\,dx=\frac{\left(x \sin{\left(x \right)} - x \cos{\left(x \right)} + \cos{\left(x \right)}\right) e^{x}}{2}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-06 `exp_product/trig_exponent` 指数が三角関数の積の微分の逆向き | 13 | 加法定理で被積分関数を変形する、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(1 - \sin{\left(2 x \right)}\right) e^{\tan{\left(x \right)}}\,dx=e^{\tan{\left(x \right)}} \cos^{2}{\left(x \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-08 `one_variable_trig/tan_homog_partial` 分母が sin x と cos x の2次式 | 11 | t=tan x と置く（sin²x・cos²x の式）、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\left(\sin{\left(x \right)} + 2 \cos{\left(x \right)}\right) \sin{\left(x \right)}}\,dx=\frac{\log{\left(\left|{\frac{\tan{\left(x \right)}}{\tan{\left(x \right)} + 2}}\right| \right)}}{2}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-15 `one_variable_trig/sin_double_partial` sin 2x と sin x・cos x の2次の分母 | 11 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{\sin{\left(2 x \right)}}{\left(\sin{\left(x \right)} + 1\right)^{2}}\,dx=2 \log{\left(\sin{\left(x \right)} + 1 \right)} + \frac{2}{\sin{\left(x \right)} + 1}+C$ |
| 奇数乗・逆数の三角関数 | 07-08 `trig_odd_power/conjugate_sum` sin²x/(1+sin x+cos x)（1を引いた式を掛ける） | 12 | 分母の共役を掛ける、因数分解と sin²x+cos²x=1 で式をまとめる、展開・項の分割をする、f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{\sin^{2}{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\frac{\log{\left(\sin{\left(x \right)} + 1 \right)}}{2} - \frac{\sin{\left(x \right)}}{2} - \frac{\cos{\left(x \right)}}{2}+C$ |
| 奇数乗・逆数の三角関数 | 07-09 `trig_odd_power/double_angle_tangent` tan x/(a±cos 2x)（t=tan x） | 12 | t=tan x と置く（sin²x・cos²x の式）、加法定理で被積分関数を変形する、f'/f の公式（log|f|）を使う |  | $\int \frac{\tan{\left(x \right)}}{2 - \cos{\left(2 x \right)}}\,dx=\frac{\log{\left(3 \tan^{2}{\left(x \right)} + 1 \right)}}{6}+C$ |
| 半角置換 t=tan(x/2) | 08-02 `half_angle/with_tangent` tan置換に続く | 12 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\cos{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$（ヒント：$t=\tan\frac{x}{2}$ と置いて分数式にし、続けて $t=a\tan\theta$ と置く） |
| 三角関数の式を1つの文字の式に戻す | 41-06 `one_variable_trig/tan_homog_repeated` sin x/(cos x (sin x+a cos x)²) | 12 | t=tan x と置く（sin²x・cos²x の式）、重複因数を含む部分分数に分解する |  | $\int \frac{\sin{\left(x \right)}}{\left(\sin{\left(x \right)} + 2 \cos{\left(x \right)}\right)^{2} \cos{\left(x \right)}}\,dx=\log{\left(\left|{\tan{\left(x \right)} + 2}\right| \right)} + \frac{2}{\tan{\left(x \right)} + 2}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-07 `one_variable_trig/tan_homog_divide_partial` 分子が sin²x で分母に cos²x を含む形 | 12 | t=tan x と置く（sin²x・cos²x の式）、多項式の割り算をする、異なる一次因数の部分分数に分解する |  | $\int \frac{\sin^{2}{\left(x \right)}}{\left(\sin^{2}{\left(x \right)} - 4 \cos^{2}{\left(x \right)}\right) \cos^{2}{\left(x \right)}}\,dx=\log{\left(\left|{\frac{\tan{\left(x \right)} - 2}{\tan{\left(x \right)} + 2}}\right| \right)} + \tan{\left(x \right)}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-12 `one_variable_trig/sum_double_divide` cos 2x/(sin x+cos x の式)（割り算する） | 12 | 加法定理で被積分関数を変形する、t=sin x+cos x と置く、多項式の割り算をする |  | $\int \frac{\cos{\left(2 x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)} - 1}\,dx=\log{\left(\left|{\sin{\left(x \right)} + \cos{\left(x \right)} - 1}\right| \right)} + \sin{\left(x \right)} + \cos{\left(x \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-11 `trig_odd_power/tangent_factor` tan x の分数式（分子から tan²x+1 をくくり出す） | 13 | 因数分解と sin²x+cos²x=1 で式をまとめる、t=tan x と置く（sin²x・cos²x の式）、多項式の割り算をする、基本公式を当てはめる |  | $\int \frac{\tan^{3}{\left(x \right)} + \tan{\left(x \right)}}{\tan^{2}{\left(x \right)} + 2}\,dx=\frac{\log{\left(\tan^{2}{\left(x \right)} + 2 \right)}}{2}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-02 `one_variable_trig/tan_poly_divide` tan x の式を展開した分数（割り算する） | 13 | 因数分解と sin²x+cos²x=1 で式をまとめる、t=tan x と置く（sin²x・cos²x の式）、多項式の割り算をする |  | $\int \frac{\tan^{3}{\left(x \right)} - \tan^{2}{\left(x \right)} + \tan{\left(x \right)} - 1}{\tan^{2}{\left(x \right)}}\,dx=\log{\left(\left|{\tan{\left(x \right)}}\right| \right)} + \frac{1}{\tan{\left(x \right)}}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-17 `one_variable_trig/half_angle_partial` 1/(a sin x+b cos x+c)（分母が因数分解できる） | 13 | t=tan(x/2) と置く、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{2 \sin{\left(x \right)} + \cos{\left(x \right)} + 2}\,dx=\log{\left(\left|{\frac{\tan{\left(\frac{x}{2} \right)} + 1}{\tan{\left(\frac{x}{2} \right)} + 3}}\right| \right)}+C$ |
| 半角置換 t=tan(x/2) | 08-03 `half_angle/sine_tangent` 1/(2+sin x)（平方完成とtan置換に続く） | 14 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\sin{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$（ヒント：$t=\tan\frac{x}{2}$ と置き、分母の2次式を平方完成する） |
| 三角関数の式を1つの文字の式に戻す | 41-09 `one_variable_trig/tan_double_partial` 分母が sin 2x と cos 2x の1次式 | 14 | 加法定理で被積分関数を変形する、t=tan x と置く（sin²x・cos²x の式）、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{2 \sin{\left(2 x \right)} + \cos{\left(2 x \right)} + 2}\,dx=\frac{\log{\left(\left|{\frac{\tan{\left(x \right)} + 1}{\tan{\left(x \right)} + 3}}\right| \right)}}{2}+C$ |
| x+1/x・x−1/x の置換 | 43-04 `reciprocal_form/factored_partial` 分子が x(x²−1)、分母が x² の式の分数式 | 11 | 置換して被積分関数全体を書き直す、分母に二次式を含む部分分数に分解する、f'/f の公式（log|f|）を使う | x の累乗で割り、x+1/x をまとめる（19） | $\int \frac{x^{3} - x}{\left(x^{2} + 1\right) \left(x^{4} + 3 x^{2} + 1\right)}\,dx=\log{\left(x^{2} + 1 \right)} - \frac{\log{\left(x^{4} + 3 x^{2} + 1 \right)}}{2}+C$ |
| 置換して全体を書き直す | 10-07 `substitution_rewrite/hidden_exp_quotient` e^{sin²x} を含む分数（商の微分の逆向き） | 12 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | t=sin x、u=t² と2回置換する（29） | $\int \frac{\left(\cos^{2}{\left(x \right)} + 1\right) e^{\sin^{2}{\left(x \right)}} \cos{\left(x \right)}}{\sin^{5}{\left(x \right)}}\,dx=- \frac{e^{\sin^{2}{\left(x \right)}}}{2 \sin^{4}{\left(x \right)}}+C$ |
| x+1/x・x−1/x の置換 | 43-01 `reciprocal_form/factored_direct` x の累乗で割ると x±1/x の式になる分数式 | 12 | 掛ける・割る・くくり出すことで導関数を作る、式の中から x や eˣ の累乗をくくり出す、f(g(x))g'(x) の形を見つける |  | $\int \frac{x^{5} - x}{\left(x^{4} + 1\right)^{2}}\,dx=- \frac{x^{2}}{2 x^{4} + 2}+C$ |
| 積分する側を工夫する部分積分 | 37-08 `parts_design/exp_sine_double` sin 2x と指数が三角関数の式 | 11 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、部分積分をする |  | $\int e^{\sin{\left(x \right)}} \sin{\left(2 x \right)}\,dx=\left(2 \sin{\left(x \right)} - 2\right) e^{\sin{\left(x \right)}}+C$ |
| 置換と部分積分の組み合わせ | 45-10 `substitution_parts/trig_parts` sin 2x と、sin x の式の積 | 11 | 加法定理で被積分関数を変形する、置換して被積分関数全体を書き直す、部分積分をする |  | $\int \log{\left(\sin{\left(x \right)} \right)} \sin{\left(2 x \right)}\,dx=\log{\left(\sin{\left(x \right)} \right)} \sin^{2}{\left(x \right)} - \frac{\sin^{2}{\left(x \right)}}{2}+C$ |
| 置換と部分積分の組み合わせ | 45-12 `substitution_parts/tan_parts` e^{tan x} と三角関数の積 | 11 | t=tan x と置く（sin²x・cos²x の式）、部分積分をする |  | $\int \frac{e^{\tan{\left(x \right)}} \sin{\left(x \right)}}{\cos^{3}{\left(x \right)}}\,dx=\left(\tan{\left(x \right)} - 1\right) e^{\tan{\left(x \right)}}+C$ |
| 置換と部分積分の併用 | 13-06 `parts_with_substitution/exp_quotient_square` xeˣ/(eˣ+a)² | 12 | 置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する | 積分する側に定数を足して部分積分する（12） | $\int \frac{x e^{x}}{\left(e^{x} + 1\right)^{2}}\,dx=\frac{x e^{x}}{e^{x} + 1} - \log{\left(e^{x} + 1 \right)}+C$（途中式のまま $x - \frac{x}{e^{x} + 1} - \log{\left(e^{x} + 1 \right)}$ を最後に整理） |
| 置換と部分積分の併用 | 13-08 `parts_with_substitution/log_over_quadratic_square` x log x/(x²+a)² | 12 | f(g(x))g'(x) の形を見つける、部分積分をする、足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う | 積分する側に定数を足して部分積分する（12） | $\int \frac{x \log{\left(x \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{x^{2} \log{\left(x \right)}}{2 x^{2} + 2} - \frac{\log{\left(x^{2} + 1 \right)}}{4}+C$ |
| 置換と部分積分の併用 | 13-09 `parts_with_substitution/x_sine_over_cos_squared` x sin x/cos²x（部分積分の後に 1/cos x の積分） | 12 | f(g(x))g'(x) の形を見つける、部分積分をする、sin²x+cos²x=1 で書き換える、異なる一次因数の部分分数に分解する |  | $\int \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)}}\,dx=\frac{x}{\cos{\left(x \right)}} + \frac{\log{\left(\frac{1 - \sin{\left(x \right)}}{\sin{\left(x \right)} + 1} \right)}}{2}+C$ |
| 置換と部分積分の併用 | 13-10 `parts_with_substitution/log_two_roots` log(√x+√(x+a))（定数を足した部分積分） | 12 | 部分積分をする、積分する側に都合のよい定数を足す、分母の共役を掛ける |  | $\int \log{\left(\sqrt{x} + \sqrt{x + 1} \right)}\,dx=\left(x + \frac{1}{2}\right) \log{\left(\sqrt{x} + \sqrt{x + 1} \right)} - \frac{\sqrt{x^{2} + x}}{2}+C$ |
| 置換と部分積分の組み合わせ | 45-13 `substitution_parts/trig_parts_twice` cos³x と e^{sin x} の積 | 12 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、部分積分をする、部分積分を繰り返す（追加1回ごと） |  | $\int e^{\sin{\left(x \right)}} \cos^{3}{\left(x \right)}\,dx=- \left(1 - \sin{\left(x \right)}\right)^{2} e^{\sin{\left(x \right)}}+C$ |
| 置換と部分積分の組み合わせ | 45-15 `substitution_parts/log_outside_square` log x と、分母が (x±1)³ の分数式の積 | 13 | 足して引いて、分子を分母や導関数にそろえる、掛け合わせた式のうち、積分する側を見きわめる、部分積分をする | x² で割って t=x+1/x の形を作る（19） | $\int \frac{\left(x - 1\right) \log{\left(x \right)}}{\left(x + 1\right)^{3}}\,dx=- \frac{x \log{\left(x \right)}}{\left(x + 1\right)^{2}} - \frac{1}{x + 1}+C$ |
| 隠れた形と部分積分 | 38-05 `parts_hidden/log_over_root_cube` log x と (x²+a) の 3/2 乗の逆数 | 20 | x=a tanθ と置く、sin²x+cos²x=1 で書き換える、部分積分をする、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、θ の式を x の式に戻す | 根号の中から x² をくくり出して部分積分する（30） | $\int \frac{\log{\left(x \right)}}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{x \log{\left(x \right)}}{\sqrt{x^{2} + 1}} - \log{\left(x + \sqrt{x^{2} + 1} \right)}+C$ |
| 部分分数（既約二次因数） | 16-02 `rational_quadratic_factor/cubic_sum` x³+1 の分母 | 12 | 分母に二次式を含む部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える |  | $\int_{0}^{1} \frac{1}{x^{3} + 1}\,dx=\frac{\log{\left(2 \right)}}{3} + \frac{\sqrt{3} \pi}{9}$ |
| 根号を含む式の置換 | 20-04 `root_substitution/euler` 1/√(x²+1) | 11 | t=x+√(x²+A) と置く、基本公式を当てはめる、例外や符号（指数−1・約分・絶対値）を確かめる |  | $\int \frac{1}{\sqrt{x^{2} + 1}}\,dx=\log{\left(x + \sqrt{x^{2} + 1} \right)}+C$ |
| 根号を含む式の置換 | 20-05 `root_substitution/root_square` √(x²+1)（x=(eᵗ−e^{−t})/2） | 13 | x=(eᵗ−e^{−t})/2 と置く、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる | 部分積分で同じ積分を出し、t=x+√(x²+1) と置く（19）<br>x=a tanθ と置く（17） | $\int \sqrt{x^{2} + 1}\,dx=\frac{x \sqrt{x^{2} + 1}}{2} + \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{2}+C$ |
| x=a sinθ（円の一部） | 17-06 `sine_substitution/root_quotient` √((x−a)/(b−x))（x=a+(b−a)sin²θ） | 14 | x=f(t) と置いて逆関数を外す、x=a sinθ と置く、sin²x+cos²x=1 で書き換える、次数下げ・積和の公式を使う、置換に合わせて積分区間を変える |  | $\int_{\frac{5}{4}}^{\frac{3}{2}} \frac{\sqrt{x - 1}}{\sqrt{2 - x}}\,dx=- \frac{1}{2} + \frac{\pi}{12} + \frac{\sqrt{3}}{4}$（ヒント：根号の中が 0 になる $x$ と分母が 0 になる $x$ を結ぶように、$x=a+(b-a)\sin^{2}\theta$ と置く） |
| 逆関数の定積分 | 21-01 `inverse_function_integral/polynomial_inverse` 三次関数の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、基本公式を当てはめる |  | $f(x)=x^3+x$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{2} f^{-1}(x)\,dx$、値は $\frac{5}{4}$ |
| 逆関数の定積分 | 21-02 `inverse_function_integral/sine_inverse` sin の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、端点を代入して値を整理する |  | $f(x)=\sin x\ \left(-\frac{\pi}{2}\le x\le\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{\frac{1}{2}} f^{-1}(x)\,dx$、値は $-1 + \frac{\pi}{12} + \frac{\sqrt{3}}{2}$ |
| 逆関数の定積分 | 21-05 `inverse_function_integral/exponential_inverse` (eˣ−e^{−x})/2 の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、基本公式を当てはめる、端点を代入して値を整理する |  | $f(x)=\frac{e^x-e^{-x}}{2}$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{\frac{3}{4}} f^{-1}(x)\,dx$、値は $- \frac{1}{4} + \frac{3 \log{\left(2 \right)}}{4}$ |
| 逆関数の定積分 | 21-03 `inverse_function_integral/tangent_inverse` tan の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、f'/f の公式（log|f|）を使う、端点を代入して値を整理する |  | $f(x)=\tan x\ \left(-\frac{\pi}{2}< x<\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{1} f^{-1}(x)\,dx$、値は $- \frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 逆関数の定積分 | 21-04 `inverse_function_integral/exp_product_inverse` xeˣ の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、部分積分を繰り返す（追加1回ごと） |  | $f(x)=xe^x\ (x\ge 0)$ の逆関数を $f^{-1}(x)$ とする。$\int_{0}^{e} f^{-1}(x)\,dx$、値は $-1 + e$ |
| 逆関数の定積分 | 21-06 `inverse_function_integral/inverse_pair` f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く） | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う、端点を代入して値を整理する |  | $\int_0^1 e^{x^2}\,dx+\int_1^e \sqrt{\log x}\,dx$、値は $e$ |
| 区間の反転（King property） | 25-01 `interval_reversal/sum_to_one_exp` 1/(1+eˣ) の対称区間 | 11 | f(x)+f(−x) が一定になる組を作る、端点を代入して値を整理する |  | $\int_{-2}^{2} \frac{1}{e^{x} + 1}\,dx=2$（ヒント：$x=-t$ と置いた式をもとの積分と足すと、分母が約分できる） |
| 区間の反転（King property） | 25-02 `interval_reversal/complementary_trig` sinⁿ/(sinⁿ+cosⁿ) | 11 | x=a+b−t と置いて元の積分と比べる、基本公式を当てはめる |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin^{3}{\left(x \right)} + \cos^{3}{\left(x \right)}}\,dx=\frac{\pi}{4}$（ヒント：$x=\frac{\pi}{2}-t$ と置いた式をもとの積分と足すと、分子が分母と等しくなる） |
| 区間の反転（King property） | 25-18 `interval_reversal/complementary_general` g/(g+h) の形（区間の反転） | 11 | x=a+b−t と置いて元の積分と比べる |  | $\int_{2}^{4} \frac{\sqrt{\log{\left(9 - x \right)}}}{\sqrt{\log{\left(9 - x \right)}} + \sqrt{\log{\left(x + 3 \right)}}}\,dx=1$ |
| 区間の反転（King property） | 25-20 `interval_reversal/exponent_sign` 1/(1+e の g(x) 乗)（和が一になる組） | 11 | f(x)+f(−x) が一定になる組を作る |  | $\int_{0}^{2 \pi} \frac{1}{e^{\sin{\left(x \right)}} + 1}\,dx=\pi$ |
| 逆数による置換 | 26-01 `reciprocal_substitution/log_vanish` log x/(1+x²) が0になる | 12 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える |  | $\int_{\frac{1}{2}}^{2} \frac{\log{\left(x \right)}}{x^{2} + 1}\,dx=0$（ヒント：$x=\frac{1}{t}$ と置くと、もとの積分の符号を変えたものになる） |
| 逆数による置換 | 26-07 `reciprocal_substitution/sign_change` x=1/t で符号が反対になる定積分 | 12 | x=1/t と置いて元の積分と比べる |  | $\int_{\frac{1}{2}}^{2} \frac{\sin{\left(x - \frac{1}{x} \right)}}{x}\,dx=0$ |
| 区間の反転（King property） | 25-03 `interval_reversal/x_times_trig_power` x×sin の累乗（区間の反転） | 13 | x=a+b−t と置いて元の積分と比べる、sin²x+cos²x=1 で書き換える |  | $\int_{0}^{\pi} x \sin^{3}{\left(x \right)}\,dx=\frac{2 \pi}{3}$ |
| 区間の反転（King property） | 25-07 `interval_reversal/sum_to_one_trig` sin²x・cos²x と 1/(1+eˣ)（次数下げに続く） | 13 | f(x)+f(−x) が一定になる組を作る、次数下げ・積和の公式を使う、端点を代入して値を整理する |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \frac{\cos^{2}{\left(x \right)}}{e^{x} + 1}\,dx=\frac{\pi}{4}$（ヒント：$x=-t$ と置いた式をもとの積分と足すと、$1+e^{x}$ が約分できる） |
| 区間の反転（King property） | 25-10 `interval_reversal/x_over_sine` x/(1+sin x)（反転と半角の公式） | 13 | x=a+b−t と置いて元の積分と比べる、次数下げ・積和の公式を使う、一次式の合成を戻す、端点を代入して値を整理する |  | $\int_{0}^{\pi} \frac{x}{\sin{\left(x \right)} + 1}\,dx=\pi$（ヒント：$x=\pi-t$ と置いた式をもとの積分と足して、分子の $x$ を消す） |
| 区間の反転（King property） | 25-19 `interval_reversal/tangent_power` tan x の累乗を含む分数（区間の反転） | 13 | x=a+b−t と置いて元の積分と比べる、sin²x+cos²x=1 で書き換える |  | $\int_{\frac{\pi}{6}}^{\frac{\pi}{3}} \frac{1}{\sqrt{\tan{\left(x \right)}} + 1}\,dx=\frac{\pi}{12}$ |
| 区間の反転（King property） | 25-09 `interval_reversal/complementary_cubic` sin³x/(sin x+cos x)（反転して約分） | 14 | x=a+b−t と置いて元の積分と比べる、因数分解して約分する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=- \frac{1}{4} + \frac{\pi}{4}$（ヒント：$x=\frac{\pi}{2}-t$ と置いた式をもとの積分と足し、3乗の和を因数分解して約分する） |
| 積分の漸化式 | 27-02 `integral_reduction/wallis_even` sinⁿx（偶数次） | 11 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{2}} \sin^{6}{\left(x \right)}\,dx=\frac{5 \pi}{32}$（ヒント：指数を $n$ とした積分を部分積分して、漸化式を作る） |
| 積分の漸化式 | 27-03 `integral_reduction/wallis_odd` cosⁿx（奇数次） | 11 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{2}} \cos^{7}{\left(x \right)}\,dx=\frac{16}{35}$（ヒント：指数を $n$ とした積分を部分積分して、漸化式を作る） |
| 積分の漸化式 | 27-04 `integral_reduction/poly_exp_n` xⁿeˣ（Iₙ=e−nIₙ₋₁） | 11 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する |  | $\int_{0}^{1} x^{4} e^{x}\,dx=-24 + 9 e$（ヒント：指数を $n$ とした積分を部分積分して、漸化式を作る） |
| 積分の漸化式 | 27-06 `integral_reduction/one_plus_trig` (1+sin x)ⁿ・(1+cos x)ⁿ（半角の公式の後に漸化式） | 13 | 次数下げ・積和の公式を使う、部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する | 展開して、対称性で奇数乗の項を消す（7。2乗と3乗のときは、これが主解法） | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(\sin{\left(x \right)} + 1\right)^{3}\,dx=\frac{5 \pi}{2}$（ヒント：$1+\cos x=2\cos^{2}\frac{x}{2}$ を使う。$\sin x$ は $\cos\left(\frac{\pi}{2}-x\right)$ と書く） |
| 分母と分子を割って導関数を作る | 28-04 `scale_fraction/quotient_square` (a−x²)/(x²+bx+a)²（x² で割る） | 12 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける |  | $\int \frac{1 - x^{2}}{\left(x^{2} + x + 1\right)^{2}}\,dx=\frac{x}{x^{2} + x + 1}+C$（途中式のまま $\frac{1}{x + 1 + \frac{1}{x}}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-02 `scale_radical/one_over_power` (xⁿ+a) の分数乗の逆数（xⁿ をくくり出す） | 12 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける | x=√a tanθ と置く（8。根号の中が x²+a のときは、これが主解法） | $\int \frac{1}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{x}{\sqrt{x^{2} + 1}}+C$（途中式のまま $\frac{1}{\sqrt{1 + \frac{1}{x^{2}}}}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-03 `scale_radical/root_over_power` xⁿ+a の n乗根を xⁿ⁺² で割る | 12 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける | x=√a tanθ と置く（10。根号の中が x²+a のときは、これが主解法） | $\int \frac{\sqrt{x^{2} + 1}}{x^{4}}\,dx=- \frac{\left(x^{2} + 1\right)^{\frac{3}{2}}}{3 x^{3}}+C$（途中式のまま $- \frac{\left(1 + \frac{1}{x^{2}}\right)^{\frac{3}{2}}}{3}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-06 `scale_radical/linear_pair` 1/((x+b)√((x+a)(x+b)))（比をまとめる） | 12 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける |  | $\int \frac{1}{\sqrt{x + 1} \left(x + 2\right)^{\frac{3}{2}}}\,dx=2 \sqrt{\frac{x + 1}{x + 2}}+C$ |
| 根号からくくり出して導関数を作る | 29-07 `scale_radical/circle_pair` 1/((a±x)√(a²−x²)) | 12 | x=a sinθ と置く、分母の共役を掛ける、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、θ の式を x の式に戻す | (a−x)/(a+x) をまとめて t と置く（12） | $\int \frac{1}{\sqrt{1 - x^{2}} \left(x + 1\right)}\,dx=- \sqrt{\frac{1 - x}{x + 1}}+C$ |
| 角の差を作る | 32-01 `angle_difference/shifted_quotient` ずれた角の積の逆数（角の差を作る） | 11 | 角を差に分けて加法定理を使う、f'/f の公式（log|f|）を使う |  | $\int \frac{\sin{\left(x \right)}}{\sin{\left(x + \frac{\pi}{6} \right)}}\,dx=\frac{\sqrt{3} x}{2} - \frac{\log{\left(\left|{\sin{\left(x + \frac{\pi}{6} \right)}}\right| \right)}}{2}+C$ |
| 角の差を作る | 32-03 `angle_difference/tangent_product` tan x tan(x+α) | 11 | 角を差に分けて加法定理を使う、f'/f の公式（log|f|）を使う |  | $\int \tan{\left(x \right)} \tan{\left(x + \frac{\pi}{4} \right)}\,dx=- x + \log{\left(\left|{\frac{\cos{\left(x \right)}}{\cos{\left(x + \frac{\pi}{4} \right)}}}\right| \right)}+C$ |
| 隠れた関数とその導関数 | 33-02 `hidden_derivative/inside_product` 内側の関数とその導関数がそろった形 | 11 | 隠れた関数とその導関数を見抜く |  | $\int \frac{\left(x + 1\right) e^{x}}{\cos^{2}{\left(x e^{x} \right)}}\,dx=\tan{\left(x e^{x} \right)}+C$ |
| 隠れた関数とその導関数 | 33-03 `hidden_derivative/denominator_itself` 分母の導関数が分子にある形 | 11 | 隠れた関数とその導関数を見抜く |  | $\int \frac{x \cos{\left(x \right)}}{x \sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=\log{\left(\left|{x \sin{\left(x \right)} + \cos{\left(x \right)}}\right| \right)}+C$ |
| 隠れた関数とその導関数 | 33-09 `hidden_derivative/log_squared` log の式とその導関数の積 | 11 | 隠れた関数とその導関数を見抜く |  | $\int \frac{\log{\left(1 + \frac{1}{x} \right)}}{x \left(x + 1\right)}\,dx=- \frac{\log{\left(1 + \frac{1}{x} \right)}^{2}}{2}+C$ |
| 隠れた関数とその導関数 | 33-10 `hidden_derivative/root_sum_power` (x+√(x²+1))ⁿ/√(x²+1) | 11 | 隠れた関数とその導関数を見抜く |  | $\int \frac{\left(x + \sqrt{x^{2} + 1}\right)^{2}}{\sqrt{x^{2} + 1}}\,dx=\frac{\left(x + \sqrt{x^{2} + 1}\right)^{2}}{2}+C$ |
| 商・積の微分が隠れた置換 | 44-01 `hidden_rule_substitution/product_direct` 分母に e^{−x} を含み、eˣ を掛けると見える形 | 12 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f'/f の公式（log|f|）を使う |  | $\int \frac{x + 1}{x - e^{- x}}\,dx=\log{\left(\left|{x e^{x} - 1}\right| \right)}+C$ |

## Lv4（スコア 15〜19）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-07 `exp_product/hidden_core` 置換すると teᵗ/(t+1)² になる形 | 16 | 置換して被積分関数全体を書き直す、足して引いて、分子を分母や導関数にそろえる、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{x^{3} e^{x^{2}}}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{e^{x^{2}}}{2 x^{2} + 2}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-08 `exp_product/hidden_square_core` 置換すると eᵗ((1−t)/(1+t²))² になる形 | 16 | 置換して被積分関数全体を書き直す、足して引いて、分子を分母や導関数にそろえる、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \frac{\left(1 - \log{\left(x \right)}\right)^{2}}{\left(\log{\left(x \right)}^{2} + 1\right)^{2}}\,dx=\frac{x}{\log{\left(x \right)}^{2} + 1}+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-10 `exp_product/log_inserted` log x の式に項を足して引く形 | 16 | 置換して被積分関数全体を書き直す、足して引いて、分子を分母や導関数にそろえる、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(\log{\left(\log{\left(x \right)} \right)} + \frac{1}{\log{\left(x \right)}^{2}}\right)\,dx=x \left(\log{\left(\log{\left(x \right)} \right)} - \frac{1}{\log{\left(x \right)}}\right)+C$ |
| eᵍ を含む積の微分の逆向き（g は x の式） | 35-03 `exp_product/inserted_term` 項を足して引いて eˣ(f+f') を2回作る | 18 | 足して引いて、分子を分母や導関数にそろえる、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う |  | $\int \left(\log{\left(x \right)} + \frac{1}{x^{2}}\right) e^{x}\,dx=\left(\log{\left(x \right)} - \frac{1}{x}\right) e^{x}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-13 `one_variable_trig/sum_double_partial` cos 2x/(sin x+cos x の式)（部分分数に分ける） | 15 | 加法定理で被積分関数を変形する、t=sin x+cos x と置く、異なる一次因数の部分分数に分解する |  | $\int \frac{\cos{\left(2 x \right)}}{\left(\sin{\left(x \right)} + \cos{\left(x \right)} + 1\right)^{2}}\,dx=\log{\left(\left|{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\right| \right)} + \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}+C$ |
| 三角関数の式を1つの文字の式に戻す | 41-03 `one_variable_trig/tan_poly_partial` tan x の式を展開した分数（部分分数に分ける） | 16 | 因数分解と sin²x+cos²x=1 で式をまとめる、t=tan x と置く（sin²x・cos²x の式）、異なる一次因数の部分分数に分解する |  | $\int \frac{\tan^{3}{\left(x \right)} + 2 \tan^{2}{\left(x \right)} + \tan{\left(x \right)} + 2}{\left(\tan{\left(x \right)} + 1\right) \tan{\left(x \right)}}\,dx=\log{\left(\frac{\tan^{2}{\left(x \right)}}{\left|{\tan{\left(x \right)} + 1}\right|} \right)}+C$ |
| 奇数乗・逆数の三角関数 | 07-10 `trig_odd_power/tangent_factor_definite` (tan⁴x+…)/(tan²x−a²)（分子から tan²x+1 をくくり出す） | 17 | 因数分解と sin²x+cos²x=1 で式をまとめる、t=tan x と置く（sin²x・cos²x の式）、多項式の割り算をする、異なる一次因数の部分分数に分解する、置換に合わせて積分区間を変える |  | $\int_{0}^{\frac{\pi}{4}} \frac{\tan^{4}{\left(x \right)} - \tan^{2}{\left(x \right)} - 2}{\tan^{2}{\left(x \right)} - 4}\,dx=1 - \frac{\log{\left(3 \right)}}{2}$ |
| 恒等式で形を変える | 39-07 `trig_rewrite/sum_to_product` sin 3x を掛けて和積の公式を使う | 18 | 掛ける・割る・くくり出すことで導関数を作る、加法定理で被積分関数を変形する、加法定理で被積分関数を変形する、因数分解して約分する（組み合わせ +3） |  | $\int \frac{\cos{\left(4 x \right)} + \cos{\left(5 x \right)}}{1 - 2 \cos{\left(3 x \right)}}\,dx=- \sin{\left(x \right)} - \frac{\sin{\left(2 x \right)}}{2}+C$ |
| x+1/x・x−1/x の置換 | 43-02 `reciprocal_form/factored_divide` x の累乗で割ると x±1/x の式になる分数式（割り算する） | 16 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、多項式の割り算をする（組み合わせ +3） |  | $\int \frac{x^{4} - 1}{x^{2} \left(x^{2} + x + 1\right)}\,dx=x + \log{\left(\left|{\frac{x}{x^{2} + x + 1}}\right| \right)} + \frac{1}{x}+C$ |
| x+1/x・x−1/x の置換 | 43-06 `reciprocal_form/expanded_partial` 係数が左右対称な4次の分母（部分分数に分ける） | 19 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{x^{2} - 1}{x^{4} + 4 x^{3} + 5 x^{2} + 4 x + 1}\,dx=\frac{\log{\left(\left|{\frac{x^{2} + x + 1}{x^{2} + 3 x + 1}}\right| \right)}}{2}+C$ |
| 置換して全体を書き直す | 10-05 `substitution_rewrite/reciprocal_difference` x⁴ の分母の定積分（t=x−1/x） | 20 | 掛ける・割る・くくり出すことで導関数を作る、平方完成する、置換して被積分関数全体を書き直す、x=a tanθ と置く、置換に合わせて積分区間を変える（組み合わせ +3） |  | $\int_{1}^{\frac{1}{2} + \frac{\sqrt{5}}{2}} \frac{x^{2} + 1}{x^{4} - x^{2} + 1}\,dx=\frac{\pi}{4}$ |
| x+1/x・x−1/x の置換 | 43-03 `reciprocal_form/factored_repeated` x の累乗で割ると x±1/x の式になる分数式（重複因数） | 20 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、重複因数を含む部分分数に分解する（組み合わせ +3） |  | $\int \frac{x^{4} - 1}{x \left(x^{2} + x - 1\right)^{2}}\,dx=\frac{x}{x^{2} + x - 1} + \log{\left(\left|{\frac{x^{2} + x - 1}{x}}\right| \right)}+C$ |
| 置換して全体を書き直す | 10-06 `substitution_rewrite/reciprocal_sum` x⁴ の分母（t=x±1/x と部分分数） | 21 | 掛ける・割る・くくり出すことで導関数を作る、平方完成する、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{x^{2} - 1}{x^{4} + x^{2} + 1}\,dx=\frac{\log{\left(\frac{x^{2} - x + 1}{x^{2} + x + 1} \right)}}{2}+C$ |
| x+1/x・x−1/x の置換 | 43-05 `reciprocal_form/expanded_square` 係数が左右対称な4次の分母（平方になる） | 21 | 掛ける・割る・くくり出すことで導関数を作る、根号や分母の中を平方の形にする、f(g(x))g'(x) の形を見つける（組み合わせ +3） |  | $\int \frac{x^{2} + 1}{x^{4} + 2 x^{3} - x^{2} - 2 x + 1}\,dx=- \frac{x}{x^{2} + x - 1}+C$ |
| 部分積分で打ち消す | 36-01 `cancel_by_parts/exp_remainder` 求まらない積分を部分積分で打ち消す | 15 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、求まらない積分どうしを部分積分で打ち消す |  | $\int \frac{\left(x \cos^{3}{\left(x \right)} - \sin{\left(x \right)}\right) e^{\sin{\left(x \right)}}}{\cos^{2}{\left(x \right)}}\,dx=\left(x - \frac{1}{\cos{\left(x \right)}}\right) e^{\sin{\left(x \right)}}+C$ |
| 積分する側を工夫する部分積分 | 37-05 `parts_design/simple_log_derivative` 導関数が簡単になる log の部分積分 | 15 | 部分積分をする、隠れた関数とその導関数を見抜く |  | $\int \log{\left(\frac{\sin{\left(x \right)} + 1}{\cos{\left(x \right)}} \right)} \cos{\left(x \right)}\,dx=\log{\left(\frac{\sin{\left(x \right)} + 1}{\cos{\left(x \right)}} \right)} \sin{\left(x \right)} + \log{\left(\cos{\left(x \right)} \right)}+C$ |
| 隠れた形と部分積分 | 38-02 `parts_hidden/log_tangent_square` log(tan x)/(sin x+a cos x)² | 15 | t=tan x と置く（sin²x・cos²x の式）、部分積分をする、異なる一次因数の部分分数に分解する | 積分する側に定数を足して部分積分する（15） | $\int \frac{\log{\left(\tan{\left(x \right)} \right)}}{\left(\sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}}\,dx=- \log{\left(\tan{\left(x \right)} + 1 \right)} + \frac{\log{\left(\tan{\left(x \right)} \right)} \sin{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}+C$ |
| 置換と部分積分の組み合わせ | 45-11 `substitution_parts/sum_parts` cos 2x と sin x+cos x の式の積 | 15 | 加法定理で被積分関数を変形する、t=sin x+cos x と置く、部分積分をする |  | $\int e^{\sin{\left(x \right)} + \cos{\left(x \right)}} \cos{\left(2 x \right)}\,dx=\left(\sin{\left(x \right)} + \cos{\left(x \right)} - 1\right) e^{\sin{\left(x \right)} + \cos{\left(x \right)}}+C$ |
| 積分する側を工夫する部分積分 | 37-07 `parts_design/sum_square` x/(sin x+cos x)² | 17 | t=tan x と置く（sin²x・cos²x の式）、部分積分をする、足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う | 積分する側に定数を足して部分積分する（17） | $\int \frac{x}{\left(\sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}}\,dx=\frac{x \left(\sin{\left(x \right)} - \cos{\left(x \right)}\right)}{2 \sin{\left(x \right)} + 2 \cos{\left(x \right)}} + \frac{\log{\left(\left|{\sin{\left(x \right)} + \cos{\left(x \right)}}\right| \right)}}{2}+C$ |
| 隠れた形と部分積分 | 38-06 `parts_hidden/root_log_over_cube` log(x+√(x²+1)) と (x²+1) の 3/2 乗の逆数 | 18 | 置換して被積分関数全体を書き直す、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う、部分積分をする、足して引いて、分子を分母や導関数にそろえる、f'/f の公式（log|f|）を使う | 1/(x²+1) の 3/2 乗を積分して部分積分する（32） | $\int \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{x \log{\left(x + \sqrt{x^{2} + 1} \right)}}{\sqrt{x^{2} + 1}} - \frac{\log{\left(x^{2} + 1 \right)}}{2}+C$ |
| 隠れた形と部分積分 | 38-16 `parts_hidden/log_over_square_partner` x log(x+1)/(x²+1)² | 18 | f(g(x))g'(x) の形を見つける、部分積分をする、相方の積分と組にする、f'/f の公式（log|f|）を使う、x=a tanθ と置く |  | $\int_{0}^{1} \frac{x \log{\left(x + 1 \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=- \frac{\log{\left(2 \right)}}{8} + \frac{\pi}{16}$ |
| 置換と部分積分の組み合わせ | 45-02 `substitution_parts/exp_hidden` xeˣ・x log x を中にもつ式 | 19 | 隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする |  | $\int x \left(x + 1\right) e^{x e^{x} + 2 x}\,dx=\left(x e^{x} - 1\right) e^{x e^{x}}+C$ |
| 置換と部分積分の組み合わせ | 45-04 `substitution_parts/reciprocal_parts` x+1/x・x−1/x を中にもつ式 | 19 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、部分積分をする（組み合わせ +3） |  | $\int \frac{\left(x^{4} - 1\right) e^{x + \frac{1}{x}}}{x^{3}}\,dx=\left(x - 1 + \frac{1}{x}\right) e^{x + \frac{1}{x}}+C$ |
| 根号を含む式の置換 | 20-10 `root_substitution/root_over_square` √(x²+a)/x²（部分積分の後に t=x+√(x²+a)） | 15 | 部分積分をする、t=x+√(x²+A) と置く、基本公式を当てはめる |  | $\int \frac{\sqrt{x^{2} + 1}}{x^{2}}\,dx=\log{\left(x + \sqrt{x^{2} + 1} \right)} - \frac{\sqrt{x^{2} + 1}}{x}+C$ |
| 根号の中を平方の形にする | 40-04 `root_of_square/nested_half` √(x±√(x²−1))（2倍して二重根号を外す） | 16 | 式の中から x や eˣ の累乗をくくり出す、足して引いて、分子を分母や導関数にそろえる、根号や分母の中を平方の形にする |  | $\int \sqrt{x + \sqrt{x^{2} - 1}}\,dx=\frac{\sqrt{2} \left(\left(x - 1\right)^{\frac{3}{2}} + \left(x + 1\right)^{\frac{3}{2}}\right)}{3}+C$ |
| 根号を含む式の置換 | 20-11 `root_substitution/root_conjugate` 1/(1+√(x²+1))（共役・部分積分・t=x+√(x²+1)） | 20 | 分母の共役を掛ける、展開・項の分割をする、部分積分をする、t=x+√(x²+A) と置く |  | $\int \frac{1}{\sqrt{x^{2} + 1} + 1}\,dx=- \frac{x}{\sqrt{x^{2} + 1} + 1} + \log{\left(x + \sqrt{x^{2} + 1} \right)}+C$ |
| 区間の反転（King property） | 25-04 `interval_reversal/king_log` log(1+tan x) | 19 | x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{4}} \log{\left(\tan{\left(x \right)} + 1 \right)}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$（ヒント：$x=\frac{\pi}{4}-t$ と置き、加法定理で $1+\tan x$ を書き直す） |
| 区間の反転（King property） | 25-08 `interval_reversal/sum_to_one_tangent` 1/((1+eˣ)(x²+a²))（tan置換に続く） | 19 | f(x)+f(−x) が一定になる組を作る、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{-1}^{1} \frac{1}{\left(x^{2} + 1\right) \left(e^{x} + 1\right)}\,dx=\frac{\pi}{4}$（ヒント：$x=-t$ と置いた式をもとの積分と足すと、$1+e^{x}$ が約分できる） |
| 逆数による置換 | 26-02 `reciprocal_substitution/rational_pair` x³ を含む分母の組 | 20 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{\frac{\sqrt{3}}{3}}^{\sqrt{3}} \frac{1}{\left(x^{2} + 1\right) \left(x^{3} + 1\right)}\,dx=\frac{\pi}{12}$（ヒント：$x=\frac{1}{t}$ と置いた式をもとの積分と足すと、分母の因数が1つ約分できる） |
| 区間の反転（King property） | 25-05 `interval_reversal/x_weighted` x sin x/(1+cos²x) | 21 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{2}}{4}$（ヒント：$x=\pi-t$ と置いた式をもとの積分と足して、分子の $x$ を消す） |
| 逆数による置換 | 26-03 `reciprocal_substitution/difference_cos` cos(x−ab/x)（逆数の置換で導関数を作る） | 21 | x=1/t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える（組み合わせ +5） |  | $\int_{1}^{2} \cos{\left(x - \frac{2}{x} \right)}\,dx=\sin{\left(1 \right)}$（ヒント：上端と下端の積を $k$ として $x=\frac{k}{t}$ と置き、できる式と足す） |
| 区間の反転（King property） | 25-06 `interval_reversal/king_log_rational` log(1+x)/(1+x²)（tan置換のあと反転） | 22 | x=a tanθ と置く、置換に合わせて積分区間を変える、x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{\log{\left(x + 1 \right)}}{x^{2} + 1}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$（ヒント：$x=\tan\theta$ と置いた後、$\theta=\frac{\pi}{4}-t$ と置いて元の積分と比べる） |
| 区間の反転（King property） | 25-11 `interval_reversal/x_weighted_log` x sin x/(a²−cos²x)（反転・置換・部分分数） | 22 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{4 - \cos^{2}{\left(x \right)}}\,dx=\frac{\pi \log{\left(3 \right)}}{4}$（ヒント：$x=\pi-t$ と置いた式をもとの積分と足して、分子の $x$ を消す） |
| 区間の反転（King property） | 25-15 `interval_reversal/cubic_weight` (3π−2x)x²·f(sin x)（反転して3次式を定数にする） | 23 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、x=a tanθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x^{2} \left(- 2 x + 3 \pi\right) \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{4}}{4}$（ヒント：$x=\pi-t$ と置いてできる式と足し、$x$ の多項式の部分だけを計算する） |
| 区間の反転（King property） | 25-16 `interval_reversal/half_sine_root` sin(x/2)√(sin x)（反転して和を作り u=sin(x/2)−cos(x/2)） | 23 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、x=a sinθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \sin{\left(\frac{x}{2} \right)} \sqrt{\sin{\left(x \right)}}\,dx=\frac{\pi}{2}$（ヒント：$x=\pi-t$ と置いてできる式と足し、$u=\sin\frac{x}{2}-\cos\frac{x}{2}$ と置く） |
| 逆数による置換 | 26-04 `reciprocal_substitution/difference_square` 1/((x−ab/x)²+d²)（逆数の置換の後に tan 置換） | 24 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、置換して被積分関数全体を書き直す、x=a tanθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{1}^{2} \frac{1}{\left(x - \frac{2}{x}\right)^{2} + 1}\,dx=\frac{\pi}{4}$（ヒント：上端と下端の積を $k$ として $x=\frac{k}{t}$ と置き、できる式と足す） |
| 区間の反転（King property） | 25-17 `interval_reversal/sum_to_one_root` sin^{2n}x√(1+cos x)/(1+eˣ)（半角の公式と置換に続く） | 27 | f(x)+f(−x) が一定になる組を作る、偶関数・奇関数を見分ける、次数下げ・積和の公式を使う、置換して被積分関数全体を書き直す、展開・項の分割をする、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{- \pi}^{\pi} \frac{\sqrt{\cos{\left(x \right)} + 1} \sin^{2}{\left(x \right)}}{e^{x} + 1}\,dx=\frac{16 \sqrt{2}}{15}$（ヒント：$x=-t$ と置いてできる式と足し、$1+\cos x$ を半角の公式で書き換える） |
| 区間の反転（King property） | 25-22 `interval_reversal/x_double_angle` x sin x cos x/(sin⁴x+cos⁴x) | 28 | x=a+b−t と置いて元の積分と比べる、因数分解と sin²x+cos²x=1 で式をまとめる、置換して被積分関数全体を書き直す、x=a tanθ と置く（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{2}} \frac{x \sin{\left(x \right)} \cos{\left(x \right)}}{\sin^{4}{\left(x \right)} + \cos^{4}{\left(x \right)}}\,dx=\frac{\pi^{2}}{16}$ |
| 積分の漸化式 | 27-07 `integral_reduction/power_root` xᵏ√(xᵐ⁻²−x²ᵐ⁻²)（x^{m/2}=sinθ の後に漸化式） | 15 | 因数分解して約分する、式の中から x や eˣ の累乗をくくり出す、x=a sinθ と置く、sin²x+cos²x=1 で書き換える、積分の漸化式を導く |  | $\int_{0}^{1} x^{3} \sqrt{- x^{4} + x}\,dx=\frac{\pi}{24}$（ヒント：根号の中から $x$ の累乗をくくり出し、根号に残る $1-x^{m}$ を $\sin\theta$ で表す） |
| 根号からくくり出して導関数を作る | 29-01 `scale_radical/outside_power` x² と根号で割る式（xⁿ を根号の外へ） | 17 | 累乗根の中から x の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける（組み合わせ +3） |  | $\int \frac{1}{x^{2} \left(x^{4} + 1\right)^{\frac{3}{4}}}\,dx=- \frac{\sqrt[4]{x^{4} + 1}}{x}+C$（途中式のまま $- \sqrt[4]{1 + \frac{1}{x^{4}}}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-04 `scale_radical/power_inside` xⁿ−x の n乗根を xⁿ⁺¹ で割る | 17 | 累乗根の中から x の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける（組み合わせ +3） |  | $\int \frac{\sqrt[4]{x^{4} - x}}{x^{5}}\,dx=\frac{4 \left(1 - \frac{1}{x^{3}}\right)^{\frac{5}{4}}}{15}+C$ |
| 根号からくくり出して導関数を作る | 29-05 `scale_radical/power_inside_reversed` x−xⁿ の n乗根を xⁿ⁺¹ で割る | 17 | 累乗根の中から x の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、f(g(x))g'(x) の形を見つける（組み合わせ +3） |  | $\int \frac{\sqrt[3]{- x^{3} + x}}{x^{4}}\,dx=- \frac{3 \left(-1 + \frac{1}{x^{2}}\right)^{\frac{4}{3}}}{8}+C$ |
| 分母と分子を割って導関数を作る | 28-03 `scale_fraction/trinomial_quotient` 3項の分母の累乗（x の累乗で割る） | 22 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{2 x^{3} + 3 x^{2}}{\left(x^{3} + x + 1\right)^{2}}\,dx=\frac{x^{3}}{x^{3} + x + 1}+C$ |
| 根号からくくり出して導関数を作る | 29-09 `scale_radical/quartic_over_x` (x⁴−a)/(x²√(x⁴+bx²+a))（x³ で割る） | 24 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{x^{4} - 1}{x^{2} \sqrt{x^{4} + x^{2} + 1}}\,dx=\frac{\sqrt{x^{4} + x^{2} + 1}}{x}+C$（途中式のまま $\sqrt{x^{2} + 1 + \frac{1}{x^{2}}}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-10 `scale_radical/quartic_over_cube` x³ と4次式の根号（x⁵ で割る） | 24 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{x^{2} - 1}{x^{3} \sqrt{2 x^{4} - 2 x^{2} + 1}}\,dx=\frac{\sqrt{2 x^{4} - 2 x^{2} + 1}}{2 x^{2}}+C$（途中式のまま $\frac{\sqrt{2 - \frac{2}{x^{2}} + \frac{1}{x^{4}}}}{2}$ を最後に整理） |
| 根号からくくり出して導関数を作る | 29-11 `scale_radical/multiply_inside` 掛ける式を根号の中に入れる | 24 | 式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） | t=√(2x+3) と置いて展開する（5。根号の中が 2x+3 のときだけ。展開し切る解法なので、難易度には数えない） | $\int \sqrt{2 x + 3} \left(x^{3} + x^{2}\right)\,dx=\frac{\left(2 x^{3} + 3 x^{2}\right)^{\frac{3}{2}}}{9}+C$ |
| 根号からくくり出して導関数を作る | 29-08 `scale_radical/nth_root_ratio` 2つの一次式の累乗の n乗根（比をまとめる） | 25 | 因数分解して約分する、式の中から x や eˣ の累乗をくくり出す、掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{1}{\left(x - 1\right)^{\frac{2}{3}} \left(x + 1\right)^{\frac{4}{3}}}\,dx=\frac{3 \sqrt[3]{\frac{x - 1}{x + 1}}}{2}+C$ |
| 角の差を作る | 32-02 `angle_difference/two_shifted` 1/(sin x sin(x+α)) の形 | 22 | 掛ける・割る・くくり出すことで導関数を作る、角を差に分けて加法定理を使う、f'/f の公式（log|f|）を使う（組み合わせ +3） |  | $\int \frac{1}{\sin{\left(x \right)} \sin{\left(x + \frac{\pi}{6} \right)}}\,dx=2 \log{\left(\left|{\frac{\sin{\left(x \right)}}{\sin{\left(x + \frac{\pi}{6} \right)}}}\right| \right)}+C$ |
| 隠れた関数とその導関数 | 33-06 `hidden_derivative/product_pair` 2つの因数の積の分母（対数の差に分ける） | 17 | 隠れた関数とその導関数を見抜く、足して引いて、分子を分母や導関数にそろえる |  | $\int \frac{x^{2}}{\left(x \sin{\left(x \right)} + \cos{\left(x \right)}\right) \left(x \cos{\left(x \right)} - \sin{\left(x \right)}\right)}\,dx=\log{\left(\left|{\frac{x \sin{\left(x \right)} + \cos{\left(x \right)}}{x \cos{\left(x \right)} - \sin{\left(x \right)}}}\right| \right)}+C$ |
| 隠れた関数とその導関数 | 33-11 `hidden_derivative/sum_difference` (sin x+cos x)/(a+b sin 2x)（t=sin x−cos x） | 17 | 隠れた関数とその導関数を見抜く、sin²x+cos²x=1 で書き換える、異なる一次因数の部分分数に分解する |  | $\int_{0}^{\frac{\pi}{4}} \frac{\sin{\left(x \right)} + \cos{\left(x \right)}}{16 \sin{\left(2 x \right)} + 9}\,dx=\frac{\log{\left(3 \right)}}{20}$ |
| 隠れた関数とその導関数 | 33-04 `hidden_derivative/ratio_square` g/x の導関数を作る（2乗の分母） | 22 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{1 - \log{\left(x \right)}}{\left(x + \log{\left(x \right)}\right)^{2}}\,dx=- \frac{x}{x + \log{\left(x \right)}}+C$ |
| 商・積の微分が隠れた置換 | 44-03 `hidden_rule_substitution/quotient_direct` 2つの関数の比をまとめる形 | 22 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{x \sin{\left(x \right)} + \cos{\left(x \right)}}{\left(x + \cos{\left(x \right)}\right)^{2}}\,dx=\frac{x}{x + \cos{\left(x \right)}}+C$ |
| 商・積の微分が隠れた置換 | 44-07 `hidden_rule_substitution/sum_log` 分母と分子を同じ式で割る形 | 22 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く（組み合わせ +3） |  | $\int \frac{x + 1}{x^{2} + x \log{\left(x \right)}}\,dx=\log{\left(\left|{x + \log{\left(x \right)}}\right| \right)}+C$ |
| 商・積の微分が隠れた置換 | 44-04 `hidden_rule_substitution/quotient_divide` 2つの関数の比をまとめる形（割り算する） | 23 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、多項式の割り算をする（組み合わせ +3） |  | $\int \frac{\left(x - 1\right) e^{2 x}}{x^{2} \left(x + e^{x}\right)}\,dx=\log{\left(\left|{\frac{x}{x + e^{x}}}\right| \right)} + \frac{e^{x}}{x}+C$ |
| 商・積の微分が隠れた置換 | 44-08 `hidden_rule_substitution/sum_square` 分母と分子を同じ式で割る形（分母が2乗） | 24 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、f(g(x))g'(x) の形を見つける（組み合わせ +3） |  | $\int \frac{\cos^{2}{\left(x \right)} + 1}{\left(x \cos{\left(x \right)} + \sin{\left(x \right)}\right)^{2}}\,dx=- \frac{1}{x + \tan{\left(x \right)}}+C$ |
| 隠れた関数とその導関数 | 33-01 `hidden_derivative/xexp_fraction` (x+1)/(x(xeˣ+a))（t=xeˣ を見抜く） | 26 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{x + 1}{x \left(x e^{x} + 1\right)}\,dx=\log{\left(e^{x} \left|{\frac{x}{x e^{x} + 1}}\right| \right)}+C$ |
| 隠れた関数とその導関数 | 33-05 `hidden_derivative/ratio_difference` g/x の導関数を作る（2乗の差の分母） | 26 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{1 - \log{\left(x \right)}}{x^{2} - \log{\left(x \right)}^{2}}\,dx=\frac{\log{\left(\left|{\frac{x + \log{\left(x \right)}}{x - \log{\left(x \right)}}}\right| \right)}}{2}+C$ |
| 商・積の微分が隠れた置換 | 44-02 `hidden_rule_substitution/product_partial` xeˣ・x log x などをまとめる形 | 26 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{\log{\left(x \right)} + 1}{x \left(x \log{\left(x \right)} + 1\right) \log{\left(x \right)}}\,dx=\log{\left(\left|{\frac{x \log{\left(x \right)}}{x \log{\left(x \right)} + 1}}\right| \right)}+C$ |
| 商・積の微分が隠れた置換 | 44-06 `hidden_rule_substitution/quotient_partial` 2つの関数の比をまとめる形（部分分数に分ける） | 26 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{1 - \log{\left(x \right)}}{\left(x + \log{\left(x \right)}\right) \log{\left(x \right)}}\,dx=\log{\left(\left|{\frac{\log{\left(x \right)}}{x + \log{\left(x \right)}}}\right| \right)}+C$ |
| 商・積の微分が隠れた置換 | 44-05 `hidden_rule_substitution/quotient_repeated` 2つの関数の比をまとめる形（重複因数が残る） | 27 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、重複因数を含む部分分数に分解する（組み合わせ +3） |  | $\int \frac{\left(1 - \log{\left(x \right)}\right) \log{\left(x \right)}}{x \left(x + \log{\left(x \right)}\right)^{2}}\,dx=\frac{x}{x + \log{\left(x \right)}} + \log{\left(\left|{\frac{x + \log{\left(x \right)}}{x}}\right| \right)}+C$ |

## Lv5（スコア 20〜99）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | 02-07 `product_rule_reverse/hidden_quotient` x²/(x cos x−sin x)²（隠れた微分を見つけて部分積分） | 29 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、部分積分をする、因数分解して約分する、sin²x+cos²x=1 で書き換える（組み合わせ +3） |  | $\int \frac{x^{2}}{\left(x \cos{\left(x \right)} - \sin{\left(x \right)}\right)^{2}}\,dx=\frac{x \sin{\left(x \right)} + \cos{\left(x \right)}}{x \cos{\left(x \right)} - \sin{\left(x \right)}}+C$（途中式のまま $\frac{x}{\left(x \cos{\left(x \right)} - \sin{\left(x \right)}\right) \sin{\left(x \right)}} - \frac{\cos{\left(x \right)}}{\sin{\left(x \right)}}$ を最後に整理） |
| 隠れた形と部分積分 | 38-01 `parts_hidden/log_of_inner` ∫u' log u の形を見抜く | 20 | 展開・項の分割をする、隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする | そのまま部分積分する（8。u が分数式の問題だけ） | $\int \left(x + 1\right) \left(x + \log{\left(x \right)}\right) e^{x}\,dx=x \left(x + \log{\left(x \right)} - 1\right) e^{x}+C$ |
| 置換と部分積分の組み合わせ | 45-07 `substitution_parts/exp_core` teᵗ/(1+t)² の t に xeˣ を隠した式 | 22 | 隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする、掛け合わせた式のうち、積分する側を見きわめる |  | $\int \frac{x \left(x + 1\right) e^{2 x} e^{x e^{x}}}{\left(x e^{x} + 1\right)^{2}}\,dx=\frac{e^{x e^{x}}}{x e^{x} + 1}+C$ |
| 置換と部分積分の組み合わせ | 45-09 `substitution_parts/reciprocal_exp_core` e の肩の x±1/x と、x±1/x の式の2乗の分母 | 22 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、部分積分をする、掛け合わせた式のうち、積分する側を見きわめる（組み合わせ +3） |  | $\int \frac{\left(x^{4} - 1\right) e^{x + \frac{1}{x}}}{x \left(x^{2} + x + 1\right)^{2}}\,dx=\frac{x e^{x + \frac{1}{x}}}{x^{2} + x + 1}+C$ |
| 隠れた形と部分積分 | 38-03 `parts_hidden/self_power_log` x の累乗の形で、指数にも log x を含む式 | 23 | f(x) の g(x) 乗を、e の g(x) log f(x) 乗と書く、隠れた関数とその導関数を見抜く、部分積分をする | 指数の部分を t と置いて teᵗ にする（27） | $\int x \left(\log{\left(x \right)} + 1\right) e^{x \log{\left(x \right)}} \log{\left(x \right)}\,dx=\left(x \log{\left(x \right)} - 1\right) e^{x \log{\left(x \right)}}+C$ |
| 置換と部分積分の組み合わせ | 45-05 `substitution_parts/log_inside_square` log(1+t)/t² の t に x log x・(log x)/x などを隠した式 | 23 | 隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する |  | $\int \frac{\left(\log{\left(x \right)} + 1\right) \log{\left(x \log{\left(x \right)} + 1 \right)}}{x^{2} \log{\left(x \right)}^{2}}\,dx=\log{\left(\frac{x \log{\left(x \right)}}{x \log{\left(x \right)} + 1} \right)} - \frac{\log{\left(x \log{\left(x \right)} + 1 \right)}}{x \log{\left(x \right)}}+C$ |
| 置換と部分積分の組み合わせ | 45-06 `substitution_parts/log_of_hidden` x+log x などを、xeˣ などの log と見る式 | 23 | 隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する |  | $\int \frac{\left(x + 1\right) \left(x + \log{\left(x \right)}\right) e^{x}}{\left(x e^{x} + 1\right)^{2}}\,dx=\frac{x \left(x + \log{\left(x \right)}\right) e^{x}}{x e^{x} + 1} - \log{\left(x e^{x} + 1 \right)}+C$ |
| 置換と部分積分の組み合わせ | 45-08 `substitution_parts/reciprocal_log` log(x±1/x) と、x±1/x の式の2乗の分母 | 23 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{\left(x^{2} - 1\right) \log{\left(\frac{x^{2} + 1}{x} \right)}}{\left(x^{2} + x + 1\right)^{2}}\,dx=- \frac{x \log{\left(\frac{x^{2} + 1}{x} \right)}}{x^{2} + x + 1} + \log{\left(\frac{x^{2} + 1}{x^{2} + x + 1} \right)}+C$ |
| 置換と部分積分の組み合わせ | 45-14 `substitution_parts/log_outside` log x と、分数式の微分になる式の積 | 23 | 掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、部分積分をする、異なる一次因数の部分分数に分解する（組み合わせ +3） |  | $\int \frac{\left(x^{2} - 1\right) \log{\left(x \right)}}{4 x^{4} + 20 x^{3} + 33 x^{2} + 20 x + 4}\,dx=- \frac{x \log{\left(x \right)}}{4 x^{2} + 10 x + 4} + \frac{\log{\left(\left|{\frac{2 x + 1}{x + 2}}\right| \right)}}{6}+C$ |
| 隠れた形と部分積分 | 38-10 `parts_hidden/king_square_weight` x² cos x/(1+sin x)² | 24 | f(g(x))g'(x) の形を見つける、部分積分をする、x=a+b−t と置いて元の積分と比べる、次数下げ・積和の公式を使う（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x^{2} \cos{\left(x \right)}}{\left(\sin{\left(x \right)} + 1\right)^{2}}\,dx=- \pi^{2} + 2 \pi$ |
| 隠れた形と部分積分 | 38-04 `parts_hidden/self_power_quotient` 指数の部分を t と置いて teᵗ/(t+1)² にする | 27 | f(x) の g(x) 乗を、e の g(x) log f(x) 乗と書く、隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする |  | $\int \frac{x \left(\log{\left(x \right)} + 1\right) e^{x \log{\left(x \right)}} \log{\left(x \right)}}{\left(x \log{\left(x \right)} + 1\right)^{2}}\,dx=\frac{e^{x \log{\left(x \right)}}}{x \log{\left(x \right)} + 1}+C$ |
| 隠れた形と部分積分 | 38-09 `parts_hidden/power_log_root` xⁿ+1 の n乗根と log の積 | 30 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする（組み合わせ +3） |  | $\int \frac{\sqrt{x^{2} + 1} \left(- 2 \log{\left(x \right)} + \log{\left(x^{2} + 1 \right)}\right)}{x^{4}}\,dx=\frac{\left(1 + \frac{1}{x^{2}}\right)^{\frac{3}{2}} \left(2 - 3 \log{\left(1 + \frac{1}{x^{2}} \right)}\right)}{9}+C$ |
| 置換と部分積分の組み合わせ | 45-03 `substitution_parts/quotient_parts` 2つの関数の比を中にもつ式 | 30 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、置換して被積分関数全体を書き直す、部分積分をする（組み合わせ +3） |  | $\int \frac{\left(1 - \log{\left(x \right)}\right) \log{\left(\frac{\log{\left(x \right)}}{x} \right)}}{x^{2}}\,dx=\frac{\left(\log{\left(\frac{\log{\left(x \right)}}{x} \right)} - 1\right) \log{\left(x \right)}}{x}+C$ |
| 隠れた形と部分積分 | 38-14 `parts_hidden/king_quotient` ∫x V′（V は p/(p+q) の形） | 31 | 隠れた関数とその導関数を見抜く、部分積分をする、x=a+b−t と置いて元の積分と比べる（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{2}} \frac{x}{\left(\sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}}\,dx=\frac{\pi}{4}$ |
| 隠れた形と部分積分 | 38-07 `parts_hidden/weighted_root_log` x log(x+√(x²+1))/(x²+1)² | 32 | f(g(x))g'(x) の形を見つける、部分積分をする、隠れた関数とその導関数を見抜く、掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す（組み合わせ +3） |  | $\int \frac{x \log{\left(x + \sqrt{x^{2} + 1} \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{x}{2 \sqrt{x^{2} + 1}} - \frac{\log{\left(x + \sqrt{x^{2} + 1} \right)}}{2 x^{2} + 2}+C$ |
| 隠れた形と部分積分 | 38-08 `parts_hidden/x_log_over_root_cube` x log x と (x²+1) の 3/2 乗の逆数 | 32 | f(g(x))g'(x) の形を見つける、部分積分をする、掛ける・割る・くくり出すことで導関数を作る、置換して被積分関数全体を書き直す、t=x+√(x²+A) と置く（組み合わせ +3） |  | $\int \frac{x \log{\left(x \right)}}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=- \log{\left(\frac{\sqrt{x^{2} + 1} + 1}{x} \right)} - \frac{\log{\left(x \right)}}{\sqrt{x^{2} + 1}}+C$ |
| 隠れた形と部分積分 | 38-15 `parts_hidden/king_tangent_weight` x/(cos x(sin x+cos x)) | 34 | 隠れた関数とその導関数を見抜く、部分積分をする、x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{4}} \frac{x}{\left(\sin{\left(x \right)} + \cos{\left(x \right)}\right) \cos{\left(x \right)}}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 隠れた形と部分積分 | 38-11 `parts_hidden/king_square_rational` x²V′（V は sin x と cos²x の分数式） | 38 | 隠れた関数とその導関数を見抜く、部分積分をする、x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、x=a tanθ と置く（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x^{2} \left(3 - \cos^{2}{\left(x \right)}\right) \cos{\left(x \right)}}{\left(\cos^{2}{\left(x \right)} + 1\right)^{2}}\,dx=- \frac{\pi^{2}}{2}$ |
| 隠れた形と部分積分 | 38-12 `parts_hidden/king_square_partial` x²V′（部分分数に続く） | 39 | 隠れた関数とその導関数を見抜く、部分積分をする、x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x^{2} \left(\cos^{2}{\left(x \right)} + 2\right) \cos{\left(x \right)}}{\left(4 - \cos^{2}{\left(x \right)}\right)^{2}}\,dx=- \frac{\pi \log{\left(3 \right)}}{2}$ |
| 逆数による置換 | 26-05 `reciprocal_substitution/log_weight` (x²−1)log x と、xⁿ+1 を含む分母 | 22 | x=1/t と置いて元の積分と比べる、展開・項の分割をする、部分積分をする、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{e^{-1}}^{e} \frac{\left(x^{2} - 1\right) \log{\left(x \right)}}{x^{2} \left(x^{3} + 1\right)}\,dx=\frac{2}{e}$（ヒント：$x=\frac{1}{t}$ と置いた式をもとの積分と足すと、分母の因数が1つ約分できる） |
| 区間の反転（King property） | 25-12 `interval_reversal/king_log_factored` x sin x·log(a²−cos²x)（反転・置換・部分積分） | 24 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、部分積分をする、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} x \log{\left(4 - \cos^{2}{\left(x \right)} \right)} \sin{\left(x \right)}\,dx=\pi \left(-2 + 3 \log{\left(3 \right)}\right)$（ヒント：$x=\pi-t$ と置いた式をもとの積分と足して、分子の $x$ を消す） |
| 区間の反転（King property） | 25-14 `interval_reversal/log_rational_square` x²log(x+1)/(x²+1)²（部分積分の後に区間の反転） | 24 | 部分積分をする、x=a+b−t と置いて元の積分と比べる、x=a tanθ と置く、展開・項の分割をする、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{x^{2} \log{\left(x + 1 \right)}}{\left(x^{2} + 1\right)^{2}}\,dx=- \frac{3 \log{\left(2 \right)}}{8} + \frac{\pi \log{\left(2 \right)}}{16} + \frac{\pi}{16}$（ヒント：$\frac{x}{(x^{2}+1)^{2}}$ を積分する側にして部分積分し、残った積分で $x=\frac{1-t}{1+t}$ と置く） |
| 逆数による置換 | 26-06 `reciprocal_substitution/log_square_weight` (x²+1)(log x)² と、xⁿ+1 を含む分母 | 24 | x=1/t と置いて元の積分と比べる、展開・項の分割をする、部分積分をする、部分積分を繰り返す（追加1回ごと）、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{e^{-1}}^{e} \frac{\left(x^{2} + 1\right) \log{\left(x \right)}^{2}}{x^{2} \left(x^{3} + 1\right)}\,dx=e - \frac{5}{e}$（ヒント：$x=\frac{1}{t}$ と置いた式をもとの積分と足すと、分母の因数が1つ約分できる） |
| 区間の反転（King property） | 25-13 `interval_reversal/king_log_tangent` x sin x·log(cos²x+a)（反転・置換・部分積分・tan置換） | 28 | x=a+b−t と置いて元の積分と比べる、置換して被積分関数全体を書き直す、部分積分をする、多項式の割り算をする、x=a tanθ と置く、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} x \log{\left(\cos^{2}{\left(x \right)} + 1 \right)} \sin{\left(x \right)}\,dx=- 2 \pi + \pi \log{\left(2 \right)} + \frac{\pi^{2}}{2}$（ヒント：$x=\pi-t$ と置いた式をもとの積分と足して、分子の $x$ を消す） |
| 隠れた関数とその導関数 | 33-07 `hidden_derivative/trig_quotient_square` 分母が (x sin x+n cos x)² の式 | 26 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、部分積分をする（組み合わせ +3） |  | $\int \frac{x^{2}}{\left(x \sin{\left(x \right)} + \cos{\left(x \right)}\right)^{2}}\,dx=\frac{- x \cos{\left(x \right)} + \sin{\left(x \right)}}{x \sin{\left(x \right)} + \cos{\left(x \right)}}+C$（途中式のまま $- \frac{x}{\left(x \sin{\left(x \right)} + \cos{\left(x \right)}\right) \cos{\left(x \right)}} + \tan{\left(x \right)}$ を最後に整理） |
| 隠れた関数とその導関数 | 33-08 `hidden_derivative/exp_quotient_square` 分母が (x(eˣ−e⁻ˣ)−(eˣ+e⁻ˣ))² などの式 | 28 | 掛ける・割る・くくり出すことで導関数を作る、隠れた関数とその導関数を見抜く、部分積分をする、(eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う（組み合わせ +3） |  | $\int \frac{x^{2}}{\left(x \left(e^{x} - e^{- x}\right) - e^{x} - e^{- x}\right)^{2}}\,dx=\frac{- x - 1}{- 2 x + 2 \left(x - 1\right) e^{2 x} - 2}+C$ |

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
| t=ax+b（一次式） | `substitution_rewrite/linear_product` 置換して全体を書き直す：x(x+a)ⁿ（1）<br>`substitution_rewrite/linear_quotient` 置換して全体を書き直す：一次式のべきで割った式（1） |
| t=g(x)（f(g(x))g'(x) の形） | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（1）<br>`visible_composition/exp_chain` f(g(x))g'(x) の形：指数の合成（1）<br>`visible_composition/trig_chain` f(g(x))g'(x) の形：三角関数の合成（1）<br>`visible_composition/log_chain` f(g(x))g'(x) の形：対数の合成（1） |
| t=x² | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（2） |
| t=√(ax+b) | `substitution_rewrite/linear_root` 置換して全体を書き直す：x√(x+a)・x/√(x+a)（1）<br>`root_substitution/linear_root_fraction` 根号を含む式の置換：t=√(x+1) で部分分数へ（2） |
| t=√x | `root_substitution/root_ratio` 根号を含む式の置換：t=√x で有理化（1）<br>`parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（2） |
| t=eˣ | `substitution_rewrite/exp_rational` 置換して全体を書き直す：t=eˣ で有理関数にする（2） |
| t=√(eˣ−1) | `root_substitution/exp_root_definite` 根号を含む式の置換：√(eˣ−1)（t=√(eˣ−1)）（2） |
| x=eᵗ（log の中身） | `exp_trig_cyclic/log_argument` 指数×三角関数（同型出現）：sin(log x)（x=eᵗ と置く）（2） |
| t=sin x・t=cos x（奇数乗） | `trig_odd_power/odd_power` 奇数乗・逆数の三角関数：sin³x（1）<br>`trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（1）<br>`trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（1） |
| t=tan x（sin²x・cos²x の式） | `trig_odd_power/tan_x_even` 奇数乗・逆数の三角関数：sin²x・cos²x の分母（t=tan x）（2）<br>`trig_odd_power/even_reciprocal` 奇数乗・逆数の三角関数：1/(sinᵐx cosⁿx)（m, n は偶数、t=tan x）（2） |
| t=tan(x/2) | `half_angle/log_value` 半角置換 t=tan(x/2)：1/(1+sin x+cos x)（一次式の逆数になる）（2）<br>`half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（3） |
| x=a sinθ | `sine_substitution/reciprocal_root` x=a sinθ（円の一部）：1/√(a²−x²)（1）<br>`sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（1）<br>`sine_substitution/x_squared_root` x=a sinθ（円の一部）：x²√(a²−x²)（2）<br>`sine_substitution/complete_square_root` x=a sinθ（円の一部）：平方完成して x−p=a sinθ（1） |
| x=a tanθ | `tangent_substitution/basic` x=a tanθ：1/(1+x²)（1）<br>`tangent_substitution/squared_denominator` x=a tanθ：1/(1+x²)²（1）<br>`complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（1）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（2） |
| x=−t（偶関数・奇関数） | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（1）<br>`interval_reversal/sum_to_one_exp` 区間の反転（King property）：1/(1+eˣ) の対称区間（3） |
| x=a+b−t（区間の反転） | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`interval_reversal/king_log` 区間の反転（King property）：log(1+tan x)（4）<br>`interval_reversal/x_weighted` 区間の反転（King property）：x sin x/(1+cos²x)（4）<br>`interval_reversal/cubic_weight` 区間の反転（King property）：(3π−2x)x²·f(sin x)（反転して3次式を定数にする）（4）<br>`interval_reversal/half_sine_root` 区間の反転（King property）：sin(x/2)√(sin x)（反転して和を作り u=sin(x/2)−cos(x/2)）（4）<br>`interval_reversal/log_rational_square` 区間の反転（King property）：x²log(x+1)/(x²+1)²（部分積分の後に区間の反転）（5） |
| x=1/t（逆数） | `reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3）<br>`reciprocal_substitution/rational_pair` 逆数による置換：x³ を含む分母の組（4）<br>`reciprocal_substitution/difference_cos` 逆数による置換：cos(x−ab/x)（逆数の置換で導関数を作る）（4）<br>`reciprocal_substitution/difference_square` 逆数による置換：1/((x−ab/x)²+d²)（逆数の置換の後に tan 置換）（4） |
| t=x−1/x | `substitution_rewrite/reciprocal_difference` 置換して全体を書き直す：x⁴ の分母の定積分（t=x−1/x）（4） |
| t=x+√(x²+1) | `root_substitution/euler` 根号を含む式の置換：1/√(x²+1)（3）<br>`root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（3）<br>`root_substitution/root_over_square` 根号を含む式の置換：√(x²+a)/x²（部分積分の後に t=x+√(x²+a)）（4）<br>`root_substitution/root_conjugate` 根号を含む式の置換：1/(1+√(x²+1))（共役・部分積分・t=x+√(x²+1)）（4） |
| x=(eᵗ−e^{−t})/2 | `root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（3） |
| x=a cosθ（x=a sinθ と同じ扱い） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（1） |
| t=√(x/(x+a))・二重の根号 | `root_substitution/root_of_quotient` 根号を含む式の置換：√(x/(x+a))（分数の根号を置き換える）（2） |
| x=f(t)（逆関数） | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3）<br>`inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（3）<br>`inverse_function_integral/inverse_pair` 逆関数の定積分：f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く）（3） |
| x=a+(b−a)sin²θ | `sine_substitution/root_quotient` x=a sinθ（円の一部）：√((x−a)/(b−x))（x=a+(b−a)sin²θ）（3） |

### 部分積分の f' の選び方

| 項目 | 細分類（Lv） |
| --- | --- |
| f'=1（相手が log x） | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（1）<br>`parts_repeated/log_square` 部分積分の反復：(log x)²（1） |
| f'=1（相手が log(1+x²)） | `parts_with_substitution/log_quadratic_definite` 置換と部分積分の併用：log(1+x²)（tan置換に続く）（2） |
| f'=eˣ（相手が多項式） | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（1）<br>`parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（1）<br>`parts_repeated/cubic_exp` 部分積分の反復：三次式×指数関数（1） |
| f'=sin x・cos x（相手が多項式） | `parts_single/poly_trig` 1回の部分積分：一次式×三角関数（1）<br>`parts_repeated/quadratic_trig` 部分積分の反復：二次式×三角関数（1） |
| f'=xⁿ（相手が log x） | `parts_single/poly_log` 1回の部分積分：多項式×対数（1）<br>`parts_with_substitution/log_linear` 置換と部分積分の併用：x log(x+a)（2） |
| f'=1/x²（相手が log x） | `parts_single/log_over_square` 1回の部分積分：log x/x²（f'=1/x²）（1） |
| f'=1/cos²x（相手が x） | `parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（1） |
| f'=xe^{x²}（置換と併用） | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（2） |
| f'=eˣ と三角関数（同型出現、別解） | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1） |
| f'=sin x と sinⁿ⁻¹x（積分の漸化式） | `integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（3） |
| 積の微分の逆向き（部分積分を使わない公式） | `product_rule_reverse/exp_log` 積・商の微分の逆向き：eˣ(f+f')（対数）（1）<br>`product_rule_reverse/exp_rational_split` 積・商の微分の逆向き：分けてから eˣ(f+f') にする（2） |
| f'=1（相手が log(x+√(x²+1))） | `exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（2） |
| f'=1/(x+a)²・1/(x+a)³（相手が log x） | `parts_with_substitution/log_over_linear_square` 置換と部分積分の併用：log x/(x+a)²（2） |
| f'=x/(x²+a)²（相手が log x） | `parts_with_substitution/log_over_quadratic_square` 置換と部分積分の併用：x log x/(x²+a)²（3） |
| f'=sin x/cos²x（相手が x） | `parts_with_substitution/x_sine_over_cos_squared` 置換と部分積分の併用：x sin x/cos²x（部分積分の後に 1/cos x の積分）（3） |
| f'=eˣ/√(eˣ+1)・e^{−x} | `parts_with_substitution/log_over_exp` 置換と部分積分の併用：e⁻ˣ log(eˣ+a)（2） |
| f'=1/x²（相手が √(x²+a)） | `root_substitution/root_over_square` 根号を含む式の置換：√(x²+a)/x²（部分積分の後に t=x+√(x²+a)）（4） |
| f'=e^{ax}sin bx（相手が x） | `exp_trig_cyclic/times_x` 指数×三角関数（同型出現）：x e^{ax}sin bx・x e^{ax}cos bx（3） |
| f'=(1/g)' の形を見つける | `product_rule_reverse/hidden_quotient` 積・商の微分の逆向き：x²/(x cos x−sin x)²（隠れた微分を見つけて部分積分）（5） |

### よくある出題

| 項目 | 細分類（Lv） |
| --- | --- |
| 絶対値を含む定積分 | `absolute_value/root_double_angle` 絶対値を含む定積分：√(1±sin2x)（2乗の形に直して絶対値で分ける）（2） |
| 積分の漸化式 | `integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（2）<br>`integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（3）<br>`integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（3） |
| 対称性（偶奇・周期・反転・逆数） | `parity/mixed_parity` 偶関数・奇関数：奇関数部分を消し偶関数部分を2倍（1）<br>`periodicity/many_periods` 周期性：複数周期の絶対値（2）<br>`interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3） |
| 逆関数の定積分 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/inverse_pair` 逆関数の定積分：f(x) と f⁻¹(x) の定積分の和（逆関数だと見抜く）（3） |

### 教科書の小節との対応

| 項目 | 細分類（Lv） |
| --- | --- |
| 4-01 定積分の定義 | `excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 4-02 積分可能性 | `excluded:theory` 扱わない：積分可能性・原始関数の存在の証明（—） |
| 4-03 定積分の性質 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—）<br>`excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—） |
| 4-04 定積分と面積 | `absolute_value/root_double_angle` 絶対値を含む定積分：√(1±sin2x)（2乗の形に直して絶対値で分ける）（2） |
| 4-05 微積分の基本定理 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—） |
| 4-06 原始関数と不定積分 | `expand_divide/split_over_x` 展開・分割・割り算：分子を展開して x で割る（1） |
| 4-07 積分の微分 | `excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—）<br>`excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 4-08 積分方程式 | `excluded:equation` 扱わない：積分方程式・微分方程式・積分で表された関数・定数を含む定積分の最小（—） |
| 5-01 基本公式 | `expand_divide/split_over_x` 展開・分割・割り算：分子を展開して x で割る（1）<br>`expand_divide/root_expand` 展開・分割・割り算：根号を含む式を展開して分ける（1） |
| 5-02 一次式の積分 | `substitution_rewrite/linear_product` 置換して全体を書き直す：x(x+a)ⁿ（1） |
| 5-03 展開と割り算 | `expand_divide/polynomial_division` 展開・分割・割り算：割り算で帯分数式にする（1） |
| 5-04 部分分数 | `partial_fraction_linear/two_factors` 部分分数（異なる一次因数）：2つの一次因数（1）<br>`partial_fraction_repeated/squared_linear` 部分分数（重複因数）：一次因数の2乗（分子を差で書く）（2）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（2） |
| 5-05 平方完成 | `complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（1） |
| 5-06 三角関数の積分 | `trig_identity/power_reduction` 次数下げ・積和：2乗の次数下げ（1）<br>`trig_identity/product_to_sum` 次数下げ・積和：積を和に直す（1） |
| 6-01 置換積分の公式 | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（1）<br>`substitution_rewrite/linear_product` 置換して全体を書き直す：x(x+a)ⁿ（1） |
| 6-02 分母とその微分 | `log_derivative/polynomial` 分母とその微分（f'/f）：多項式の分母（1） |
| 6-03 積分区間の変換 | `substitution_rewrite/linear_quotient` 置換して全体を書き直す：一次式のべきで割った式（1） |
| 6-04 逆関数による置換 | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3） |
| 6-05 三角置換（図形と置換） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（1）<br>`tangent_substitution/basic` x=a tanθ：1/(1+x²)（1） |
| 6-06 置換後の計算 | `trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（1） |
| 7-01 部分積分の公式 | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（1） |
| 7-02 因子の選び方 | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（1）<br>`parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（1） |
| 7-03 部分積分の反復 | `parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（1） |
| 7-04 循環する積分 | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1） |
| 7-05 置換との併用 | `parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（2） |
| 7-06 根号を含む積分 | `root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（3） |
| 7-07 定積分の部分積分 | `excluded:plain_definite` 扱わない：原始関数に端点を代入するだけの定積分（—） |
| 7-08 加速度と位置 | `excluded:application` 扱わない：積分の応用（面積・体積・長さ・運動・平均値・重心）（—） |
| 8-01 偶関数と奇関数 | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（1） |
| 8-02 区間の反転 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3） |
| 8-03 正弦と余弦 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`integral_reduction/wallis_odd` 積分の漸化式：cosⁿx（奇数次）（3） |
| 8-04 周期性 | `periodicity/shifted_period` 周期性：1周期ずれた区間（2） |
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
| 10-04 積分と漸化式 | `integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（3）<br>`integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（2） |
| 10-05 ウォリスの公式 | `integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（3）<br>`excluded:limit_and_inequality` 扱わない：区分求積法・積分を含む極限・積分の不等式（—） |
| 10-06 ベータ積分 | `integral_reduction/beta_integer` 積分の漸化式：(x−α)ᵐ(β−x)ⁿ（ベータ積分）（2）<br>`lv6:beta_integral` Lv6：ベータ積分（整数指数）（6） |
| 11-01 逆三角関数 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（3） |
| 11-02 三角関数の逆数 | `trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（1）<br>`trig_odd_power/reciprocal_cos` 奇数乗・逆数の三角関数：1/cos x（1） |
| 11-03 半角置換 | `half_angle/log_value` 半角置換 t=tan(x/2)：1/(1+sin x+cos x)（一次式の逆数になる）（2） |
| 11-04 円の媒介変数表示 | `half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（3）<br>`sine_substitution/partial_range` x=a sinθ（円の一部）：√(a²−x²)（扇形と三角形）（1） |
| 11-05 双曲線関数 | `exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（2）<br>`inverse_function_integral/exponential_inverse` 逆関数の定積分：(eˣ−e^{−x})/2 の逆関数（3） |
| 11-06 根号を含む積分の別解 | `root_substitution/euler` 根号を含む式の置換：1/√(x²+1)（3）<br>`root_substitution/root_square` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（3） |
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
| `definite_eval` | 端点を代入して値を整理する | 0 |  | 36 |
| `exception_check` | 例外や符号（指数−1・約分・絶対値）を確かめる | 0 |  | 2 |
| `formula` | 基本公式を当てはめる | 0 |  | 56 |
| `interval_transform` | 置換に合わせて積分区間を変える | 0 |  | 40 |
| `linear_inner` | 一次式の合成を戻す | 0 |  | 12 |
| `reduction_apply` | 積分の漸化式を具体的なnまで適用する | 0 |  | 5 |
| `divide` | 多項式の割り算をする | 1 |  | 19 |
| `expand` | 展開・項の分割をする | 1 |  | 31 |
| `factor_cancel` | 因数分解して約分する | 1 |  | 12 |
| `abs_split` | 絶対値の中の符号で区間を分ける | 2 |  | 2 |
| `by_parts_repeat` | 部分積分を繰り返す（追加1回ごと） | 2 |  | 8 |
| `complete_square` | 平方完成する | 2 |  | 7 |
| `composition` | f(g(x))g'(x) の形を見つける | 2 |  | 42 |
| `hyperbolic_identity` | (eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う | 2 |  | 2 |
| `log_derivative` | f'/f の公式（log|f|）を使う | 2 |  | 32 |
| `pull_out` | 式の中から x や eˣ の累乗をくくり出す | 2 |  | 16 |
| `trig_pythagorean` | sin²x+cos²x=1 で書き換える | 2 |  | 27 |
| `trig_reduce` | 次数下げ・積和の公式を使う | 2 |  | 19 |
| `addition_formula` | 加法定理で被積分関数を変形する | 3 |  | 22 |
| `back_to_x` | θ の式を x の式に戻す | 3 |  | 0 |
| `choose_side` | 掛け合わせた式のうち、積分する側を見きわめる | 3 |  | 2 |
| `sin_substitution` | x=a sinθ と置く | 3 |  | 8 |
| `tan_substitution` | x=a tanθ と置く | 3 |  | 31 |
| `by_parts` | 部分積分をする | 4 |  | 81 |
| `by_parts_cyclic` | もとの積分が再び現れる等式を解く | 4 |  | 0 |
| `choose_constant` | 積分する側に都合のよい定数を足す | 4 |  | 11 |
| `conjugate` | 分母の共役を掛ける | 4 |  | 5 |
| `exp_trig_formula` | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 4 |  | 4 |
| `orthogonality` | 1周期の積分で0になる項を見分ける | 4 |  | 1 |
| `parity` | 偶関数・奇関数を見分ける | 4 |  | 4 |
| `partial_fraction` | 異なる一次因数の部分分数に分解する | 4 |  | 35 |
| `pull_out_root` | 累乗根の中から x の累乗をくくり出す | 4 |  | 3 |
| `root_substitution` | 根号全体を置き換えて有理化する | 4 |  | 9 |
| `substitution` | 置換して被積分関数全体を書き直す | 4 |  | 59 |
| `factor_identity` | 因数分解と sin²x+cos²x=1 で式をまとめる | 5 |  | 8 |
| `partial_fraction_quadratic` | 分母に二次式を含む部分分数に分解する | 5 |  | 1 |
| `partial_fraction_repeated` | 重複因数を含む部分分数に分解する | 5 |  | 4 |
| `periodicity` | 周期性で積分区間を移す | 5 |  | 2 |
| `add_subtract` | 足して引いて、分子を分母や導関数にそろえる | 6 |  | 19 |
| `reverse_product` | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 6 |  | 20 |
| `inverse_substitution` | x=f(t) と置いて逆関数を外す | 7 |  | 7 |
| `partner` | 相方の積分と組にする | 7 |  | 3 |
| `reduction_formula` | 積分の漸化式を導く | 7 |  | 6 |
| `tan_x_substitution` | t=tan x と置く（sin²x・cos²x の式） | 7 |  | 18 |
| `make_derivative` | 掛ける・割る・くくり出すことで導関数を作る | 8 | 3 | 55 |
| `perfect_square` | 根号や分母の中を平方の形にする | 8 |  | 7 |
| `power_log` | f(x) の g(x) 乗を、e の g(x) log f(x) 乗と書く | 8 |  | 3 |
| `sum_substitution` | t=sin x+cos x と置く | 8 |  | 3 |
| `angle_split` | 角を差に分けて加法定理を使う | 9 |  | 3 |
| `cancel_parts` | 求まらない積分どうしを部分積分で打ち消す | 9 |  | 1 |
| `half_angle` | t=tan(x/2) と置く | 9 |  | 5 |
| `hyperbolic_substitution` | x=(eᵗ−e^{−t})/2 と置く | 10 |  | 1 |
| `euler_substitution` | t=x+√(x²+A) と置く | 11 |  | 5 |
| `hidden_derivative` | 隠れた関数とその導関数を見抜く | 11 |  | 40 |
| `interval_reversal` | x=a+b−t と置いて元の積分と比べる | 11 | 5 | 22 |
| `sum_to_one` | f(x)+f(−x) が一定になる組を作る | 11 | 5 | 5 |
| `reciprocal_substitution` | x=1/t と置いて元の積分と比べる | 12 | 5 | 7 |

## Leanの検証区分

| 区分 | 内容 |
| --- | --- |
| P1 | 原始関数：答えの導関数が被積分関数に一致することを、定義域の上で証明する |
| P2 | 定積分の値：微積分の基本定理と連続性で証明し、値の簡約まで確かめる |
| P3 | 初等的な原始関数を使わない定積分：置換・区間の反転などの補題で値を証明する |
