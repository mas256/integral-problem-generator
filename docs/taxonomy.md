# 積分の問題：系統・細分類・難易度

<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->

規則版 `education-integral-0.6`。42系統・210細分類（Lv1〜5）と、Lv6の固定問題で扱う13分野。
スコアは主解法に登録した操作の重みの和に、数値コストと組み合わせの加点を足した値です。難易度の区間は漸化式の問題生成（規則版 education-2.0）と同じです。決め方は [difficulty.md](difficulty.md) にあります。

- 組み合わせ：combo_bonus を持つ操作は、重み3以上の別の操作と同じ解法で使うと、その分を加える。単独の典型はLv3のまま、組み合わせると大きく難しくなることを表す。
- 逆三角関数：逆三角関数の名前・記号は、問題文・途中式・答えのどこにも書かない。sin・tan の逆関数は、問題文で「f(x)=sin x（−π/2≦x≦π/2）の逆関数を f⁻¹(x) とする」のように断って f⁻¹(x) と書き、f⁻¹(x) 単体の定積分だけを出す。1/(a²+x²)・1/√(a²−x²) の形は、x=a tanθ・x=a sinθ と置いて値が求まる定積分にだけ使う。
- 広義積分：広義積分は出題しない。被積分関数は閉区間の両端を含めて有限にする。置換すれば広義積分にならない問題は扱う。
- 誘導：高校の範囲で解けるが発想が範囲外に近い置換（t=tan(x/2)、t=x+√(x²+1)、t=x−1/x、x=(eᵗ−e^{−t})/2）は、問題文に誘導として置き方を書く。
- 三角関数：三角関数は sin・cos・tan だけを使う。逆数は 1/sin x・1/cos x・1/tan x と分数で書き、別の名前や記号を付けない。
- 書き方：高校の範囲を超える道具（双曲線関数、回転面の面積、パップス＝ギュルダンの定理、台形公式・シンプソン公式、微分方程式）も扱うが、問題文で定義・公式を示し、高校の微積分だけで理解できる形で書く。双曲線関数は名前を使わず (eˣ+e^{−x})/2 のように指数関数で書く。

## 難易度の区間

| Lv | スコア | 目安 | 細分類数 |
| --- | --- | --- | ---: |
| 1 | 0〜3 | 公式を1つ当てはめる。指数−1・向きの逆転など例外の確認を含む | 23 |
| 2 | 4〜7 | 式変形を1つ行ってから公式に帰着する | 58 |
| 3 | 8〜12 | 教科書の標準的な型。鍵となる手法を1つ使う | 74 |
| 4 | 13〜18 | 2段階の帰着。正規化や置換のあとに別の型を解く | 40 |
| 5 | 19〜25 | 3段階以上の複合。部分分数・置換・部分積分などを連ねる | 15 |

## 系統の一覧

