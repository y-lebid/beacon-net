from __future__ import annotations

import argparse
import json
import math
import queue
import sys
import threading
import time
from dataclasses import asdict

from rich.console import Console
from rich.live import Live

from beacon import __version__
from beacon import config as beacon_config
from beacon.config import add_trusted_process, load_whitelist
from beacon.database import ConnectionHistoryDB
from beacon.engines import VALID_ENGINES
from beacon.monitor import NetworkMonitor
from beacon.tui_input import KeyReader
from beacon.ui import (
    SIGNAL_ORDER,
    TuiState,
    build_dashboard,
    can_toggle_trust,
    filter_connections,
    filter_history,
    filter_whitelist,
    print_connections_table,
    print_history_table,
)

UI_POLL_INTERVAL = 0.04  # 25 FPS input polling loop
FLASH_DURATION = 2.5
ENGINE_TRANSITION_DURATION = 0.36
DEFAULT_INTERVAL = 1.0
MIN_INTERVAL = 0.2
MAX_INTERVAL = 60.0
DEFAULT_TOP = 100
DEFAULT_HISTORY_LIMIT = 200
VIEW_ORDER = ("live", "history", "whitelist")


def positive_float(value: str) -> float:
    try:
        parsed = float(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(f"invalid float value: {value!r}") from exc

    if not math.isfinite(parsed) or not (MIN_INTERVAL <= parsed <= MAX_INTERVAL):
        raise argparse.ArgumentTypeError(
            f"interval must be between {MIN_INTERVAL} and {MAX_INTERVAL} seconds"
        )
    return parsed


def positive_int(value: str) -> int:
    try:
        parsed = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError(f"invalid int value: {value!r}") from exc

    if parsed < 1:
        raise argparse.ArgumentTypeError("value must be >= 1")
    return parsed


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="beacon",
        description="Beacon — deterministic outbound process network telemetry & socket radar.",
    )
    parser.add_argument(
        "-e",
        "--engine",
        choices=VALID_ENGINES,
        default="auto",
        help="Socket scanning engine backend (default: auto)",
    )
    parser.add_argument(
        "-i",
        "--interval",
        type=positive_float,
        default=DEFAULT_INTERVAL,
        help=f"Refresh interval in seconds (default: {DEFAULT_INTERVAL})",
    )
    parser.add_argument(
        "-n",
        "--top",
        type=positive_int,
        default=DEFAULT_TOP,
        help=f"Maximum rows to scan per refresh (default: {DEFAULT_TOP})",
    )
    parser.add_argument(
        "--once",
        action="store_true",
        help="Scan active outbound connections once, print output, and exit",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help="Emit machine-readable JSON output (implies --once unless --history is set)",
    )
    parser.add_argument(
        "--history",
        action="store_true",
        help="Print historical connection baseline from SQLite and exit",
    )
    parser.add_argument(
        "--suspicious",
        action="store_true",
        help="Filter --history and --once output to UNKNOWN or PORT-DRIFT entries",
    )
    parser.add_argument(
        "--limit",
        type=positive_int,
        default=DEFAULT_HISTORY_LIMIT,
        help=f"Maximum historical records to display with --history (default: {DEFAULT_HISTORY_LIMIT})",
    )
    parser.add_argument(
        "--clear-history",
        action="store_true",
        help="Clear stored SQLite connection history and exit",
    )
    parser.add_argument(
        "--no-dns",
        action="store_true",
        help="Disable reverse DNS lookups (faster, IP-only mode)",
    )
    parser.add_argument(
        "-v",
        "--version",
        action="version",
        version=f"%(prog)s {__version__}",
    )
    return parser.parse_args(argv)


def _remove_trusted_process(process_name: str, whitelist: set[str]) -> None:
    normalized = process_name.strip().lower()
    beacon_config.remove_trusted_process(normalized)
    whitelist.discard(normalized)


def _set_flash(state: TuiState, message: str, now: float) -> None:
    state.flash_message = message
    state.flash_expires_at = now + FLASH_DURATION


def _visible_count(
    state: TuiState,
    connections: list[dict],
    history_records: list[dict],
    whitelist: set[str],
) -> int:
    if state.view == "live":
        return len(filter_connections(connections, state))
    if state.view == "history":
        return len(filter_history(history_records, state))
    return len(filter_whitelist(sorted(whitelist), state))


def _get_selected_process(
    state: TuiState,
    connections: list[dict],
    history_records: list[dict],
    whitelist: set[str],
) -> str | None:
    if state.view == "live":
        rows = filter_connections(connections, state)
        if 0 <= state.selected_idx < len(rows):
            return rows[state.selected_idx].get("process")
    elif state.view == "history":
        rows = filter_history(history_records, state)
        if 0 <= state.selected_idx < len(rows):
            return rows[state.selected_idx].get("process")
    elif state.view == "whitelist":
        items = filter_whitelist(sorted(whitelist), state)
        if 0 <= state.selected_idx < len(items):
            return items[state.selected_idx]
    return None


