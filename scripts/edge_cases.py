#!/usr/bin/env python3
"""Every edge-case id the engine cites is a row of a crate's README, and every row's test file exists.

    python3 -I -B scripts/edge_cases.py   exit 1 naming each id cited without a row, or a row's missing test file

Rows are `| E<n> | case | expected | test |` lines in `crates/*/README.md`; the test cell names files in backticks,
relative to the crate. Citations are `E<n>` anywhere in tracked Rust, Markdown and TOML files.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ROW = re.compile(r"^\| (E[1-9][0-9]*) \|")
CITE = re.compile(r"(?<![\w+])E[1-9][0-9]{0,2}\b")
CITED_IN = (".rs", ".md", ".toml")
FILE = re.compile(r"`([\w./-]+\.(?:rs|json|sexpr|html|txt|png|jpg|avif|svg))`")


def tracked():
    out = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    return out.splitlines()


def main():
    files = tracked()
    rows, bad = {}, []
    for name in files:
        if not re.fullmatch(r"crates/[^/]+/README\.md", name):
            continue
        crate = ROOT / Path(name).parent
        for number, line in enumerate((ROOT / name).read_text(encoding="utf-8").splitlines(), 1):
            match = ROW.match(line)
            if not match:
                continue
            rows.setdefault(match.group(1), name)
            test = line.rstrip().rstrip("|").rsplit("|", 1)[-1]
            for path in FILE.findall(test):
                if not (crate / path).exists():
                    bad.append(f"{name}:{number}: {match.group(1)}'s test {path} does not exist")
    highest = max((int(i[1:]) for i in rows), default=0)
    for name in files:
        if not name.endswith(CITED_IN):
            continue
        for number, line in enumerate((ROOT / name).read_text(encoding="utf-8", errors="replace").splitlines(), 1):
            for cited in CITE.findall(line):
                # A number past the highest row is one of INTERCAL's own error codes (E000 to E999), not a missing row.
                if cited not in rows and int(cited[1:]) <= highest:
                    bad.append(f"{name}:{number}: {cited} is no row of a crate's README (add the row, or say it in words)")
    for line in bad:
        print(line)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