| 大分類 | 系統 | 細分類 | Lv | Lean | 教科書（予定） |
| --- | --- | ---: | --- | --- | --- |
| 基本：公式 | `power_basic` べき関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式 |
| 基本：公式 | `elementary_basic` 指数・三角関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式・06 三角関数の積分 |
| 基本：公式 | `linear_inner` 一次式の合成 | 4 | 1 | P1 | 第5章 積分の計算／02 一次式の積分 |
| 基本：公式 | `definite_basic` 基本的な定積分 | 6 | 1〜2 | P2 | 第4章 積分／05 微積分の基本定理 |
| 微分公式の逆向き | `log_derivative` 分母とその微分（f'/f） | 4 | 1〜2 | P1 | 第6章 置換積分／02 分母とその微分 |
| 微分公式の逆向き | `product_rule_reverse` 積・商の微分の逆向き | 6 | 1〜2 | P1 | 第7章 部分積分（積の微分の逆向き） |
| 微分公式の逆向き | `exp_trig_cyclic` 指数×三角関数（同型出現） | 5 | 1〜3 | P1・P2 | 第7章 部分積分／04 循環する積分 |
| 基本：式変形 | `expand_divide` 展開・分割・割り算 | 4 | 2 | P1 | 第5章 積分の計算／03 展開と割り算 |
| 基本：式変形 | `absolute_value` 絶対値を含む定積分 | 4 | 2〜3 | P2 | 第4章 積分／04 定積分と面積 |
| 三角関数 | `trig_identity` 次数下げ・積和 | 5 | 2〜3 | P1・P2 | 第5章 積分の計算／06 三角関数の積分 |
| 三角関数 | `trig_odd_power` 奇数乗・逆数の三角関数 | 7 | 2〜4 | P1・P2 | 第6章 置換積分／06 置換後の計算・第11章 置換と図形／02 三角関数の逆数 |
| 三角関数 | `half_angle` 半角置換 t=tan(x/2) | 4 | 4〜5 | P2 | 第11章 置換と図形／03 半角置換 |
| 置換積分 | `visible_composition` f(g(x))g'(x) の形 | 4 | 2 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 置換積分 | `substitution_rewrite` 置換して全体を書き直す | 6 | 3〜4 | P1・P2 | 第6章 置換積分／01 置換積分の公式・03 積分区間の変換・06 置換後の計算 |
| 部分積分 | `parts_single` 1回の部分積分 | 7 | 2 | P1・P2 | 第7章 部分積分／01 部分積分の公式・02 因子の選び方 |
| 部分積分 | `parts_repeated` 部分積分の反復 | 4 | 3 | P1 | 第7章 部分積分／03 部分積分の反復 |
| 部分積分 | `parts_with_substitution` 置換と部分積分の併用 | 8 | 3〜4 | P1・P2 | 第7章 部分積分／05 置換との併用 |
| 有理関数 | `partial_fraction_linear` 部分分数（異なる一次因数） | 6 | 2〜3 | P1・P2 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `partial_fraction_repeated` 部分分数（重複因数） | 2 | 4 | P1・P2 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `rational_quadratic_factor` 部分分数（既約二次因数） | 6 | 4〜5 | P2 | 第5章 積分の計算／04 部分分数・05 平方完成 |
| 有理関数 | `complete_square_tangent` 平方完成とtan置換 | 3 | 3 | P2 | 第5章 積分の計算／05 平方完成 |
| 根号・三角置換 | `sine_substitution` x=a sinθ（円の一部） | 5 | 3〜4 | P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `tangent_substitution` x=a tanθ | 4 | 3 | P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `root_substitution` 根号を含む式の置換 | 10 | 3〜4 | P1・P2 | 第6章 置換積分／04 逆関数による置換・第11章 置換と図形／06 根号を含む積分の別解 |
| 逆関数 | `inverse_function_integral` 逆関数の定積分 | 5 | 3〜4 | P2 | 第6章 置換積分／04 逆関数による置換 |
| 双曲線関数（指数関数で表す） | `exponential_hyperbolic` eˣ と e^{−x} の和・差 | 3 | 2〜3 | P1・P2 | 第11章 置換と図形／05 双曲線関数 |
| 定積分の対称性 | `parity` 偶関数・奇関数 | 3 | 2 | P2 | 第8章 定積分の対称性／01 偶関数と奇関数 |
| 定積分の対称性 | `periodicity` 周期性 | 2 | 3 | P2 | 第8章 定積分の対称性／04 周期性 |
| 定積分の対称性 | `interval_reversal` 区間の反転（King property） | 11 | 3〜5 | P2・P3 | 第8章 定積分の対称性／02 区間の反転・06 和が一になる関数・07 対称性の使い方 |
| 定積分の対称性 | `reciprocal_substitution` 逆数による置換 | 2 | 3〜5 | P3 | 第8章 定積分の対称性／05 逆数による置換 |
| 積分と漸化式 | `integral_reduction` 積分の漸化式 | 6 | 3〜5 | P2・P4 | 第10章 積分と数列／04 積分と漸化式・05 ウォリスの公式 |
| 積分と漸化式 | `riemann_sum` 区分求積法 | 4 | 2〜4 | P5 | 第10章 積分と数列／01 区分求積法 |
| 積分で表された関数 | `integral_function` 積分で表された関数 | 5 | 2〜4 | P2・P4 | 第4章 積分／07 積分の微分・08 積分方程式 |
| 積分で表された関数 | `differential_equation` 微分方程式（積の微分の逆向き・変数分離） | 5 | 2〜4 | P4 | 第3章 微分の応用／08 微分方程式・第4章 積分／08 積分方程式 |
| 積分で表された関数 | `parameter_integral` 定数を含む定積分と最小 | 3 | 2〜3 | P2 | 第4章 積分／03 定積分の性質・04 定積分と面積 |
| 近似 | `numerical_integration` 台形公式・シンプソン公式 | 4 | 2 | P6 | 第12章 近似と広義積分／02 台形公式とシンプソン公式 |
| 積分の応用 | `motion` 速度と位置・道のり | 4 | 2〜3 | P2（立式は対象外） | 第9章 積分の応用／05 位置と道のり |
| 積分の応用 | `area_between` 曲線で囲まれた面積 | 7 | 2〜4 | P2（立式は対象外） | 第9章 積分の応用／01 面積 |
| 積分の応用 | `volume_rotation` 断面積と x軸の周りの回転体 | 11 | 2〜4 | P2（立式は対象外） | 第9章 積分の応用／02 断面積と体積・03 回転体 |
| 積分の応用 | `volume_shell` y軸の周りの回転体 | 4 | 3〜4 | P2（立式は対象外） | 第9章 積分の応用／03 回転体（02 円筒による分割） |
| 積分の応用 | `mean_centroid` 平均値・重心・パップス＝ギュルダンの定理 | 3 | 2〜3 | P2（立式は対象外） | 第9章 積分の応用／06 平均値・07 重心・08 パップス＝ギュルダンの定理 |
| 積分の応用 | `curve_length` 曲線の長さと回転面の面積 | 8 | 2〜5 | P2（立式は対象外） | 第9章 積分の応用／04 曲線の長さ・08 パップス＝ギュルダンの定理（01 回転面の面積） |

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
| 基本的な定積分 | `definite_basic/polynomial` 多項式の定積分 | 2 | 基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{2} \left(x^{2} - x\right)\,dx=\frac{2}{3}$ |
| 基本的な定積分 | `definite_basic/trig` 三角関数の定積分 | 2 | 基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{2}} \cos{\left(x \right)}\,dx=1$ |
| べき関数の基本公式 | `power_basic/reciprocal_exception` 指数−1の例外（対数になる項） | 3 | 展開・項の分割をする、基本公式を当てはめる、例外（指数−1・約分・区間の向き）を確かめる |  | $\int \frac{x^{2} + 1}{x}\,dx=\frac{x^{2}}{2} + \log{\left(\left|{x}\right| \right)}+C$ |
| 一次式の合成 | `linear_inner/trig_linear` 一次式の三角関数 | 3 | 一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \sin{\left(2 x + \frac{\pi}{3} \right)}\,dx=- \frac{\cos{\left(2 x + \frac{\pi}{3} \right)}}{2}+C$ |
| 一次式の合成 | `linear_inner/log_linear` 一次式の逆数（絶対値つきの対数） | 3 | 一次式の合成を戻す、基本公式を当てはめる、例外（指数−1・約分・区間の向き）を確かめる |  | $\int \frac{1}{2 x + 3}\,dx=\frac{\log{\left(\left|{2 x + 3}\right| \right)}}{2}+C$ |
| 基本的な定積分 | `definite_basic/reversed_bounds` 上端が下端より小さい | 3 | 基本公式を当てはめる、端点を代入して値を整理する、例外（指数−1・約分・区間の向き）を確かめる |  | $\int_{2}^{0} x^{2}\,dx=- \frac{8}{3}$ |
| 基本的な定積分 | `definite_basic/one_sixth` 1/6公式 | 3 | 1/6公式を使う、端点を代入して値を整理する |  | $\int_{-1}^{2} \left(x - 2\right) \left(x + 1\right)\,dx=- \frac{9}{2}$ |
| 基本的な定積分 | `definite_basic/exp_log` 指数・対数を含む定積分 | 3 | 基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{e} \left(1 + \frac{1}{x}\right)\,dx=e$ |
| 積・商の微分の逆向き | `product_rule_reverse/x_derivative` (xf)' = f + xf' | 2 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(x \cos{\left(x \right)} + \sin{\left(x \right)}\right)\,dx=x \sin{\left(x \right)}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/exp_trig_sum` eˣ(f+f')（三角関数） | 2 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 項を分けて片方を部分積分し、残りと打ち消す（5） | $\int \left(\sin{\left(x \right)} + \cos{\left(x \right)}\right) e^{x}\,dx=e^{x} \sin{\left(x \right)}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/exp_sin` eˣ sin x | 2 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 部分積分を2回して同じ積分を解く（11） | $\int e^{x} \sin{\left(x \right)}\,dx=\frac{\left(\sin{\left(x \right)} - \cos{\left(x \right)}\right) e^{x}}{2}+C$ |
| 分母とその微分（f'/f） | `log_derivative/polynomial` 多項式の分母 | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{2 x + 1}{x^{2} + x + 1}\,dx=\log{\left(x^{2} + x + 1 \right)}+C$（途中式のまま $\log{\left(\left|{x^{2} + x + 1}\right| \right)}$ を最後に整理） |
| 分母とその微分（f'/f） | `log_derivative/tangent` tan x | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \tan{\left(x \right)}\,dx=- \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}+C$ |
| 分母とその微分（f'/f） | `log_derivative/exp_denominator` 指数関数の分母 | 3 | f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $\int \frac{e^{x}}{e^{x} + 1}\,dx=\log{\left(e^{x} + 1 \right)}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/exp_log` eˣ(f+f')（対数） | 3 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +1） | 項を分けて片方を部分積分し、残りと打ち消す（6） | $\int \left(\log{\left(x \right)} + \frac{1}{x}\right) e^{x}\,dx=e^{x} \log{\left(x \right)}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/definite` 定積分 | 3 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、端点を代入して値を整理する | 部分積分を2回して同じ積分を解く（12） | $\int_{0}^{\pi} e^{x} \sin{\left(x \right)}\,dx=\frac{1}{2} + \frac{e^{\pi}}{2}$ |

## Lv2（スコア 4〜7）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 基本的な定積分 | `definite_basic/one_twelfth` 1/12公式 | 4 | 1/12公式を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{-1}^{2} \left(x - 2\right) \left(x + 1\right)^{2}\,dx=- \frac{27}{4}$ |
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
| 次数下げ・積和 | `trig_identity/orthogonality_distinct` 直交性（周波数が異なる） | 5 | 次数下げ・積和の公式を使う、端点を代入して値を整理する、例外（指数−1・約分・区間の向き）を確かめる |  | $\int_{0}^{2 \pi} \sin{\left(2 x \right)} \sin{\left(3 x \right)}\,dx=0$ |
| 次数下げ・積和 | `trig_identity/orthogonality_equal` 直交性（周波数が等しい） | 5 | 次数下げ・積和の公式を使う、端点を代入して値を整理する、例外（指数−1・約分・区間の向き）を確かめる |  | $\int_{0}^{2 \pi} \cos^{2}{\left(3 x \right)}\,dx=\pi$ |
| 次数下げ・積和 | `trig_identity/product_to_sum` 積を和に直す | 6 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \sin{\left(3 x \right)} \cos{\left(x \right)}\,dx=- \frac{\cos{\left(2 x \right)}}{4} - \frac{\cos{\left(4 x \right)}}{8}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/odd_power` sin³x | 7 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)}\,dx=\frac{\cos^{3}{\left(x \right)}}{3} - \cos{\left(x \right)}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/power_chain` べきの合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x \left(x^{2} + 1\right)^{3}\,dx=\frac{\left(x^{2} + 1\right)^{4}}{8}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/exp_chain` 指数の合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int x e^{x^{2}}\,dx=\frac{e^{x^{2}}}{2}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/trig_chain` 三角関数の合成 | 4 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる |  | $\int \sin^{3}{\left(x \right)} \cos{\left(x \right)}\,dx=\frac{\sin^{4}{\left(x \right)}}{4}+C$ |
| f(g(x))g'(x) の形 | `visible_composition/log_chain` 対数の合成 | 5 | f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}^{2}}{x}\,dx=\frac{\log{\left(x \right)}^{3}}{3}+C$ |
| 1回の部分積分 | `parts_single/poly_exp` 一次式×指数関数 | 5 | 部分積分をする、基本公式を当てはめる |  | $\int x e^{x}\,dx=\left(x - 1\right) e^{x}+C$ |
| 1回の部分積分 | `parts_single/poly_trig` 一次式×三角関数 | 5 | 部分積分をする、基本公式を当てはめる |  | $\int x \cos{\left(x \right)}\,dx=x \sin{\left(x \right)} + \cos{\left(x \right)}+C$ |
| 1回の部分積分 | `parts_single/log_one` 1を微分の形とみる（log x） | 5 | 部分積分をする、基本公式を当てはめる |  | $\int \log{\left(x \right)}\,dx=x \log{\left(x \right)} - x+C$ |
| 1回の部分積分 | `parts_single/poly_log` 多項式×対数 | 6 | 部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int x \log{\left(x \right)}\,dx=\frac{x^{2} \log{\left(x \right)}}{2} - \frac{x^{2}}{4}+C$ |
| 1回の部分積分 | `parts_single/log_over_square` log x/x²（f'=1/x²） | 6 | 部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int \frac{\log{\left(x \right)}}{x^{2}}\,dx=\frac{- \log{\left(x \right)} - 1}{x}+C$ |
| 1回の部分積分 | `parts_single/definite` 定積分の部分積分 | 6 | 部分積分をする、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\pi} x \sin{\left(x \right)}\,dx=\pi$ |
| 1回の部分積分 | `parts_single/x_over_cos_squared` x/cos²x（f'=1/cos²x） | 7 | 部分積分をする、f'/f の公式（log|f|）を使う（数値 +1） |  | $\int \frac{x}{\cos^{2}{\left(x \right)}}\,dx=x \tan{\left(x \right)} + \log{\left(\cos{\left(x \right)} \right)}+C$（途中式のまま $x \tan{\left(x \right)} + \log{\left(\left|{\cos{\left(x \right)}}\right| \right)}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/cancel_exception` 約分で一次式の逆数に退化 | 5 | 因数分解して約分する、一次式の合成を戻す、基本公式を当てはめる、例外（指数−1・約分・区間の向き）を確かめる |  | $\int \frac{x - 1}{x^{2} - 1}\,dx=\log{\left(\left|{x + 1}\right| \right)}+C$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/square_sum` ((eˣ+e^{−x})/2)² | 4 | 展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \left(\frac{e^{x}}{2} + \frac{e^{- x}}{2}\right)^{2}\,dx=\frac{x}{2} + \frac{e^{2 x}}{8} - \frac{e^{- 2 x}}{8}+C$ |
| 偶関数・奇関数 | `parity/odd_transcendental` 奇関数で計算せずに0 | 4 | 偶関数・奇関数を見分ける（数値 +1） |  | $\int_{- \pi}^{\pi} x^{2} \sin{\left(x \right)}\,dx=0$ |
| 偶関数・奇関数 | `parity/even_double` 超越関数を含む偶関数部分 | 5 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(x \cos{\left(x \right)} + \cos{\left(x \right)}\right)\,dx=2$ |
| 偶関数・奇関数 | `parity/mixed_parity` 奇関数部分を消し偶関数部分を2倍 | 6 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \left(x^{5} - 3 x^{3} + x^{2}\right)\,dx=\frac{16}{3}$ |
| 区分求積法 | `riemann_sum/power` (1/n)Σ(k/n)² | 6 | 和の極限を定積分に直す（区分求積）、基本公式を当てはめる、端点を代入して値を整理する |  | $\lim_{n\to\infty}\frac{1}{n}\sum_{k=1}^{n}\left(\frac{k}{n}\right)^2=\frac{1}{3}$ |
| 区分求積法 | `riemann_sum/log_two` Σ1/(n+k) | 7 | 和の極限を定積分に直す（区分求積）、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\lim_{n\to\infty}\sum_{k=1}^{n}\frac{1}{n+k}=\log{\left(2 \right)}$ |
| 積分で表された関数 | `integral_function/limit_of_integral` 積分を含む極限 | 5 | 積分で表された関数を微分する、基本公式を当てはめる（数値 +1） |  | $\lim_{x\to 0}\frac{1}{x}\int_0^x e^{t^2}\,dt$（答え $1$） |
| 微分方程式（積の微分の逆向き・変数分離） | `differential_equation/exponential` f'=kf | 5 | eᵃˣ を掛けて積の微分の形にする、基本公式を当てはめる |  | $f'(x)=2f(x),\ f(0)=3$ を満たす $f(x)$（$e^{-2x}f(x)$ の微分を考える）（答え $f(x)=3 e^{2 x}$） |
| 積分で表された関数 | `integral_function/derivative_bound` 上端が関数の積分を微分 | 6 | 積分で表された関数を微分する、f(g(x))g'(x) の形を見つける |  | $\frac{d}{dx}\int_0^{x^2}\cos t\,dt$ を求めよ。 |
| 積分で表された関数 | `integral_function/constant_unknown` 定数とおく積分方程式 | 6 | 定積分を未知の定数とおく、基本公式を当てはめる（数値 +1） |  | $f(x)=x+2\int_0^1 f(t)\,dt$ を満たす $f(x)$ を求めよ。答え：$f(x)=x-1$ |
| 積分で表された関数 | `integral_function/extremum` 積分で表された関数の極値 | 6 | 積分で表された関数を微分する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $f(x)=\int_0^x (t^2-4t+3)\,dt$ の極大値を求めよ（$x=1$ で極大）。（答え $\frac{4}{3}$） |
| 微分方程式（積の微分の逆向き・変数分離） | `differential_equation/separable` f'=xf（変数分離） | 7 | 変数を分離して両辺を積分する、f'/f の公式（log|f|）を使う、基本公式を当てはめる |  | $f'(x)=xf(x),\ f(0)=1,\ f(x)>0$ を満たす $f(x)$（答え $f(x)=e^{\frac{x^{2}}{2}}$） |
| 定数を含む定積分と最小 | `parameter_integral/abs_parameter` |x−a| の定積分を a で表す | 7 | 定数の値で場合分けする、絶対値の中の符号で区間を分ける、基本公式を当てはめる（数値 +1） |  | $0\le a\le 2$ のとき、$\int_0^2 |x-a|\,dx$ を $a$ で表せ（検算では $a$ を $x$ と書く）。答え：$a^2-2a+2$ |
| 台形公式・シンプソン公式 | `numerical_integration/trapezoid` 台形公式（2等分） | 4 | 台形公式・シンプソン公式に代入する、端点を代入して値を整理する（数値 +1） |  | $\int_0^1\frac{dx}{1+x}$ を、区間を2等分した台形公式 $\frac{h}{2}\{f(x_0)+2f(x_1)+f(x_2)\}$ で近似した値（答え $\frac{17}{24}$） |
| 台形公式・シンプソン公式 | `numerical_integration/simpson` シンプソン公式（2等分） | 4 | 台形公式・シンプソン公式に代入する、端点を代入して値を整理する（数値 +1） |  | $\int_0^1\frac{dx}{1+x}$ を、シンプソン公式 $\frac{h}{3}\{f(x_0)+4f(x_1)+f(x_2)\}$ で近似した値（答え $\frac{25}{36}$） |
| 台形公式・シンプソン公式 | `numerical_integration/simpson_exact_cubic` 三次式ではシンプソン公式が一致する | 4 | 台形公式・シンプソン公式に代入する、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_0^2 x^3\,dx$ とシンプソン公式による近似値が一致することを確かめる（答え $4$） |
| 台形公式・シンプソン公式 | `numerical_integration/error_value` 近似の誤差 | 6 | 台形公式・シンプソン公式に代入する、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_0^1\frac{dx}{1+x}$ とシンプソン公式による近似値の差（答え $- \frac{25}{36} + \log{\left(2 \right)}$） |
| 平均値・重心・パップス＝ギュルダンの定理 | `mean_centroid/mean_value` 関数の平均値 | 4 | 平均値を立式する、基本公式を当てはめる、端点を代入して値を整理する |  | $0\le x\le\pi$ における $\sin x$ の平均値 $\frac{1}{\pi}\int_0^{\pi}\sin x\,dx$（答え $\frac{2}{\pi}$） |
| 速度と位置・道のり | `motion/displacement` 位置の変化 | 5 | 速度から位置・道のりを立式する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | 速度 $v(t)=t^2-3t+2$ で動く点の $0\le t\le 3$ における位置の変化（$\int_{0}^{3} \left(x^{2} - 3 x + 2\right)\,dx=\frac{3}{2}$） |
| 速度と位置・道のり | `motion/acceleration_position` 加速度から位置 | 5 | 速度から位置・道のりを立式する、基本公式を当てはめる、基本公式を当てはめる、端点を代入して値を整理する | x(T)=∫₀ᵀ(T−t)a(t)dt を部分積分で導いて使う（7） | 加速度 $a(t)=\sin t$、$v(0)=0$、$x(0)=0$ で動く点の $t=\pi$ での位置（答え $\pi$） |
| 曲線で囲まれた面積 | `area_between/exp_curve` 指数関数と直線 | 5 | 交点と上下関係から面積を立式する、基本公式を当てはめる、端点を代入して値を整理する |  | 曲線 $y=e^x$、直線 $y=e$、$y$ 軸で囲まれた部分の面積（答え $1$） |
| 平均値・重心・パップス＝ギュルダンの定理 | `mean_centroid/pappus_torus` 円の回転体（パップス＝ギュルダン） | 6 | パップス＝ギュルダンの定理を使う、基本公式を当てはめる（数値 +1） | 円筒分割で x を積分する（16） | 円 $(x-2)^2+y^2\le 1$ を $y$ 軸の周りに回転した立体の体積。図形を軸の周りに回転した体積は「図形の面積×重心が描く円周の長さ」に等しいこと（パップス＝ギュルダンの定理）を用いてよい。（答え $4 \pi^{2}$） |
| 曲線で囲まれた面積 | `area_between/parabola_line` 放物線と直線（1/6公式） | 7 | 交点と上下関係から面積を立式する、1/6公式を使う、端点を代入して値を整理する（数値 +1） |  | 放物線 $y=x^2$ と直線 $y=x+2$ で囲まれた部分の面積（答え $\frac{9}{2}$） |
| 曲線で囲まれた面積 | `area_between/integrate_in_y` y で積分する | 7 | 交点と上下関係から面積を立式する、積分する変数を y に選ぶ、基本公式を当てはめる、端点を代入して値を整理する | x で積分する（log x を部分積分）（8） | 曲線 $y=\log x$、$y$ 軸、直線 $y=0$、$y=1$ で囲まれた部分の面積（答え $-1 + e$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/polynomial_x` 多項式 | 7 | 回転体の体積を断面から立式する、展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $y=x(2-x)$ と $x$ 軸で囲まれた部分を $x$ 軸の周りに回転した体積（答え $\frac{16 \pi}{15}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/exp_x` 指数関数 | 7 | 回転体の体積を断面から立式する、一次式の合成を戻す、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $y=e^x\ (0\le x\le 1)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi \left(-1 + e^{2}\right)}{2}$） |
| 曲線の長さと回転面の面積 | `curve_length/surface_sphere` 球面の一部 | 7 | 回転面の面積を立式する、展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する |  | $y=\sqrt{4-x^2}\ (0\le x\le 1)$ を $x$ 軸の周りに回転した曲面の面積。曲線 $y=f(x)$ を回転した曲面の面積が $2\pi\int f(x)\sqrt{1+f'(x)^2}\,dx$ で表されることを用いてよい。（答え $4 \pi$） |

## Lv3（スコア 8〜12）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/squared_definite` e^{ax}cos²x（次数下げの後に同型出現） | 9 | 次数下げ・積和の公式を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{\frac{\pi}{2}} e^{x} \cos^{2}{\left(x \right)}\,dx=- \frac{3}{5} + \frac{2 e^{\frac{\pi}{2}}}{5}$ |
| 絶対値を含む定積分 | `absolute_value/root_double_angle` √(1±sin2x)（2乗の形に直して絶対値で分ける） | 9 | sin²x+cos²x=1 で書き換える、絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\pi} \sqrt{1 - \sin{\left(2 x \right)}}\,dx=2 \sqrt{2}$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/mixed_odd` sinᵐx cosⁿx（一方が奇数） | 8 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、展開・項の分割をする、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)} \cos^{3}{\left(x \right)}\,dx=- \frac{\sin^{5}{\left(x \right)}}{5} + \frac{\sin^{3}{\left(x \right)}}{3}+C$ |
| 次数下げ・積和 | `trig_identity/fourth_power` 4乗の次数下げ（2回） | 9 | 次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる |  | $\int \cos^{4}{\left(x \right)}\,dx=\frac{3 x}{8} + \frac{\sin{\left(2 x \right)}}{4} + \frac{\sin{\left(4 x \right)}}{32}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_sin` 1/sin x | 11 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\sin{\left(x \right)}}\,dx=\frac{\log{\left(\frac{1 - \cos{\left(x \right)}}{\cos{\left(x \right)} + 1} \right)}}{2}+C$（途中式のまま $\frac{\log{\left(\left|{\cos{\left(x \right)} - 1}\right| \right)}}{2} - \frac{\log{\left(\left|{\cos{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 奇数乗・逆数の三角関数 | `trig_odd_power/conjugate` 1/(1+sin x)（共役を掛ける） | 11 | 分母の共役を掛ける、sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{4}} \frac{1}{\sin{\left(x \right)} + 1}\,dx=2 - \sqrt{2}$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_cos` 1/cos x | 12 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{4}} \frac{1}{\cos{\left(x \right)}}\,dx=\log{\left(1 + \sqrt{2} \right)}$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/tan_x_even` sin²x・cos²x の分母（t=tan x） | 12 | t=tan x と置く（sin²x・cos²x の式）、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\frac{\pi}{6}} \frac{1}{3 \sin^{2}{\left(x \right)} + \cos^{2}{\left(x \right)}}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_product` 一次式のべきとxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \left(2 x + 1\right)^{5}\,dx=\frac{\left(2 x + 1\right)^{7}}{28} - \frac{\left(2 x + 1\right)^{6}}{24}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_root` 一次式の根号とxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \sqrt{x + 1}\,dx=\frac{2 \left(x + 1\right)^{\frac{5}{2}}}{5} - \frac{2 \left(x + 1\right)^{\frac{3}{2}}}{3}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/definite_bounds` 区間を変えて定積分 | 8 | 置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{x}{\left(x + 1\right)^{3}}\,dx=\frac{1}{8}$ |
| 置換して全体を書き直す | `substitution_rewrite/exp_rational` t=eˣ で有理関数にする | 8 | 置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{e^{x} + 1}\,dx=x - \log{\left(e^{x} + 1 \right)}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/reciprocal_sum` (x²−1)/(x⁴+x²+1)（t=x+1/x と部分分数） | 12 | 展開・項の分割をする、置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（数値 +1） |  | $t=x+\frac{1}{x}$ とおいて求めよ。（$\int_{1}^{2} \frac{x^{2} - 1}{x^{4} + x^{2} + 1}\,dx=\frac{\log{\left(\frac{9}{7} \right)}}{2}$）（誘導：t=x+1/x とおく） |
| 部分積分の反復 | `parts_repeated/quadratic_exp` 二次式×指数関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} e^{x}\,dx=\left(x^{2} - 2 x + 2\right) e^{x}+C$ |
| 部分積分の反復 | `parts_repeated/quadratic_trig` 二次式×三角関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} \sin{\left(x \right)}\,dx=- x^{2} \cos{\left(x \right)} + 2 x \sin{\left(x \right)} + 2 \cos{\left(x \right)}+C$ |
| 部分積分の反復 | `parts_repeated/log_square` (log x)² | 9 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる（数値 +1） |  | $\int \log{\left(x \right)}^{2}\,dx=x \log{\left(x \right)}^{2} - 2 x \log{\left(x \right)} + 2 x+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_linear_definite` x log(1+x)（割り算を伴う） | 9 | 部分積分をする、多項式の割り算をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} x \log{\left(x + 1 \right)}\,dx=\frac{1}{4}$ |
| 置換と部分積分の併用 | `parts_with_substitution/odd_power_exp` x³ e^{x²} | 10 | 置換して被積分関数全体を書き直す、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int x^{3} e^{x^{2}}\,dx=\frac{\left(x^{2} - 1\right) e^{x^{2}}}{2}+C$ |
| 部分積分の反復 | `parts_repeated/cubic_exp` 三次式×指数関数 | 11 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{3} e^{- x}\,dx=\left(- x^{3} - 3 x^{2} - 6 x - 6\right) e^{- x}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_over_linear_square` log x/(x+a)²（部分積分の後に部分分数） | 11 | 部分積分をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{e} \frac{\log{\left(x \right)}}{\left(x + 1\right)^{2}}\,dx=\log{\left(\frac{2}{1 + e} \right)} + \frac{e}{1 + e}$ |
| 置換と部分積分の併用 | `parts_with_substitution/exp_root` e^{√x} | 11 | 根号全体を置き換えて有理化する、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int e^{\sqrt{x}}\,dx=\left(2 \sqrt{x} - 2\right) e^{\sqrt{x}}+C$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/two_factors` 2つの一次因数 | 8 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +2） |  | $\int \frac{1}{\left(x - 1\right) \left(x + 2\right)}\,dx=\frac{\log{\left(\left|{\frac{x - 1}{x + 2}}\right| \right)}}{3}+C$（途中式のまま $\frac{\log{\left(\left|{x - 1}\right| \right)}}{3} - \frac{\log{\left(\left|{x + 2}\right| \right)}}{3}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/linear_numerator` 分子が一次式 | 9 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x + 5}{x^{2} + x - 2}\,dx=\log{\left(\frac{\left(x - 1\right)^{2}}{\left|{x + 2}\right|} \right)}+C$（途中式のまま $2 \log{\left(\left|{x - 1}\right| \right)} - \log{\left(\left|{x + 2}\right| \right)}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/definite` 定積分 | 9 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{2}^{3} \frac{1}{x^{2} - 1}\,dx=\frac{\log{\left(\frac{3}{2} \right)}}{2}$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/three_factors` 3つの一次因数 | 10 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +4） |  | $\int \frac{1}{x \left(x - 1\right) \left(x + 1\right)}\,dx=\frac{\log{\left(\left|{\frac{x^{2} - 1}{x^{2}}}\right| \right)}}{2}+C$（途中式のまま $- \log{\left(\left|{x}\right| \right)} + \frac{\log{\left(\left|{x - 1}\right| \right)}}{2} + \frac{\log{\left(\left|{x + 1}\right| \right)}}{2}$ を最後に整理） |
| 平方完成とtan置換 | `complete_square_tangent/monic_definite` x²の係数が1 | 10 | 平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{-1}^{0} \frac{1}{x^{2} + 2 x + 2}\,dx=\frac{\pi}{4}$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/division_then_fraction` 割り算のあと部分分数 | 11 | 多項式の割り算をする、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x^{3}}{x^{2} - 3 x + 2}\,dx=\frac{x^{2}}{2} + 3 x + \log{\left(\frac{\left(x - 2\right)^{8}}{\left|{x - 1}\right|} \right)}+C$（途中式のまま $\frac{x^{2}}{2} + 3 x + 8 \log{\left(\left|{x - 2}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)}$ を最後に整理） |
| 平方完成とtan置換 | `complete_square_tangent/nonmonic_definite` x²の係数が1でない | 11 | 平方完成する、一次式の合成を戻す、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{- \frac{1}{2}}^{0} \frac{1}{4 x^{2} + 4 x + 2}\,dx=\frac{\pi}{8}$ |
| 平方完成とtan置換 | `complete_square_tangent/numerator_split` 分子を f' と定数に分ける | 12 | 平方完成する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{-1}^{0} \frac{x + 2}{x^{2} + 2 x + 2}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| x=a sinθ（円の一部） | `sine_substitution/reciprocal_root` 1/√(a²−x²) | 8 | x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{1}{2}} \frac{1}{\sqrt{1 - x^{2}}}\,dx=\frac{\pi}{6}$ |
| x=a tanθ | `tangent_substitution/basic` 1/(1+x²) | 8 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{x^{2} + 1}\,dx=\frac{\pi}{4}$ |
| x=a tanθ | `tangent_substitution/power_three_halves` 1/(1+x²)^{3/2} | 8 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{\sqrt{2}}{2}$ |
| x=a sinθ（円の一部） | `sine_substitution/quarter_circle` √(a²−x²)（四分円） | 9 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{2} \sqrt{4 - x^{2}}\,dx=\pi$ |
| x=a tanθ | `tangent_substitution/scaled` 1/(x²+a²) | 9 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +2） |  | $\int_{0}^{\sqrt{3}} \frac{1}{x^{2} + 3}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| x=a sinθ（円の一部） | `sine_substitution/complete_square_root` 平方完成して x−p=a sinθ | 10 | 平方完成する、x=a sinθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{1}^{3} \frac{1}{\sqrt{- x^{2} + 4 x}}\,dx=\frac{\pi}{3}$ |
| 根号を含む式の置換 | `root_substitution/root_ratio_definite` t=√x で有理化 | 10 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{\sqrt{x}}{\sqrt{x} + 1}\,dx=-1 + 2 \log{\left(2 \right)}$ |
| x=a sinθ（円の一部） | `sine_substitution/partial_range` √(a²−x²)（扇形と三角形） | 11 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \sqrt{4 - x^{2}}\,dx=\frac{\sqrt{3}}{2} + \frac{\pi}{3}$ |
| x=a tanθ | `tangent_substitution/squared_denominator` 1/(1+x²)² | 11 | x=a tanθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{1}{4} + \frac{\pi}{8}$ |
| 根号を含む式の置換 | `root_substitution/linear_root_fraction` t=√(x+1) で部分分数へ | 11 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \sqrt{x + 1}}\,dx=\log{\left(\left|{\frac{\sqrt{x + 1} - 1}{\sqrt{x + 1} + 1}}\right| \right)}+C$ |
| 逆関数の定積分 | `inverse_function_integral/polynomial_inverse` 三次関数の逆関数 | 8 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $f(x)=x^3+x$ の逆関数を $f^{-1}(x)$ とする。$\int_0^2 f^{-1}(x)\,dx$ を求めよ。（答え $\frac{5}{4}$） |
| 逆関数の定積分 | `inverse_function_integral/exponential_inverse` (eˣ−e^{−x})/2 の逆関数 | 9 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $f(x)=\frac{e^x-e^{-x}}{2}$ の逆関数を $f^{-1}(x)$ とする。$\int_0^{\frac{3}{4}} f^{-1}(x)\,dx$ を求めよ。（答え $- \frac{1}{4} + \frac{3 \log{\left(2 \right)}}{4}$） |
| 逆関数の定積分 | `inverse_function_integral/sine_inverse` sin の逆関数 | 11 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、端点を代入して値を整理する（数値 +1） |  | $f(x)=\sin x\ \left(-\frac{\pi}{2}\le x\le\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_0^{\frac{1}{2}} f^{-1}(x)\,dx$ を求めよ。（答え $-1 + \frac{\pi}{12} + \frac{\sqrt{3}}{2}$） |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/log_root_parts` log(x+√(x²+1))（f'=1） | 10 | 部分積分をする、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{1} \log{\left(x + \sqrt{x^{2} + 1} \right)}\,dx=- \sqrt{2} + \log{\left(1 + \sqrt{2} \right)} + 1$ |
| eˣ と e^{−x} の和・差 | `exponential_hyperbolic/reciprocal_sum_definite` 2/(eˣ+e^{−x})（t=eˣ のあと tan置換） | 12 | 置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\log{\left(\sqrt{3} \right)}} \frac{2}{e^{x} + e^{- x}}\,dx=\frac{\pi}{6}$ |
| 周期性 | `periodicity/shifted_period` 1周期ずれた区間 | 8 | 周期性で積分区間を移す、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{\pi}{3}}^{\frac{7 \pi}{3}} \sin^{2}{\left(x \right)}\,dx=\pi$ |
| 周期性 | `periodicity/many_periods` 複数周期の絶対値 | 8 | 周期性で積分区間を移す、絶対値の中の符号で区間を分ける、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{5 \pi} \left|{\sin{\left(x \right)}}\right|\,dx=10$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_exp` 1/(1+eˣ) の対称区間 | 8 | f(x)+f(−x) が一定になる組を作る、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \frac{1}{e^{x} + 1}\,dx=2$ |
| 逆数による置換 | `reciprocal_substitution/log_vanish` log x/(1+x²) が0になる | 9 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える |  | $\int_{\frac{1}{2}}^{2} \frac{\log{\left(x \right)}}{x^{2} + 1}\,dx=0$ |
| 区間の反転（King property） | `interval_reversal/x_times_trig_power` x sin³x（部分積分でも解ける） | 10 | 次数下げ・積和の公式を使う、部分積分をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） | x=π−t で x を外す（20） | $\int_{0}^{\pi} x \sin^{3}{\left(x \right)}\,dx=\frac{2 \pi}{3}$ |
| 区間の反転（King property） | `interval_reversal/complementary_trig` sinⁿ/(sinⁿ+cosⁿ) | 11 | x=a+b−t と置いて元の積分と比べる、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin^{3}{\left(x \right)} + \cos^{3}{\left(x \right)}}\,dx=\frac{\pi}{4}$ |
| 積分の漸化式 | `integral_reduction/beta_integer` (x−α)ᵐ(β−x)ⁿ（ベータ積分） | 9 | 展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +6） | x−1=2t と置き、部分積分で次数を移す（13） | $\int_{1}^{3} \left(3 - x\right)^{3} \left(x - 1\right)^{2}\,dx=\frac{16}{15}$ |
| 区分求積法 | `riemann_sum/quarter_pi` Σn/(n²+k²) | 11 | 和の極限を定積分に直す（区分求積）、x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる |  | $\lim_{n\to\infty}\sum_{k=1}^{n}\frac{n}{n^2+k^2}=\frac{\pi}{4}$ |
| 微分方程式（積の微分の逆向き・変数分離） | `differential_equation/integral_to_de` 積分方程式から f'=2f | 8 | 積分方程式を微分して微分方程式にする、eᵃˣ を掛けて積の微分の形にする、基本公式を当てはめる |  | $f(x)=1+2\int_0^x f(t)\,dt$ を満たす $f(x)$。答え：$f(x)=e^{2x}$ |
| 定数を含む定積分と最小 | `parameter_integral/least_squares` ∫(f−a)² を最小にする定数 | 8 | 展開・項の分割をする、基本公式を当てはめる、二次関数の最小を求める、端点を代入して値を整理する（数値 +2） |  | $\int_0^1 (e^x-a)^2\,dx$ の最小値（$a=e-1$ で最小）（答え $- \frac{e^{2}}{2} - \frac{3}{2} + 2 e$） |
| 定数を含む定積分と最小 | `parameter_integral/abs_minimum` |x−a| の定積分の最小 | 10 | 定数の値で場合分けする、絶対値の中の符号で区間を分ける、基本公式を当てはめる、二次関数の最小を求める（数値 +1） |  | $0\le a\le 2$ で $\int_0^2 |x-a|\,dx$ の最小値（$a=1$ で最小）（答え $1$） |
| 微分方程式（積の微分の逆向き・変数分離） | `differential_equation/linear_first_order` f'+f=x（eˣ を掛ける） | 11 | eᵃˣ を掛けて積の微分の形にする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う、部分積分をする（数値 +1） |  | $f'(x)+f(x)=x,\ f(0)=0$ を満たす $f(x)$（答え $f(x)=x - 1 + e^{- x}$） |
| 曲線で囲まれた面積 | `area_between/trig_curves` 正弦と余弦の間 | 8 | 交点と上下関係から面積を立式する、基本公式を当てはめる、端点を代入して値を整理する（数値 +3） |  | $\frac{\pi}{4}\le x\le\frac{5\pi}{4}$ で $y=\sin x$ と $y=\cos x$ に囲まれた部分の面積（答え $2 \sqrt{2}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/cross_section` 断面が正方形の立体 | 8 | 断面積から体積を立式する、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $0\le x\le\pi$ で、$x$ 軸に垂直な断面が1辺 $\sin x$ の正方形である立体の体積（答え $\frac{\pi}{2}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/trig_x` 正弦曲線（次数下げ） | 8 | 回転体の体積を断面から立式する、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $y=\sin x\ (0\le x\le\pi)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi^{2}}{2}$） |
| 速度と位置・道のり | `motion/distance` 道のり（符号で分ける） | 9 | 速度から位置・道のりを立式する、絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | 速度 $v(t)=t^2-3t+2$ で動く点の $0\le t\le 3$ における道のり（$\int_{0}^{3} \left|{x^{2} - 3 x + 2}\right|\,dx=\frac{11}{6}$） |
| 速度と位置・道のり | `motion/plane_distance` 平面上の道のり | 9 | 速度から位置・道のりを立式する、曲線の長さを立式し、根号を外す、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $x=e^t\cos t,\ y=e^t\sin t$ の $0\le t\le 1$ における道のり（答え $\sqrt{2} \left(-1 + e\right)$） |
| y軸の周りの回転体 | `volume_shell/shell_exp` x e^{−x²} | 9 | 円筒分割（バームクーヘン型）で体積を立式する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する |  | $0\le x\le 1,\ 0\le y\le e^{-x^2}$ を $y$ 軸の周りに回転した体積（答え $\pi \left(1 - e^{-1}\right)$） |
| 平均値・重心・パップス＝ギュルダンの定理 | `mean_centroid/centroid_semicircle` 半円板の重心 | 9 | 重心の座標を立式する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（数値 +1） |  | 半円板 $x^2+y^2\le 1,\ y\ge 0$ の重心の $y$ 座標 $\frac{1}{S}\int_0^1 y\cdot 2\sqrt{1-y^2}\,dy$（$S$ は面積）（答え $\frac{4}{3 \pi}$） |
| 曲線の長さと回転面の面積 | `curve_length/catenary` 懸垂線（完全平方） | 9 | 曲線の長さを立式し、根号を外す、展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $y=\frac{e^x+e^{-x}}{2}\ (0\le x\le 1)$ の長さ（答え $- \frac{1}{2 e} + \frac{e}{2}$） |
| 曲線で囲まれた面積 | `area_between/parametric_area` 媒介変数で表された曲線（サイクロイド） | 10 | 媒介変数で面積を立式する、展開・項の分割をする、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $x=\theta-\sin\theta,\ y=1-\cos\theta\ (0\le\theta\le 2\pi)$ と $x$ 軸で囲まれた部分の面積（答え $3 \pi$） |
| y軸の周りの回転体 | `volume_shell/log_curve` y で積分する（逆関数で表す） | 10 | 回転体の体積を断面から立式する、x=f(t) と置いて逆関数を外す、一次式の合成を戻す、端点を代入して値を整理する（数値 +1） | 円筒分割（バームクーヘン型）（11） | 曲線 $y=\log x$、$x$ 軸、直線 $x=e$ で囲まれた部分を $y$ 軸の周りに回転した体積（答え $\frac{\pi \left(1 + e^{2}\right)}{2}$） |
| 曲線の長さと回転面の面積 | `curve_length/cycloid` サイクロイド（半角） | 10 | 曲線の長さを立式し、根号を外す、次数下げ・積和の公式を使う、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $x=\theta-\sin\theta,\ y=1-\cos\theta\ (0\le\theta\le 2\pi)$ の長さ（答え $8$） |
| 曲線の長さと回転面の面積 | `curve_length/surface_cubic` 三次曲線の回転面 | 10 | 回転面の面積を立式する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（数値 +2） |  | $y=\frac{x^3}{3}\ (0\le x\le 1)$ を $x$ 軸の周りに回転した曲面の面積（公式 $2\pi\int f(x)\sqrt{1+f'(x)^2}\,dx$ を用いてよい）（答え $\frac{\pi \left(-1 + 2 \sqrt{2}\right)}{9}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/exp_sin_x` 減衰振動（次数下げ＋循環） | 11 | 回転体の体積を断面から立式する、次数下げ・積和の公式を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、端点を代入して値を整理する（数値 +2） | 部分積分を2回して同じ積分を解く（20） | $y=e^{-x}\sin x\ (0\le x\le\pi)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi \left(1 - e^{- 2 \pi}\right)}{8}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/overlap` x軸の両側にまたがる図形（回転後の重なり） | 11 | 回転体の体積を断面から立式する、回転後の重なりを見て外側の曲線を選ぶ、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $0\le x\le\pi,\ -\frac{1}{2}\sin x\le y\le\sin x$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi^{2}}{2}$） |
| 曲線で囲まれた面積 | `area_between/tangent_area` 曲線と接線 | 12 | 接線の方程式を求める、交点と上下関係から面積を立式する、部分積分をする、端点を代入して値を整理する（数値 +1） |  | 曲線 $y=\log x$、原点を通るその接線、$x$ 軸で囲まれた部分の面積（答え $-1 + \frac{e}{2}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/log_x` 対数曲線（部分積分2回） | 12 | 回転体の体積を断面から立式する、部分積分をする、部分積分を繰り返す（追加1回ごと）、端点を代入して値を整理する（数値 +1） |  | $y=\log x\ (1\le x\le e)$ を $x$ 軸の周りに回転した体積（答え $\pi \left(-2 + e\right)$） |
| y軸の周りの回転体 | `volume_shell/shell_sine` x sin x | 12 | 円筒分割（バームクーヘン型）で体積を立式する、部分積分をする、端点を代入して値を整理する（数値 +2） |  | $0\le x\le\pi,\ 0\le y\le\sin x$ を $y$ 軸の周りに回転した体積（答え $2 \pi^{2}$） |
| 曲線の長さと回転面の面積 | `curve_length/astroid` アステロイド（対称性で4倍） | 12 | 曲線の長さを立式し、根号を外す、周期性で積分区間を移す、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $x=\cos^3\theta,\ y=\sin^3\theta\ (0\le\theta\le 2\pi)$ の長さ（答え $6$） |

