#!/usr/bin/env python3
"""Create a source archive and its makepkg recipe without uploading anything."""

import argparse
import hashlib
import re
import shlex
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from gzip import GzipFile
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent.parent
SOURCE_FILES = (
    "Cargo.toml", "Cargo.lock", "Makefile", "build.rs", "README.md", "ARCHITECTURE.md",
    "CONTRIBUTING.md", "SECURITY.md", "AGENTS.md", "ROADMAP.md",
    "assets", "docs", "packaging", "qml", "src", "tests",
)


def https_url(value):
    parsed = urlsplit(value)
    if parsed.scheme != "https" or not parsed.hostname or parsed.username or parsed.password:
        raise argparse.ArgumentTypeError("Use an HTTPS URL without credentials.")
    return value


def metadata(item):
    item.uid = item.gid = item.mtime = 0
    item.uname = item.gname = ""
    return item


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "dist")
    parser.add_argument("--project-url", type=https_url)
    parser.add_argument("--source-url", type=https_url,
                        help="Published URL for the exact generated source archive")
    parser.add_argument("--license", help="Owner-selected SPDX identifier")
    args = parser.parse_args()
    if args.source_url and not (args.project_url and args.license and (ROOT / "LICENSE").is_file()):
        parser.error("A public recipe requires a project URL, a license identifier and LICENSE.")
    if args.license and not re.fullmatch(r"[A-Za-z0-9.-]+", args.license):
        parser.error("Provide a single SPDX identifier.")

    with (ROOT / "Cargo.toml").open("rb") as handle:
        package = tomllib.load(handle)["package"]
    version = package["version"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        parser.error("The release recipe expects a numeric X.Y.Z version.")
    stem = f"{package['name']}-{version}"
    archive_name = f"{stem}.tar.gz"
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.output) as temporary:
        work = Path(temporary)
        archive = work / archive_name
        with archive.open("wb") as raw, GzipFile(fileobj=raw, mode="wb", mtime=0, filename="") as stream:
            with tarfile.open(fileobj=stream, mode="w") as bundle:
                for name in SOURCE_FILES + (("LICENSE",) if (ROOT / "LICENSE").is_file() else ()):
                    bundle.add(ROOT / name, arcname=f"{stem}/{name}", filter=metadata)
        with archive.open("rb") as raw:
            digest = hashlib.file_digest(raw, "sha256").hexdigest()
        source = f"{archive_name}::{args.source_url}" if args.source_url else archive_name
        project_url = f"url={shlex.quote(args.project_url)}" if args.project_url else ""
        recipe = (ROOT / "packaging/arch/PKGBUILD.in").read_text()
        fields = {
            "VERSION": version,
            "PROJECT_URL": project_url,
            "LICENSE": shlex.quote(args.license or "LicenseRef-NotSpecified"),
            "SOURCE": shlex.quote(source),
            "SHA256": digest,
        }
        recipe = re.sub(r"@([A-Z0-9_]+)@", lambda token: fields[token[1]], recipe)
        if shutil.which("makepkg") is None:
            parser.error("makepkg is required to generate .SRCINFO.")
        (work / "PKGBUILD").write_text(recipe)
        with (work / ".SRCINFO").open("wb") as info:
            subprocess.run(["makepkg", "--printsrcinfo"], cwd=work, stdout=info, check=True)
        destination = args.output / "arch"
        destination.mkdir(exist_ok=True)
        for name in ("PKGBUILD", ".SRCINFO"):
            (work / name).replace(destination / name)
        archive.replace(args.output / archive_name)
        if not args.source_url:
            shutil.copyfile(args.output / archive_name, destination / archive_name)
        print(args.output / archive_name)
        print(destination)


if __name__ == "__main__":
    main()
