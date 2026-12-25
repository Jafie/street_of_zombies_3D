"""Print the licenses of the libraries built into the web version, to publish them with it.

    python tools/third_party_licenses.py > dist/THIRD_PARTY_LICENSES.txt

Most of these licenses ask for their text and copyright notice to come with every copy of the
program. The texts are read from the sources downloaded by Cargo.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

TARGET = "wasm32-unknown-unknown"
NOTICE_PREFIXES = ("license", "licence", "copying", "copyright", "notice", "unlicense")
HEADER = """Third-party licenses of Street of Zombies 3D

The game itself is under the license of the LICENSE file. It is built with the Rust standard library
(MIT OR Apache-2.0, https://github.com/rust-lang/rust) and the libraries below.

Bevy also embeds the work of other authors:
- A part of the font Fira Mono: Copyright (c) The Mozilla Foundation and Telefonica S.A., under the
  same license as assets/fonts/FiraSans-LICENSE.txt
- The color table Tony McMapface: Copyright (c) 2023 Tomasz Stachowiak, MIT OR Apache-2.0,
  https://github.com/h3r2tic/tony-mc-mapface
- The color tables AgX and Filmic, after the work of Troy Sobotka: https://github.com/sobotka/AgX,
  https://github.com/MrLixm/AgXc
- The anti-aliasing SMAA: Copyright (C) 2013 Jorge Jimenez, Jose I. Echevarria, Belen Masia, Fernando
  Navarro and Diego Gutierrez, MIT, https://github.com/iryoku/smaa

A few libraries come without the text of their license: it is the standard one, also used by others.
"""


def read_packages():
    """The packages of the web version, the game excluded"""
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET]
    metadata = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)
    used = {node["id"] for node in metadata["resolve"]["nodes"]}
    return [p for p in metadata["packages"] if p["id"] in used and p["source"]]


def credit(package):
    """One line about a package, without the email addresses of its authors"""
    authors = ", ".join(re.sub(r"\s*<[^>]*>", "", author) for author in package["authors"])
    parts = [package["license"], authors, package["repository"]]
    return f"- {package['name']} {package['version']}: {', '.join(part for part in parts if part)}"


def read_notices(package):
    """The text of every license file at the root of a package"""
    root = Path(package["manifest_path"]).parent
    return [
        path.read_text(encoding="utf-8", errors="replace").strip()
        for path in sorted(root.iterdir())
        if path.is_file() and path.name.lower().startswith(NOTICE_PREFIXES)
    ]


def main():
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    packages = sorted(read_packages(), key=lambda package: (package["name"], package["version"]))

    print(HEADER)
    users_of_text = {}
    for package in packages:
        print(credit(package))
        for text in read_notices(package):
            users_of_text.setdefault(text, []).append(f"{package['name']} {package['version']}")

    for text, users in users_of_text.items():
        print(f"\n{'=' * 80}\n{', '.join(users)}\n{'=' * 80}\n\n{text}")


if __name__ == "__main__":
    main()