## Lv4（スコア 13〜18）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 半角置換 t=tan(x/2) | `half_angle/log_value` 対数で値が決まる | 14 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\log{\left(2 \right)}$（誘導：t=tan(x/2) とおく） |
| 半角置換 t=tan(x/2) | `half_angle/perfect_square` 分母が完全平方になる | 14 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、一次式の合成を戻す、端点を代入して値を整理する（数値 +1） |  | $t=\tan\frac{x}{2}$ とおいて求めよ。（$\int_{0}^{\frac{\pi}{2}} \frac{1}{4 \sin{\left(x \right)} + 3 \cos{\left(x \right)} + 5}\,dx=\frac{1}{6}$）（誘導：t=tan(x/2) とおく） |
| 奇数乗・逆数の三角関数 | `trig_odd_power/reciprocal_cube` 1/cos³x（t=sin x と重複因数の部分分数） | 16 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、重複因数を含む部分分数に分解する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{3}} \frac{1}{\cos^{3}{\left(x \right)}}\,dx=\frac{\log{\left(\sqrt{3} + 2 \right)}}{2} + \sqrt{3}$ |
| 置換して全体を書き直す | `substitution_rewrite/reciprocal_difference` (x²+1)/(x⁴+1)（t=x−1/x） | 13 | 展開・項の分割をする、置換して被積分関数全体を書き直す、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $t=x-\frac{1}{x}$ とおいて求めよ。（$\int_{1}^{\frac{\sqrt{2}}{2} + \frac{\sqrt{6}}{2}} \frac{x^{2} + 1}{x^{4} + 1}\,dx=\frac{\sqrt{2} \pi}{8}$）（誘導：t=x−1/x とおく） |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic_definite` log(1+x²)（tan置換に続く） | 14 | 部分積分をする、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \log{\left(x^{2} + 1 \right)}\,dx=-2 + \log{\left(2 \right)} + \frac{\pi}{2}$ |
| 置換と部分積分の併用 | `parts_with_substitution/exp_quotient_square` x eˣ/(eˣ+a)²（部分積分の後に置換と部分分数） | 15 | 部分積分をする、置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\log{\left(2 \right)}} \frac{x e^{x}}{\left(e^{x} + 1\right)^{2}}\,dx=- \frac{\log{\left(2 \right)}}{3} + \log{\left(\frac{4}{3} \right)}$ |
| 置換と部分積分の併用 | `parts_with_substitution/root_parts_twice` √x sin√x（置換の後に部分積分2回） | 15 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、部分積分をする、部分積分を繰り返す（追加1回ごと）、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\pi^{2}} \sqrt{x} \sin{\left(\sqrt{x} \right)}\,dx=-8 + 2 \pi^{2}$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic_composed` cos x log(1+sin²x)（置換・部分積分・tan置換） | 18 | f(g(x))g'(x) の形を見つける、置換に合わせて積分区間を変える、部分積分をする、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \log{\left(\sin^{2}{\left(x \right)} + 1 \right)} \cos{\left(x \right)}\,dx=-2 + \log{\left(2 \right)} + \frac{\pi}{2}$ |
| 部分分数（重複因数） | `partial_fraction_repeated/squared_linear` 一次因数の2乗 | 13 | 異なる一次因数の部分分数に分解する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \left(x - 1\right)^{2}}\,dx=\log{\left(\left|{\frac{x}{x - 1}}\right| \right)} - \frac{1}{x - 1}+C$（途中式のまま $\log{\left(\left|{x}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)} - \frac{1}{x - 1}$ を最後に整理） |
| 部分分数（重複因数） | `partial_fraction_repeated/definite_repeated` 定積分 | 14 | 異なる一次因数の部分分数に分解する、重複因数を含む部分分数に分解する、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{1}^{2} \frac{1}{x^{2} \left(x + 1\right)}\,dx=\log{\left(\frac{3}{4} \right)} + \frac{1}{2}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/even_power` 1/(x²(x²+a²))（x² の部分分数とtan置換） | 15 | 既約二次因数を含む部分分数に分解する、基本公式を当てはめる、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{\sqrt{3}} \frac{1}{x^{2} \left(x^{2} + 1\right)}\,dx=- \frac{\sqrt{3}}{3} - \frac{\pi}{12} + 1$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/double_quadratic_log` 1/((x+1)²(x²+1))（部分分数と対数） | 17 | 重複因数を含む部分分数に分解する、既約二次因数を含む部分分数に分解する、一次式の合成を戻す、f'/f の公式（log|f|）を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{1}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(2 \right)}}{4} + \frac{1}{4}$ |
| x=a sinθ（円の一部） | `sine_substitution/x_squared_root` x²√(a²−x²) | 13 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う（数値 +1） |  | $\int_{0}^{1} x^{2} \sqrt{1 - x^{2}}\,dx=\frac{\pi}{16}$ |
| 根号を含む式の置換 | `root_substitution/euler_definite` 1/√(x²+1) | 13 | t=x+√(x²+1) と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{\sqrt{x^{2} + 1}}\,dx=\log{\left(1 + \sqrt{2} \right)}$（誘導：t=x+√(x²+1) とおく） |
| 根号を含む式の置換 | `root_substitution/exp_root_log` 1/√(eˣ+1)（t=√(eˣ+1) の後に部分分数） | 13 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、異なる一次因数の部分分数に分解する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{\log{\left(3 \right)}}^{\log{\left(8 \right)}} \frac{1}{\sqrt{e^{x} + 1}}\,dx=\log{\left(\frac{3}{2} \right)}$ |
| 根号を含む式の置換 | `root_substitution/exp_root_definite` √(eˣ−1)（t=√(eˣ−1)） | 14 | 根号全体を置き換えて有理化する、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +1） |  | $\int_{0}^{\log{\left(2 \right)}} \sqrt{e^{x} - 1}\,dx=2 - \frac{\pi}{2}$ |
| 根号を含む式の置換 | `root_substitution/x_root_difference` 1/(x√(x²−a²))（t=√(x²−a²) の後にtan置換） | 14 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{2 \sqrt{3}}{3}}^{\sqrt{2}} \frac{1}{x \sqrt{x^{2} - 1}}\,dx=\frac{\pi}{12}$ |
| 根号を含む式の置換 | `root_substitution/root_square_exponential` √(x²+1)（x=(eᵗ−e^{−t})/2） | 15 | x=(eᵗ−e^{−t})/2 と置く、置換に合わせて積分区間を変える、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{3}{4}} \sqrt{x^{2} + 1}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{15}{32}$（誘導：x=(eᵗ−e^{−t})/2 とおく） |
| 根号を含む式の置換 | `root_substitution/root_to_tangent` √x/(x+1)（t=√x の後にtan置換） | 15 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{\sqrt{x}}{x + 1}\,dx=2 - \frac{\pi}{2}$ |
| 根号を含む式の置換 | `root_substitution/exp_root_split` √(eˣ+1)（t=√(eˣ+1) の後に割り算と部分分数） | 15 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、異なる一次因数の部分分数に分解する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{\log{\left(3 \right)}}^{\log{\left(8 \right)}} \sqrt{e^{x} + 1}\,dx=\log{\left(\frac{3}{2} \right)} + 2$ |
| 根号を含む式の置換 | `root_substitution/root_square_definite` √(x²+1) | 18 | t=x+√(x²+1) と置く、部分積分をする、もとの積分が再び現れる等式を解く |  | $\int_{0}^{1} \sqrt{x^{2} + 1}\,dx=\frac{\log{\left(1 + \sqrt{2} \right)}}{2} + \frac{\sqrt{2}}{2}$（誘導：t=x+√(x²+1) とおく） |
| 逆関数の定積分 | `inverse_function_integral/exp_product_inverse` xeˣ の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、部分積分を繰り返す（追加1回ごと）（数値 +1） |  | $f(x)=xe^x\ (x\ge 0)$ の逆関数を $f^{-1}(x)$ とする。$\int_0^e f^{-1}(x)\,dx$ を求めよ。（答え $-1 + e$） |
| 逆関数の定積分 | `inverse_function_integral/tangent_inverse` tan の逆関数 | 13 | x=f(t) と置いて逆関数を外す、置換に合わせて積分区間を変える、部分積分をする、f'/f の公式（log|f|）を使う、端点を代入して値を整理する（数値 +1） |  | $f(x)=\tan x\ \left(-\frac{\pi}{2}< x<\frac{\pi}{2}\right)$ の逆関数を $f^{-1}(x)$ とする。$\int_0^1 f^{-1}(x)\,dx$ を求めよ。（答え $- \frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$） |
| 区間の反転（King property） | `interval_reversal/sum_to_one_trig` sin²x・cos²x と 1/(1+eˣ)（次数下げに続く） | 16 | f(x)+f(−x) が一定になる組を作る、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \frac{\cos^{2}{\left(x \right)}}{e^{x} + 1}\,dx=\frac{\pi}{4}$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_tangent` 1/((1+eˣ)(x²+a²))（tan置換に続く） | 18 | f(x)+f(−x) が一定になる組を作る、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{-1}^{1} \frac{1}{\left(x^{2} + 1\right) \left(e^{x} + 1\right)}\,dx=\frac{\pi}{4}$ |
| 積分の漸化式 | `integral_reduction/tan_power` tanⁿx（Tₙ+Tₙ₋₂） | 13 | 積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、sin²x+cos²x=1 で書き換える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{4}} \tan^{6}{\left(x \right)}\,dx=\frac{13}{15} - \frac{\pi}{4}$ |
| 区分求積法 | `riemann_sum/product` 積の極限（対数をとる） | 13 | 和の極限を定積分に直す（区分求積）、積の極限の対数をとる、部分積分をする、端点を代入して値を整理する（数値 +2） |  | $\lim_{n\to\infty}\left(\frac{(2n)!}{n!\,n^n}\right)^{\frac{1}{n}}=\frac{4}{e}$ |
| 積分の漸化式 | `integral_reduction/wallis_even` sinⁿx（偶数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \sin^{6}{\left(x \right)}\,dx=\frac{5 \pi}{32}$ |
| 積分の漸化式 | `integral_reduction/wallis_odd` cosⁿx（奇数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \cos^{7}{\left(x \right)}\,dx=\frac{16}{35}$ |
| 積分の漸化式 | `integral_reduction/poly_exp_n` xⁿeˣ（Iₙ=e−nIₙ₋₁） | 15 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{1} x^{4} e^{x}\,dx=-24 + 9 e$ |
| 積分で表された関数 | `integral_function/two_constants` 2つの定数をおく積分方程式 | 14 | 定積分を未知の定数とおく、定積分を未知の定数とおく、未知の定数の連立方程式を解く、基本公式を当てはめる（数値 +2） |  | $f(x)=x+\int_0^1 (x-t)f(t)\,dt$ を満たす $f(x)$ を求めよ。答え：$f(x)=\frac{18}{13}x-\frac{4}{13}$ |
| 微分方程式（積の微分の逆向き・変数分離） | `differential_equation/convolution` x と t を含む積分方程式（2回微分する） | 18 | 積分方程式を微分して微分方程式にする、積分方程式を微分して微分方程式にする、eᵃˣ を掛けて積の微分の形にする、eᵃˣ を掛けて積の微分の形にする、未知の定数の連立方程式を解く（数値 +1） |  | $f(x)=x+\int_0^x (x-t)f(t)\,dt$ を満たす $f(x)$。答え：$f(x)=\frac{e^x-e^{-x}}{2}$ |
| 断面積と x軸の周りの回転体 | `volume_rotation/tangent_profile` 1/(x²+1) の回転体（tan置換と次数下げ） | 14 | 回転体の体積を断面から立式する、x=a tanθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $y=\frac{1}{x^2+1}\ (0\le x\le 1)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi}{4} + \frac{\pi^{2}}{8}$） |
| 曲線で囲まれた面積 | `area_between/astroid_area` アステロイドの面積（媒介変数と次数下げ） | 15 | 媒介変数で面積を立式する、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する |  | $x=\cos^3\theta,\ y=\sin^3\theta$ で囲まれた部分の面積（答え $\frac{3 \pi}{8}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/x_trig` x sin x・x cos x（次数下げと部分積分2回） | 15 | 回転体の体積を断面から立式する、次数下げ・積和の公式を使う、部分積分をする、部分積分を繰り返す（追加1回ごと）、端点を代入して値を整理する（数値 +1） |  | $y=x\sin x\ (0\le x\le\pi)$ を $x$ 軸の周りに回転した体積（答え $- \frac{\pi^{2}}{4} + \frac{\pi^{4}}{6}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/cycloid` サイクロイドの回転体 | 16 | 回転体の体積を断面から立式する、媒介変数で面積を立式する、置換に合わせて積分区間を変える、展開・項の分割をする、次数下げ・積和の公式を使う、sin²x+cos²x=1 で書き換える、端点を代入して値を整理する |  | サイクロイド（1周期分）を $x$ 軸の周りに回転した体積（答え $5 \pi^{2}$） |
| 曲線の長さと回転面の面積 | `curve_length/log_cosine` y=log(cos x) の長さ | 17 | 曲線の長さを立式し、根号を外す、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、異なる一次因数の部分分数に分解する、端点を代入して値を整理する |  | $y=\log(\cos x)\ (0\le x\le\frac{\pi}{6})$ の長さ（答え $\frac{\log{\left(3 \right)}}{2}$） |
| 断面積と x軸の周りの回転体 | `volume_rotation/astroid` アステロイドの回転体 | 18 | 回転体の体積を断面から立式する、媒介変数で面積を立式する、置換に合わせて積分区間を変える、sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、展開・項の分割をする、端点を代入して値を整理する（数値 +1） |  | $x=\cos^3\theta,\ y=\sin^3\theta$ の上半分を $x$ 軸の周りに回転した体積（答え $\frac{32 \pi}{105}$） |
| y軸の周りの回転体 | `volume_shell/circle_product` x√(a²−x²) の y 軸回転（円筒分割と三角置換） | 18 | 円筒分割（バームクーヘン型）で体積を立式する、x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、端点を代入して値を整理する |  | $0\le y\le x\sqrt{1-x^2}$ を $y$ 軸の周りに回転した体積（答え $\frac{\pi^{2}}{8}$） |
| 曲線の長さと回転面の面積 | `curve_length/log_curve` y=log x・y=eˣ の長さ（根号の置換と部分分数） | 18 | 曲線の長さを立式し、根号を外す、根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（数値 +1） |  | $y=\log x\ (\sqrt{3}\le x\le 2\sqrt{2})$ の長さ（答え $\frac{\log{\left(\frac{3}{2} \right)}}{2} + 1$） |

## Lv5（スコア 19〜25）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 半角置換 t=tan(x/2) | `half_angle/with_tangent` tan置換に続く | 19 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\cos{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$（誘導：t=tan(x/2) とおく） |
| 半角置換 t=tan(x/2) | `half_angle/sine_tangent` 1/(2+sin x)（平方完成とtan置換に続く） | 21 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える（数値 +2） |  | $t=\tan\frac{x}{2}$ とおいて求めよ。（$\int_{0}^{\frac{\pi}{2}} \frac{1}{\sin{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$）（誘導：t=tan(x/2) とおく） |
| 部分分数（既約二次因数） | `rational_quadratic_factor/linear_quadratic` 一次因数と x²+1 | 19 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{2}{\left(x + 1\right) \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/double_quadratic` x/((x+1)²(x²+1))（部分分数とtan置換） | 21 | 重複因数を含む部分分数に分解する、既約二次因数を含む部分分数に分解する、一次式の合成を戻す、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{x}{\left(x + 1\right)^{2} \left(x^{2} + 1\right)}\,dx=- \frac{1}{4} + \frac{\pi}{8}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/cubic_sum` x³+1 の因数分解 | 22 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{1}{x^{3} + 1}\,dx=\frac{\log{\left(2 \right)}}{3} + \frac{\sqrt{3} \pi}{9}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/quartic` x⁴+1 を2つの二次式に分ける | 25 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +4） |  | $\int_{0}^{1} \frac{1}{x^{4} + 1}\,dx=\frac{\sqrt{2} \left(2 \log{\left(1 + \sqrt{2} \right)} + \pi\right)}{8}$ |
| 区間の反転（King property） | `interval_reversal/king_log` log(1+tan x) | 19 | x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{4}} \log{\left(\tan{\left(x \right)} + 1 \right)}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 区間の反転（King property） | `interval_reversal/x_over_sine` x/(1+sin x)（反転と半角の公式） | 19 | x=a+b−t と置いて元の積分と比べる、次数下げ・積和の公式を使う、一次式の合成を戻す、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x}{\sin{\left(x \right)} + 1}\,dx=\pi$ |
| 区間の反転（King property） | `interval_reversal/complementary_cubic` sin³x/(sin x+cos x)（反転して約分） | 20 | x=a+b−t と置いて元の積分と比べる、因数分解して約分する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin{\left(x \right)} + \cos{\left(x \right)}}\,dx=- \frac{1}{4} + \frac{\pi}{4}$ |
| 逆数による置換 | `reciprocal_substitution/rational_pair` x³ を含む分母の組 | 22 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{\frac{\sqrt{3}}{3}}^{\sqrt{3}} \frac{1}{\left(x^{2} + 1\right) \left(x^{3} + 1\right)}\,dx=\frac{\pi}{12}$ |
| 区間の反転（King property） | `interval_reversal/x_weighted_log` x sin x/(a²−cos²x)（反転・置換・部分分数） | 23 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、異なる一次因数の部分分数に分解する、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{4 - \cos^{2}{\left(x \right)}}\,dx=\frac{\pi \log{\left(3 \right)}}{4}$ |
| 区間の反転（King property） | `interval_reversal/king_log_rational` log(1+x)/(1+x²)（tan置換のあと反転） | 24 | x=a tanθ と置く、置換に合わせて積分区間を変える、x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{\log{\left(x + 1 \right)}}{x^{2} + 1}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 区間の反転（King property） | `interval_reversal/x_weighted` x sin x/(1+cos²x) | 25 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、x=a tanθ と置く、置換に合わせて積分区間を変える、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{2}}{4}$ |
| 積分の漸化式 | `integral_reduction/wallis_general` 一般のnの sinⁿx | 19 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、漸化式から一般のnの値を求める、端点を代入して値を整理する（数値 +2） |  | $I_n=\int_0^{\pi/2}\sin^n x\,dx$ を一般の自然数 $n$ について求めよ（検算は $n=10$）。（答え $\frac{63 \pi}{512}$） |
| 曲線の長さと回転面の面積 | `curve_length/parabola` 放物線（√(x²+1) の積分） | 22 | 曲線の長さを立式し、根号を外す、t=x+√(x²+1) と置く、部分積分をする、もとの積分が再び現れる等式を解く |  | $y=\frac{x^2}{2}\ (0\le x\le 1)$ の長さ（答え $\frac{\log{\left(1 + \sqrt{2} \right)}}{2} + \frac{\sqrt{2}}{2}$）（誘導：t=x+√(x²+1) とおく） |

