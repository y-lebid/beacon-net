import json
import sys
from types import SimpleNamespace

import pytest

from beacon import __version__
from beacon import cli
from beacon.cli import parse_args


def test_history_options_are_parsed(monkeypatch):
    monkeypatch.setattr(
        sys,
        "argv",
        ["beacon", "--history", "--suspicious", "--limit", "12"],
    )

    args = parse_args()

    assert args.history is True
    assert args.suspicious is True
    assert args.limit == 12


@pytest.mark.parametrize("value", ["0", "-1", "nan", "inf", "-inf", "not-a-number"])
def test_scan_interval_rejects_non_positive_or_non_finite_values(monkeypatch, value):
    monkeypatch.setattr(sys, "argv", ["beacon", "--interval", value])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 2


def test_once_json_outputs_structured_snapshot(monkeypatch, capsys):
    sample = [
        {
            "pid": 100,
            "process": "chrome.exe",
            "exe_path": "C:\\chrome.exe",
            "remote_ip": "140.82.112.26",
            "hostname": "github.com",
            "provider": "GitHub",
            "remote_port": 443,
            "local_ports": [50000],
            "status": "ESTABLISHED",
            "signal": "LOCKED",
            "count": 1,
        },
        {
            "pid": 200,
            "process": "agent.exe",
            "exe_path": "",
            "remote_ip": "198.51.100.42",
            "hostname": "198.51.100.42",
            "provider": None,
            "remote_port": 4444,
            "local_ports": [50001],
            "status": "ESTABLISHED",
            "signal": "UNKNOWN",
            "count": 1,
        },
    ]

    class FakeDB:
        def record_connections(self, connections):
            return connections

        def close(self):
            pass

    class FakeMonitor:
        def __init__(self, resolve_dns, engine="auto"):
            self.engine_name = "rust" if engine == "auto" else engine
            self.last_scan_ms = 1.234
            self.last_error = None

        def scan(self, whitelist, limit):
            return list(sample)

        def shutdown(self):
            pass

    monkeypatch.setattr(cli, "load_whitelist", lambda: {"chrome.exe"})
    monkeypatch.setattr(cli, "ConnectionHistoryDB", FakeDB)
    monkeypatch.setattr(cli, "NetworkMonitor", FakeMonitor)

    assert cli.main(["--once", "--json"]) == 0
    payload = json.loads(capsys.readouterr().out)
    assert payload["engine"] == "rust"
    assert payload["scan_ms"] == 1.23
    assert payload["error"] is None
    assert len(payload["connections"]) == 2

    assert cli.main(["--once", "--suspicious", "--json"]) == 0
    suspicious_payload = json.loads(capsys.readouterr().out)
    assert [c["process"] for c in suspicious_payload["connections"]] == ["agent.exe"]


def test_history_json_outputs_records(monkeypatch, capsys):
    records = [
        {
            "process": "curl.exe",
            "remote_ip": "1.1.1.1",
            "hostname": "one.one.one.one",
            "remote_port": 443,
            "signal_level": "UNKNOWN",
            "first_seen": "2026-12-01 00:00:00",
            "last_seen": "2026-12-01 00:01:00",
            "hit_count": 3,
        }
    ]

    class FakeDB:
        def get_recent_history(self, limit, only_suspicious=False):
            return records

        def close(self):
            pass

    monkeypatch.setattr(cli, "ConnectionHistoryDB", FakeDB)

    assert cli.main(["--history", "--json"]) == 0
    assert json.loads(capsys.readouterr().out) == records


def test_version_option_reports_package_version(monkeypatch, capsys):
    monkeypatch.setattr(sys, "argv", ["beacon", "--version"])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 0
    assert capsys.readouterr().out.strip() == f"beacon {__version__}"


def test_run_tui_polls_key_reader_and_quits(monkeypatch):
    class FakeReader:
        def __enter__(self):
            return self

        def __exit__(self, *exc_info):
            pass

        def poll(self):
            return "q"

    class FakeLive:
        def __enter__(self):
            return self

        def __exit__(self, *exc_info):
            pass

    class FakeDatabase:
        def record_connections(self, connections):
            pass

        def fetch_history(self, limit):
            return []

        def close(self):
            pass

    class FakeMonitor:
        def __init__(self, resolve_dns, engine="auto"):
            self.engine_name = "python" if engine == "auto" else engine
            self.last_scan_ms = 0.0
            self.last_error = None

        def scan(self, whitelist, limit):
            return []

        def set_engine(self, engine):
            self.engine_name = engine

        def shutdown(self):
            pass

    monkeypatch.setattr(cli, "load_whitelist", lambda: set())
    monkeypatch.setattr(cli, "ConnectionHistoryDB", FakeDatabase)
    monkeypatch.setattr(cli, "NetworkMonitor", FakeMonitor)
    monkeypatch.setattr(cli, "KeyReader", FakeReader)
    monkeypatch.setattr(cli, "Live", lambda *args, **kwargs: FakeLive())
    monkeypatch.setattr(cli, "build_dashboard", lambda *args, **kwargs: None)

    args = SimpleNamespace(no_dns=True, top=10, interval=1)
    console = SimpleNamespace(size=SimpleNamespace(height=24, width=80))

    assert cli.run_tui(args, console) == 0


@pytest.mark.parametrize("value", ["0", "-1", "not-a-number"])
def test_history_limit_rejects_invalid_values(monkeypatch, value):
    monkeypatch.setattr(sys, "argv", ["beacon", "--history", "--limit", value])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 2
