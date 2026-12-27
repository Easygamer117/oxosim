"""Collects the licenses of everything that is compiled into a wheel.

python .github/licenses.py x86_64-unknown-linux-gnu
"""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

LICENSE = re.compile(r"(un)?licen[sc]e|copying|copyright|notice", re.IGNORECASE)


def run(*command: str) -> str:
    return subprocess.run(command, check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout


def main() -> None:
    tree = ("cargo", "tree", "--locked", "--prefix=none", "--edges=normal,no-proc-macro")
    lines = run(*tree, "--format={p}", f"--target={sys.argv[1]}").splitlines()
    compiled = {tuple(line.split()[:2]) for line in lines}
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version=1"))

    # Many packages have exactly the same text.
    packages: dict[str, list[str]] = {}
    for package in metadata["packages"]:
        name, version = package["name"], package["version"]
        if name == "oxosim" or (name, f"v{version}") not in compiled:
            continue
        files = sorted(Path(package["manifest_path"]).parent.iterdir())
        texts = [
            file.read_text(encoding="utf-8").strip()
            for file in files
            if file.is_file() and LICENSE.match(file.name)
        ]
        if not texts:
            sys.exit(f"{name} has no license text")
        for text in texts:
            packages.setdefault(text, []).append(f"{name} {version} ({package['license']})")

    parts = ["oxosim contains these Rust packages. LICENSE-RUST.html is about Rust itself."]
    parts += ["\n".join([*names, "", text]) for text, names in packages.items()]
    separator = f"\n\n{'=' * 80}\n\n"
    Path("LICENSE-THIRD-PARTY").write_text(separator.join(parts) + "\n", encoding="utf-8")

    sysroot = Path(run("rustc", "--print=sysroot").strip())
    (notices,) = sysroot.glob("share/doc/*/COPYRIGHT-library.html")
    shutil.copyfile(notices, "LICENSE-RUST.html")


if __name__ == "__main__":
    main()