## Lv6（固定問題で扱う分野）

| ID | 分野 | 教科書（予定） | 生成しない理由 |
| --- | --- | --- | --- |
| `riemann_sum_limit` | 区分求積と評価・はさみうちを組み合わせる極限 | 第10章 積分と数列／01 区分求積法 | 和を積分に直すだけでは決まらず、不等式による評価が要る |
| `sum_integral_comparison` | 和と積分の比較による評価 | 第10章 積分と数列／02 和と積分の比較 | 答えが不等式・漸近評価で、値ではない |
| `integral_inequality` | 積分の不等式 | 第10章 積分と数列／03 積分の不等式 | 証明問題で、評価する関数の選び方が問題ごとに違う |
| `reduction_limit` | 積分漸化式の極限（ウォリスの公式など） | 第10章 積分と数列／05 ウォリスの公式 | 漸化式の導出に加え、はさみうちによる極限が要る |
| `beta_integral` | ベータ積分（整数指数） | 第10章 積分と数列／06 ベータ積分 | 二変数の漸化式と対称性を組み合わせる。実数指数は広義積分になるため扱わない |
| `integral_equation_kernel` | x と t を含む積分方程式（発展） | 第4章 積分／08 積分方程式 | 生成する2回微分の型を超え、関数の決定に場合分けや評価が要る |
| `repeated_integration_bound` | 積分を繰り返して eˣ・log x を多項式で評価する | 第12章 近似と広義積分／01 テイラーの公式 | 答えが不等式。剰余項の公式は使わず、積分の繰り返しで示す |
| `area_comparison` | 台形・長方形の面積との比較による評価 | 第10章 積分と数列／02 和と積分の比較 | 答えが不等式で、比べる図形の選び方が問題ごとに違う |
| `integral_series` | 積分値を項とする無限級数 | 第10章 積分と数列／04 積分と漸化式 | ∫e^{−x}|sin x| を区間ごとに足すなど、積分と無限等比級数を組み合わせる |
| `tilted_axis_rotation` | 座標軸に平行でない直線の周りの回転体 | 第9章 積分の応用／03 回転体 | 回転軸に沿った座標の取り直しが問題ごとに違う |
| `taylor_integral_remainder` | 積分で表した剰余項による評価（テイラーの公式） | 第12章 近似と広義積分／01 テイラーの公式 | 答えが不等式。剰余項は部分積分の繰り返しで導く形で問題文に示す |
| `quadrature_error` | 台形公式・シンプソン公式の誤差の評価 | 第12章 近似と広義積分／02 台形公式とシンプソン公式（03 誤差） | 答えが不等式。誤差の式は部分積分による誘導つきで示す |
| `parameter_differentiation` | 定数について微分して積分を求める | 第12章 近似と広義積分（発展） | 微分と積分の順序の交換を問題文で認めて使う。発想が登録した操作で表せない |

