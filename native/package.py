"""Build a desktop distribution from an explicit list of runtime files."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import sys
import zipfile
import subprocess
import tarfile
import tempfile

NATIVE = Path(__file__).resolve().parent
DIST = NATIVE.parent / "dist"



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
        if name == "openh264-sys2":
            files.append(source / "upstream" / "LICENSE")
        if not files and "Apache-2.0" in (pkg["license"] or ""):
            files = [next(Path(p["manifest_path"]).parent / "LICENSE.APACHE"
                          for p in packages if p["name"] == "wgpu")]
        for file in files:
            text = file.read_text(encoding="utf-8", errors="replace").strip()
            texts.setdefault(text, []).append(f"{name} {version} / {file.name}")
        lines.append("")
    for text, names in texts.items():
        lines.extend(["\n".join(names), "", text, ""])
    return "\n".join(lines)


def mac_app(game, target, release, version):
    app = game / "Featherman.app" / "Contents"
    (app / "MacOS").mkdir(parents=True)
    (app / "Resources").mkdir()
    subprocess.run(["lipo", "-create", target / "x86_64-apple-darwin/release/featherman",
                    release / "featherman", "-output", app / "MacOS/featherman"], check=True)
    subprocess.run(["lipo", app / "MacOS/featherman", "-verify_arch", "arm64", "x86_64"], check=True)
    iconset = game.parent / "Featherman.iconset"
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            pixels = str(size * scale)
            name = f"icon_{size}x{size}" + ("@2x" if scale == 2 else "") + ".png"
            subprocess.run(["sips", "-z", pixels, pixels, "steam/icon.png", "--out",
                            iconset / name], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o",
                    app / "Resources/Featherman.icns"], check=True)
    with (app / "Info.plist").open("wb") as out:
        plistlib.dump(dict(CFBundleExecutable="featherman", CFBundleName="Featherman",
                           CFBundleIconFile="Featherman.icns", CFBundlePackageType="APPL",
                           CFBundleIdentifier="com.hagaostudio.featherman.desktop",
                           CFBundleVersion=version, CFBundleShortVersionString=version,
                           LSMinimumSystemVersion="11.0", NSHighResolutionCapable=True), out)


def main():
    os.chdir(NATIVE)
    build = ["cargo", "build", "--locked", "--release"]
    subprocess.run(build, check=True)
    mac = sys.platform == "darwin"
    windows = sys.platform == "win32"
    if mac:
        subprocess.run(build + ["--target", "x86_64-apple-darwin"], check=True)
    host = next(line.split()[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", host]))
    version = next(p["version"] for p in metadata["packages"] if p["name"] == "featherman")
    target = Path(metadata["target_directory"])
    release = target / "release"
    DIST.mkdir(exist_ok=True)
    suffix = "macOS-universal.zip" if mac else "Windows-x86_64.zip" if windows else "linux-x86_64.tar.xz"
    archive = DIST / ("Featherman-" + suffix)
    with tempfile.TemporaryDirectory(dir=DIST) as tmp:
        game = Path(tmp) / "Featherman"
        game.mkdir()
        if mac:
            mac_app(game, target, release, version)
        elif windows:
            shutil.copyfile(release / "featherman.exe", game / "Featherman.exe")
        else:
            shutil.copy2(release / "featherman", game / "featherman")
            subprocess.run(["strip", "--strip-unneeded", game / "featherman"], check=True)
            shutil.copy2("launch.sh", game / "launch.sh")
        shutil.copytree("steam", game / "steam")
        for notice in ("OFL.txt", "Vanilla.txt"):
            shutil.copyfile(Path("../fonts") / notice, game / notice)
        (game / "THIRD-PARTY.txt").write_text(notices(metadata["packages"]), encoding="utf-8")
        shutil.copyfile("PLAY.txt", game / "PLAY.txt")
        if mac:
            subprocess.run(["ditto", "-c", "-k", "--keepParent", game, archive], check=True)
        elif windows:
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as out:
                for file in game.rglob("*"):
                    if file.is_file():
                        out.write(file, file.relative_to(tmp))
        else:
            with tarfile.open(archive, "w:xz", preset=6) as tar:
                tar.add(game, arcname=game.name)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    Path(str(archive) + ".sha256").write_bytes(f"{digest}  {archive.name}\n".encode("ascii"))
    print(f"{archive.name}  {archive.stat().st_size} bytes  sha256 {digest}")


if __name__ == "__main__":
    main()
