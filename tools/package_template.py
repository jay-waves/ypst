"""Build the standalone Typst template archives without the ypst executable."""
import argparse
import hashlib
from pathlib import Path
import tarfile
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parent.parent
TEMPLATE = ROOT / "ypst-template"


def package_files(staging: Path):
    files = {}
    for source in (TEMPLATE / "package.files").read_text().splitlines():
        name = source.removeprefix("ypst-template/")
        path = ROOT / source
        if name == "html/html.typ":
            # The archive carries its own copy of the shared browser assets.
            local = staging / "html.typ"
            local.write_bytes(path.read_bytes().replace(b"../../html/", b"./"))
            path = local
        files[name] = path
    for name in ("README.md", "YPST.md"):
        files[name] = ROOT / name
    return files


def package(output: Path):
    manifest = tomllib.loads((TEMPLATE / "typst.toml").read_text())
    if manifest["package"]["version"] != "0.1.0":
        raise ValueError("The template package must remain at version 0.1.0")
    output.mkdir(parents=True, exist_ok=True)
    stem = "ypst-template-0.1.0"
    with tempfile.TemporaryDirectory() as staging:
        files = package_files(Path(staging))
        archive = output / f"{stem}.tar.xz"
        with tarfile.open(archive, "w:xz") as bundle:
            for name, source in sorted(files.items()):
                bundle.add(source, arcname=f"{stem}/{name}", recursive=False)
        archive = output / f"{stem}.zip"
        with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
            for name, source in sorted(files.items()):
                bundle.write(source, arcname=f"{stem}/{name}")
    for extension in ("tar.xz", "zip"):
        archive = output / f"{stem}.{extension}"
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        archive.with_name(archive.name + ".sha256").write_text(
            f"{digest}  {archive.name}\n", encoding="utf-8"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="Directory for release archives")
    package(parser.parse_args().output)