## 網羅の確認

よくある置換・部分積分・出題と、教科書（微積分の体系的解説）の第4〜12章の小節を、どの細分類が扱うかの対応です。生成しないものは Lv6 の固定問題か、扱わない範囲に対応させます。検査で、全ての項目に登録済みの対応先があることを確かめます。

### よくある置換

| 項目 | 細分類（Lv） |
| --- | --- |
| t=ax+b（一次式） | `substitution_rewrite/linear_product` 置換して全体を書き直す：一次式のべきとxの積（3）<br>`substitution_rewrite/definite_bounds` 置換して全体を書き直す：区間を変えて定積分（3） |
| t=g(x)（f(g(x))g'(x) の形） | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（2）<br>`visible_composition/exp_chain` f(g(x))g'(x) の形：指数の合成（2）<br>`visible_composition/trig_chain` f(g(x))g'(x) の形：三角関数の合成（2）<br>`visible_composition/log_chain` f(g(x))g'(x) の形：対数の合成（2） |
| t=x² | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（3） |
| t=√(ax+b) | `substitution_rewrite/linear_root` 置換して全体を書き直す：一次式の根号とxの積（3）<br>`root_substitution/linear_root_fraction` 根号を含む式の置換：t=√(x+1) で部分分数へ（3） |
| t=√x | `root_substitution/root_ratio_definite` 根号を含む式の置換：t=√x で有理化（3）<br>`parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（3） |
| t=eˣ | `substitution_rewrite/exp_rational` 置換して全体を書き直す：t=eˣ で有理関数にする（3） |
| t=√(eˣ−1) | `root_substitution/exp_root_definite` 根号を含む式の置換：√(eˣ−1)（t=√(eˣ−1)）（4） |
| x=eᵗ（log の中身） | `exp_trig_cyclic/log_argument` 指数×三角関数（同型出現）：sin(log x)（x=eᵗ と置く）（2） |
| t=sin x・t=cos x（奇数乗） | `trig_odd_power/odd_power` 奇数乗・逆数の三角関数：sin³x（2）<br>`trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（3）<br>`trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（3） |
| t=tan x（sin²x・cos²x の式） | `trig_odd_power/tan_x_even` 奇数乗・逆数の三角関数：sin²x・cos²x の分母（t=tan x）（3） |
| t=tan(x/2)（誘導つき） | `half_angle/log_value` 半角置換 t=tan(x/2)：対数で値が決まる（4）<br>`half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（5） |
| x=a sinθ | `sine_substitution/reciprocal_root` x=a sinθ（円の一部）：1/√(a²−x²)（3）<br>`sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3）<br>`sine_substitution/x_squared_root` x=a sinθ（円の一部）：x²√(a²−x²)（4）<br>`sine_substitution/complete_square_root` x=a sinθ（円の一部）：平方完成して x−p=a sinθ（3） |
| x=a tanθ | `tangent_substitution/basic` x=a tanθ：1/(1+x²)（3）<br>`tangent_substitution/squared_denominator` x=a tanθ：1/(1+x²)²（3）<br>`complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（3）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（5） |
| x=−t（偶関数・奇関数） | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（2）<br>`interval_reversal/sum_to_one_exp` 区間の反転（King property）：1/(1+eˣ) の対称区間（3） |
| x=a+b−t（区間の反転） | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`interval_reversal/king_log` 区間の反転（King property）：log(1+tan x)（5）<br>`interval_reversal/x_weighted` 区間の反転（King property）：x sin x/(1+cos²x)（5） |
| x=1/t（逆数） | `reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3）<br>`reciprocal_substitution/rational_pair` 逆数による置換：x³ を含む分母の組（5） |
| t=x−1/x（誘導つき） | `substitution_rewrite/reciprocal_difference` 置換して全体を書き直す：(x²+1)/(x⁴+1)（t=x−1/x）（4） |
| t=x+√(x²+1)（誘導つき） | `root_substitution/euler_definite` 根号を含む式の置換：1/√(x²+1)（4）<br>`root_substitution/root_square_definite` 根号を含む式の置換：√(x²+1)（4） |
| x=f(t)（逆関数） | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3）<br>`inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（4） |
| x=(eᵗ−e^{−t})/2（誘導つき） | `root_substitution/root_square_exponential` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4） |
| x=a cosθ（x=a sinθ と同じ扱い） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3） |

