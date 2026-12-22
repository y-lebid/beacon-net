import ipaddress
import json
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

from beacon.engines import ScanEngine, get_engine


class NetworkMonitor:
    """Collects active outbound sockets, resolves PTR records, and classifies signals."""

    DNS_LOOKUP_TIMEOUT = 3.0
    DNS_SUCCESS_TTL = 3600.0
    DNS_FAILURE_TTL = 300.0
    MAX_PENDING_DNS_LOOKUPS = 256
    MAX_DNS_CACHE_ENTRIES = 4096
    PROVIDER_DOMAINS = {
        "Google": (
            "1e100.net",
            "google.com",
            "googleusercontent.com",
            "googleapis.com",
            "googlevideo.com",
            "gvt1.com",
        ),
        "Cloudflare": (
            "cloudflare.com",
            "cloudflare-dns.com",
            "cloudflare.net",
            "one.one.one.one",
        ),
        "Discord": (
            "discord.com",
            "discord.gg",
            "discord.media",
            "discordapp.com",
            "discordapp.net",
            "discordapp.io",
            "discordcdn.com",
        ),
        "Microsoft": (
            "microsoft.com",
            "microsoftonline.com",
            "microsoftonline-p.com",
            "windows.net",
            "azure.com",
            "azure.net",
            "azureedge.net",
            "office.com",
            "office365.com",
            "outlook.com",
            "live.com",
            "msedge.net",
            "msftconnecttest.com",
            "msftncsi.com",
        ),
    }

    def __init__(
        self,
        trusted_processes: set[str] | None = None,
        max_dns_workers: int = 4,
        resolve_dns: bool = True,
        engine: str | ScanEngine = "auto",
    ):
        self.set_trusted_processes(trusted_processes or set())
        self.resolve_dns = resolve_dns
        self.engine: ScanEngine = (
            get_engine(engine) if isinstance(engine, str) else engine
        )
        self.last_scan_ms: float = 0.0
        self._dns_cache: dict[str, str] = {}
        self._dns_cache_expiry: dict[str, float] = {}
        self._pending_lookups: set[str] = set()
        self._executor = ThreadPoolExecutor(max_workers=max_dns_workers)

    @property
    def engine_name(self) -> str:
        return self.engine.name

    def set_engine(self, engine: str | ScanEngine) -> None:
        """Switch the scanner used by subsequent scans."""
        replacement = get_engine(engine) if isinstance(engine, str) else engine
        self.engine = replacement

    def set_trusted_processes(self, trusted_processes: set[str]) -> None:
        """Replace the trusted process names used by subsequent scans."""
        self.trusted_processes = {
            name.strip().lower() for name in trusted_processes if name.strip()
        }

    def shutdown(self) -> None:
        self._executor.shutdown(wait=False, cancel_futures=True)

    def _resolve_worker(self, ip: str) -> None:
        try:
            result = subprocess.run(
                self._dns_helper_command(ip),
                check=True,
                capture_output=True,
                text=True,
                timeout=self.DNS_LOOKUP_TIMEOUT,
            )
            hostname = json.loads(result.stdout).rstrip(".")
            self._dns_cache[ip] = hostname or ip
            self._dns_cache_expiry[ip] = time.monotonic() + self.DNS_SUCCESS_TTL
        except (OSError, subprocess.SubprocessError, json.JSONDecodeError):
            self._dns_cache[ip] = ip
            self._dns_cache_expiry[ip] = time.monotonic() + self.DNS_FAILURE_TTL
        finally:
            self._pending_lookups.discard(ip)
        if len(self._dns_cache) > self.MAX_DNS_CACHE_ENTRIES:
            oldest_ip = next(iter(self._dns_cache))
            self._dns_cache.pop(oldest_ip, None)
            self._dns_cache_expiry.pop(oldest_ip, None)

    @staticmethod
    def _dns_helper_command(ip: str) -> list[str]:
        if getattr(sys, "frozen", False):
            return [sys.executable, "--beacon-internal-resolve-ip", ip]
        return [
            sys.executable,
            "-c",
            "import json, socket, sys; print(json.dumps(socket.gethostbyaddr(sys.argv[1])[0]))",
            ip,
        ]

    def get_hostname(self, ip: str) -> str:
        if not self.resolve_dns:
            return ip
        if ip in self._dns_cache:
            expiry = self._dns_cache_expiry.get(ip)
            if expiry is None or expiry > time.monotonic():
                return self._dns_cache[ip]
        self._dns_cache.pop(ip, None)
        self._dns_cache_expiry.pop(ip, None)
        if (
            ip not in self._pending_lookups
            and len(self._pending_lookups) < self.MAX_PENDING_DNS_LOOKUPS
        ):
            self._pending_lookups.add(ip)
            self._executor.submit(self._resolve_worker, ip)
        return ip

    @classmethod
    def get_provider(cls, hostname: str) -> str | None:
        """Infer a known provider from a resolved reverse-DNS name."""
        hostname = hostname.rstrip(".").lower()
        for provider, domains in cls.PROVIDER_DOMAINS.items():
            if any(
                hostname == domain or hostname.endswith(f".{domain}")
                for domain in domains
            ):
                return provider
        return None

    @staticmethod
    def is_non_public_ip(ip: str) -> bool:
        try:
            return not ipaddress.ip_address(ip).is_global
        except ValueError:
            return True

    def get_signal_level(self, process_name: str, port: int, status: str) -> str:
        if status != "ESTABLISHED":
            return "STANDBY"
        if process_name.lower() not in self.trusted_processes:
            return "UNKNOWN"
        if port not in (80, 443, 53):
            return "PORT-DRIFT"
        return "LOCKED"

    def scan(
        self,
        whitelist: set[str] | None = None,
        limit: int | None = None,
    ) -> list[dict]:
        """Scans active external connections and groups duplicate sockets per target."""
        if whitelist is not None:
            self.set_trusted_processes(whitelist)
        grouped: dict[tuple, dict] = {}

        t0 = time.perf_counter()
        raw_sockets = self.engine.scan_sockets()
        self.last_scan_ms = (time.perf_counter() - t0) * 1000.0

        for sock in raw_sockets:
            if sock.status == "TIME_WAIT" or self.is_non_public_ip(sock.remote_ip):
                continue

            hostname = self.get_hostname(sock.remote_ip)
            provider = self.get_provider(hostname)

            key = (
                sock.pid,
                sock.process,
                sock.remote_ip,
                sock.remote_port,
                sock.status,
            )
            if key in grouped:
                grouped[key]["count"] += 1
                if (
                    sock.local_port is not None
                    and sock.local_port not in grouped[key]["local_ports"]
                ):
                    grouped[key]["local_ports"].append(sock.local_port)
            else:
                grouped[key] = {
                    "pid": sock.pid,
                    "process": sock.process,
                    "exe_path": sock.exe_path,
                    "remote_ip": sock.remote_ip,
                    "hostname": hostname,
                    "provider": provider,
                    "remote_port": sock.remote_port,
                    "local_ports": [sock.local_port]
                    if sock.local_port is not None
                    else [],
                    "status": sock.status,
                    "signal": self.get_signal_level(
                        sock.process, sock.remote_port, sock.status
                    ),
                    "count": 1,
                }

        results = list(grouped.values())
        for result in results:
            result["local_ports"].sort()
        ordered = sorted(results, key=lambda x: (x["process"].lower(), x["hostname"]))
        if limit is not None and limit > 0:
            return ordered[:limit]
        return ordered
