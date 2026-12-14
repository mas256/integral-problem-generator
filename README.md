# 積分の問題生成

積分の演習問題を難易度別に生成するエンジンを作るためのリポジトリです。漸化式の問題生成（[recurrence-equation-generator](https://github.com/mas256/recurrence-equation-generator)）と同じ構成を目指します。

1. 生成エンジンが、乱数の種から問題・解法・別解をまとめて作る。
2. 全問を検証する（最終的にはLean）。
3. [数学書の本棚](https://github.com/mas256/math-textbooks) の静的ページで出題する。

## 現在の状態

**系統・細分類・難易度の登録表を作成した段階です。** 生成エンジン、画面、Leanによる検証はまだありません。

- 42系統・180細分類（Lv1〜5）と、Lv6の固定問題で扱う13分野
- 出題範囲は「[微積分の体系的解説](https://github.com/mas256/Integral)」の第4〜12章と「[教科書に乗っていない積分の話](https://github.com/mas256/textbook-not-in-textbook-integrals)」に対応させる予定です。教科書が未完成のため、各系統の章の対応は予定です。
- 難易度は漸化式と同じスコアの区間で決めます。決め方は [docs/difficulty.md](docs/difficulty.md) にあります。

## ファイル

| パス | 内容 |
| --- | --- |
| [`taxonomy/taxonomy.json`](taxonomy/taxonomy.json) | 正本。大分類・系統・細分類、操作の重み、Lvの区間、Leanの区分、Lv6の分野 |
| [`docs/taxonomy.md`](docs/taxonomy.md) | 正本から生成した一覧（直接編集しない） |
| [`docs/difficulty.md`](docs/difficulty.md) | 難易度の決め方、高校の範囲に収める規則、Lv6の基準、検証の計画 |
| [`scripts/taxonomy.py`](scripts/taxonomy.py) | 登録表の検査と一覧の生成 |
| [`scripts/brackets.py`](scripts/brackets.py) | 数式のかっこの表記（入れ子のかっこの形、不要なかっこの除去） |

## 確認

```bash
python3 -m pip install -r requirements-dev.txt
python3 scripts/taxonomy.py          # 検査して docs/taxonomy.md を作り直す
python3 scripts/taxonomy.py --check  # 検査し、一覧が古ければ失敗する（CIと同じ）
```

検査する内容は次のとおりです。

- IDの重複がないこと
- 未登録の操作・大分類を使っていないこと
- 各細分類のスコアがLv1〜5のどれかの区間に入ること
- 主解法のスコアが、登録した別解のスコア以下であること
- 逆三角関数の名前を書かず、答えにも使わないこと。逆関数は問題文で f⁻¹(x) として断ること
- 三角関数は sin・cos・tan だけを使い、双曲線関数は指数関数で書くこと
- よくある置換・部分積分・出題と、教科書の第4〜12章の全ての小節に、登録済みの細分類（または Lv6 の分野・扱わない範囲）が対応していること
- 数式のかっこが共通の表記に従うこと。かっこの外側のかっこは ( ) → { } → [ ] の順に変え、分数などの高い式を囲むときだけ大きさを合わせる。関数の引数は1つの項ならかっこを付けない（sin x、log 2、log|x−1|。sin(2x+1) は付ける）。規則は [`scripts/brackets.py`](scripts/brackets.py) にあり、漸化式の問題生成と同じです
- 広義積分がないこと（区間が有限で、端点で被積分関数が有限）
- Lv1〜5のそれぞれに細分類があること
- 全ての作例の答えが正しいこと
  - 不定積分：答え（整理前の形を含む）の導関数と被積分関数が、定義域内の点で一致する
  - 定積分・応用：40桁の数値積分の値と一致する
  - 積分を含む極限・台形公式とシンプソン公式・微分方程式：極限の近くの値、近似の和、方程式への代入で照合する

細分類を加えるときは、`taxonomy.json` に主解法と別解の操作・数値コスト・作例を書き、`python3 scripts/taxonomy.py` で一覧を作り直してください。
