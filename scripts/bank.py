#!/usr/bin/env python3
"""The problem bank (bank/): problems of Lv1-5 that have passed the finite
checks and, for the types of claims that have proofs, Lean.

  generate   choose new problems, prove them with Lean and replace the bank
  check      without Lean: every recipe rebuilds exactly the recorded problem,
             and its claims still lead to the recorded proof sources
             (--lean runs Lean on them again)
  tex        write the bank as a workbook (pLaTeX + dvipdfmx)
"""
import argparse
import collections
import hashlib
import json
import os
import secrets
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lean_proofs as lp

ROOT = Path(__file__).resolve().parent.parent
SCHEMA = "integral-bank-1"
LEVELS = [1, 2, 3, 4, 5]


def cli(binary, *args, stdin=None):
    r = subprocess.run([binary, *args], input=stdin, capture_output=True, text=True)
    if r.returncode: sys.exit(f"integral-cli {args[0]}: {r.stderr.strip()}")
    return r.stdout


def dump(value):
    return json.dumps(value, ensure_ascii=False, indent=1, sort_keys=True) + "\n"


def distinct(claims):
    """the claims of a problem; the sample points are not part of a statement"""
    return list({json.dumps({k: v for k, v in c.items() if k != "points"}, sort_keys=True): c for c in claims}.values())


def write_proofs(entries, jobs, second=frozenset()):
    """[(name, claim)], {name: (source, error)}, {name: problem id} for every claim of the problems;
    second: (problem id, number of the claim) of the claims that need the second proof"""
    work, owner, alt = [], {}, set()
    for e in entries:
        i = e["problem"]["id"]
        for k, c in enumerate(distinct(e["claims"])):
            name = f"p{len(work)}"
            work.append((name, c))
            owner[name] = i
            if (i, k) in second: alt.add(name)
    built = {}
    for flag in (False, True):
        part = [job for job in work if (job[0] in alt) == flag]
        if part: built.update(zip([n for n, _ in part], lp.build_all(part, jobs, flag)))
    return work, built, owner, alt


def prove(args, work, built, owner, alt):
    """runs Lean; the reasons for the claims that were not proved. A claim whose first proof
    Lean rejects gets the second one, in built and alt too."""
    with tempfile.TemporaryDirectory() as out:
        proved, failed, second = lp.prove_all(work, [built[n] for n, _ in work], owner, out, args.chunk, args.timeout, args.jobs, args.record)
    for n, src in second.items():
        built[n] = (src, None)
        alt.add(n)
    return [f"{owner[n]} {n}: {failed.get(n, 'not proved')}" for n, _ in work if n not in proved]


def lean_records(entries, work, built, owner, alt):
    """what the bank says about the proofs of each problem"""
    theorems = collections.defaultdict(list)
    for name, c in work:
        src = built[name][0]
        theorems[owner[name]].append({"claim": c["type"], "source_sha256": lp.fingerprint(src) if src else None, **({"second_proof": True} if name in alt else {})})
    out = {}
    for e in entries:
        i = e["problem"]["id"]
        assert all(c["type"] in lp.COVERED for c in e["claims"]), i
        out[i] = {"status": "proved", "theorems": theorems[i]}
    return out


def summary(problems):
    return {
        "count": len(problems),
        "counts": {str(l): sum(p["level"] == l for p in problems) for l in LEVELS},
        "lean": dict(sorted(collections.Counter(p["lean"]["status"] for p in problems).items())),
        "theorems": sum(len(p["lean"]["theorems"]) for p in problems),
    }


