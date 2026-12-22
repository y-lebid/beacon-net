from typing import NamedTuple, Protocol


class RawSocket(NamedTuple):
    pid: int
    process: str
    exe_path: str
    local_port: int | None
    remote_ip: str
    remote_port: int
    status: str


class ScanEngine(Protocol):
    name: str

    def scan_sockets(self) -> list[RawSocket]: ...
