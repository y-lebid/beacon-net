import subprocess
import sys
from unittest.mock import patch

from beacon.engines.base import RawSocket
from beacon.monitor import NetworkMonitor


def test_frozen_dns_helper_command_uses_executable_mode(monkeypatch):
    monkeypatch.setattr(sys, "frozen", True, raising=False)
    monkeypatch.setattr(sys, "executable", "beacon.exe")
    assert NetworkMonitor._dns_helper_command("1.1.1.1") == [
        "beacon.exe", "--beacon-internal-resolve-ip", "1.1.1.1"
    ]


def test_public_ip_classification():
    for ip in ("127.0.0.1", "192.168.1.1", "10.0.0.5", "::1", "fe80::1", "100.64.0.1", "invalid-ip"):
        assert NetworkMonitor.is_non_public_ip(ip)
    assert not NetworkMonitor.is_non_public_ip("140.82.112.26")


def test_signal_classification():
    monitor = NetworkMonitor(trusted_processes={"Chrome.EXE"})
    try:
        assert monitor.get_signal_level("unknown.exe", 443, "ESTABLISHED") == "UNKNOWN"
        assert monitor.get_signal_level("chrome.exe", 8080, "ESTABLISHED") == "PORT-DRIFT"
        assert monitor.get_signal_level("chrome.exe", 443, "ESTABLISHED") == "LOCKED"
        assert monitor.get_signal_level("chrome.exe", 443, "CLOSE_WAIT") == "STANDBY"
    finally:
        monitor.shutdown()


def test_dns_timeout_falls_back_to_ip_and_clears_pending():
    monitor = NetworkMonitor(resolve_dns=False)
    ip = "140.82.112.26"
    monitor._pending_lookups.add(ip)
    try:
        with patch("beacon.monitor.subprocess.run", side_effect=subprocess.TimeoutExpired(cmd="python", timeout=3)):
            monitor._resolve_worker(ip)
        assert monitor._dns_cache[ip] == ip
        assert ip not in monitor._pending_lookups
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
    assert results[0]["count"] == 2
    assert results[0]["signal"] == "LOCKED"
