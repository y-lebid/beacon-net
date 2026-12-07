"""Build a PyPI distribution containing only Beacon's terminal package."""

from __future__ import annotations

import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from zipfile import ZipFile

if sys.version_info >= (3, 11):
    import tomllib
else:
    import tomli as tomllib


ROOT = Path(__file__).resolve().parents[1]


def toml_string(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def requirement_name(requirement: str) -> str:
    return re.split(r"[<>=!~;\[]", requirement, maxsplit=1)[0].strip().lower().replace("_", "-")


def build_pyproject(metadata: dict) -> str:
    project = metadata["project"]
    dependencies = ",\n    ".join(toml_string(item) for item in project["dependencies"])
    urls = "\n".join(
        f"{toml_string(name)} = {toml_string(value)}"
        for name, value in project["urls"].items()
    )
    scripts = "\n".join(
        f"{toml_string(name)} = {toml_string(value)}"
        for name, value in project["scripts"].items()
    )
    return f'''[build-system]
requires = ["setuptools>=77.0"]
build-backend = "setuptools.build_meta"

[project]
name = {toml_string(project["name"])}
version = {toml_string(project["version"])}
description = "Terminal-only outbound process network monitor"
readme = "README.md"
requires-python = {toml_string(project["requires-python"])}
license = {toml_string(project["license"])}
license-files = ["LICENSE"]
classifiers = {json.dumps(project["classifiers"], ensure_ascii=False)}
dependencies = [
    {dependencies}
]

[project.urls]
{urls}

[project.scripts]
{scripts}

[tool.setuptools.packages.find]
where = ["src"]
include = ["beacon"]
'''


def verify_artifacts(output_dir: Path, project: dict) -> None:
    version = project["version"]
    wheel_path = output_dir / f"beacon_net-{version}-py3-none-any.whl"
    sdist_path = output_dir / f"beacon_net-{version}.tar.gz"
    if not wheel_path.is_file() or not sdist_path.is_file():
        raise SystemExit("Build did not produce both the expected wheel and source archive.")

    with ZipFile(wheel_path) as wheel:
        members = wheel.namelist()
        metadata_path = next(
            (name for name in members if name.endswith(".dist-info/METADATA")), None
        )
        entries_path = next(
            (name for name in members if name.endswith(".dist-info/entry_points.txt")), None
        )
        if metadata_path is None or entries_path is None:
            raise SystemExit("Wheel is missing package metadata or its CLI entry point.")
        if any(name.startswith("beacon/web/") for name in members):
            raise SystemExit("Web modules were included in the terminal-only wheel.")

        from email.parser import Parser

        metadata = Parser().parsestr(wheel.read(metadata_path).decode("utf-8"))
        if metadata.get_all("Provides-Extra"):
            raise SystemExit("Optional extras were included in the terminal-only wheel.")
        required = {requirement_name(item) for item in metadata.get_all("Requires-Dist", [])}
        expected = {requirement_name(item) for item in project["dependencies"]}
        if required != expected:
            raise SystemExit(f"Unexpected wheel dependencies: {sorted(required)}")
        if "beacon = beacon.cli:main" not in wheel.read(entries_path).decode("utf-8"):
            raise SystemExit("Wheel does not define the beacon terminal command.")

    with tarfile.open(sdist_path, "r:gz") as archive:
        if any("/src/beacon/web/" in f"/{name}" for name in archive.getnames()):
            raise SystemExit("Web modules were included in the terminal-only source archive.")

    print("Verified: CLI entry point present; web modules and extras absent.")


def main() -> None:
    metadata = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))
    project = metadata["project"]
    output_dir = ROOT / "dist" / "pypi-cli"
    output_dir.mkdir(parents=True, exist_ok=True)

    build_root = ROOT / "build"
    build_root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="beacon-cli-pypi-", dir=build_root) as temp:
        source = Path(temp)
        package_dir = source / "src" / "beacon"
        package_dir.mkdir(parents=True)
        for module in (ROOT / "src" / "beacon").glob("*.py"):
            shutil.copy2(module, package_dir / module.name)

        shutil.copy2(ROOT / "README.pypi.md", source / "README.md")
        shutil.copy2(ROOT / "LICENSE", source / "LICENSE")
        (source / "pyproject.toml").write_text(
            build_pyproject(metadata), encoding="utf-8"
        )

        subprocess.run(
            [sys.executable, "-m", "build", "--outdir", str(output_dir), str(source)],
            cwd=ROOT,
            check=True,
        )

    verify_artifacts(output_dir, project)
    print(f"Terminal-only PyPI artifacts are in {output_dir.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
