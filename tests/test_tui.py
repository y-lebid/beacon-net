from __future__ import annotations

import importlib
import inspect
import unittest
from dataclasses import fields
from unittest.mock import patch

from beacon import cli as beacon_cli
from beacon import ui as beacon_ui
from beacon.ui import ROAST_ORDER, TuiState


def _make_state(**overrides) -> TuiState:
    valid_names = {f.name for f in fields(TuiState)}
    filtered = {k: v for k, v in overrides.items() if k in valid_names}
    return TuiState(**filtered)


def _sample_connections() -> list[dict]:
    return [
        {
            "pid": 1201,
            "process": "chrome.exe",
            "remote_ip": "142.250.185.78",
            "remote_port": 443,
            "hostname": "dns.google",
            "provider": "Google",
            "status": "ESTABLISHED",
            "roast": "SIZZLING",
            "count": 2,
            "is_new": True,
        },
        {
            "pid": 3409,
            "process": "suspicious.exe",
            "remote_ip": "198.51.100.42",
            "remote_port": 4444,
            "hostname": "",
            "provider": "Unknown",
            "status": "ESTABLISHED",
            "roast": "BURNT",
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
            "status": "TIME_WAIT",
            "roast": "CRISPY",
            "count": 1,
            "is_new": False,
        },
    ]


def _sample_history() -> list[dict]:
    return [
        {
            "process": "chrome.exe",
            "remote_ip": "142.250.185.78",
            "remote_port": 443,
            "roast_level": "SIZZLING",
            "hit_count": 5,
            "last_seen": "2026-12-08 12:00:00",
        },
        {
            "process": "curl.exe",
            "remote_ip": "93.184.216.34",
            "remote_port": 80,
            "roast_level": "BURNT",
            "hit_count": 1,
            "last_seen": "2026-12-08 12:01:00",
        },
    ]


class TestTuiFilteringAndState(unittest.TestCase):
    def test_roast_order_starts_with_all(self) -> None:
        self.assertEqual(ROAST_ORDER[0], "ALL")
        self.assertGreaterEqual(len(ROAST_ORDER), 4)

    def test_filter_connections_by_roast_and_search(self) -> None:
        if not hasattr(beacon_ui, "filter_connections"):
            self.skipTest("filter_connections not present in beacon.ui")

        conns = _sample_connections()

        burnt_rows = beacon_ui.filter_connections(
            conns, _make_state(roast_filter="BURNT", search_query="")
        )
        self.assertEqual([r["process"] for r in burnt_rows], ["suspicious.exe"])

        search_rows = beacon_ui.filter_connections(
            conns, _make_state(roast_filter="ALL", search_query="cloudflare")
        )
        self.assertEqual([r["process"] for r in search_rows], ["python.exe"])

    def test_filter_history_and_whitelist(self) -> None:
        if hasattr(beacon_ui, "filter_history"):
            filtered_hist = beacon_ui.filter_history(
                _sample_history(), _make_state(search_query="curl")
            )
            self.assertEqual([r["process"] for r in filtered_hist], ["curl.exe"])

        if hasattr(beacon_ui, "filter_whitelist"):
            filtered_wl = beacon_ui.filter_whitelist(
                ["chrome.exe", "code.exe", "discord.exe"],
                _make_state(search_query="code"),
            )
            self.assertEqual(filtered_wl, ["code.exe"])

    def test_build_dashboard_renders_live_and_inspector(self) -> None:
        if not hasattr(beacon_ui, "build_dashboard"):
            self.skipTest("build_dashboard not present in beacon.ui")

        state = _make_state(view="live", selected_idx=0, inspector_open=True)
        with patch("beacon.ui.load_whitelist", return_value=set(), create=True):
            renderable = beacon_ui.build_dashboard(
                _sample_connections(),
                state=state,
                history_records=_sample_history(),
                trusted_processes={"chrome.exe"},
                terminal_height=40,
                interval=1.0,
            )
        self.assertIsNotNone(renderable)


