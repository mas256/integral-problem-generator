# 積分の問題：系統・細分類・難易度

<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->

規則版 `education-integral-0.2`。36系統・144細分類（Lv1〜5）と、Lv6の固定問題で扱う12分野。
スコアは主解法に登録した操作の重みの和に、数値コストと組み合わせの加点を足した値です。難易度の区間は漸化式の問題生成（規則版 education-2.0）と同じです。決め方は [difficulty.md](difficulty.md) にあります。

- 組み合わせ：combo_bonus を持つ操作は、重み3以上の別の操作と同じ解法で使うと、その分を加える。単独の典型はLv3のまま、組み合わせると大きく難しくなることを表す。
- 逆三角関数：逆三角関数は、被積分関数が導関数の形（1/(a²+x²)、1/√(a²−x²) など）のときに答えとして使う。被積分関数に逆三角関数を書くのは、f⁻¹(x) 単体を積分する問題だけに限る。

## 難易度の区間

| Lv | スコア | 目安 | 細分類数 |
| --- | --- | --- | ---: |
| 1 | 0〜3 | 公式を1つ当てはめる。指数−1・向きの逆転など例外の確認を含む | 27 |
| 2 | 4〜7 | 式変形を1つ行ってから公式に帰着する | 44 |
| 3 | 8〜12 | 教科書の標準的な型。鍵となる手法を1つ使う | 53 |
| 4 | 13〜18 | 2段階の帰着。正規化や置換のあとに別の型を解く | 14 |
| 5 | 19〜25 | 3段階以上の複合。部分分数・置換・部分積分などを連ねる | 6 |

## 系統の一覧

| 大分類 | 系統 | 細分類 | Lv | Lean | 教科書（予定） |
| --- | --- | ---: | --- | --- | --- |
| 基本：公式 | `power_basic` べき関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式 |
| 基本：公式 | `elementary_basic` 指数・三角関数の基本公式 | 3 | 1 | P1 | 第5章 積分の計算／01 基本公式・06 三角関数の積分 |
| 基本：公式 | `linear_inner` 一次式の合成 | 4 | 1 | P1 | 第5章 積分の計算／02 一次式の積分 |
| 基本：公式 | `definite_basic` 基本的な定積分 | 5 | 1 | P2 | 第4章 積分／05 微積分の基本定理 |
| 微分公式の逆向き | `log_derivative` 分母とその微分（f'/f） | 4 | 1〜2 | P1 | 第6章 置換積分／02 分母とその微分 |
| 微分公式の逆向き | `product_rule_reverse` 積・商の微分の逆向き | 6 | 1〜2 | P1 | 第7章 部分積分（積の微分の逆向き） |
| 微分公式の逆向き | `exp_trig_cyclic` 指数×三角関数（同型出現） | 3 | 1〜2 | P1・P2 | 第7章 部分積分／04 循環する積分 |
| 基本：式変形 | `expand_divide` 展開・分割・割り算 | 4 | 2 | P1 | 第5章 積分の計算／03 展開と割り算 |
| 基本：式変形 | `absolute_value` 絶対値を含む定積分 | 3 | 2 | P2 | 第4章 積分／04 定積分と面積 |
| 三角関数 | `trig_identity` 次数下げ・積和 | 5 | 2〜3 | P1・P2 | 第5章 積分の計算／06 三角関数の積分 |
| 三角関数 | `trig_odd_power` 奇数乗・逆数の三角関数 | 3 | 2〜3 | P1 | 第6章 置換積分／06 置換後の計算・第11章 置換と図形／02 三角関数の逆数 |
| 三角関数 | `half_angle` 半角置換 t=tan(x/2) | 2 | 4 | P2 | 第11章 置換と図形／03 半角置換 |
| 置換積分 | `visible_composition` f(g(x))g'(x) の形 | 4 | 2 | P1 | 第6章 置換積分／01 置換積分の公式 |
| 置換積分 | `substitution_rewrite` 置換して全体を書き直す | 4 | 3 | P1・P2 | 第6章 置換積分／01 置換積分の公式・03 積分区間の変換・06 置換後の計算 |
| 部分積分 | `parts_single` 1回の部分積分 | 5 | 2 | P1・P2 | 第7章 部分積分／01 部分積分の公式・02 因子の選び方 |
| 部分積分 | `parts_repeated` 部分積分の反復 | 4 | 3 | P1 | 第7章 部分積分／03 部分積分の反復 |
| 部分積分 | `parts_with_substitution` 置換と部分積分の併用 | 4 | 3 | P1・P2 | 第7章 部分積分／05 置換との併用 |
| 有理関数 | `partial_fraction_linear` 部分分数（異なる一次因数） | 6 | 2〜3 | P1・P2 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `partial_fraction_repeated` 部分分数（重複因数） | 2 | 4 | P1・P2 | 第5章 積分の計算／04 部分分数 |
| 有理関数 | `rational_quadratic_factor` 部分分数（既約二次因数） | 4 | 4〜5 | P1・P2 | 第5章 積分の計算／04 部分分数・05 平方完成 |
| 根号・三角置換 | `sine_substitution` x=a sinθ（円の一部） | 3 | 3 | P1・P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `tangent_substitution` x=a tanθ | 3 | 3 | P1・P2 | 第6章 置換積分／05 三角置換 |
| 根号・三角置換 | `root_substitution` 根号を含む式の置換 | 4 | 3〜4 | P1・P2 | 第6章 置換積分／04 逆関数による置換・第11章 置換と図形／06 根号を含む積分の別解 |
| 逆三角関数 | `inverse_trig_derivative` 逆三角関数の導関数の形 | 9 | 1〜2 | P1・P2 | 第11章 置換と図形／01 逆三角関数・第5章 積分の計算／05 平方完成 |
| 逆三角関数 | `inverse_trig_integrand` 逆三角関数そのものの積分 | 3 | 2〜3 | P1・P2 | 第7章 部分積分／02 因子の選び方・第11章 置換と図形／01 逆三角関数 |
| 定積分の対称性 | `parity` 偶関数・奇関数 | 3 | 2 | P2 | 第8章 定積分の対称性／01 偶関数と奇関数 |
| 定積分の対称性 | `periodicity` 周期性 | 2 | 3 | P2 | 第8章 定積分の対称性／04 周期性 |
| 定積分の対称性 | `interval_reversal` 区間の反転（King property） | 6 | 3〜5 | P2・P3 | 第8章 定積分の対称性／02 区間の反転・06 和が一になる関数・07 対称性の使い方 |
| 定積分の対称性 | `reciprocal_substitution` 逆数による置換 | 2 | 3 | P3 | 第8章 定積分の対称性／05 逆数による置換 |
| 積分と漸化式 | `integral_reduction` 積分の漸化式 | 5 | 4〜5 | P2・P5 | 第10章 積分と数列／04 積分と漸化式・05 ウォリスの公式 |
| 積分で表された関数 | `integral_function` 積分で表された関数 | 4 | 2〜4 | P2・P5 | 第4章 積分／07 積分の微分・08 積分方程式 |
| 広義積分 | `improper_integral` 広義積分 | 6 | 3 | P4 | 第12章 近似と広義積分／04 広義積分 |
| 積分の応用 | `area_between` 曲線で囲まれた面積 | 4 | 2〜3 | P2（立式は対象外） | 第9章 積分の応用／01 面積 |
| 積分の応用 | `volume_rotation` x軸の周りの回転体 | 5 | 2〜3 | P2（立式は対象外） | 第9章 積分の応用／02 断面積と体積・03 回転体 |
| 積分の応用 | `volume_shell` y軸の周りの回転体（円筒分割） | 3 | 3 | P2（立式は対象外） | 第9章 積分の応用／03 回転体（02 円筒による分割） |
| 積分の応用 | `curve_length` 曲線の長さ | 4 | 3〜5 | P2（立式は対象外） | 第9章 積分の応用／04 曲線の長さ |

