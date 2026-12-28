from __future__ import annotations

from beacon.engines.base import RawSocket

try:
    import _native_rust
except ImportError:
    from beacon import _native_rust  # type: ignore[no-redef]


class RustEngine:
    name = "rust"

    def __init__(self) -> None:
        self.backend = _native_rust.engine_info()
        self.last_error: str | None = None

    def scan_sockets(self) -> list[RawSocket]:
        self.last_error = None
        try:
            raw = _native_rust.scan_raw()
        except (OSError, RuntimeError) as exc:
            self.last_error = f"Rust scanner failed: {exc}"
            return []

        return [
            RawSocket(
                pid=pid,
                process=process,
                exe_path=exe_path,
                local_port=local_port or None,
                remote_ip=remote_ip,
                remote_port=remote_port,
                status=status,
            )
            for pid, process, exe_path, local_port, remote_ip, remote_port, status in raw
        ]
