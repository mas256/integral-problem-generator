#!/usr/bin/env python3
"""Build the static page: compile the engine to WebAssembly and bind it.

    python3 scripts/build_site.py

Needs the wasm32-unknown-unknown target and wasm-bindgen-cli of the same
version as the wasm-bindgen crate in Cargo.toml. The page is site/; the
generated binding goes to site/engine/ (not committed).
"""
from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
OUT = SITE / "engine"


def run(*cmd: str) -> None:
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True)


def main() -> int:
    pinned = re.search(r'wasm-bindgen = \{ version = "=([0-9.]+)"', (ROOT / "Cargo.toml").read_text()).group(1)
    found = subprocess.run(["wasm-bindgen", "--version"], capture_output=True, text=True, check=True).stdout.split()[-1]
    if found != pinned:
        print(f"wasm-bindgen-cli {found} does not match the crate {pinned}", file=sys.stderr)
        return 1
    run("cargo", "build", "--release", "--target", "wasm32-unknown-unknown", "--features", "browser", "--lib")
    if OUT.exists():
        shutil.rmtree(OUT)
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "integral_lab.wasm"
    run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", str(OUT), str(wasm))
    size = (OUT / "integral_lab_bg.wasm").stat().st_size
    print(f"site/engine/integral_lab_bg.wasm: {size / 1024:.0f} KiB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