## Lv1（スコア 0〜3）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| べき関数の基本公式 | `power_basic/integer_power` 整数次の多項式 | 1 | 基本公式を当てはめる |  | $\int \left(3 x^{2} - 4 x + 1\right)\,dx=x^{3} - 2 x^{2} + x+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/sin_cos` 正弦・余弦 | 1 | 基本公式を当てはめる |  | $\int \left(2 \sin{\left(x \right)} - \cos{\left(x \right)}\right)\,dx=- \sin{\left(x \right)} - 2 \cos{\left(x \right)}+C$ |
| べき関数の基本公式 | `power_basic/negative_fractional` 負・分数の指数 | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \left(\sqrt{x} + \frac{1}{x^{3}}\right)\,dx=\frac{2 x^{\frac{3}{2}}}{3} - \frac{1}{2 x^{2}}+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/exp_base` 底がeでない指数関数 | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \left(2^{x} + e^{x}\right)\,dx=\frac{2^{x}}{\log{\left(2 \right)}} + e^{x}+C$ |
| 指数・三角関数の基本公式 | `elementary_basic/sec_squared` 1/cos²x | 2 | 基本公式を当てはめる（数値 +1） |  | $\int \frac{3}{\cos^{2}{\left(x \right)}}\,dx=3 \tan{\left(x \right)}+C$ |
| 一次式の合成 | `linear_inner/power_linear` 一次式のべき | 2 | 一次式の合成を戻す、基本公式を当てはめる |  | $\int \left(2 x + 1\right)^{5}\,dx=\frac{\left(2 x + 1\right)^{6}}{12}+C$ |
| 一次式の合成 | `linear_inner/exp_linear` 一次式の指数関数 | 2 | 一次式の合成を戻す、基本公式を当てはめる |  | $\int e^{3 x - 1}\,dx=\frac{e^{3 x - 1}}{3}+C$ |
| 基本的な定積分 | `definite_basic/polynomial` 多項式の定積分 | 2 | 基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{2} \left(x^{2} - x\right)\,dx=\frac{2}{3}$ |
| 基本的な定積分 | `definite_basic/trig` 三角関数の定積分 | 2 | 基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\frac{\pi}{2}} \cos{\left(x \right)}\,dx=1$ |
| べき関数の基本公式 | `power_basic/reciprocal_exception` 指数−1の例外（対数になる項） | 3 | 展開・項の分割をする、基本公式を当てはめる、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int \frac{x^{2} + 1}{x}\,dx=\frac{x^{2}}{2} + \log{\left(\left|{x}\right| \right)}+C$ |
| 一次式の合成 | `linear_inner/trig_linear` 一次式の三角関数 | 3 | 一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \sin{\left(2 x + \frac{\pi}{3} \right)}\,dx=- \frac{\cos{\left(2 x + \frac{\pi}{3} \right)}}{2}+C$ |
| 一次式の合成 | `linear_inner/log_linear` 一次式の逆数（絶対値つきの対数） | 3 | 一次式の合成を戻す、基本公式を当てはめる、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int \frac{1}{2 x + 3}\,dx=\frac{\log{\left(\left|{2 x + 3}\right| \right)}}{2}+C$ |
| 基本的な定積分 | `definite_basic/reversed_bounds` 上端が下端より小さい | 3 | 基本公式を当てはめる、端点を代入して値を整理する、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int_{2}^{0} x^{2}\,dx=- \frac{8}{3}$ |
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
| 逆三角関数の導関数の形 | `inverse_trig_derivative/arctan_definite` 1/(1+x²) の定積分 | 2 | 逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する | x=tanθ と置く（7） | $\int_{0}^{1} \frac{1}{x^{2} + 1}\,dx=\frac{\pi}{4}$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/arcsin_definite` 1/√(1−x²) の定積分 | 2 | 逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する | x=sinθ と置く（7） | $\int_{0}^{\frac{1}{2}} \frac{1}{\sqrt{1 - x^{2}}}\,dx=\frac{\pi}{6}$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/arctan_scaled` 1/(x²+a²) | 2 | 逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す |  | $\int \frac{1}{x^{2} + 4}\,dx=\frac{\arctan{\left(\frac{x}{2} \right)}}{2}+C$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/arcsin_scaled` 1/√(a²−x²) | 2 | 逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す |  | $\int \frac{1}{\sqrt{9 - x^{2}}}\,dx=\arcsin{\left(\frac{x}{3} \right)}+C$ |

