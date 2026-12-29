#!/usr/bin/env python3
"""Number the problems: writes taxonomy/ids.txt, which the engine reads.

An id is family-kind-problem, as 12-03-005. A number is never given twice or
moved: families, kinds and parameters that the engine offers and the file does
not have yet are added at the end of their list, and those that are no longer
offered stay in the file. So links keep their meaning. A kind whose table gets
a new row needs it below the others, because the row is one of its parameters.

  python3 scripts/ids.py          # add the missing numbers (then build again)
  python3 scripts/ids.py --check  # fail if any is missing
"""
import collections, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "taxonomy/ids.txt"
HEAD = """# 問題の番号（系統-型-問題）。scripts/ids.py が書き足す。
# 番号は共有リンクに使うので、行や項目を消したり並べ替えたりしない。
"""


def read():
    kinds = {}
    if OUT.exists():
        for line in OUT.read_text().splitlines():
            if line and line[0] != "#":
                head, params = line.split(": ")
                code, name = head.split(" ")
                kinds[name] = (code, params.split("; "))
    return kinds


def main():
    offered = collections.defaultdict(list)
    run = subprocess.run([ROOT / "target/release/integral-cli", "params"], capture_output=True, text=True, check=True)
    for line in run.stdout.splitlines():
        name, params = line.split(" ")
        offered[name].append(params)
    kinds, families, added = read(), {}, 0
    for name, (code, _) in kinds.items():
        families[name.split("/")[0]] = int(code.split("-")[0])
    last = collections.Counter()
    for code, _ in kinds.values():
        f, k = map(int, code.split("-"))
        last[f] = max(last[f], k)
    # new families in the order of the registry
    import json
    order = [f"{f['id']}/{v['id']}" for f in json.loads((ROOT / "taxonomy/taxonomy.json").read_text())["families"] for v in f["variants"]]
    for name in sorted(offered, key=order.index):
        family = name.split("/")[0]
        if name not in kinds:
            f = families.setdefault(family, max(families.values(), default=0) + 1)
            last[f] += 1
            kinds[name] = (f"{f:02}-{last[f]:02}", [])
        known = set(kinds[name][1])
        new = [p for p in offered[name] if p not in known]
        kinds[name][1].extend(new)
        added += len(new)
    codes = [code for code, _ in kinds.values()]
    assert len(set(codes)) == len(codes) and all(len(set(p)) == len(p) for _, p in kinds.values())
    if "--check" in sys.argv:
        print(f"{sum(map(len, offered.values()))} problems, {added} without a number")
        sys.exit(1 if added else 0)
    lines = [f"{code} {name}: {'; '.join(params)}" for name, (code, params) in kinds.items()]
    OUT.write_text(HEAD + "\n".join(sorted(lines, key=lambda l: [int(n) for n in l.split(" ")[0].split("-")])) + "\n")
    print(f"{added} numbers added, {sum(len(p) for _, p in kinds.values())} in all")


if __name__ == "__main__":
    main()
