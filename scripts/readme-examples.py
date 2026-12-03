#!/usr/bin/env python3
"""Jalankan setiap contoh examples/contohNN_*.rs dan sinkronkan README.md: isi di antara penanda
`<!-- contoh:contohNN_nama -->` dan `<!-- /contoh -->` diganti dengan kode contoh dan output aslinya.

    ./scripts/readme-examples.py          # perbarui README.md
    ./scripts/readme-examples.py --check  # gagal (exit 1) bila README tidak sinkron (dipakai CI)
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARKER = re.compile(r"<!-- contoh:([0-9A-Za-z_]+) -->\n.*?<!-- /contoh -->", re.S)


def fail(msg):
    print(f"readme-examples: {msg}", file=sys.stderr)
    sys.exit(1)


def main():
    check = "--check" in sys.argv[1:]
    readme_path = ROOT / "README.md"
    readme = readme_path.read_text(encoding="utf-8")
    contoh = sorted(p.stem for p in (ROOT / "examples").glob("contoh[0-9][0-9]_*.rs"))
    if not contoh:
        fail("tidak ada contoh di examples/")
    subprocess.run(["cargo", "build", "-q", "--release", "--examples"], cwd=ROOT, check=True)

    used = set()

    def ganti(m):
        name = m.group(1)
        used.add(name)
        src = (ROOT / "examples" / f"{name}.rs").read_text(encoding="utf-8").rstrip("\n")
        r = subprocess.run(["cargo", "run", "-q", "--release", "--example", name], cwd=ROOT, capture_output=True,
                           text=True)
        if r.returncode != 0:
            fail(f"contoh {name} gagal:\n{r.stderr}")
        out = r.stdout.rstrip(" \t\n")
        return f"<!-- contoh:{name} -->\n```rust\n{src}\n```\n\nHasil:\n\n```text\n{out}\n```\n<!-- /contoh -->"

    baru = MARKER.sub(ganti, readme)
    for name in contoh:
        if name not in used:
            fail(f"contoh {name} belum punya penanda <!-- contoh:{name} --> di README.md")
    if baru == readme:
        print(f"README.md sinkron ({len(used)} contoh)")
        return
    if check:
        fail("README.md tidak sinkron dengan examples/; jalankan: ./scripts/readme-examples.py")
    readme_path.write_text(baru, encoding="utf-8")
    print(f"README.md diperbarui ({len(used)} contoh)")


if __name__ == "__main__":
    main()
