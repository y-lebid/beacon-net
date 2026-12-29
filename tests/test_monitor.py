from unittest.mock import patch

from beacon.engines.base import RawSocket
from beacon.engines.python_engine import PythonEngine
from beacon.monitor import NetworkMonitor


def test_public_ip_classification():
    for ip in ("127.0.0.1", "192.168.1.1", "10.0.0.5", "::1", "fe80::1", "100.64.0.1", "invalid-ip"):
        assert NetworkMonitor.is_non_public_ip(ip)
    assert not NetworkMonitor.is_non_public_ip("140.82.112.26")


def test_provider_domain_detection():
    assert NetworkMonitor.get_provider("lb-140-82-112-26-fra.github.com") == "GitHub"
    assert NetworkMonitor.get_provider("ec2-54-1-2-3.amazonaws.com") == "Amazon AWS"
    assert NetworkMonitor.get_provider("cache.steamcontent.com") == "Steam"
    assert NetworkMonitor.get_provider("api.telegram.org") == "Telegram"
    assert NetworkMonitor.get_provider("unknown.example.invalid") is None


def test_signal_classification():
    monitor = NetworkMonitor(trusted_processes={"Chrome.EXE"})
    try:
        assert monitor.get_signal_level("unknown.exe", 443, "ESTABLISHED") == "UNKNOWN"
        assert monitor.get_signal_level("chrome.exe", 8080, "ESTABLISHED") == "PORT-DRIFT"
        assert monitor.get_signal_level("chrome.exe", 443, "ESTABLISHED") == "LOCKED"
        assert monitor.get_signal_level("chrome.exe", 443, "CLOSE_WAIT") == "STANDBY"
    finally:
        monitor.shutdown()


def test_in_process_dns_resolves_hostname_and_clears_pending():
    monitor = NetworkMonitor(resolve_dns=True)
    ip = "1.1.1.1"
    monitor._pending_lookups.add(ip)
    try:
        with patch("beacon.monitor.socket.gethostbyaddr", return_value=("one.one.one.one.", [], [ip])):
            monitor._resolve_worker(ip)
        assert monitor._dns_cache[ip] == "one.one.one.one"
        assert ip not in monitor._pending_lookups
    finally:
        monitor.shutdown()


def test_dns_error_falls_back_to_ip_and_clears_pending():
    monitor = NetworkMonitor(resolve_dns=False)
    ip = "140.82.112.26"
    monitor._pending_lookups.add(ip)
    try:
        with patch("beacon.monitor.socket.gethostbyaddr", side_effect=OSError("lookup failed")):
            monitor._resolve_worker(ip)
        assert monitor._dns_cache[ip] == ip
        assert ip not in monitor._pending_lookups
    finally:
        monitor.shutdown()


def test_python_engine_surfaces_permission_error_via_monitor():
    engine = PythonEngine()
    monitor = NetworkMonitor(engine=engine, resolve_dns=False)
    try:
        with patch("beacon.engines.python_engine.psutil.net_connections", side_effect=PermissionError("denied")):
            results = monitor.scan()
        assert results == []
        assert engine.last_error is not None
        assert monitor.last_error == engine.last_error
    finally:
        monitor.shutdown()


def test_scan_filters_and_groups_sockets():
    class FakeEngine:
        name = "python"

        def scan_sockets(self):
            return [
                RawSocket(1234, "chrome.exe", "C:\\Program Files\\chrome.exe", 50001, "140.82.112.26", 443, "ESTABLISHED"),
                RawSocket(1234, "chrome.exe", "C:\\Program Files\\chrome.exe", 50002, "140.82.112.26", 443, "ESTABLISHED"),
                RawSocket(1234, "chrome.exe", "C:\\Program Files\\chrome.exe", 50003, "140.82.112.26", 443, "TIME_WAIT"),
                RawSocket(1234, "chrome.exe", "C:\\Program Files\\chrome.exe", 50004, "192.168.0.1", 53, "ESTABLISHED"),
            ]

    monitor = NetworkMonitor(trusted_processes={"chrome.exe"}, engine=FakeEngine())
    monitor._dns_cache["140.82.112.26"] = "github.com"
    try:
        results = monitor.scan()
    finally:
        monitor.shutdown()
    assert len(results) == 1
    assert results[0]["process"] == "chrome.exe"
    assert results[0]["hostname"] == "github.com"
    assert results[0]["provider"] == "GitHub"
    assert results[0]["count"] == 2
    assert results[0]["signal"] == "LOCKED"
    assert results[0]["signal_reason"] == "Trusted process uses a standard remote port"


def test_ipv4_mapped_ipv6_normalization_and_reclassify():
    assert NetworkMonitor.normalize_ip("::ffff:140.82.112.26") == "140.82.112.26"
    assert NetworkMonitor.is_non_public_ip("::ffff:127.0.0.1")
    assert not NetworkMonitor.is_non_public_ip("::ffff:140.82.112.26")

    rows = [
        {
            "pid": 42,
            "process": "firefox",
            "remote_ip": "140.82.112.26",
            "remote_port": 443,
            "status": "ESTABLISHED",
            "signal": "UNKNOWN",
            "signal_reason": "Process is not in the local trust ledger",
        }
    ]
    monitor = NetworkMonitor(trusted_processes=set(), resolve_dns=False)
    try:
        monitor.reclassify(rows, {"firefox"})
        assert rows[0]["signal"] == "LOCKED"
        assert rows[0]["signal_reason"] == "Trusted process uses a standard remote port"
        monitor.set_trusted_processes({"steam", "chrome"})
        assert monitor.is_trusted("steamwebhelper")
        assert monitor.is_trusted("Google Chrome Helper (Renderer)")
        assert monitor.get_signal_level("steamwebhelper", 443, "ESTABLISHED") == "LOCKED"
    finally:
        monitor.shutdown()
