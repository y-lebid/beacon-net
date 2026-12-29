from __future__ import annotations

import ipaddress
import time
from pathlib import Path

import psutil

from beacon.engines.base import RawSocket


def _normalize_ip(ip: str) -> str:
    try:
        addr = ipaddress.ip_address(ip)
    except ValueError:
        return ip
    if isinstance(addr, ipaddress.IPv6Address) and addr.ipv4_mapped is not None:
        return str(addr.ipv4_mapped)
    return str(addr)


class PythonEngine:
    name = "python"
    _PROC_CACHE_TTL = 5.0

    def __init__(self) -> None:
        self.last_error: str | None = None
        self._proc_cache: dict[int, tuple[float, str, str]] = {}

    def _resolve_process(self, pid: int, now: float) -> tuple[str, str]:
        if pid == 0:
            return "System / Unknown", ""

        cached = self._proc_cache.get(pid)
        if cached is not None and cached[0] > now:
            return cached[1], cached[2]

        try:
            proc = psutil.Process(pid)
            proc_name = proc.name()
            try:
                candidate = proc.exe()
                exe_path = candidate if isinstance(candidate, str) else ""
                if exe_path.endswith(" (deleted)"):
                    exe_path = exe_path[: -len(" (deleted)")]
            except psutil.Error:
                exe_path = ""
            if exe_path:
                proc_name = Path(exe_path).name or proc_name
        except psutil.Error:
            proc_name, exe_path = f"Restricted (PID {pid})", ""

        self._proc_cache[pid] = (now + self._PROC_CACHE_TTL, proc_name, exe_path)
        return proc_name, exe_path

    def scan_sockets(self) -> list[RawSocket]:
        self.last_error = None
        try:
            connections = psutil.net_connections(kind="tcp")
        except (psutil.AccessDenied, PermissionError):
            self.last_error = (
                "Permission denied reading system sockets. "
                "Run with elevated privileges or switch to Rust engine (E)."
            )
            return []
        except OSError as exc:
            self.last_error = f"Socket scan failed: {exc}"
            return []

        now = time.monotonic()
        active_pids: set[int] = set()
        results: list[RawSocket] = []

        for conn in connections:
            if not conn.raddr or conn.status in ("TIME_WAIT", "NONE"):
                continue

            pid = conn.pid or 0
            if pid:
                active_pids.add(pid)
            proc_name, exe_path = self._resolve_process(pid, now)

            results.append(
                RawSocket(
                    pid=pid,
                    process=proc_name,
                    exe_path=exe_path,
                    local_port=conn.laddr.port if conn.laddr else None,
                    remote_ip=_normalize_ip(conn.raddr.ip),
                    remote_port=conn.raddr.port,
                    status=conn.status or "UNKNOWN",
                )
            )

        if len(self._proc_cache) > 512:
            self._proc_cache = {
                pid: entry
                for pid, entry in self._proc_cache.items()
                if pid in active_pids or entry[0] > now
            }

        return results