def _switch_view(state: TuiState, next_view: str) -> tuple[bool, bool, bool]:
    if state.view == next_view:
        return False, False, False
    state.view = next_view
    state.selected_idx = 0
    if next_view == "whitelist":
        state.inspector_open = False
    return False, True, next_view == "history"


def _handle_key(
    key: str,
    state: TuiState,
    connections: list[dict],
    history_records: list[dict],
    whitelist: set[str],
    now: float,
    monitor: NetworkMonitor | None = None,
    page_size: int = 10,
) -> tuple[bool, bool, bool]:
    """
    Handles a single keypress.
    Returns (should_quit, state_changed, reload_history).
    """
    if state.search_active:
        if key in ("ENTER", "ESC"):
            state.search_active = False
            return False, True, False
        if key in ("BACKSPACE", "DELETE"):
            if state.search_query:
                state.search_query = state.search_query[:-1]
                state.selected_idx = 0
                return False, True, False
            return False, False, False
        if len(key) == 1 and key.isprintable():
            state.search_query += key
            state.selected_idx = 0
            return False, True, False
        return False, False, False

    total_items = _visible_count(state, connections, history_records, whitelist)
    max_idx = max(0, total_items - 1)
    jump = max(1, page_size)

    if key in ("G", "END"):
        if state.selected_idx != max_idx:
            state.selected_idx = max_idx
            return False, True, False
        return False, False, False

    if key in ("g", "HOME"):
        if state.selected_idx != 0:
            state.selected_idx = 0
            return False, True, False
        return False, False, False

    upper = key.upper()

    if upper == "Q":
        return True, False, False

    if upper == "E" and monitor is not None:
        target_engine = "rust" if monitor.engine_name == "python" else "python"
        previous_engine = monitor.engine_name
        try:
            monitor.set_engine(target_engine)
        except RuntimeError as exc:
            _set_flash(state, str(exc), now)
        else:
            _set_flash(state, f"Scanner engine: {monitor.engine_name}", now)
            state.engine_transition_from = previous_engine
            state.engine_transition_started_at = now
        return False, True, False

    if key == "ESC":
        if state.inspector_open:
            state.inspector_open = False
            return False, True, False
        if state.search_query:
            state.search_query = ""
            state.selected_idx = 0
            return False, True, False
        return False, False, False

    if key == "UP" or key == "k":
        if state.selected_idx > 0:
            state.selected_idx -= 1
            return False, True, False
        return False, False, False

    if key == "DOWN" or key == "j":
        if state.selected_idx < max_idx:
            state.selected_idx += 1
            return False, True, False
        return False, False, False

    if key == "PGUP":
        next_idx = max(0, state.selected_idx - jump)
        if next_idx != state.selected_idx:
            state.selected_idx = next_idx
            return False, True, False
        return False, False, False

    if key == "PGDN":
        next_idx = min(max_idx, state.selected_idx + jump)
        if next_idx != state.selected_idx:
            state.selected_idx = next_idx
            return False, True, False
        return False, False, False

    if key == "ENTER":
        if state.view != "whitelist":
            state.inspector_open = not state.inspector_open
            return False, True, False
        return False, False, False

    if key == "1":
        return _switch_view(state, "live")

    if key == "2":
        return _switch_view(state, "history")

    if key == "3":
        return _switch_view(state, "whitelist")

    if key in ("TAB", "RIGHT"):
        next_view = VIEW_ORDER[(VIEW_ORDER.index(state.view) + 1) % len(VIEW_ORDER)]
        return _switch_view(state, next_view)

    if key == "LEFT":
        next_view = VIEW_ORDER[(VIEW_ORDER.index(state.view) - 1) % len(VIEW_ORDER)]
        return _switch_view(state, next_view)

    if upper == "F":
        next_idx = (SIGNAL_ORDER.index(state.signal_filter) + 1) % len(SIGNAL_ORDER)
        state.signal_filter = SIGNAL_ORDER[next_idx]
        state.selected_idx = 0
        _set_flash(state, f"Filter: {state.signal_filter}", now)
        return False, True, False

    if key == "/":
        state.search_active = True
        return False, True, False

    if key == "SPACE":
        state.paused = not state.paused
        _set_flash(state, "Stream paused" if state.paused else "Stream resumed", now)
        return False, True, False

    if upper == "T":
        proc = _get_selected_process(state, connections, history_records, whitelist)
        if not proc:
            return False, False, False
        if not can_toggle_trust(proc):
            _set_flash(state, f"Cannot modify trust policy for '{proc}'", now)
            return False, True, False

        normalized = proc.strip().lower()
        if normalized in whitelist:
            _remove_trusted_process(normalized, whitelist)
            _set_flash(state, f"Removed '{proc}' from whitelist", now)
        else:
            add_trusted_process(normalized)
            whitelist.add(normalized)
            _set_flash(state, f"Trusted '{proc}'", now)
        if monitor is not None and hasattr(monitor, "reclassify"):
            monitor.reclassify(connections, whitelist)
        return False, True, False

    return False, False, False


