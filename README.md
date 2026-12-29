# 積分の問題生成

積分の演習問題を難易度別に生成するエンジンを作るためのリポジトリです。漸化式の問題生成（[recurrence-equation-generator](https://github.com/mas256/recurrence-equation-generator)）と同じ構成を目指します。

1. 生成エンジンが、乱数の種から問題・解法・別解をまとめて作る。
2. 全問を検証する（数値と記号計算による検査、Lean による証明）。
3. [数学書の本棚](https://github.com/mas256/math-textbooks) の静的ページで出題する。

## 現在の状態

**技巧的な式変形を身につけるための、積分の計算問題を出題します。** 長い計算よりも、鍵になる変形に気づくことを練習します。不定積分が中心で、定積分は、定積分でしか使えない技巧（x=a sinθ・x=a tanθ、対称性、区間の反転、積分の漸化式など）だけを扱います。逆関数 f⁻¹(x) の定積分も、f を問題文で定めて出します。面積・体積などの応用、近似、区分求積、積分方程式・微分方程式、誘導つきの問題は扱いません。置き方などの手がかりは、問題文ではなくヒントで示します。答えが短くまとまる係数だけを出題し、式は教科書の書き方で表示します。

生成エンジンと独立したブラウザー版の画面、問題バンク、TeX の出力があります。エンジンが作れる全問題の答えを Lean で証明しています（版0.11.0、重複を除く主張は3,139件）。[数学書の本棚](https://mas256.github.io/math-textbooks/integral/)でも、漸化式の問題生成と同じ画面で使えます。

- 公開ページ：<https://mas256.github.io/integral-problem-generator/>
- 45系統・299細分類（Lv1〜5）の全てに生成規則を登録し、係数の組 2,586通りから出題します。Lv6の固定問題（2分野）は未作成です。
- 全問を Rust の有限の検査（倍精度）と、sympy・mpmath による独立の検査（30桁）で確かめています。設計との違いは [docs/engine-design.md の「実装の現状」](docs/engine-design.md#実装の現状) にあります。
- 出題範囲は「[微積分の体系的解説](https://github.com/mas256/Integral)」の第4〜12章と「[教科書に乗っていない積分の話](https://github.com/mas256/textbook-not-in-textbook-integrals)」に対応させる予定です。教科書が未完成のため、各系統の章の対応は予定です。
- 難易度は、式の変形の見つけにくさで決めます（計算の量や数の大きさは数えません）。決め方は [docs/difficulty.md](docs/difficulty.md) にあります。

## ファイル

| パス | 内容 |
| --- | --- |
| [`taxonomy/taxonomy.json`](taxonomy/taxonomy.json) | 正本。大分類・系統・細分類、操作の重み、Lvの区間、Leanの区分、Lv6の分野 |
| [`docs/taxonomy.md`](docs/taxonomy.md) | 正本から生成した一覧（直接編集しない） |
| [`docs/difficulty.md`](docs/difficulty.md) | 難易度の決め方、高校の範囲に収める規則、Lv6の基準、検証の計画 |
| [`docs/engine-design.md`](docs/engine-design.md) | 生成エンジンの設計（漸化式の生成と同じ方針。全系統の生成規則、検査、Lean、バンク） |
| [`scripts/taxonomy.py`](scripts/taxonomy.py) | 登録表の検査と一覧の生成 |
| [`src/`](src) | 生成エンジン（Rust）。`families/` に系統ごとの生成規則（式をテキストで書く種類は `families/kinds/*.txt`、書式は `families/data.rs` の冒頭）、`engine.rs` に選択・難易度・Recipe、`check.rs` に有限の検査 |
| [`src/bin/integral-cli.rs`](src/bin/integral-cli.rs) | 全構成の検査（`audit`）、出題する係数と答えの大きさ（`sizes`）、作例・主張の書き出し、問題の生成 |
| [`scripts/engine_audit.py`](scripts/engine_audit.py) | 全問の主張を sympy・mpmath で検査し直し、登録表の作例と照合する |
| [`scripts/check_steps.py`](scripts/check_steps.py) | 途中式の各行の等式を数値で確かめる（両辺を点での値・数値積分・2点での差で比べる） |
| [`scripts/lint_display.py`](scripts/lint_display.py) | 全問の問題文・途中式・答えの書き方を検査する（未定義の TeX 命令、約分していない分数、係数の 1、両辺が同じ式など） |
| [`lean/`](lean) | Lean 4.19.0 と mathlib の設定、証明で使う補題（`IntegralLab.lean`） |
| [`scripts/compose.py`](scripts/compose.py) | 易しい積分・置換・隠す変形を組み合わせた問題のデータ（`families/kinds/composed.txt`）を書き出す |
| [`scripts/lean_proofs.py`](scripts/lean_proofs.py) | 問題ごとの主張の Lean の証明を作り、Lean で検査する。使った公理も調べる |
| [`src/latex.rs`](src/latex.rs) | TeX の出力（jsbook・A4・2段組）。画面の「TeX」ボタンと、バンクの問題集の両方で使う |
| [`bank/`](bank) | 問題バンク。Lv1〜5 を30問ずつ（問題がそれより少ない Lv は全部）。`problems.json` に問題・解法・Recipe・検査と証明の記録、`manifest.json` に乱数の種・版・件数・ハッシュ |
| [`scripts/bank.py`](scripts/bank.py) | 問題バンクの作成（`generate`）、検査（`check`）、TeX の問題集（`tex`） |
| [`site/`](site) | 独立したブラウザー版の画面。`scripts/build_site.py` でエンジンを WebAssembly にして `site/engine/` に置く |

## 確認

```bash
python3 -m pip install -r requirements-dev.txt
python3 scripts/taxonomy.py          # 検査して docs/taxonomy.md を作り直す
python3 scripts/taxonomy.py --check  # 検査し、一覧が古ければ失敗する（CIと同じ）

cargo build --release --bin integral-cli
./target/release/integral-cli audit            # 全構成・全係数の組を生成して検査する
./target/release/integral-cli generate --level 3 --seed 1
./target/release/integral-cli sizes            # 構成ごとに、出題する件数・答えが長くて除く件数・最も大きい答え
python3 scripts/lint_display.py                # 途中式を含む表示の検査
python3 scripts/check_steps.py                 # 途中式の等式を数値で検査する（並列で30秒ほど）
python3 scripts/engine_audit.py                # sympy・mpmath による独立の検査（並列で1分ほど）

# Lean（初回だけ mathlib のキャッシュを取得する）
(cd lean && lake exe cache get)
python3 scripts/lean_proofs.py --types anti,def,val --per-variant 1   # 各細分類1件ずつ
python3 scripts/lean_proofs.py --types anti,def,val --chunk 8 --timeout 400 --record lean/generated/proved.txt   # 全件（4並列で2〜3時間。止めても続きから再開できる）

# 問題バンク
python3 scripts/bank.py check                                    # Recipe から作り直して一致を確かめる（Lean 不要）
python3 scripts/bank.py generate                                 # 新しい問題を選び、Lean で証明して置き換える
python3 scripts/bank.py tex --answers --out workbook.tex         # 問題集。platex と dvipdfmx で組版する

rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.105 --locked
python3 scripts/build_site.py                  # site/engine/ を作る
python3 -m http.server -d site                 # http://localhost:8000/ で確認
```

`main` に push すると、`.github/workflows/pages.yml` が全構成を検査してから画面を GitHub Pages に公開します。

検査する内容は次のとおりです。

- IDの重複がないこと
- 未登録の操作・大分類を使っていないこと
- 各細分類のスコアがLv1〜5のどれかの区間に入ること
- 最初に見せる解法が1つに決まり、展開し切るだけの解法が先頭に来ないこと
- 逆三角関数の名前を書かず、被積分関数にも答えにも使わないこと
- 問題が積分の式だけでできていること（文章による誘導や設定がない）
- 三角関数は sin・cos・tan だけを使い、双曲線関数は指数関数で書くこと
- よくある置換・部分積分・出題と、教科書の第4〜12章の全ての小節に、登録済みの細分類（または Lv6 の分野・扱わない範囲）が対応していること
- 広義積分がないこと（区間が有限で、端点で被積分関数が有限）
- Lv1〜5のそれぞれに細分類があること
- 全ての作例の答えが正しいこと
  - 不定積分：答え（整理前の形を含む）の導関数と被積分関数が、定義域内の点で一致する
  - 定積分：40桁の数値積分の値と一致する

細分類を加えるときは、`taxonomy.json` に主解法と別解の操作・作例を書き、`python3 scripts/taxonomy.py` で一覧を作り直してください。