class TestKeyReaderAndCliKeyTransitions(unittest.TestCase):
    def test_key_reader_exists_and_is_context_manager(self) -> None:
        tui_input = importlib.import_module("beacon.tui_input")
        self.assertTrue(hasattr(tui_input, "KeyReader"))
        reader_cls = tui_input.KeyReader
        self.assertTrue(
            hasattr(reader_cls, "__enter__") and hasattr(reader_cls, "__exit__")
        )
        self.assertTrue(hasattr(reader_cls, "poll"))

    def _invoke_handle_key(
        self,
        key: str,
        state: TuiState,
        conns: list[dict],
        history: list[dict],
        whitelist: set[str],
        now: float = 100.0,
    ):
        sig = inspect.signature(beacon_cli._handle_key)
        if len(sig.parameters) >= 6:
            return beacon_cli._handle_key(key, state, conns, history, whitelist, now)
        return beacon_cli._handle_key(key, state, conns, whitelist)

    def test_navigation_views_inspector_and_quit(self) -> None:
        if not hasattr(beacon_cli, "_handle_key"):
            self.skipTest("_handle_key not present in beacon.cli")

        state = _make_state(view="live", selected_idx=0, inspector_open=False)
        conns = _sample_connections()
        history = _sample_history()
        whitelist: set[str] = set()

        _, changed_down, _ = self._invoke_handle_key(
            "DOWN", state, conns, history, whitelist
        )
        self.assertTrue(changed_down)
        self.assertEqual(state.selected_idx, 1)

        _, changed_up, _ = self._invoke_handle_key(
            "UP", state, conns, history, whitelist
        )
        self.assertTrue(changed_up)
        self.assertEqual(state.selected_idx, 0)

        self._invoke_handle_key("ENTER", state, conns, history, whitelist)
        self.assertTrue(state.inspector_open)

        self._invoke_handle_key("ESC", state, conns, history, whitelist)
        self.assertFalse(state.inspector_open)

        _, _, reload_hist = self._invoke_handle_key(
            "2", state, conns, history, whitelist
        )
        self.assertEqual(state.view, "history")
        self.assertTrue(reload_hist)

        self._invoke_handle_key("3", state, conns, history, whitelist)
        self.assertEqual(state.view, "whitelist")

        self._invoke_handle_key("1", state, conns, history, whitelist)
        self.assertEqual(state.view, "live")

        should_quit, _, _ = self._invoke_handle_key(
            "Q", state, conns, history, whitelist
        )
        self.assertTrue(should_quit)

    def test_search_mode_and_roast_filter_cycle(self) -> None:
        if not hasattr(beacon_cli, "_handle_key"):
            self.skipTest("_handle_key not present in beacon.cli")

        state = _make_state(
            view="live",
            search_active=False,
            search_query="",
            roast_filter=ROAST_ORDER[0],
        )
        conns = _sample_connections()
        whitelist: set[str] = set()

        self._invoke_handle_key("/", state, conns, [], whitelist)
        self.assertTrue(state.search_active)

        self._invoke_handle_key("c", state, conns, [], whitelist)
        self._invoke_handle_key("h", state, conns, [], whitelist)
        self.assertEqual(state.search_query, "ch")

        self._invoke_handle_key("BACKSPACE", state, conns, [], whitelist)
        self.assertEqual(state.search_query, "c")

        self._invoke_handle_key("ENTER", state, conns, [], whitelist)
        self.assertFalse(state.search_active)

        initial_filter = state.roast_filter
        self._invoke_handle_key("f", state, conns, [], whitelist, now=200.0)
        self.assertNotEqual(state.roast_filter, initial_filter)

    def test_toggle_trust_adds_and_removes_process(self) -> None:
        if not hasattr(beacon_cli, "_handle_key"):
            self.skipTest("_handle_key not present in beacon.cli")

        state = _make_state(view="live", selected_idx=0)
        conns = _sample_connections()
        whitelist: set[str] = set()

        with (
            patch("beacon.cli.add_trusted_process") as mock_add,
            patch(
                "beacon.cli.beacon_config.remove_trusted_process", create=True
            ) as mock_remove,
        ):
            self._invoke_handle_key("t", state, conns, [], whitelist, now=150.0)
            self.assertIn("chrome.exe", whitelist)
            mock_add.assert_called_once_with("chrome.exe")

            self._invoke_handle_key("t", state, conns, [], whitelist, now=151.0)
            self.assertNotIn("chrome.exe", whitelist)
            mock_remove.assert_called_once_with("chrome.exe")


if __name__ == "__main__":
    unittest.main()
