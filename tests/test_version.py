import re
from pathlib import Path

from beacon import __version__


def test_package_version_is_in_sync_with_project_metadata():
    project_file = Path(__file__).parents[1] / "pyproject.toml"
    project_version = re.search(
        r'^version\s*=\s*"([^"]+)"$',
        project_file.read_text(encoding="utf-8"),
        flags=re.MULTILINE,
    )

    assert project_version is not None
    assert __version__ == project_version.group(1)