## Lv2（スコア 4〜7）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 積・商の微分の逆向き | `product_rule_reverse/exp_negative` e^{−x}(f'−f) | 4 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） | 項を分けて片方を部分積分し、残りと打ち消す（7） | $\int \left(- x^{2} + 2 x\right) e^{- x}\,dx=x^{2} e^{- x}+C$ |
| 積・商の微分の逆向き | `product_rule_reverse/quotient` 商の微分の逆向き | 4 | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） |  | $\int \frac{x \cos{\left(x \right)} - \sin{\left(x \right)}}{x^{2}}\,dx=\frac{\sin{\left(x \right)}}{x}+C$ |
| 指数×三角関数（同型出現） | `exp_trig_cyclic/exp_cos_scaled` 係数つき e^{ax} cos bx | 4 | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う（数値 +2） | 部分積分を2回して同じ積分を解く（13） | $\int e^{2 x} \cos{\left(3 x \right)}\,dx=\frac{\left(3 \sin{\left(3 x \right)} + 2 \cos{\left(3 x \right)}\right) e^{2 x}}{13}+C$ |
| 分母とその微分（f'/f） | `log_derivative/coefficient_adjust` 係数を合わせる | 5 | f'/f の公式（log|f|）を使う、基本公式を当てはめる（数値 +2） |  | $\int \frac{x}{2 x^{2} + 6}\,dx=\frac{\log{\left(x^{2} + 3 \right)}}{4}+C$（途中式のまま $\frac{\log{\left(2 x^{2} + 6 \right)}}{4}$ を最後に整理） |
| 積・商の微分の逆向き | `product_rule_reverse/exp_rational_split` 分けてから eˣ(f+f') にする | 5 | 展開・項の分割をする、積・商の微分の逆向き（eˣ(f+f') など）を公式として使う（数値 +2） | 1/(x+1)² を積分する側にして部分積分する（7） | $\int \frac{x e^{x}}{\left(x + 1\right)^{2}}\,dx=\frac{e^{x}}{x + 1}+C$ |
| 展開・分割・割り算 | `expand_divide/root_expand` 根号を含む式を展開して分ける | 4 | 展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int \frac{\left(\sqrt{x} + 1\right)^{2}}{x}\,dx=4 \sqrt{x} + x + \log{\left(x \right)}+C$ |
| 展開・分割・割り算 | `expand_divide/exp_split` 指数関数の分数を分ける | 4 | 展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int \left(e^{2 x} + 1\right) e^{- x}\,dx=e^{x} - e^{- x}+C$ |
| 展開・分割・割り算 | `expand_divide/tan_square` tan²x を書き換える | 4 | sin²x+cos²x=1 で書き換える、基本公式を当てはめる |  | $\int \tan^{2}{\left(x \right)}\,dx=- x + \tan{\left(x \right)}+C$ |
| 展開・分割・割り算 | `expand_divide/polynomial_division` 割り算で帯分数式にする | 5 | 多項式の割り算をする、基本公式を当てはめる、一次式の合成を戻す（数値 +1） |  | $\int \frac{x^{2} + 1}{x + 1}\,dx=\frac{x^{2}}{2} - x + 2 \log{\left(\left|{x + 1}\right| \right)}+C$ |
| 絶対値を含む定積分 | `absolute_value/trig_split` 三角関数の符号で分ける | 5 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\pi} \left|{\cos{\left(x \right)}}\right|\,dx=2$ |
| 絶対値を含む定積分 | `absolute_value/exp_split` 指数関数と定数の大小で分ける | 6 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{2} \left|{e^{x} - e}\right|\,dx=\left(-1 + e\right)^{2}$ |
| 絶対値を含む定積分 | `absolute_value/polynomial_split` 二次式の符号で3区間に分ける | 7 | 絶対値の中の符号で区間を分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{3} \left|{x^{2} - 3 x + 2}\right|\,dx=\frac{11}{6}$ |
| 次数下げ・積和 | `trig_identity/power_reduction` 2乗の次数下げ | 5 | 次数下げ・積和の公式を使う、一次式の合成を戻す、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)}\,dx=\frac{x}{2} - \frac{\sin{\left(2 x \right)}}{4}+C$ |
| 次数下げ・積和 | `trig_identity/orthogonality_distinct` 直交性（周波数が異なる） | 5 | 次数下げ・積和の公式を使う、端点を代入して値を整理する、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int_{0}^{2 \pi} \sin{\left(2 x \right)} \sin{\left(3 x \right)}\,dx=0$ |
| 次数下げ・積和 | `trig_identity/orthogonality_equal` 直交性（周波数が等しい） | 5 | 次数下げ・積和の公式を使う、端点を代入して値を整理する、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int_{0}^{2 \pi} \cos^{2}{\left(3 x \right)}\,dx=\pi$ |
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
| 1回の部分積分 | `parts_single/definite` 定積分の部分積分 | 6 | 部分積分をする、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{0}^{\pi} x \sin{\left(x \right)}\,dx=\pi$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/cancel_exception` 約分で一次式の逆数に退化 | 5 | 因数分解して約分する、一次式の合成を戻す、基本公式を当てはめる、例外（指数−1・約分・区間の向き・発散）を確かめる |  | $\int \frac{x - 1}{x^{2} - 1}\,dx=\log{\left(\left|{x + 1}\right| \right)}+C$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/arctan_scaled_definite` 1/(x²+a²) の定積分 | 4 | 逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\sqrt{3}} \frac{1}{x^{2} + 3}\,dx=\frac{\sqrt{3} \pi}{12}$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/complete_square_arctan` 平方完成して arctan | 4 | 平方完成する、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す |  | $\int \frac{1}{x^{2} + 2 x + 5}\,dx=\frac{\arctan{\left(\frac{x}{2} + \frac{1}{2} \right)}}{2}+C$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/complete_square_arcsin` 平方完成して arcsin | 5 | 平方完成する、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す（数値 +1） |  | $\int \frac{1}{\sqrt{- x^{2} + 4 x}}\,dx=\arcsin{\left(\frac{x}{2} - 1 \right)}+C$ |
| 逆三角関数そのものの積分 | `inverse_trig_integrand/arctan_alone` arctan x | 6 | 部分積分をする、f'/f の公式（log|f|）を使う |  | $\int \arctan{\left(x \right)}\,dx=x \arctan{\left(x \right)} - \frac{\log{\left(x^{2} + 1 \right)}}{2}+C$（途中式のまま $x \arctan{\left(x \right)} - \frac{\log{\left(x^{2} + 1 \right)}}{2}$ を最後に整理） |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/numerator_split` 分子を f' と定数に分ける | 7 | 平方完成する、f'/f の公式（log|f|）を使う、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す（数値 +1） |  | $\int \frac{x + 3}{x^{2} + 2 x + 5}\,dx=\frac{\log{\left(x^{2} + 2 x + 5 \right)}}{2} + \arctan{\left(\frac{x}{2} + \frac{1}{2} \right)}+C$ |
| 逆三角関数の導関数の形 | `inverse_trig_derivative/nonmonic_definite` x²の係数が1でない定積分 | 7 | 平方完成する、一次式の合成を戻す、逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する（数値 +2） |  | $\int_{- \frac{1}{2}}^{0} \frac{1}{4 x^{2} + 4 x + 2}\,dx=\frac{\pi}{8}$ |
| 逆三角関数そのものの積分 | `inverse_trig_integrand/arcsin_alone` arcsin x | 7 | 部分積分をする、f(g(x))g'(x) の形を見つける | x=sin t と置いて t cos t を部分積分する（10） | $\int \arcsin{\left(x \right)}\,dx=x \arcsin{\left(x \right)} + \sqrt{1 - x^{2}}+C$ |
| 偶関数・奇関数 | `parity/odd_transcendental` 奇関数で計算せずに0 | 4 | 偶関数・奇関数を見分ける（数値 +1） |  | $\int_{- \pi}^{\pi} x^{2} \sin{\left(x \right)}\,dx=0$ |
| 偶関数・奇関数 | `parity/even_double` 超越関数を含む偶関数部分 | 5 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する |  | $\int_{- \frac{\pi}{2}}^{\frac{\pi}{2}} \left(x \cos{\left(x \right)} + \cos{\left(x \right)}\right)\,dx=2$ |
| 偶関数・奇関数 | `parity/mixed_parity` 奇関数部分を消し偶関数部分を2倍 | 6 | 偶関数・奇関数を見分ける、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \left(x^{5} - 3 x^{3} + x^{2}\right)\,dx=\frac{16}{3}$ |
| 積分で表された関数 | `integral_function/derivative_bound` 上端が関数の積分を微分 | 6 | 積分で表された関数を微分する、f(g(x))g'(x) の形を見つける |  | $\frac{d}{dx}\int_0^{x^2}\cos t\,dt$ を求めよ。 |
| 積分で表された関数 | `integral_function/constant_unknown` 定数とおく積分方程式 | 6 | 定積分を未知の定数とおく、基本公式を当てはめる（数値 +1） |  | $f(x)=x+2\int_0^1 f(t)\,dt$ を満たす $f(x)$ を求めよ。答え：$f(x)=x-1$ |
| 積分で表された関数 | `integral_function/extremum` 積分で表された関数の極値 | 6 | 積分で表された関数を微分する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $f(x)=\int_0^x (t^2-4t+3)\,dt$ の極大値を求めよ（$x=1$ で極大）。（答え $\frac{4}{3}$） |
| 曲線で囲まれた面積 | `area_between/exp_curve` 指数関数と直線 | 5 | 交点と上下関係から面積を立式する、基本公式を当てはめる、端点を代入して値を整理する |  | 曲線 $y=e^x$、直線 $y=e$、$y$ 軸で囲まれた部分の面積（答え $1$） |
| 曲線で囲まれた面積 | `area_between/parabola_line` 放物線と直線（1/6公式） | 7 | 交点と上下関係から面積を立式する、1/6公式を使う、端点を代入して値を整理する（数値 +1） |  | 放物線 $y=x^2$ と直線 $y=x+2$ で囲まれた部分の面積（答え $\frac{9}{2}$） |
| x軸の周りの回転体 | `volume_rotation/polynomial_x` 多項式 | 7 | 回転体の体積を断面から立式する、展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $y=x(2-x)$ と $x$ 軸で囲まれた部分を $x$ 軸の周りに回転した体積（答え $\frac{16 \pi}{15}$） |
| x軸の周りの回転体 | `volume_rotation/exp_x` 指数関数 | 7 | 回転体の体積を断面から立式する、一次式の合成を戻す、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $y=e^x\ (0\le x\le 1)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi \left(-1 + e^{2}\right)}{2}$） |

