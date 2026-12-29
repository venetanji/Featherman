"""Build a Linux distribution from an explicit list of runtime files."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

NATIVE = Path(__file__).resolve().parent
DIST = NATIVE.parent / "dist"
TARGET = "x86_64-unknown-linux-gnu"


def notices(packages):
    # Keep the license, copyright and attribution files from Cargo's exact
    # resolved versions. Deduplicate identical license texts across crates.
    texts = {}
    lines = ["Third-party Rust components", "",
             "Symphonia is used unmodified under the Mozilla Public License 2.0.",
             "https://www.mozilla.org/MPL/2.0/",
             "Each link below provides the corresponding crate source.", ""]
    for pkg in packages:
        if not pkg["source"]:
            continue
        name, version = pkg["name"], pkg["version"]
        source = Path(pkg["manifest_path"]).parent
        lines.extend([f"{name} {version}  ({pkg['license']})",
                      f"https://crates.io/api/v1/crates/{name}/{version}/download"])
        if pkg["authors"]:
            lines.append(", ".join(pkg["authors"]))
        files = sorted(p for p in source.iterdir() if p.is_file() and
                       p.name.lower().startswith(("license", "licence", "copyright", "copying", "notice")))
        if not files and "Apache-2.0" in (pkg["license"] or ""):
            files = [next(Path(p["manifest_path"]).parent / "LICENSE.APACHE"
                          for p in packages if p["name"] == "wgpu")]
        for file in files:
            text = file.read_text(encoding="utf-8").strip()
            texts.setdefault(text, []).append(f"{name} {version} / {file.name}")
        lines.append("")
    for text, names in texts.items():
        lines.extend(["\n".join(names), "", text, ""])
    return "\n".join(lines)


def main():
    os.chdir(NATIVE)
    subprocess.run(["cargo", "build", "--locked", "--release"], check=True)
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET]))
    binary = Path(metadata["target_directory"]) / "release" / "featherman"
    DIST.mkdir(exist_ok=True)
    archive = DIST / "Featherman-linux-x86_64.tar.xz"
    with tempfile.TemporaryDirectory(dir=DIST) as tmp:
        game = Path(tmp) / "Featherman"
        game.mkdir()
        shutil.copy2(binary, game / "featherman")
        subprocess.run(["strip", "--strip-unneeded", game / "featherman"], check=True)
        shutil.copyfile("../fonts/OFL.txt", game / "OFL.txt")
        (game / "THIRD-PARTY.txt").write_text(notices(metadata["packages"]), encoding="utf-8")
        shutil.copyfile("PLAY.txt", game / "PLAY.txt")
        with tarfile.open(archive, "w:xz", preset=6) as tar:
            tar.add(game, arcname=game.name)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_suffix(".xz.sha256").write_text(f"{digest}  {archive.name}\n", encoding="ascii")
    print(f"{archive.name}  {archive.stat().st_size} bytes  sha256 {digest}")


if __name__ == "__main__":
    main()
