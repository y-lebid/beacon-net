from concurrent.futures import ThreadPoolExecutor
import ipaddress
import json
import subprocess
import sys
import time
import psutil


class NetworkMonitor:
    """Collects active outbound sockets, resolves PTR records, and scores risk."""

    DNS_LOOKUP_TIMEOUT = 3.0
    DNS_SUCCESS_TTL = 3600.0
    DNS_FAILURE_TTL = 300.0
    MAX_PENDING_DNS_LOOKUPS = 256
    MAX_DNS_CACHE_ENTRIES = 4096
    PROVIDER_DOMAINS = {
        "Google": (
            "1e100.net", "google.com", "googleusercontent.com", "googleapis.com",
            "googlevideo.com", "gvt1.com",
        ),
        "Cloudflare": (
            "cloudflare.com", "cloudflare-dns.com", "cloudflare.net", "one.one.one.one",
        ),
        "Discord": (
            "discord.com", "discord.gg", "discord.media", "discordapp.com",
            "discordapp.net", "discordapp.io", "discordcdn.com",
        ),
        "Microsoft": (
            "microsoft.com", "microsoftonline.com", "microsoftonline-p.com", "windows.net",
            "azure.com", "azure.net", "azureedge.net", "office.com", "office365.com",
            "outlook.com", "live.com", "msedge.net", "msftconnecttest.com", "msftncsi.com",
        ),
    }

    def __init__(self, trusted_processes: set[str], max_dns_workers: int = 4):
        self.set_trusted_processes(trusted_processes)
        self._dns_cache: dict[str, str] = {}
        self._dns_cache_expiry: dict[str, float] = {}
        self._pending_lookups: set[str] = set()
        self._executor = ThreadPoolExecutor(max_workers=max_dns_workers)

    def set_trusted_processes(self, trusted_processes: set[str]) -> None:
        """Replace the trusted process names used by subsequent scans."""
        self.trusted_processes = {
            name.strip().lower() for name in trusted_processes if name.strip()
        }

    def shutdown(self) -> None:
        self._executor.shutdown(wait=False, cancel_futures=True)

    def _resolve_worker(self, ip: str) -> None:
        try:
            # Run libc's potentially unbounded resolver in a child process. This
            # keeps executor threads bounded and lets shutdown finish promptly.
            result = subprocess.run(
                [
                    sys.executable,
                    "-c",
                    "import json, socket, sys; print(json.dumps(socket.gethostbyaddr(sys.argv[1])[0]))",
                    ip,
                ],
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

    def get_hostname(self, ip: str) -> str:
        if ip in self._dns_cache:
            expiry = self._dns_cache_expiry.get(ip)
            if expiry is None or expiry > time.monotonic():
                return self._dns_cache[ip]
        self._dns_cache.pop(ip, None)
        self._dns_cache_expiry.pop(ip, None)
        if ip not in self._pending_lookups and len(self._pending_lookups) < self.MAX_PENDING_DNS_LOOKUPS:
            self._pending_lookups.add(ip)
            self._executor.submit(self._resolve_worker, ip)
        return ip

    @classmethod
    def get_provider(cls, hostname: str) -> str | None:
        """Infer a known provider from a resolved reverse-DNS name."""
        hostname = hostname.rstrip(".").lower()
        for provider, domains in cls.PROVIDER_DOMAINS.items():
            if any(hostname == domain or hostname.endswith(f".{domain}") for domain in domains):
                return provider
        return None

    @staticmethod
    def is_non_public_ip(ip: str) -> bool:
        try:
            addr = ipaddress.ip_address(ip)
            return (
                addr.is_private
                or addr.is_loopback
                or addr.is_link_local
                or addr.is_unspecified
                or addr.is_multicast
                or addr.is_reserved
            )
        except ValueError:
            return True

    def get_roast_level(self, process_name: str, port: int, status: str) -> str:
        if status != "ESTABLISHED":
            return "RAW"
        if process_name.lower() not in self.trusted_processes:
            return "BURNT"
        if port not in (80, 443, 53):
            return "CRISPY"
        return "SIZZLING"

    def scan(self) -> list[dict]:
        """Scans active external connections and groups duplicate sockets per target."""
        grouped: dict[tuple, dict] = {}
        process_cache: dict[int, tuple[str, str]] = {}

        try:
            connections = psutil.net_connections(kind="inet")
        except (psutil.AccessDenied, PermissionError):
            connections = []

        for conn in connections:
            # Skip closed lingering sockets (usually owned by PID 0) and listening ports
            if not conn.raddr or conn.status == "TIME_WAIT":
                continue
            status = conn.status or "UNKNOWN"

            if self.is_non_public_ip(conn.raddr.ip):
                continue

            pid = conn.pid or 0
            proc_name = "System / Unknown"
            exe_path = ""

            if pid and pid not in process_cache:
                try:
                    process = psutil.Process(pid)
                    proc_name = process.name()
                    try:
                        candidate_path = process.exe()
                        exe_path = candidate_path if isinstance(candidate_path, str) else ""
                    except psutil.Error:
                        pass
                except psutil.Error:
                    proc_name = f"Restricted (PID {pid})"
                process_cache[pid] = (proc_name, exe_path)
            elif pid:
                proc_name, exe_path = process_cache[pid]

            remote_ip = conn.raddr.ip
            remote_port = conn.raddr.port
            local_port = conn.laddr.port if conn.laddr else None
            hostname = self.get_hostname(remote_ip)
            provider = self.get_provider(hostname)

            # Prevent table flooding from multi-socket apps like browsers
            key = (pid, proc_name, remote_ip, remote_port, status)
            if key in grouped:
                grouped[key]["count"] += 1
                if local_port is not None and local_port not in grouped[key]["local_ports"]:
                    grouped[key]["local_ports"].append(local_port)
            else:
                grouped[key] = {
                    "pid": pid,
                    "process": proc_name,
                    "exe_path": exe_path,
                    "remote_ip": remote_ip,
                    "hostname": hostname,
                    "provider": provider,
                    "remote_port": remote_port,
                    "local_ports": [local_port] if local_port is not None else [],
                    "status": status,
                    "roast": self.get_roast_level(proc_name, remote_port, status),
                    "count": 1,
                }

        results = list(grouped.values())
        for result in results:
            result["local_ports"].sort()
        return sorted(results, key=lambda x: (x["process"].lower(), x["hostname"]))
