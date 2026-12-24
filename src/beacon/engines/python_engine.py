from pathlib import Path

import psutil

from beacon.engines.base import RawSocket


class PythonEngine:
    name = "python"

    def __init__(self) -> None:
        self.last_error: str | None = None

    def scan_sockets(self) -> list[RawSocket]:
        self.last_error = None
        try:
            connections = psutil.net_connections(kind="inet")
        except (psutil.AccessDenied, PermissionError):
            self.last_error = (
                "Permission denied reading system sockets. "
                "Run with elevated privileges or switch to Rust engine (E)."
            )
            return []

        results: list[RawSocket] = []
        process_cache: dict[int, tuple[str, str]] = {}

        for conn in connections:
            if not conn.raddr or conn.status == "TIME_WAIT":
                continue

            pid = conn.pid or 0
            if pid == 0:
                proc_name, exe_path = "System / Unknown", ""
            elif pid in process_cache:
                proc_name, exe_path = process_cache[pid]
            else:
                try:
                    proc = psutil.Process(pid)
                    proc_name = proc.name()
                    try:
                        candidate = proc.exe()
                        exe_path = candidate if isinstance(candidate, str) else ""
                    except psutil.Error:
                        exe_path = ""
                    if exe_path:
                        proc_name = Path(exe_path).name or proc_name
                except psutil.Error:
                    proc_name, exe_path = f"Restricted (PID {pid})", ""
                process_cache[pid] = (proc_name, exe_path)

            results.append(
                RawSocket(
                    pid=pid,
                    process=proc_name,
                    exe_path=exe_path,
                    local_port=conn.laddr.port if conn.laddr else None,
                    remote_ip=conn.raddr.ip,
                    remote_port=conn.raddr.port,
                    status=conn.status or "UNKNOWN",
                )
            )

        return results