def _render_signature(
    state: TuiState,
    connections: list[dict],
    history_records: list[dict],
    whitelist: set[str],
    term_height: int,
    term_width: int,
    error_message: str | None = None,
) -> tuple:
    """Builds a lightweight comparable signature for dirty-check rendering."""
    if state.view == "live":
        visible_sig = tuple(
            (
                c["pid"],
                c["process"],
                c["remote_ip"],
                c["remote_port"],
                c["hostname"],
                c["count"],
                c["status"],
                c["signal"],
                c.get("is_new", False),
            )
            for c in filter_connections(connections, state)
        )
    elif state.view == "history":
        visible_sig = tuple(
            (
                r["process"],
                r["remote_ip"],
                r["remote_port"],
                r["hit_count"],
                r["last_seen"],
                r["signal_level"],
            )
            for r in filter_history(history_records, state)
        )
    else:
        visible_sig = tuple(filter_whitelist(sorted(whitelist), state))

    return (
        asdict(state),
        term_height,
        term_width,
        error_message,
        visible_sig,
    )


def run_tui(args: argparse.Namespace, console: Console) -> int:
    whitelist = load_whitelist()
    db = ConnectionHistoryDB()
    monitor = NetworkMonitor(
        resolve_dns=not args.no_dns,
        engine=getattr(args, "engine", "auto"),
    )
    state = TuiState()

    connections: list[dict] = monitor.scan(whitelist=whitelist, limit=args.top)
    db.record_connections(connections)
    history_records: list[dict] = db.fetch_history(limit=DEFAULT_HISTORY_LIMIT)
    activity_history: list[int] = [
        sum(int(item.get("count", 1)) for item in connections)
    ]

    last_scan_at = time.monotonic()
    last_sig: tuple | None = None
    scan_queue: queue.SimpleQueue[tuple[int, set[str], list[dict], str | None]] = (
        queue.SimpleQueue()
    )
    scan_inflight = False
    scan_generation = 0

    def _launch_background_scan(generation: int) -> None:
        try:
            wl = load_whitelist()
            scanned = monitor.scan(whitelist=wl, limit=args.top)
            err = getattr(monitor, "last_error", None)
            scan_queue.put((generation, wl, scanned, err))
        except Exception as exc:
            scan_queue.put((generation, set(whitelist), list(connections), str(exc)))

    try:
        with (
            KeyReader() as reader,
            Live(
                build_dashboard(
                    connections,
                    state=state,
                    history_records=history_records,
                    trusted_processes=whitelist,
                    terminal_height=console.size.height,
                    terminal_width=console.size.width,
                    interval=args.interval,
                    engine_name=monitor.engine_name,
                    scan_ms=monitor.last_scan_ms,
                    engine_transition_from=state.engine_transition_from,
                    engine_transition_progress=1.0,
                    error_message=getattr(monitor, "last_error", None),
                    activity_history=activity_history,
                ),
                console=console,
                auto_refresh=False,
                screen=True,
            ) as live,
        ):
            last_sig = _render_signature(
                state,
                connections,
                history_records,
                whitelist,
                console.size.height,
                console.size.width,
                getattr(monitor, "last_error", None),
            )

            while True:
                now = time.monotonic()
                dirty = False
                if state.engine_transition_started_at:
                    transition_progress = min(
                        1.0,
                        (now - state.engine_transition_started_at)
                        / ENGINE_TRANSITION_DURATION,
                    )
                    dirty = True
                    if transition_progress >= 1.0:
                        state.engine_transition_started_at = 0.0
                else:
                    transition_progress = 1.0

                if state.flash_message and now >= state.flash_expires_at:
                    state.flash_message = ""
                    dirty = True

                while True:
                    try:
                        gen, wl, scanned, scan_err = scan_queue.get_nowait()
                    except queue.Empty:
                        break
                    scan_inflight = False
                    if gen != scan_generation:
                        continue
                    whitelist = wl
                    connections = scanned
                    if scan_err is not None and hasattr(monitor, "last_error"):
                        monitor.last_error = scan_err
                    db.record_connections(connections)
                    activity_history.append(
                        sum(int(item.get("count", 1)) for item in connections)
                    )
                    if len(activity_history) > 60:
                        del activity_history[:-60]
                    if state.view == "history":
                        history_records = db.fetch_history(limit=DEFAULT_HISTORY_LIMIT)
                    last_scan_at = now
                    dirty = True

                page_size = max(1, console.size.height - 15)
                while True:
                    key = reader.poll()
                    if key is None:
                        break
                    engine_before = monitor.engine_name
                    should_quit, changed, reload_hist = _handle_key(
                        key,
                        state,
                        connections,
                        history_records,
                        whitelist,
                        now,
                        monitor=monitor,
                        page_size=page_size,
                    )
                    if should_quit:
                        return 0
                    if reload_hist:
                        history_records = db.fetch_history(limit=DEFAULT_HISTORY_LIMIT)
                    if changed:
                        dirty = True
                    if monitor.engine_name != engine_before:
                        scan_generation += 1
                        scan_inflight = False
                        last_scan_at = now - args.interval
                        transition_progress = 0.0

                if (
                    not state.paused
                    and not scan_inflight
                    and (now - last_scan_at) >= args.interval
                ):
                    scan_inflight = True
                    threading.Thread(
                        target=_launch_background_scan,
                        args=(scan_generation,),
                        name="beacon-scan",
                        daemon=True,
                    ).start()

                current_error = getattr(monitor, "last_error", None)
                current_sig = _render_signature(
                    state,
                    connections,
                    history_records,
                    whitelist,
                    console.size.height,
                    console.size.width,
                    current_error,
                )

                if dirty or current_sig != last_sig:
                    live.update(
                        build_dashboard(
                            connections,
                            state=state,
                            history_records=history_records,
                            trusted_processes=whitelist,
                            terminal_height=console.size.height,
                            terminal_width=console.size.width,
                            interval=args.interval,
                            engine_name=monitor.engine_name,
                            scan_ms=monitor.last_scan_ms,
                            engine_transition_from=state.engine_transition_from,
                            engine_transition_progress=transition_progress,
                            error_message=current_error,
                            activity_history=activity_history,
                        ),
                        refresh=True,
                    )
                    last_sig = current_sig

                time.sleep(UI_POLL_INTERVAL)
    except KeyboardInterrupt:
        return 0
    finally:
        if hasattr(monitor, "shutdown"):
            monitor.shutdown()
        if hasattr(db, "close"):
            db.close()


