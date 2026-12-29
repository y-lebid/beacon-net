import ipaddress
import socket
import threading
import time

from beacon.engines import ScanEngine, get_engine


class NetworkMonitor:
    """Collects active outbound sockets, resolves PTR records, and classifies signals."""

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
        "Amazon AWS": (
            "amazonaws.com",
            "cloudfront.net",
            "aws.amazon.com",
            "amazon.com",
        ),
        "GitHub": (
            "github.com",
            "githubusercontent.com",
            "githubassets.com",
            "github.io",
        ),
        "Fastly": (
            "fastly.net",
            "fastlylb.net",
            "fastly.com",
        ),
        "Akamai": (
            "akamai.net",
            "akamaiedge.net",
            "akamaitechnologies.com",
            "edgekey.net",
            "edgesuite.net",
        ),
        "Apple": (
            "apple.com",
            "icloud.com",
            "mzstatic.com",
            "aaplimg.com",
            "apple-dns.net",
        ),
        "Meta": (
            "facebook.com",
            "fbcdn.net",
            "instagram.com",
            "cdninstagram.com",
            "whatsapp.net",
            "whatsapp.com",
            "meta.com",
        ),
        "Steam": (
            "steampowered.com",
            "steamcommunity.com",
            "steamcontent.com",
            "steamserver.net",
            "steamstatic.com",
            "valvesoftware.com",
        ),
        "Telegram": (
            "telegram.org",
            "t.me",
            "tdesktop.com",
            "telegra.ph",
        ),
        "DigitalOcean": (
            "digitalocean.com",
            "digitaloceanspaces.com",
        ),
        "Hetzner": (
            "hetzner.com",
            "hetzner.de",
            "your-server.de",
        ),
        "Oracle Cloud": (
            "oraclecloud.com",
            "oracle.com",
        ),
        "Twitch": (
            "twitch.tv",
            "ttvnw.net",
            "jtvnw.net",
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
        self.last_error: str | None = None
        self._dns_cache: dict[str, str] = {}
        self._dns_cache_expiry: dict[str, float] = {}
        self._pending_lookups: set[str] = set()
        self._dns_lock = threading.Lock()
        self._dns_semaphore = threading.Semaphore(max(1, max_dns_workers))
        self._shutdown_event = threading.Event()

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
        self._shutdown_event.set()

    def _resolve_worker(self, ip: str) -> None:
        try:
            with self._dns_semaphore:
                if self._shutdown_event.is_set():
                    return
                try:
                    hostname = socket.gethostbyaddr(ip)[0].rstrip(".")
                    resolved = hostname or ip
                    ttl = self.DNS_SUCCESS_TTL
                except OSError:
                    resolved = ip
                    ttl = self.DNS_FAILURE_TTL

                with self._dns_lock:
                    self._dns_cache[ip] = resolved
                    self._dns_cache_expiry[ip] = time.monotonic() + ttl
                    if len(self._dns_cache) > self.MAX_DNS_CACHE_ENTRIES:
                        oldest_ip = next(iter(self._dns_cache))
                        self._dns_cache.pop(oldest_ip, None)
                        self._dns_cache_expiry.pop(oldest_ip, None)
        finally:
            with self._dns_lock:
                self._pending_lookups.discard(ip)

    def get_hostname(self, ip: str) -> str:
        if not self.resolve_dns:
            return ip

        should_start = False
        with self._dns_lock:
            if ip in self._dns_cache:
                expiry = self._dns_cache_expiry.get(ip)
                if expiry is None or expiry > time.monotonic():
                    return self._dns_cache[ip]
            self._dns_cache.pop(ip, None)
            self._dns_cache_expiry.pop(ip, None)
            if (
                not self._shutdown_event.is_set()
                and ip not in self._pending_lookups
                and len(self._pending_lookups) < self.MAX_PENDING_DNS_LOOKUPS
            ):
                self._pending_lookups.add(ip)
                should_start = True

        if should_start:
            threading.Thread(
                target=self._resolve_worker,
                args=(ip,),
                name=f"beacon-dns-{ip}",
                daemon=True,
            ).start()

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
    def normalize_ip(ip: str) -> str:
        try:
            addr = ipaddress.ip_address(ip)
        except ValueError:
            return ip
        if isinstance(addr, ipaddress.IPv6Address) and addr.ipv4_mapped is not None:
            return str(addr.ipv4_mapped)
        return str(addr)

    @staticmethod
    def is_non_public_ip(ip: str) -> bool:
        try:
            addr = ipaddress.ip_address(ip)
            if isinstance(addr, ipaddress.IPv6Address) and addr.ipv4_mapped is not None:
                addr = addr.ipv4_mapped
            return not addr.is_global
        except ValueError:
            return True

    @staticmethod
    def trust_lookup_candidates(process_name: str) -> list[str]:
        """Returns normalized process name + cross-platform aliases (mirrors Desktop)."""
        lower = process_name.strip().lower()
        candidates: list[str] = []

        def push_unique(value: str) -> None:
            if value and value not in candidates:
                candidates.append(value)

        push_unique(lower)

        base_names = [lower]
        if " helper" in lower:
            helper_base = lower.split(" helper", 1)[0].strip()
            if helper_base:
                push_unique(f"{helper_base} helper")
                push_unique(helper_base)
                base_names.append(helper_base)

        aliases = {
            "google chrome": "chrome",
            "microsoft edge": "msedge.exe",
            "steam_osx": "steam",
            "steamwebhelper": "steam",
            "visual studio code": "code",
        }
        for name in base_names:
            target = aliases.get(name)
            if target:
                push_unique(target)

        return candidates

    def is_trusted(self, process_name: str) -> bool:
        return any(
            candidate in self.trusted_processes
            for candidate in self.trust_lookup_candidates(process_name)
        )

    def get_signal_level(self, process_name: str, port: int, status: str) -> str:
        if status != "ESTABLISHED":
            return "STANDBY"
        if not self.is_trusted(process_name):
            return "UNKNOWN"
        if port not in (80, 443, 53):
            return "PORT-DRIFT"
        return "LOCKED"

    def get_signal_reason(self, process_name: str, port: int, status: str) -> str:
        if status != "ESTABLISHED":
            return "Connection is not established"
        if not self.is_trusted(process_name):
            return "Process is not in the local trust ledger"
        if port not in (80, 443, 53):
            return "Trusted process uses a non-standard remote port"
        return "Trusted process uses a standard remote port"

    def reclassify(
        self, connections: list[dict], whitelist: set[str] | None = None
    ) -> None:
        """Re-evaluates signal & reason for existing rows after a trust policy change."""
        if whitelist is not None:
            self.set_trusted_processes(whitelist)
        for item in connections:
            proc = str(item.get("process", ""))
            port = int(item.get("remote_port", 0))
            status = str(item.get("status", "UNKNOWN"))
            item["signal"] = self.get_signal_level(proc, port, status)
            item["signal_reason"] = self.get_signal_reason(proc, port, status)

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
        self.last_error = getattr(self.engine, "last_error", None)

        for sock in raw_sockets:
            remote_ip = self.normalize_ip(sock.remote_ip)
            if sock.status == "TIME_WAIT" or self.is_non_public_ip(remote_ip):
                continue

            hostname = self.get_hostname(remote_ip)
            provider = self.get_provider(hostname)

            key = (
                sock.pid,
                sock.process,
                remote_ip,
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
                    "remote_ip": remote_ip,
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
                    "signal_reason": self.get_signal_reason(
                        sock.process, sock.remote_port, sock.status
                    ),
                    "count": 1,
                }

        results = list(grouped.values())
        for result in results:
            result["local_ports"].sort()
        ordered = sorted(
            results,
            key=lambda x: (x["process"].lower(), x["remote_ip"], x["remote_port"]),
        )
        if limit is not None and limit > 0:
            return ordered[:limit]
        return ordered