### 部分積分の f' の選び方

| 項目 | 細分類（Lv） |
| --- | --- |
| f'=1（相手が log x） | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（2）<br>`parts_repeated/log_square` 部分積分の反復：(log x)²（3） |
| f'=1（相手が log(1+x²)） | `parts_with_substitution/log_quadratic_definite` 置換と部分積分の併用：log(1+x²)（tan置換に続く）（4） |
| f'=eˣ（相手が多項式） | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（2）<br>`parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（3）<br>`parts_repeated/cubic_exp` 部分積分の反復：三次式×指数関数（3） |
| f'=sin x・cos x（相手が多項式） | `parts_single/poly_trig` 1回の部分積分：一次式×三角関数（2）<br>`parts_single/definite` 1回の部分積分：定積分の部分積分（2）<br>`parts_repeated/quadratic_trig` 部分積分の反復：二次式×三角関数（3） |
| f'=xⁿ（相手が log x） | `parts_single/poly_log` 1回の部分積分：多項式×対数（2）<br>`parts_with_substitution/log_linear_definite` 置換と部分積分の併用：x log(1+x)（割り算を伴う）（3） |
| f'=1/x²（相手が log x） | `parts_single/log_over_square` 1回の部分積分：log x/x²（f'=1/x²）（2） |
| f'=1/cos²x（相手が x） | `parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（2） |
| f'=xe^{x²}（置換と併用） | `parts_with_substitution/odd_power_exp` 置換と部分積分の併用：x³ e^{x²}（3） |
| f'=eˣ と三角関数（同型出現、別解） | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1）<br>`exp_trig_cyclic/definite` 指数×三角関数（同型出現）：定積分（1） |
| f'=sin x と sinⁿ⁻¹x（積分の漸化式） | `integral_reduction/wallis_even` 積分の漸化式：sinⁿx（偶数次）（4）<br>`integral_reduction/wallis_general` 積分の漸化式：一般のnの sinⁿx（5） |
| 逆関数を置換したあとの部分積分 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/exp_product_inverse` 逆関数の定積分：xeˣ の逆関数（4） |
| 積の微分の逆向き（部分積分を使わない公式） | `product_rule_reverse/exp_log` 積・商の微分の逆向き：eˣ(f+f')（対数）（1）<br>`product_rule_reverse/exp_rational_split` 積・商の微分の逆向き：分けてから eˣ(f+f') にする（2） |
| f'=1（相手が log(x+√(x²+1))） | `exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（3） |