## Lv3（スコア 8〜12）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 奇数乗・逆数の三角関数 | `trig_odd_power/mixed_odd` sinᵐx cosⁿx（一方が奇数） | 8 | sin²x+cos²x=1 で書き換える、f(g(x))g'(x) の形を見つける、展開・項の分割をする、基本公式を当てはめる |  | $\int \sin^{2}{\left(x \right)} \cos^{3}{\left(x \right)}\,dx=- \frac{\sin^{5}{\left(x \right)}}{5} + \frac{\sin^{3}{\left(x \right)}}{3}+C$ |
| 次数下げ・積和 | `trig_identity/fourth_power` 4乗の次数下げ（2回） | 9 | 次数下げ・積和の公式を使う、次数下げ・積和の公式を使う、展開・項の分割をする、一次式の合成を戻す、基本公式を当てはめる |  | $\int \cos^{4}{\left(x \right)}\,dx=\frac{3 x}{8} + \frac{\sin{\left(2 x \right)}}{4} + \frac{\sin{\left(4 x \right)}}{32}+C$ |
| 奇数乗・逆数の三角関数 | `trig_odd_power/cosecant` 1/sin x | 11 | sin²x+cos²x=1 で書き換える、置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{\sin{\left(x \right)}}\,dx=\frac{\log{\left(\frac{1 - \cos{\left(x \right)}}{\cos{\left(x \right)} + 1} \right)}}{2}+C$（途中式のまま $\frac{\log{\left(\left|{\cos{\left(x \right)} - 1}\right| \right)}}{2} - \frac{\log{\left(\left|{\cos{\left(x \right)} + 1}\right| \right)}}{2}$ を最後に整理） |
| 置換して全体を書き直す | `substitution_rewrite/linear_product` 一次式のべきとxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \left(2 x + 1\right)^{5}\,dx=\frac{\left(2 x + 1\right)^{7}}{28} - \frac{\left(2 x + 1\right)^{6}}{24}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/linear_root` 一次式の根号とxの積 | 8 | 置換して被積分関数全体を書き直す、展開・項の分割をする、基本公式を当てはめる（数値 +2） |  | $\int x \sqrt{x + 1}\,dx=\frac{2 \left(x + 1\right)^{\frac{5}{2}}}{5} - \frac{2 \left(x + 1\right)^{\frac{3}{2}}}{3}+C$ |
| 置換して全体を書き直す | `substitution_rewrite/definite_bounds` 区間を変えて定積分 | 8 | 置換して被積分関数全体を書き直す、置換に合わせて積分区間を変える、展開・項の分割をする、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{x}{\left(x + 1\right)^{3}}\,dx=\frac{1}{8}$ |
| 置換して全体を書き直す | `substitution_rewrite/exp_rational` t=eˣ で有理関数にする | 8 | 置換して被積分関数全体を書き直す、異なる一次因数の部分分数に分解する |  | $\int \frac{1}{e^{x} + 1}\,dx=x - \log{\left(e^{x} + 1 \right)}+C$ |
| 部分積分の反復 | `parts_repeated/quadratic_exp` 二次式×指数関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} e^{x}\,dx=\left(x^{2} - 2 x + 2\right) e^{x}+C$ |
| 部分積分の反復 | `parts_repeated/quadratic_trig` 二次式×三角関数 | 8 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{2} \sin{\left(x \right)}\,dx=- x^{2} \cos{\left(x \right)} + 2 x \sin{\left(x \right)} + 2 \cos{\left(x \right)}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_quadratic` log(1+x²)（割り算と arctan） | 8 | 部分積分をする、多項式の割り算をする、逆三角関数の導関数の形を公式で積分する（数値 +1） |  | $\int \log{\left(x^{2} + 1 \right)}\,dx=x \log{\left(x^{2} + 1 \right)} - 2 x + 2 \arctan{\left(x \right)}+C$ |
| 部分積分の反復 | `parts_repeated/log_square` (log x)² | 9 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる（数値 +1） |  | $\int \log{\left(x \right)}^{2}\,dx=x \log{\left(x \right)}^{2} - 2 x \log{\left(x \right)} + 2 x+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/log_linear_definite` x log(1+x)（割り算を伴う） | 9 | 部分積分をする、多項式の割り算をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} x \log{\left(x + 1 \right)}\,dx=\frac{1}{4}$ |
| 置換と部分積分の併用 | `parts_with_substitution/odd_power_exp` x³ e^{x²} | 10 | 置換して被積分関数全体を書き直す、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int x^{3} e^{x^{2}}\,dx=\frac{\left(x^{2} - 1\right) e^{x^{2}}}{2}+C$ |
| 部分積分の反復 | `parts_repeated/cubic_exp` 三次式×指数関数 | 11 | 部分積分をする、部分積分を繰り返す（追加1回ごと）、部分積分を繰り返す（追加1回ごと）、基本公式を当てはめる |  | $\int x^{3} e^{- x}\,dx=\left(- x^{3} - 3 x^{2} - 6 x - 6\right) e^{- x}+C$ |
| 置換と部分積分の併用 | `parts_with_substitution/exp_root` e^{√x} | 11 | 根号全体を置き換えて有理化する、部分積分をする、基本公式を当てはめる（数値 +1） |  | $\int e^{\sqrt{x}}\,dx=\left(2 \sqrt{x} - 2\right) e^{\sqrt{x}}+C$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/two_factors` 2つの一次因数 | 8 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +2） |  | $\int \frac{1}{\left(x - 1\right) \left(x + 2\right)}\,dx=\frac{\log{\left(\left|{\frac{x - 1}{x + 2}}\right| \right)}}{3}+C$（途中式のまま $\frac{\log{\left(\left|{x - 1}\right| \right)}}{3} - \frac{\log{\left(\left|{x + 2}\right| \right)}}{3}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/linear_numerator` 分子が一次式 | 9 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x + 5}{x^{2} + x - 2}\,dx=\log{\left(\frac{\left(x - 1\right)^{2}}{\left|{x + 2}\right|} \right)}+C$（途中式のまま $2 \log{\left(\left|{x - 1}\right| \right)} - \log{\left(\left|{x + 2}\right| \right)}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/definite` 定積分 | 9 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{2}^{3} \frac{1}{x^{2} - 1}\,dx=\frac{\log{\left(\frac{3}{2} \right)}}{2}$ |
| 部分分数（異なる一次因数） | `partial_fraction_linear/three_factors` 3つの一次因数 | 10 | 異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +4） |  | $\int \frac{1}{x \left(x - 1\right) \left(x + 1\right)}\,dx=\frac{\log{\left(\left|{\frac{x^{2} - 1}{x^{2}}}\right| \right)}}{2}+C$（途中式のまま $- \log{\left(\left|{x}\right| \right)} + \frac{\log{\left(\left|{x - 1}\right| \right)}}{2} + \frac{\log{\left(\left|{x + 1}\right| \right)}}{2}$ を最後に整理） |
| 部分分数（異なる一次因数） | `partial_fraction_linear/division_then_fraction` 割り算のあと部分分数 | 11 | 多項式の割り算をする、異なる一次因数の部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +3） |  | $\int \frac{x^{3}}{x^{2} - 3 x + 2}\,dx=\frac{x^{2}}{2} + 3 x + \log{\left(\frac{\left(x - 2\right)^{8}}{\left|{x - 1}\right|} \right)}+C$（途中式のまま $\frac{x^{2}}{2} + 3 x + 8 \log{\left(\left|{x - 2}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)}$ を最後に整理） |
| x=a tanθ | `tangent_substitution/power_three_halves` 1/(1+x²)^{3/2} | 8 | x=a tanθ と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{\frac{3}{2}}}\,dx=\frac{\sqrt{2}}{2}$ |
| x=a sinθ（円の一部） | `sine_substitution/quarter_circle` √(a²−x²)（四分円） | 9 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う |  | $\int_{0}^{2} \sqrt{4 - x^{2}}\,dx=\pi$ |
| 根号を含む式の置換 | `root_substitution/root_ratio_definite` t=√x で有理化 | 10 | 根号全体を置き換えて有理化する、置換に合わせて積分区間を変える、多項式の割り算をする、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{\sqrt{x}}{\sqrt{x} + 1}\,dx=-1 + 2 \log{\left(2 \right)}$ |
| x=a sinθ（円の一部） | `sine_substitution/partial_range` √(a²−x²)（扇形と三角形） | 11 | x=a sinθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \sqrt{4 - x^{2}}\,dx=\frac{\sqrt{3}}{2} + \frac{\pi}{3}$ |
| x=a sinθ（円の一部） | `sine_substitution/circle_indefinite` √(a²−x²) の不定積分 | 11 | x=a sinθ と置く、次数下げ・積和の公式を使う、置換した変数を x に戻す（逆三角関数で表す）（数値 +1） |  | $\int \sqrt{4 - x^{2}}\,dx=\frac{x \sqrt{4 - x^{2}}}{2} + 2 \arcsin{\left(\frac{x}{2} \right)}+C$ |
| x=a tanθ | `tangent_substitution/squared_denominator` 1/(1+x²)² | 11 | x=a tanθ と置く、置換に合わせて積分区間を変える、次数下げ・積和の公式を使う（数値 +2） |  | $\int_{0}^{1} \frac{1}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{1}{4} + \frac{\pi}{8}$ |
| x=a tanθ | `tangent_substitution/squared_indefinite` 1/(1+x²)² の不定積分 | 11 | x=a tanθ と置く、次数下げ・積和の公式を使う、置換した変数を x に戻す（逆三角関数で表す）（数値 +1） |  | $\int \frac{1}{\left(x^{2} + 1\right)^{2}}\,dx=\frac{x}{2 x^{2} + 2} + \frac{\arctan{\left(x \right)}}{2}+C$ |
| 根号を含む式の置換 | `root_substitution/linear_root_fraction` t=√(x+1) で部分分数へ | 11 | 根号全体を置き換えて有理化する、異なる一次因数の部分分数に分解する、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \sqrt{x + 1}}\,dx=\log{\left(\left|{\frac{\sqrt{x + 1} - 1}{\sqrt{x + 1} + 1}}\right| \right)}+C$ |
| 逆三角関数そのものの積分 | `inverse_trig_integrand/arctan_definite` arctan x の定積分 | 8 | 部分積分をする、f'/f の公式（log|f|）を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \arctan{\left(x \right)}\,dx=- \frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 周期性 | `periodicity/shifted_period` 1周期ずれた区間 | 8 | 周期性で積分区間を移す、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{\pi}{3}}^{\frac{7 \pi}{3}} \sin^{2}{\left(x \right)}\,dx=\pi$ |
| 周期性 | `periodicity/many_periods` 複数周期の絶対値 | 8 | 周期性で積分区間を移す、絶対値の中の符号で区間を分ける、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{5 \pi} \left|{\sin{\left(x \right)}}\right|\,dx=10$ |
| 区間の反転（King property） | `interval_reversal/sum_to_one_exp` 1/(1+eˣ) の対称区間 | 8 | f(x)+f(−x) が一定になる組を作る、端点を代入して値を整理する（数値 +1） |  | $\int_{-2}^{2} \frac{1}{e^{x} + 1}\,dx=2$ |
| 逆数による置換 | `reciprocal_substitution/log_vanish` log x/(1+x²) が0になる | 9 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える |  | $\int_{\frac{1}{2}}^{2} \frac{\log{\left(x \right)}}{x^{2} + 1}\,dx=0$ |
| 区間の反転（King property） | `interval_reversal/x_times_trig_power` x sin³x（部分積分でも解ける） | 10 | 次数下げ・積和の公式を使う、部分積分をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） | x=π−t で x を外す（20） | $\int_{0}^{\pi} x \sin^{3}{\left(x \right)}\,dx=\frac{2 \pi}{3}$ |
| 区間の反転（King property） | `interval_reversal/complementary_trig` sinⁿ/(sinⁿ+cosⁿ) | 11 | x=a+b−t と置いて元の積分と比べる、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \frac{\sin^{3}{\left(x \right)}}{\sin^{3}{\left(x \right)} + \cos^{3}{\left(x \right)}}\,dx=\frac{\pi}{4}$ |
| 逆数による置換 | `reciprocal_substitution/rational_pair` x³ を含む分母の組 | 12 | x=1/t と置いて元の積分と比べる、置換に合わせて積分区間を変える、逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する（数値 +1） |  | $\int_{\frac{\sqrt{3}}{3}}^{\sqrt{3}} \frac{1}{\left(x^{2} + 1\right) \left(x^{3} + 1\right)}\,dx=\frac{\pi}{12}$ |
| 広義積分 | `improper_integral/power_infinite` 無限区間のべき関数 | 8 | 広義積分を極限として計算する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{1}^{\infty} \frac{1}{x^{2}}\,dx=1$ |
| 広義積分 | `improper_integral/endpoint_singular` 端点で発散する被積分関数 | 8 | 広義積分を極限として計算する、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{1}{\sqrt{x}}\,dx=2$ |
| 広義積分 | `improper_integral/divergent_case` 発散する例外 | 8 | 広義積分を極限として計算する、基本公式を当てはめる、例外（指数−1・約分・区間の向き・発散）を確かめる（数値 +1） |  | $\int_{1}^{\infty} \frac{1}{x}\,dx$ は発散 |
| 広義積分 | `improper_integral/arctan_infinite` 1/(1+x²) | 8 | 広義積分を極限として計算する、逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\infty} \frac{1}{x^{2} + 1}\,dx=\frac{\pi}{2}$ |
| 広義積分 | `improper_integral/exp_sin_infinite` e^{−x} sin x（循環する部分積分） | 8 | 広義積分を極限として計算する、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、端点を代入して値を整理する | 部分積分を2回して同じ積分を解く（16） | $\int_{0}^{\infty} e^{- x} \sin{\left(x \right)}\,dx=\frac{1}{2}$ |
| 広義積分 | `improper_integral/exp_parts` x e^{−x} | 11 | 広義積分を極限として計算する、部分積分をする、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\infty} x e^{- x}\,dx=1$ |
| 曲線で囲まれた面積 | `area_between/trig_curves` 正弦と余弦の間 | 8 | 交点と上下関係から面積を立式する、基本公式を当てはめる、端点を代入して値を整理する（数値 +3） |  | $\frac{\pi}{4}\le x\le\frac{5\pi}{4}$ で $y=\sin x$ と $y=\cos x$ に囲まれた部分の面積（答え $2 \sqrt{2}$） |
| x軸の周りの回転体 | `volume_rotation/trig_x` 正弦曲線（次数下げ） | 8 | 回転体の体積を断面から立式する、次数下げ・積和の公式を使う、端点を代入して値を整理する（数値 +1） |  | $y=\sin x\ (0\le x\le\pi)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi^{2}}{2}$） |
| y軸の周りの回転体（円筒分割） | `volume_shell/shell_exp` x e^{−x²} | 9 | 円筒分割（バームクーヘン型）で体積を立式する、f(g(x))g'(x) の形を見つける、端点を代入して値を整理する |  | $0\le x\le 1,\ 0\le y\le e^{-x^2}$ を $y$ 軸の周りに回転した体積（答え $\pi \left(1 - e^{-1}\right)$） |
| 曲線の長さ | `curve_length/catenary` 懸垂線（完全平方） | 9 | 曲線の長さを立式し、根号を外す、展開・項の分割をする、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $y=\frac{e^x+e^{-x}}{2}\ (0\le x\le 1)$ の長さ（答え $- \frac{1}{2 e} + \frac{e}{2}$） |
| 曲線の長さ | `curve_length/cycloid` サイクロイド（半角） | 10 | 曲線の長さを立式し、根号を外す、次数下げ・積和の公式を使う、基本公式を当てはめる、端点を代入して値を整理する（数値 +1） |  | $x=\theta-\sin\theta,\ y=1-\cos\theta\ (0\le\theta\le 2\pi)$ の長さ（答え $8$） |
| x軸の周りの回転体 | `volume_rotation/exp_sin_x` 減衰振動（次数下げ＋循環） | 11 | 回転体の体積を断面から立式する、次数下げ・積和の公式を使う、e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う、端点を代入して値を整理する（数値 +2） | 部分積分を2回して同じ積分を解く（20） | $y=e^{-x}\sin x\ (0\le x\le\pi)$ を $x$ 軸の周りに回転した体積（答え $\frac{\pi \left(1 - e^{- 2 \pi}\right)}{8}$） |
| y軸の周りの回転体（円筒分割） | `volume_shell/shell_log` x log x | 11 | 円筒分割（バームクーヘン型）で体積を立式する、部分積分をする、端点を代入して値を整理する（数値 +1） |  | $1\le x\le e,\ 0\le y\le\log x$ を $y$ 軸の周りに回転した体積（答え $\frac{\pi \left(1 + e^{2}\right)}{2}$） |
| 曲線で囲まれた面積 | `area_between/tangent_area` 曲線と接線 | 12 | 接線の方程式を求める、交点と上下関係から面積を立式する、部分積分をする、端点を代入して値を整理する（数値 +1） |  | 曲線 $y=\log x$、原点を通るその接線、$x$ 軸で囲まれた部分の面積（答え $-1 + \frac{e}{2}$） |
| x軸の周りの回転体 | `volume_rotation/log_x` 対数曲線（部分積分2回） | 12 | 回転体の体積を断面から立式する、部分積分をする、部分積分を繰り返す（追加1回ごと）、端点を代入して値を整理する（数値 +1） |  | $y=\log x\ (1\le x\le e)$ を $x$ 軸の周りに回転した体積（答え $\pi \left(-2 + e\right)$） |
| y軸の周りの回転体（円筒分割） | `volume_shell/shell_sine` x sin x | 12 | 円筒分割（バームクーヘン型）で体積を立式する、部分積分をする、端点を代入して値を整理する（数値 +2） |  | $0\le x\le\pi,\ 0\le y\le\sin x$ を $y$ 軸の周りに回転した体積（答え $2 \pi^{2}$） |
| 曲線の長さ | `curve_length/astroid` アステロイド（対称性で4倍） | 12 | 曲線の長さを立式し、根号を外す、周期性で積分区間を移す、f(g(x))g'(x) の形を見つける、基本公式を当てはめる（数値 +1） |  | $x=\cos^3\theta,\ y=\sin^3\theta\ (0\le\theta\le 2\pi)$ の長さ（答え $6$） |

