import json
from pathlib import Path

from beacon.security import (
    atomic_write_secure,
    ensure_secure_dir,
    secure_file,
    validate_no_symlink,
)

CONFIG_DIR = Path.home() / ".beacon"
WHITELIST_PATH = CONFIG_DIR / "whitelist.json"

DEFAULT_TRUSTED_PROCESSES = [
    "chrome",
    "chrome.exe",
    "msedge.exe",
    "firefox",
    "firefox.exe",
    "code",
    "code.exe",
    "discord",
    "discord.exe",
    "telegram",
    "telegram.exe",
    "steam",
    "steam.exe",
    "svchost.exe",
    "systemd-resolved",
    "chronyd",
    "networkmanager",
]

_WHITELIST_CACHE: dict[Path, tuple[int, int, set[str]]] = {}


def _save_whitelist(processes: list[str], path: Path = WHITELIST_PATH) -> None:
    payload = json.dumps(sorted(set(processes)), indent=2) + "\n"
    atomic_write_secure(path, payload)
    _WHITELIST_CACHE.pop(path, None)


def load_whitelist(path: Path = WHITELIST_PATH) -> set[str]:
    """Loads trusted process names from JSON, cached by (mtime_ns, size)."""
    if not path.exists():
        ensure_secure_dir(path.parent)
        _save_whitelist(DEFAULT_TRUSTED_PROCESSES, path)
        return {p.lower() for p in DEFAULT_TRUSTED_PROCESSES}

    validate_no_symlink(path)
    try:
        st = path.stat()
        cached = _WHITELIST_CACHE.get(path)
        if cached is not None and cached[0] == st.st_mtime_ns and cached[1] == st.st_size:
            return set(cached[2])
    except OSError:
        return {p.lower() for p in DEFAULT_TRUSTED_PROCESSES}

    secure_file(path)

    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(data, list):
            raise ValueError("Whitelist JSON root must be a list")
        result = {str(item).strip().lower() for item in data if str(item).strip()}
        st = path.stat()
        _WHITELIST_CACHE[path] = (st.st_mtime_ns, st.st_size, result)
        return set(result)
    except (json.JSONDecodeError, OSError, ValueError):
        return {p.lower() for p in DEFAULT_TRUSTED_PROCESSES}


def add_trusted_process(process_name: str, path: Path = WHITELIST_PATH) -> list[str]:
    """Adds a normalized process name to the persistent whitelist."""
    current = load_whitelist(path)
    normalized = process_name.strip().lower()
    if normalized:
        current.add(normalized)
    sorted_list = sorted(current)
    _save_whitelist(sorted_list, path)
    return sorted_list


def remove_trusted_process(process_name: str, path: Path = WHITELIST_PATH) -> list[str]:
    """Removes a normalized process name from the persistent whitelist."""
    current = load_whitelist(path)
    current.discard(process_name.strip().lower())
    sorted_list = sorted(current)
    _save_whitelist(sorted_list, path)
    return sorted_list
