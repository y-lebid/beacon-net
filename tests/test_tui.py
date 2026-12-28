from __future__ import annotations

from unittest.mock import patch

from beacon import cli, ui
from beacon.ui import SIGNAL_ORDER, TuiState


def sample_connections() -> list[dict]:
    return [
        {
            "pid": 1201,
            "process": "chrome.exe",
            "remote_ip": "142.250.185.78",
            "remote_port": 443,
            "hostname": "dns.google",
            "provider": "Google",
            "status": "ESTABLISHED",
            "signal": "LOCKED",
            "count": 2,
            "is_new": True,
        },
        {
            "pid": 3409,
            "process": "suspicious.exe",
            "remote_ip": "198.51.100.42",
            "remote_port": 4444,
            "hostname": "198.51.100.42",
            "provider": None,
            "status": "ESTABLISHED",
            "signal": "UNKNOWN",
            "count": 1,
            "is_new": False,
        },
        {
            "pid": 5120,
            "process": "python.exe",
            "remote_ip": "1.1.1.1",
            "remote_port": 853,
            "hostname": "one.one.one.one",
            "provider": "Cloudflare",
            "status": "CLOSE_WAIT",
            "signal": "STANDBY",
            "count": 1,
            "is_new": False,
        },
    ]


def sample_history() -> list[dict]:
    return [
        {
            "process": "chrome.exe",
            "remote_ip": "142.250.185.78",
            "remote_port": 443,
            "signal_level": "LOCKED",
            "hit_count": 5,
            "last_seen": "2026-12-08 12:00:00",
        },
        {
            "process": "curl.exe",
            "remote_ip": "93.184.216.34",
            "remote_port": 80,
            "signal_level": "UNKNOWN",
            "hit_count": 1,
            "last_seen": "2026-12-08 12:01:00",
        },
    ]


def test_signal_order_and_connection_filters():
    assert SIGNAL_ORDER == ("ALL", "UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY")
    connections = sample_connections()
    assert [r["process"] for r in ui.filter_connections(connections, TuiState(signal_filter="UNKNOWN"))] == ["suspicious.exe"]
    assert [r["process"] for r in ui.filter_connections(connections, TuiState(search_query="cloudflare"))] == ["python.exe"]
    assert [r["process"] for r in ui.filter_connections(connections, TuiState(search_query="4444"))] == ["suspicious.exe"]


def test_history_and_whitelist_filters():
    assert [r["process"] for r in ui.filter_history(sample_history(), TuiState(signal_filter="UNKNOWN"))] == ["curl.exe"]
    assert ui.filter_whitelist(["chrome.exe", "code.exe", "discord.exe"], TuiState(search_query="code")) == ["code.exe"]


def test_dashboard_renders_with_inspector():
    state = TuiState(view="live", selected_idx=0, inspector_open=True)
    rendered = ui.build_dashboard(
        sample_connections(), state=state, history_records=sample_history(),
        trusted_processes={"chrome.exe"}, terminal_height=40, interval=1.0,
    )
    assert rendered is not None


class FakeMonitor:
    def __init__(self, engine="python"):
        self.engine_name = engine

    def set_engine(self, engine):
        self.engine_name = engine


def test_engine_hotkey_switches_back_and_forth():
    monitor = FakeMonitor()
    state = TuiState()
    for expected in ("rust", "python"):
        assert cli._handle_key("e", state, [], [], set(), 100.0, monitor)[1]
        assert monitor.engine_name == expected
        assert state.flash_message == f"Scanner engine: {expected}"


def test_navigation_search_filter_and_quit():
    state = TuiState()
    rows = sample_connections()
    assert cli._handle_key("DOWN", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == 1
    cli._handle_key("ENTER", state, rows, [], set(), 1.0)
    assert state.inspector_open
    cli._handle_key("ESC", state, rows, [], set(), 1.0)
    assert not state.inspector_open
    cli._handle_key("2", state, rows, sample_history(), set(), 1.0)
    assert state.view == "history"
    cli._handle_key("/", state, rows, [], set(), 1.0)
    cli._handle_key("c", state, rows, [], set(), 1.0)
    assert state.search_query == "c"
    cli._handle_key("ENTER", state, rows, [], set(), 1.0)
    state.signal_filter = SIGNAL_ORDER[-1]
    cli._handle_key("f", state, rows, [], set(), 1.0)
    assert state.signal_filter == SIGNAL_ORDER[0]
    assert cli._handle_key("q", state, rows, [], set(), 1.0)[0]


def test_missing_rust_engine_is_reported_without_crashing(monkeypatch):
    monitor = FakeMonitor()
    state = TuiState()
    def fail(_engine):
        raise RuntimeError("Rust engine unavailable")
    monitor.set_engine = fail
    assert cli._handle_key("e", state, [], [], set(), 1.0, monitor)[1]
    assert state.flash_message == "Rust engine unavailable"


def test_extended_navigation_keys_and_clamping():
    rows = sample_connections()
    state = TuiState()

    assert cli._handle_key("j", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == 1
    assert cli._handle_key("k", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == 0

    assert cli._handle_key("G", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == len(rows) - 1
    # DOWN at the bottom clamps and does not trigger unnecessary redraw
    assert cli._handle_key("DOWN", state, rows, [], set(), 1.0)[1] is False
    assert state.selected_idx == len(rows) - 1

    assert cli._handle_key("g", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == 0

    assert cli._handle_key("PGDN", state, rows, [], set(), 1.0, page_size=2)[1]
    assert state.selected_idx == 2
    assert cli._handle_key("PGUP", state, rows, [], set(), 1.0, page_size=2)[1]
    assert state.selected_idx == 0

    assert cli._handle_key("RIGHT", state, rows, sample_history(), set(), 1.0)[1]
    assert state.view == "history"
    assert cli._handle_key("LEFT", state, rows, sample_history(), set(), 1.0)[1]
    assert state.view == "live"


def test_dashboard_renders_narrow_and_with_error_banner():
    state = TuiState(view="live", selected_idx=0, inspector_open=True)
    rendered = ui.build_dashboard(
        sample_connections(),
        state=state,
        trusted_processes={"chrome.exe"},
        terminal_height=28,
        terminal_width=78,
        interval=1.0,
        engine_name="rust",
        scan_ms=0.85,
        error_message="Permission denied reading system sockets.",
        activity_history=[2, 4, 3, 5, 4],
    )
    assert rendered is not None


def test_home_end_and_immediate_trust_reclassification(monkeypatch):
    from beacon.monitor import NetworkMonitor
    from beacon.tui_input import _utf8_seq_len

    assert _utf8_seq_len(ord("a")) == 1
    assert _utf8_seq_len("ї".encode("utf-8")[0]) == 2
    assert _utf8_seq_len("中".encode("utf-8")[0]) == 3

    rows = sample_connections()
    state = TuiState(selected_idx=0, paused=True)
    assert cli._handle_key("END", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == len(rows) - 1
    assert cli._handle_key("HOME", state, rows, [], set(), 1.0)[1]
    assert state.selected_idx == 0

    monitor = NetworkMonitor(trusted_processes=set(), resolve_dns=False)
    wl: set[str] = set()
    state.selected_idx = 1  # suspicious.exe on port 4444
    monkeypatch.setattr(cli, "add_trusted_process", lambda _p: None)
    try:
        assert cli._handle_key("t", state, rows, [], wl, 1.0, monitor=monitor)[1]
        assert "suspicious.exe" in wl
        assert rows[1]["signal"] == "PORT-DRIFT"
    finally:
        monitor.shutdown()