def _run_once(args: argparse.Namespace, console: Console) -> int:
    whitelist = load_whitelist()
    db = ConnectionHistoryDB()
    monitor = NetworkMonitor(
        resolve_dns=not args.no_dns,
        engine=args.engine,
    )
    try:
        connections = monitor.scan(whitelist=whitelist, limit=args.top)
        db.record_connections(connections)
        if args.suspicious:
            connections = [
                c for c in connections if c.get("signal") in ("UNKNOWN", "PORT-DRIFT")
            ]
        error_message = getattr(monitor, "last_error", None)
        if args.json:
            payload = {
                "engine": monitor.engine_name,
                "scan_ms": round(monitor.last_scan_ms, 2),
                "error": error_message,
                "connections": connections,
            }
            print(json.dumps(payload, indent=2))
        else:
            print_connections_table(
                connections,
                console,
                engine_name=monitor.engine_name,
                scan_ms=monitor.last_scan_ms,
                error_message=error_message,
            )
        return 1 if error_message else 0
    finally:
        if hasattr(monitor, "shutdown"):
            monitor.shutdown()
        if hasattr(db, "close"):
            db.close()


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    console = Console()

    if args.clear_history:
        db = ConnectionHistoryDB()
        try:
            db.clear()
        finally:
            if hasattr(db, "close"):
                db.close()
        console.print("[green]Beacon connection history cleared.[/]")
        return 0

    if args.history:
        db = ConnectionHistoryDB()
        try:
            if hasattr(db, "get_recent_history"):
                records = db.get_recent_history(
                    limit=args.limit,
                    only_suspicious=args.suspicious,
                )
            else:
                records = db.fetch_history(limit=args.limit)
                if args.suspicious:
                    records = [
                        r
                        for r in records
                        if r.get("signal_level") in ("UNKNOWN", "PORT-DRIFT")
                    ]
        finally:
            if hasattr(db, "close"):
                db.close()
        if args.json:
            print(json.dumps(records, indent=2))
        else:
            print_history_table(records, console)
        return 0

    if args.once or args.json:
        try:
            return _run_once(args, console)
        except RuntimeError as exc:
            console.print(f"[red]{exc}[/]")
            return 1

    try:
        return run_tui(args, console)
    except RuntimeError as exc:
        console.print(f"[red]{exc}[/]")
        return 1


if __name__ == "__main__":
    sys.exit(main())