def generate(args):
    seed = args.seed if args.seed is not None else secrets.randbits(64)
    data = json.loads(cli(args.binary, "bank", "--seed", str(seed), "--per-level", str(args.per_level)))
    entries = data.pop("entries")
    work, built, owner, alt = write_proofs(entries, args.jobs)
    failed = prove(args, work, built, owner, alt)
    if failed:
        for e in failed: print("FAIL", e)
        sys.exit(f"{len(failed)} claims were not proved; the bank is unchanged (seed {seed})")
    lean = lean_records(entries, work, built, owner, alt)
    problems = [{**e["problem"], "lean": lean[e["problem"]["id"]]} for e in entries]
    text = dump({"schema_version": SCHEMA, **data, "seed": str(seed), "problems": problems})
    manifest = {
        "schema_version": SCHEMA, **data, "seed": str(seed), "per_level": args.per_level, **summary(problems),
        "lean_version": (lp.LEAN / "lean-toolchain").read_text().strip(),
        "problems_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "generated_at": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
    }
    args.bank.mkdir(parents=True, exist_ok=True)
    (args.bank / "problems.json").write_text(text)
    (args.bank / "manifest.json").write_text(dump(manifest))
    print(f"wrote {len(problems)} problems to {args.bank} (seed {seed}): {manifest['lean']}, {manifest['theorems']} theorems")


def read_bank(path):
    text = (path / "problems.json").read_text()
    return text, json.loads(text), json.loads((path / "manifest.json").read_text())


def check(args):
    text, bank, manifest = read_bank(args.bank)
    errors = []
    if hashlib.sha256(text.encode()).hexdigest() != manifest["problems_sha256"]: errors.append("problems.json differs from the hash in manifest.json")
    if text != dump(bank): errors.append("problems.json is not in the written format")
    problems = bank["problems"]
    if len({p["id"] for p in problems}) != len(problems): errors.append("a problem appears twice")
    if [p["level"] for p in problems] != sorted(p["level"] for p in problems): errors.append("the levels are out of order")
    for k, v in summary(problems).items():
        if manifest[k] != v: errors.append(f"manifest.json: {k} should be {v}")
    for k in ("engine_version", "rules_version", "selection_policy_version", "seed"):
        if manifest[k] != bank[k]: errors.append(f"{k} differs between the two files")
    entries = json.loads(cli(args.binary, "replay", stdin=json.dumps([p["recipe"] for p in problems])))
    second = {(p["id"], k) for p in problems for k, t in enumerate(p["lean"]["theorems"]) if t.get("second_proof")}
    work, built, owner, alt = write_proofs(entries, args.jobs, second)
    lean = lean_records(entries, work, built, owner, alt)
    for p, e in zip(problems, entries):
        for k, v in {**e["problem"], "lean": lean[e["problem"]["id"]]}.items():
            if p.get(k) != v: errors.append(f"{p['id']}: {k} differs from what the recipe builds")
        if set(p) != {*e["problem"], "lean"}: errors.append(f"{p['id']}: unknown fields")
    if args.lean: errors += prove(args, work, built, owner, alt)
    for e in errors[:20]: print("ERROR", e)
    print(f"problems checked: {len(problems)}, proof sources rebuilt: {len(work)}")
    print(f"FAILURES {len(errors)}")
    sys.exit(1 if errors else 0)


def tex(args):
    _, bank, _ = read_bank(args.bank)
    recipes = [p["recipe"] for p in bank["problems"] if not args.level or p["level"] == args.level]
    Path(args.out).write_text(cli(args.binary, "tex", *(["--answers"] if args.answers else []), stdin=json.dumps(recipes)))
    print(f"wrote {len(recipes)} problems to {args.out}")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--binary", default=str(ROOT / "target/release/integral-cli"))
    ap.add_argument("--bank", type=Path, default=ROOT / "bank")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    sub = ap.add_subparsers(dest="command", required=True)
    g = sub.add_parser("generate")
    g.add_argument("--seed", type=int, help="reproduce a bank (default: random)")
    g.add_argument("--per-level", type=int, default=30)
    c = sub.add_parser("check")
    c.add_argument("--lean", action="store_true", help="prove every claim again")
    for p in (g, c):
        p.add_argument("--chunk", type=int, default=4)
        p.add_argument("--timeout", type=int, default=600)
        p.add_argument("--record", default="", help="see lean_proofs.py")
    t = sub.add_parser("tex")
    t.add_argument("--out", required=True)
    t.add_argument("--answers", action="store_true", help="with plans, answers and solutions")
    t.add_argument("--level", type=int, choices=LEVELS)
    args = ap.parse_args()
    {"generate": generate, "check": check, "tex": tex}[args.command](args)


if __name__ == "__main__":
    lp.fix_hash_seed()
    main()