## Lv4（スコア 13〜18）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 半角置換 t=tan(x/2) | `half_angle/log_value` 対数で値が決まる | 14 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\sin{\left(x \right)} + \cos{\left(x \right)} + 1}\,dx=\log{\left(2 \right)}$ |
| 半角置換 t=tan(x/2) | `half_angle/with_tangent` tan置換に続く | 15 | t=tan(x/2) と置く、置換に合わせて積分区間を変える、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す（数値 +2） |  | $\int_{0}^{\frac{\pi}{2}} \frac{1}{\cos{\left(x \right)} + 2}\,dx=\frac{\sqrt{3} \pi}{9}$ |
| 部分分数（重複因数） | `partial_fraction_repeated/squared_linear` 一次因数の2乗 | 13 | 異なる一次因数の部分分数に分解する、重複因数を含む部分分数に分解する、一次式の合成を戻す、基本公式を当てはめる（数値 +1） |  | $\int \frac{1}{x \left(x - 1\right)^{2}}\,dx=\log{\left(\left|{\frac{x}{x - 1}}\right| \right)} - \frac{1}{x - 1}+C$（途中式のまま $\log{\left(\left|{x}\right| \right)} - \log{\left(\left|{x - 1}\right| \right)} - \frac{1}{x - 1}$ を最後に整理） |
| 部分分数（重複因数） | `partial_fraction_repeated/definite_repeated` 定積分 | 14 | 異なる一次因数の部分分数に分解する、重複因数を含む部分分数に分解する、基本公式を当てはめる、端点を代入して値を整理する（数値 +2） |  | $\int_{1}^{2} \frac{1}{x^{2} \left(x + 1\right)}\,dx=\log{\left(\frac{3}{4} \right)} + \frac{1}{2}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/linear_quadratic` 一次因数と x²+1 | 14 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する |  | $\int_{0}^{1} \frac{2}{\left(x + 1\right) \left(x^{2} + 1\right)}\,dx=\frac{\log{\left(2 \right)}}{2} + \frac{\pi}{4}$ |
| 部分分数（既約二次因数） | `rational_quadratic_factor/cubic_indefinite` x³+1 の不定積分 | 17 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す（数値 +1） |  | $\int \frac{1}{x^{3} + 1}\,dx=\frac{\log{\left(\frac{\left(x + 1\right)^{2}}{x^{2} - x + 1} \right)}}{6} + \frac{\sqrt{3} \arctan{\left(\frac{\sqrt{3} \left(2 x - 1\right)}{3} \right)}}{3}+C$（途中式のまま $\frac{\log{\left(\left|{x + 1}\right| \right)}}{3} - \frac{\log{\left(\left|{x^{2} - x + 1}\right| \right)}}{6} + \frac{\sqrt{3} \arctan{\left(\frac{\sqrt{3} \left(2 x - 1\right)}{3} \right)}}{3}$ を最後に整理） |
| 部分分数（既約二次因数） | `rational_quadratic_factor/cubic_sum` x³+1 の因数分解 | 18 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{1} \frac{1}{x^{3} + 1}\,dx=\frac{\log{\left(2 \right)}}{3} + \frac{\sqrt{3} \pi}{9}$ |
| 根号を含む式の置換 | `root_substitution/euler_definite` 1/√(x²+1) | 13 | t=x+√(x²+1) と置く、置換に合わせて積分区間を変える、基本公式を当てはめる（数値 +1） |  | $\int_{0}^{1} \frac{1}{\sqrt{x^{2} + 1}}\,dx=\log{\left(1 + \sqrt{2} \right)}$ |
| 根号を含む式の置換 | `root_substitution/root_square_definite` √(x²+1) | 18 | t=x+√(x²+1) と置く、部分積分をする、もとの積分が再び現れる等式を解く |  | $\int_{0}^{1} \sqrt{x^{2} + 1}\,dx=\frac{\log{\left(1 + \sqrt{2} \right)}}{2} + \frac{\sqrt{2}}{2}$ |
| 積分の漸化式 | `integral_reduction/tan_power` tanⁿx（Tₙ+Tₙ₋₂） | 13 | 積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、sin²x+cos²x=1 で書き換える、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{4}} \tan^{6}{\left(x \right)}\,dx=\frac{13}{15} - \frac{\pi}{4}$ |
| 積分の漸化式 | `integral_reduction/wallis_even` sinⁿx（偶数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \sin^{6}{\left(x \right)}\,dx=\frac{5 \pi}{32}$ |
| 積分の漸化式 | `integral_reduction/wallis_odd` cosⁿx（奇数次） | 14 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +1） |  | $\int_{0}^{\frac{\pi}{2}} \cos^{7}{\left(x \right)}\,dx=\frac{16}{35}$ |
| 積分の漸化式 | `integral_reduction/poly_exp_n` xⁿeˣ（Iₙ=e−nIₙ₋₁） | 15 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、端点を代入して値を整理する（数値 +2） |  | $\int_{0}^{1} x^{4} e^{x}\,dx=-24 + 9 e$ |
| 積分で表された関数 | `integral_function/two_constants` 2つの定数をおく積分方程式 | 14 | 定積分を未知の定数とおく、定積分を未知の定数とおく、未知の定数の連立方程式を解く、基本公式を当てはめる（数値 +2） |  | $f(x)=x+\int_0^1 (x-t)f(t)\,dt$ を満たす $f(x)$ を求めよ。答え：$f(x)=\frac{18}{13}x-\frac{4}{13}$ |

## Lv5（スコア 19〜25）

| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |
| --- | --- | ---: | --- | --- | --- |
| 部分分数（既約二次因数） | `rational_quadratic_factor/quartic` x⁴+1 を2つの二次式に分ける | 23 | 既約二次因数を含む部分分数に分解する、異なる一次因数の部分分数に分解する、f'/f の公式（log|f|）を使う、平方完成する、平方完成する、逆三角関数の導関数の形を公式で積分する、一次式の合成を戻す、端点を代入して値を整理する（数値 +4） |  | $\int_{0}^{1} \frac{1}{x^{4} + 1}\,dx=\frac{\sqrt{2} \left(2 \log{\left(1 + \sqrt{2} \right)} + \pi\right)}{8}$ |
| 区間の反転（King property） | `interval_reversal/king_log` log(1+tan x) | 19 | x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる、端点を代入して値を整理する（組み合わせ +5） |  | $\int_{0}^{\frac{\pi}{4}} \log{\left(\tan{\left(x \right)} + 1 \right)}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 区間の反転（King property） | `interval_reversal/x_weighted` x sin x/(1+cos²x) | 20 | x=a+b−t と置いて元の積分と比べる、f(g(x))g'(x) の形を見つける、逆三角関数の導関数の形を公式で積分する、端点を代入して値を整理する（数値 +1）（組み合わせ +5） |  | $\int_{0}^{\pi} \frac{x \sin{\left(x \right)}}{\cos^{2}{\left(x \right)} + 1}\,dx=\frac{\pi^{2}}{4}$ |
| 区間の反転（King property） | `interval_reversal/king_arctan` log(1+x)/(1+x²)（tan置換のあと反転） | 24 | x=a tanθ と置く、置換に合わせて積分区間を変える、x=a+b−t と置いて元の積分と比べる、加法定理で被積分関数を変形する、基本公式を当てはめる（組み合わせ +5） |  | $\int_{0}^{1} \frac{\log{\left(x + 1 \right)}}{x^{2} + 1}\,dx=\frac{\pi \log{\left(2 \right)}}{8}$ |
| 積分の漸化式 | `integral_reduction/wallis_general` 一般のnの sinⁿx | 19 | 部分積分をする、積分の漸化式を導く、積分の漸化式を具体的なnまで適用する、漸化式から一般のnの値を求める、端点を代入して値を整理する（数値 +2） |  | $I_n=\int_0^{\pi/2}\sin^n x\,dx$ を一般の自然数 $n$ について求めよ（検算は $n=10$）。（答え $\frac{63 \pi}{512}$） |
| 曲線の長さ | `curve_length/parabola` 放物線（√(x²+1) の積分） | 22 | 曲線の長さを立式し、根号を外す、t=x+√(x²+1) と置く、部分積分をする、もとの積分が再び現れる等式を解く |  | $y=\frac{x^2}{2}\ (0\le x\le 1)$ の長さ（答え $\frac{\log{\left(1 + \sqrt{2} \right)}}{2} + \frac{\sqrt{2}}{2}$） |

## Lv6（固定問題で扱う分野）

| ID | 分野 | 教科書（予定） | 生成しない理由 |
| --- | --- | --- | --- |
| `riemann_sum_limit` | 区分求積法による和の極限 | 第10章 積分と数列／01 区分求積法 | 答えが極限値で、和を積分に読み替える発想が要る |
| `sum_integral_comparison` | 和と積分の比較による評価 | 第10章 積分と数列／02 和と積分の比較 | 答えが不等式・漸近評価で、値ではない |
| `integral_inequality` | 積分の不等式 | 第10章 積分と数列／03 積分の不等式 | 証明問題で、評価する関数の選び方が問題ごとに違う |
| `reduction_limit` | 積分漸化式の極限（ウォリスの公式など） | 第10章 積分と数列／05 ウォリスの公式 | 漸化式の導出に加え、はさみうちによる極限が要る |
| `beta_integral` | ベータ積分 | 第10章 積分と数列／06 ベータ積分 | 二変数の漸化式と対称性を組み合わせる |
| `integral_equation_kernel` | 畳み込み型の積分方程式 | 第4章 積分／08 積分方程式 | 微分して微分方程式に直す。定数とおく型より一段深い |
| `convergence_test` | 広義積分の収束判定・条件収束 | 第12章 近似と広義積分／05 収束の判定 | 答えが収束・発散の判定と証明 |
| `taylor_error` | テイラーの公式と誤差評価 | 第12章 近似と広義積分／01 テイラーの公式 | 剰余項の評価で、答えが不等式 |
| `numerical_error` | 台形公式・シンプソン公式の誤差 | 第12章 近似と広義積分／02 台形公式とシンプソン公式 | 誤差の評価で、答えが不等式 |
| `log_sine_integral` | ∫log sin x などの特殊な定積分 | 第8章 定積分の対称性／07 対称性の使い方 | 対称性・倍角・広義積分を組み合わせ、登録した型の範囲を超える |
| `pappus_guldin` | パップス＝ギュルダンの定理・回転面の面積 | 第9章 積分の応用／07 重心・08 パップス＝ギュルダンの定理 | 重心の計算と図形的な立式を組み合わせる |
| `hyperbolic` | 双曲線関数による原始関数 | 第11章 置換と図形／05 双曲線関数 | 高校の範囲外の関数で答えを表す（逆三角関数は生成の対象に加えた） |

## 操作の重み

| ID | 操作 | 重み | 組み合わせの加点 | 主解法で使う細分類 |
| --- | --- | ---: | ---: | ---: |
| `definite_eval` | 端点を代入して値を整理する | 1 |  | 57 |
| `exception_check` | 例外（指数−1・約分・区間の向き・発散）を確かめる | 1 |  | 7 |
| `expand` | 展開・項の分割をする | 1 |  | 11 |
| `formula` | 基本公式を当てはめる | 1 |  | 81 |
| `interval_transform` | 置換に合わせて積分区間を変える | 1 |  | 12 |
| `inverse_trig_formula` | 逆三角関数の導関数の形を公式で積分する | 1 |  | 18 |
| `linear_inner` | 一次式の合成を戻す | 1 |  | 28 |
| `back_substitution` | 置換した変数を x に戻す（逆三角関数で表す） | 2 |  | 2 |
| `complete_square` | 平方完成する | 2 |  | 7 |
| `divide` | 多項式の割り算をする | 2 |  | 5 |
| `exp_trig_formula` | e^{ax}sin bx・e^{ax}cos bx の公式（同型出現）を使う | 2 |  | 5 |
| `factor_cancel` | 因数分解して約分する | 2 |  | 1 |
| `log_derivative` | f'/f の公式（log|f|）を使う | 2 |  | 11 |
| `one_sixth` | 1/6公式を使う | 2 |  | 2 |
| `reduction_apply` | 積分の漸化式を具体的なnまで適用する | 2 |  | 5 |
| `reverse_product` | 積・商の微分の逆向き（eˣ(f+f') など）を公式として使う | 2 |  | 6 |
| `abs_split` | 絶対値の中の符号で区間を分ける | 3 |  | 4 |
| `addition_formula` | 加法定理で被積分関数を変形する | 3 |  | 2 |
| `by_parts_repeat` | 部分積分を繰り返す（追加1回ごと） | 3 |  | 5 |
| `composition` | f(g(x))g'(x) の形を見つける | 3 |  | 11 |
| `integral_derivative` | 積分で表された関数を微分する | 3 |  | 2 |
| `inverse_trig_identity` | arctan x+arctan(1/x)=π/2 を使う | 3 |  | 0 |
| `linear_system` | 未知の定数の連立方程式を解く | 3 |  | 1 |
| `parity` | 偶関数・奇関数を見分ける | 3 |  | 3 |
| `periodicity` | 周期性で積分区間を移す | 3 |  | 3 |
| `region_setup` | 交点と上下関係から面積を立式する | 3 |  | 4 |
| `rotation_setup` | 回転体の体積を断面から立式する | 3 |  | 5 |
| `tangent_line` | 接線の方程式を求める | 3 |  | 1 |
| `trig_pythagorean` | sin²x+cos²x=1 で書き換える | 3 |  | 5 |
| `trig_reduce` | 次数下げ・積和の公式を使う | 3 |  | 15 |
| `by_parts` | 部分積分をする | 4 |  | 28 |
| `by_parts_cyclic` | もとの積分が再び現れる等式を解く | 4 |  | 2 |
| `induction` | 漸化式から一般のnの値を求める | 4 |  | 1 |
| `integral_constant` | 定積分を未知の定数とおく | 4 |  | 2 |
| `length_setup` | 曲線の長さを立式し、根号を外す | 4 |  | 4 |
| `partial_fraction` | 異なる一次因数の部分分数に分解する | 4 |  | 14 |
| `substitution` | 置換して被積分関数全体を書き直す | 4 |  | 6 |
| `improper_limit` | 広義積分を極限として計算する | 5 |  | 6 |
| `root_substitution` | 根号全体を置き換えて有理化する | 5 |  | 3 |
| `shell_setup` | 円筒分割（バームクーヘン型）で体積を立式する | 5 |  | 3 |
| `sin_substitution` | x=a sinθ と置く | 5 |  | 3 |
| `tan_substitution` | x=a tanθ と置く | 5 |  | 4 |
| `partial_fraction_repeated` | 重複因数を含む部分分数に分解する | 6 |  | 2 |
| `quadratic_factor` | 既約二次因数を含む部分分数に分解する | 6 |  | 4 |
| `reduction_formula` | 積分の漸化式を導く | 6 |  | 5 |
| `sum_to_one` | f(x)+f(−x) が一定になる組を作る | 6 | 5 | 1 |
| `reciprocal_substitution` | x=1/t と置いて元の積分と比べる | 8 | 5 | 2 |
| `interval_reversal` | x=a+b−t と置いて元の積分と比べる | 9 | 5 | 4 |
| `euler_substitution` | t=x+√(x²+1) と置く | 10 |  | 3 |
| `half_angle` | t=tan(x/2) と置く | 10 |  | 2 |

## Leanの検証区分

| 区分 | 内容 |
| --- | --- |
| P1 | 原始関数：答えの導関数が被積分関数に一致することを、定義域の上で証明する |
| P2 | 定積分の値：微積分の基本定理と連続性で証明し、値の簡約まで確かめる |
| P3 | 初等的な原始関数を使わない定積分：置換・区間の反転などの補題で値を証明する |
| P4 | 広義積分：極限としての収束と値（または発散）を証明する |
| P5 | 関数・数列の性質：積分方程式の解の一意性、積分漸化式の一般項（帰納法）を証明する |
