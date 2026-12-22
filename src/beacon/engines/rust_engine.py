from beacon.engines.base import RawSocket

try:
    import _native_rust
except ImportError:
    from beacon import _native_rust  # type: ignore[no-redef]


class RustEngine:
    name = "rust"

    def __init__(self) -> None:
        self.backend = _native_rust.engine_info()

    def scan_sockets(self) -> list[RawSocket]:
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
            for pid, process, exe_path, local_port, remote_ip, remote_port, status in _native_rust.scan_raw()
        ]