### よくある出題

| 項目 | 細分類（Lv） |
| --- | --- |
| 1/6・1/12公式 | `definite_basic/one_sixth` 基本的な定積分：1/6公式（1）<br>`definite_basic/one_twelfth` 基本的な定積分：1/12公式（2）<br>`area_between/parabola_line` 曲線で囲まれた面積：放物線と直線（1/6公式）（2） |
| 絶対値を含む定積分 | `absolute_value/polynomial_split` 絶対値を含む定積分：二次式の符号で3区間に分ける（2）<br>`parameter_integral/abs_parameter` 定数を含む定積分と最小：|x−a| の定積分を a で表す（2） |
| 定数を含む定積分の最大・最小 | `parameter_integral/abs_minimum` 定数を含む定積分と最小：|x−a| の定積分の最小（3）<br>`parameter_integral/least_squares` 定数を含む定積分と最小：∫(f−a)² を最小にする定数（3） |
| 定積分で表された関数（微分・極値・方程式） | `integral_function/derivative_bound` 積分で表された関数：上端が関数の積分を微分（2）<br>`integral_function/extremum` 積分で表された関数：積分で表された関数の極値（2）<br>`integral_function/constant_unknown` 積分で表された関数：定数とおく積分方程式（2）<br>`integral_function/two_constants` 積分で表された関数：2つの定数をおく積分方程式（4） |
| 区分求積法 | `riemann_sum/power` 区分求積法：(1/n)Σ(k/n)²（2）<br>`riemann_sum/log_two` 区分求積法：Σ1/(n+k)（2）<br>`riemann_sum/quarter_pi` 区分求積法：Σn/(n²+k²)（3）<br>`riemann_sum/product` 区分求積法：積の極限（対数をとる）（4） |
| 積分の漸化式 | `integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（4）<br>`integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（4）<br>`integral_reduction/wallis_general` 積分の漸化式：一般のnの sinⁿx（5） |
| 面積（2曲線・接線・媒介変数） | `area_between/trig_curves` 曲線で囲まれた面積：正弦と余弦の間（3）<br>`area_between/tangent_area` 曲線で囲まれた面積：曲線と接線（3）<br>`area_between/parametric_area` 曲線で囲まれた面積：媒介変数で表された曲線（サイクロイド）（3） |
| 体積（断面・x軸回転・y軸回転） | `volume_rotation/cross_section` 断面積と x軸の周りの回転体：断面が正方形の立体（3）<br>`volume_rotation/trig_x` 断面積と x軸の周りの回転体：正弦曲線（次数下げ）（3）<br>`volume_shell/log_curve` y軸の周りの回転体：y で積分する（逆関数で表す）（3）<br>`volume_shell/shell_sine` y軸の周りの回転体：x sin x（3） |
| 曲線の長さ・道のり | `curve_length/cycloid` 曲線の長さと回転面の面積：サイクロイド（半角）（3）<br>`curve_length/catenary` 曲線の長さと回転面の面積：懸垂線（完全平方）（3）<br>`motion/distance` 速度と位置・道のり：道のり（符号で分ける）（3）<br>`motion/plane_distance` 速度と位置・道のり：平面上の道のり（3） |
| 対称性（偶奇・周期・反転・逆数） | `parity/mixed_parity` 偶関数・奇関数：奇関数部分を消し偶関数部分を2倍（2）<br>`periodicity/many_periods` 周期性：複数周期の絶対値（3）<br>`interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3） |
| 逆関数の定積分 | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3）<br>`inverse_function_integral/exp_product_inverse` 逆関数の定積分：xeˣ の逆関数（4） |
| 平均値・重心・パップス＝ギュルダン | `mean_centroid/mean_value` 平均値・重心・パップス＝ギュルダンの定理：関数の平均値（2）<br>`mean_centroid/centroid_semicircle` 平均値・重心・パップス＝ギュルダンの定理：半円板の重心（3）<br>`mean_centroid/pappus_torus` 平均値・重心・パップス＝ギュルダンの定理：円の回転体（パップス＝ギュルダン）（2） |
| 回転面の面積 | `curve_length/surface_sphere` 曲線の長さと回転面の面積：球面の一部（2）<br>`curve_length/surface_cubic` 曲線の長さと回転面の面積：三次曲線の回転面（3） |
| 近似値（台形公式・シンプソン公式） | `numerical_integration/trapezoid` 台形公式・シンプソン公式：台形公式（2等分）（2）<br>`numerical_integration/simpson` 台形公式・シンプソン公式：シンプソン公式（2等分）（2） |
| 微分方程式・積分方程式 | `differential_equation/separable` 微分方程式（積の微分の逆向き・変数分離）：f'=xf（変数分離）（2）<br>`differential_equation/integral_to_de` 微分方程式（積の微分の逆向き・変数分離）：積分方程式から f'=2f（3） |
| 積分を含む極限 | `integral_function/limit_of_integral` 積分で表された関数：積分を含む極限（2） |

### 教科書の小節との対応

| 項目 | 細分類（Lv） |
| --- | --- |
| 4-01 定積分の定義 | `riemann_sum/power` 区分求積法：(1/n)Σ(k/n)²（2） |
| 4-02 積分可能性 | `excluded:theory` 扱わない：積分可能性・原始関数の存在の証明（—） |
| 4-03 定積分の性質 | `definite_basic/reversed_bounds` 基本的な定積分：上端が下端より小さい（1）<br>`parameter_integral/abs_parameter` 定数を含む定積分と最小：|x−a| の定積分を a で表す（2） |
| 4-04 定積分と面積 | `absolute_value/polynomial_split` 絶対値を含む定積分：二次式の符号で3区間に分ける（2） |
| 4-05 微積分の基本定理 | `definite_basic/polynomial` 基本的な定積分：多項式の定積分（1） |
| 4-06 原始関数と不定積分 | `power_basic/integer_power` べき関数の基本公式：整数次の多項式（1） |
| 4-07 積分の微分 | `integral_function/derivative_bound` 積分で表された関数：上端が関数の積分を微分（2）<br>`integral_function/extremum` 積分で表された関数：積分で表された関数の極値（2）<br>`integral_function/limit_of_integral` 積分で表された関数：積分を含む極限（2） |
| 4-08 積分方程式 | `integral_function/constant_unknown` 積分で表された関数：定数とおく積分方程式（2）<br>`integral_function/two_constants` 積分で表された関数：2つの定数をおく積分方程式（4）<br>`differential_equation/integral_to_de` 微分方程式（積の微分の逆向き・変数分離）：積分方程式から f'=2f（3）<br>`differential_equation/convolution` 微分方程式（積の微分の逆向き・変数分離）：x と t を含む積分方程式（2回微分する）（4） |
| 5-01 基本公式 | `power_basic/negative_fractional` べき関数の基本公式：負・分数の指数（1）<br>`elementary_basic/exp_base` 指数・三角関数の基本公式：底がeでない指数関数（1） |
| 5-02 一次式の積分 | `linear_inner/power_linear` 一次式の合成：一次式のべき（1） |
| 5-03 展開と割り算 | `expand_divide/polynomial_division` 展開・分割・割り算：割り算で帯分数式にする（2） |
| 5-04 部分分数 | `partial_fraction_linear/two_factors` 部分分数（異なる一次因数）：2つの一次因数（3）<br>`partial_fraction_repeated/squared_linear` 部分分数（重複因数）：一次因数の2乗（4）<br>`rational_quadratic_factor/linear_quadratic` 部分分数（既約二次因数）：一次因数と x²+1（5） |
| 5-05 平方完成 | `complete_square_tangent/monic_definite` 平方完成とtan置換：x²の係数が1（3） |
| 5-06 三角関数の積分 | `trig_identity/power_reduction` 次数下げ・積和：2乗の次数下げ（2）<br>`trig_identity/product_to_sum` 次数下げ・積和：積を和に直す（2） |
| 6-01 置換積分の公式 | `visible_composition/power_chain` f(g(x))g'(x) の形：べきの合成（2）<br>`substitution_rewrite/linear_product` 置換して全体を書き直す：一次式のべきとxの積（3） |
| 6-02 分母とその微分 | `log_derivative/polynomial` 分母とその微分（f'/f）：多項式の分母（1） |
| 6-03 積分区間の変換 | `substitution_rewrite/definite_bounds` 置換して全体を書き直す：区間を変えて定積分（3） |
| 6-04 逆関数による置換 | `inverse_function_integral/polynomial_inverse` 逆関数の定積分：三次関数の逆関数（3） |
| 6-05 三角置換（図形と置換） | `sine_substitution/quarter_circle` x=a sinθ（円の一部）：√(a²−x²)（四分円）（3）<br>`tangent_substitution/basic` x=a tanθ：1/(1+x²)（3） |
| 6-06 置換後の計算 | `trig_odd_power/mixed_odd` 奇数乗・逆数の三角関数：sinᵐx cosⁿx（一方が奇数）（3） |
| 7-01 部分積分の公式 | `parts_single/poly_exp` 1回の部分積分：一次式×指数関数（2） |
| 7-02 因子の選び方 | `parts_single/log_one` 1回の部分積分：1を微分の形とみる（log x）（2）<br>`parts_single/x_over_cos_squared` 1回の部分積分：x/cos²x（f'=1/cos²x）（2） |
| 7-03 部分積分の反復 | `parts_repeated/quadratic_exp` 部分積分の反復：二次式×指数関数（3） |
| 7-04 循環する積分 | `exp_trig_cyclic/exp_sin` 指数×三角関数（同型出現）：eˣ sin x（1） |
| 7-05 置換との併用 | `parts_with_substitution/exp_root` 置換と部分積分の併用：e^{√x}（3） |
| 7-06 根号を含む積分 | `root_substitution/root_square_definite` 根号を含む式の置換：√(x²+1)（4） |
| 7-07 定積分の部分積分 | `parts_single/definite` 1回の部分積分：定積分の部分積分（2） |
| 7-08 加速度と位置 | `motion/acceleration_position` 速度と位置・道のり：加速度から位置（2） |
| 8-01 偶関数と奇関数 | `parity/odd_transcendental` 偶関数・奇関数：奇関数で計算せずに0（2） |
| 8-02 区間の反転 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3） |
| 8-03 正弦と余弦 | `interval_reversal/complementary_trig` 区間の反転（King property）：sinⁿ/(sinⁿ+cosⁿ)（3）<br>`integral_reduction/wallis_odd` 積分の漸化式：cosⁿx（奇数次）（4） |
| 8-04 周期性 | `periodicity/shifted_period` 周期性：1周期ずれた区間（3） |
| 8-05 逆数による置換 | `reciprocal_substitution/log_vanish` 逆数による置換：log x/(1+x²) が0になる（3） |
| 8-06 和が一になる関数 | `interval_reversal/sum_to_one_exp` 区間の反転（King property）：1/(1+eˣ) の対称区間（3） |
| 8-07 対称性の使い方 | `interval_reversal/king_log` 区間の反転（King property）：log(1+tan x)（5）<br>`interval_reversal/x_weighted` 区間の反転（King property）：x sin x/(1+cos²x)（5） |
| 9-01 面積（積分変数の選択） | `area_between/parabola_line` 曲線で囲まれた面積：放物線と直線（1/6公式）（2）<br>`area_between/integrate_in_y` 曲線で囲まれた面積：y で積分する（2） |
| 9-02 断面積と体積 | `volume_rotation/cross_section` 断面積と x軸の周りの回転体：断面が正方形の立体（3） |
| 9-03 回転体（重なり・円筒分割） | `volume_rotation/trig_x` 断面積と x軸の周りの回転体：正弦曲線（次数下げ）（3）<br>`volume_rotation/overlap` 断面積と x軸の周りの回転体：x軸の両側にまたがる図形（回転後の重なり）（3）<br>`volume_shell/shell_sine` y軸の周りの回転体：x sin x（3） |
| 9-04 曲線の長さ（媒介変数表示） | `curve_length/catenary` 曲線の長さと回転面の面積：懸垂線（完全平方）（3）<br>`curve_length/cycloid` 曲線の長さと回転面の面積：サイクロイド（半角）（3） |
| 9-05 位置と道のり | `motion/distance` 速度と位置・道のり：道のり（符号で分ける）（3） |
| 9-06 平均値 | `mean_centroid/mean_value` 平均値・重心・パップス＝ギュルダンの定理：関数の平均値（2） |
| 9-07 重心 | `mean_centroid/centroid_semicircle` 平均値・重心・パップス＝ギュルダンの定理：半円板の重心（3） |
| 9-08 パップス＝ギュルダンの定理（回転面の面積） | `mean_centroid/pappus_torus` 平均値・重心・パップス＝ギュルダンの定理：円の回転体（パップス＝ギュルダン）（2）<br>`curve_length/surface_sphere` 曲線の長さと回転面の面積：球面の一部（2） |
| 10-01 区分求積法 | `riemann_sum/log_two` 区分求積法：Σ1/(n+k)（2）<br>`riemann_sum/quarter_pi` 区分求積法：Σn/(n²+k²)（3） |
| 10-02 和と積分の比較 | `lv6:area_comparison` Lv6：台形・長方形の面積との比較による評価（6） |
| 10-03 積分の不等式 | `lv6:integral_inequality` Lv6：積分の不等式（6） |
| 10-04 積分と漸化式 | `integral_reduction/poly_exp_n` 積分の漸化式：xⁿeˣ（Iₙ=e−nIₙ₋₁）（4）<br>`integral_reduction/tan_power` 積分の漸化式：tanⁿx（Tₙ+Tₙ₋₂）（4） |
| 10-05 ウォリスの公式 | `integral_reduction/wallis_general` 積分の漸化式：一般のnの sinⁿx（5）<br>`lv6:reduction_limit` Lv6：積分漸化式の極限（ウォリスの公式など）（6） |
| 10-06 ベータ積分 | `integral_reduction/beta_integer` 積分の漸化式：(x−α)ᵐ(β−x)ⁿ（ベータ積分）（3）<br>`lv6:beta_integral` Lv6：ベータ積分（整数指数）（6） |
| 11-01 逆三角関数 | `inverse_function_integral/sine_inverse` 逆関数の定積分：sin の逆関数（3）<br>`inverse_function_integral/tangent_inverse` 逆関数の定積分：tan の逆関数（4） |
| 11-02 三角関数の逆数 | `trig_odd_power/reciprocal_sin` 奇数乗・逆数の三角関数：1/sin x（3）<br>`trig_odd_power/reciprocal_cos` 奇数乗・逆数の三角関数：1/cos x（3） |
| 11-03 半角置換 | `half_angle/log_value` 半角置換 t=tan(x/2)：対数で値が決まる（4） |
| 11-04 円の媒介変数表示 | `half_angle/with_tangent` 半角置換 t=tan(x/2)：tan置換に続く（5）<br>`sine_substitution/partial_range` x=a sinθ（円の一部）：√(a²−x²)（扇形と三角形）（3） |
| 11-05 双曲線関数 | `exponential_hyperbolic/square_sum` eˣ と e^{−x} の和・差：((eˣ+e^{−x})/2)²（2）<br>`exponential_hyperbolic/log_root_parts` eˣ と e^{−x} の和・差：log(x+√(x²+1))（f'=1）（3）<br>`inverse_function_integral/exponential_inverse` 逆関数の定積分：(eˣ−e^{−x})/2 の逆関数（3） |
| 11-06 根号を含む積分の別解 | `root_substitution/euler_definite` 根号を含む式の置換：1/√(x²+1)（4）<br>`root_substitution/root_square_exponential` 根号を含む式の置換：√(x²+1)（x=(eᵗ−e^{−t})/2）（4） |
| 12-01 テイラーの公式 | `lv6:taylor_integral_remainder` Lv6：積分で表した剰余項による評価（テイラーの公式）（6）<br>`lv6:repeated_integration_bound` Lv6：積分を繰り返して eˣ・log x を多項式で評価する（6） |
| 12-02 台形公式とシンプソン公式 | `numerical_integration/trapezoid` 台形公式・シンプソン公式：台形公式（2等分）（2）<br>`numerical_integration/simpson` 台形公式・シンプソン公式：シンプソン公式（2等分）（2）<br>`lv6:quadrature_error` Lv6：台形公式・シンプソン公式の誤差の評価（6） |
| 12-03 ロピタルの定理（積分を含む極限） | `integral_function/limit_of_integral` 積分で表された関数：積分を含む極限（2） |
| 12-04 広義積分 | `excluded:improper` 扱わない：広義積分（—） |
| 12-05 収束の判定 | `excluded:improper` 扱わない：広義積分（—） |
| 12-06 原始関数の存在と表示 | `excluded:theory` 扱わない：積分可能性・原始関数の存在の証明（—） |
| 3-08 微分方程式 | `differential_equation/exponential` 微分方程式（積の微分の逆向き・変数分離）：f'=kf（2）<br>`differential_equation/separable` 微分方程式（積の微分の逆向き・変数分離）：f'=xf（変数分離）（2）<br>`differential_equation/linear_first_order` 微分方程式（積の微分の逆向き・変数分離）：f'+f=x（eˣ を掛ける）（3） |

## 扱わない範囲

| ID | 内容 | 理由 |
| --- | --- | --- |
| `inverse_trig_names` | 逆三角関数の名前・記号を使う問題 | 高校の範囲外の記号。逆関数は問題文で f⁻¹(x) と断り、値が求まる定積分は x=a tanθ・x=a sinθ で扱う |
| `reciprocal_trig_names` | sin・cos・tan の逆数に付けた別の名前・記号を使う問題 | 三角関数は sin・cos・tan だけを使い、逆数は分数で書く |
| `improper` | 広義積分 | 置換で広義積分にならないものは扱う |
| `theory` | 積分可能性・原始関数の存在の証明 | 計算問題として出題しない（教科書の本文で扱う） |

## 操作の重み

| ID | 操作 | 重み | 組み合わせの加点 | 主解法で使う細分類 |
| --- | --- | ---: | ---: | ---: |
| `definite_eval` | 端点を代入して値を整理する | 1 |  | 104 |
| `exception_check` | 例外（指数−1・約分・区間の向き）を確かめる | 1 |  | 6 |
| `expand` | 展開・項の分割をする | 1 |  | 22 |
| `formula` | 基本公式を当てはめる | 1 |  | 117 |
| `interval_transform` | 置換に合わせて積分区間を変える | 1 |  | 57 |
| `linear_inner` | 一次式の合成を戻す | 1 |  | 25 |
| `choose_variable` | 積分する変数を y に選ぶ | 2 |  | 1 |
| `complete_square` | 平方完成する | 2 |  | 7 |
| `divide` | 多項式の割り算をする | 2 |  | 10 |
| `exp_trig_formula` | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 2 |  | 6 |
| `factor_cancel` | 因数分解して約分する | 2 |  | 2 |
| `hyperbolic_identity` | (eˣ+e^{−x})²−(eˣ−e^{−x})²=4 を使う | 2 |  | 0 |
| `log_derivative` | f'/f の公式（log|f|）を使う | 2 |  | 12 |
| `mean_setup` | 平均値を立式する | 2 |  | 1 |
| `motion_setup` | 速度から位置・道のりを立式する | 2 |  | 4 |
| `one_sixth` | 1/6公式を使う | 2 |  | 2 |
| `one_twelfth` | 1/12公式を使う | 2 |  | 1 |
| `parameter_case` | 定数の値で場合分けする | 2 |  | 2 |
| `quadrature_rule` | 台形公式・シンプソン公式に代入する | 2 |  | 4 |
| `reduction_apply` | 積分の漸化式を具体的なnまで適用する | 2 |  | 5 |
| `reverse_product` | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 2 |  | 7 |
| `take_log` | 積の極限の対数をとる | 2 |  | 1 |
| `abs_split` | 絶対値の中の符号で区間を分ける | 3 |  | 8 |
| `addition_formula` | 加法定理で被積分関数を変形する | 3 |  | 2 |
| `by_parts_repeat` | 部分積分を繰り返す（追加1回ごと） | 3 |  | 8 |
| `composition` | f(g(x))g'(x) の形を見つける | 3 |  | 18 |
| `conjugate` | 分母の共役を掛ける | 3 |  | 1 |
| `de_from_integral` | 積分方程式を微分して微分方程式にする | 3 |  | 2 |
| `integral_derivative` | 積分で表された関数を微分する | 3 |  | 3 |
| `linear_system` | 未知の定数の連立方程式を解く | 3 |  | 2 |
| `overlap_check` | 回転後の重なりを見て外側の曲線を選ぶ | 3 |  | 1 |
| `parity` | 偶関数・奇関数を見分ける | 3 |  | 3 |
| `periodicity` | 周期性で積分区間を移す | 3 |  | 3 |
| `quadratic_min` | 二次関数の最小を求める | 3 |  | 2 |
| `region_setup` | 交点と上下関係から面積を立式する | 3 |  | 5 |
| `rotation_setup` | 回転体の体積を断面から立式する | 3 |  | 11 |
| `section_setup` | 断面積から体積を立式する | 3 |  | 1 |
| `tangent_line` | 接線の方程式を求める | 3 |  | 1 |
| `trig_pythagorean` | sin²x+cos²x=1 で書き換える | 3 |  | 12 |
| `trig_reduce` | 次数下げ・積和の公式を使う | 3 |  | 25 |
| `by_parts` | 部分積分をする | 4 |  | 36 |
| `by_parts_cyclic` | もとの積分が再び現れる等式を解く | 4 |  | 2 |
| `centroid_setup` | 重心の座標を立式する | 4 |  | 1 |
| `induction` | 漸化式から一般のnの値を求める | 4 |  | 1 |
| `integral_constant` | 定積分を未知の定数とおく | 4 |  | 2 |
| `integrating_factor` | eᵃˣ を掛けて積の微分の形にする | 4 |  | 4 |
| `inverse_substitution` | x=f(t) と置いて逆関数を外す | 4 |  | 6 |
| `length_setup` | 曲線の長さを立式し、根号を外す | 4 |  | 7 |
| `pappus` | パップス＝ギュルダンの定理を使う | 4 |  | 1 |
| `parametric_setup` | 媒介変数で面積を立式する | 4 |  | 4 |
| `partial_fraction` | 異なる一次因数の部分分数に分解する | 4 |  | 22 |
| `riemann_setup` | 和の極限を定積分に直す（区分求積） | 4 |  | 4 |
| `separation` | 変数を分離して両辺を積分する | 4 |  | 1 |
| `substitution` | 置換して被積分関数全体を書き直す | 4 |  | 15 |
| `surface_setup` | 回転面の面積を立式する | 4 |  | 2 |
| `tan_x_substitution` | t=tan x と置く（sin²x・cos²x の式） | 4 |  | 1 |
| `root_substitution` | 根号全体を置き換えて有理化する | 5 |  | 10 |
| `shell_setup` | 円筒分割（バームクーヘン型）で体積を立式する | 5 |  | 3 |
| `sin_substitution` | x=a sinθ と置く | 5 |  | 6 |
| `tan_substitution` | x=a tanθ と置く | 5 |  | 28 |
| `partial_fraction_repeated` | 重複因数を含む部分分数に分解する | 6 |  | 5 |
| `quadratic_factor` | 既約二次因数を含む部分分数に分解する | 6 |  | 6 |
| `reduction_formula` | 積分の漸化式を導く | 6 |  | 5 |
| `sum_to_one` | f(x)+f(−x) が一定になる組を作る | 6 | 5 | 3 |
| `reciprocal_substitution` | x=1/t と置いて元の積分と比べる | 8 | 5 | 2 |
| `interval_reversal` | x=a+b−t と置いて元の積分と比べる | 9 | 5 | 7 |
| `euler_substitution` | t=x+√(x²+1) と置く | 10 |  | 3 |
| `half_angle` | t=tan(x/2) と置く | 10 |  | 4 |
| `hyperbolic_substitution` | x=(eᵗ−e^{−t})/2 と置く | 10 |  | 1 |

## Leanの検証区分

| 区分 | 内容 |
| --- | --- |
| P1 | 原始関数：答えの導関数が被積分関数に一致することを、定義域の上で証明する |
| P2 | 定積分の値：微積分の基本定理と連続性で証明し、値の簡約まで確かめる |
| P3 | 初等的な原始関数を使わない定積分：置換・区間の反転などの補題で値を証明する |
| P4 | 関数・数列の性質：積分方程式の解の一意性、積分漸化式の一般項（帰納法）を証明する |
| P5 | 和の極限：区分求積の和が定積分に収束することと、その値を証明する |
| P6 | 有限の計算：台形公式・シンプソン公式の近似値を有理数の計算で確かめる |
