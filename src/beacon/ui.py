from __future__ import annotations

import math
from dataclasses import dataclass

from rich import box
from rich.console import Console, Group
from rich.panel import Panel
from rich.table import Table
from rich.text import Text

from beacon import __version__
from beacon.monitor import NetworkMonitor

SIGNAL_ORDER = ("ALL", "UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY")

C_BG_TERM = "#0d1117"
C_BG_PANEL = "#161b22"
C_BG_SEL = "#1c2b3a"
C_BORDER_DIM = "#21262d"
C_BORDER_BRIGHT = "#30363d"
C_ACCENT = "#58a6ff"
C_TEXT = "#e6edf3"
C_DIM = "#8b949e"
C_UNKNOWN = "#f85149"
C_PORT_DRIFT = "#d29922"
C_LOCKED = "#3fb950"
C_STANDBY = "#8b949e"
C_CYAN = "#39c5cf"
C_PURPLE = "#bd93f9"
C_RUST_ACCENT = "#f97316"
C_RUST_SECONDARY = "#facc15"

SIGNAL_COLORS = {
    "UNKNOWN": C_UNKNOWN,
    "PORT-DRIFT": C_PORT_DRIFT,
    "LOCKED": C_LOCKED,
    "STANDBY": C_STANDBY,
}

NON_TRUSTABLE_PROCESSES = {"system / unknown", ""}


@dataclass
class TuiState:
    view: str = "live"  # "live" | "history" | "whitelist"
    selected_idx: int = 0
    signal_filter: str = "ALL"
    search_query: str = ""
    search_active: bool = False
    inspector_open: bool = False
    paused: bool = False
    flash_message: str = ""
    flash_expires_at: float = 0.0
    engine_transition_from: str = ""
    engine_transition_started_at: float = 0.0


def can_toggle_trust(process_name: str) -> bool:
    lowered = process_name.strip().lower()
    return (
        bool(lowered)
        and lowered not in NON_TRUSTABLE_PROCESSES
        and not lowered.startswith("restricted (pid ")
    )


def filter_connections(connections: list[dict], state: TuiState) -> list[dict]:
    query = state.search_query.strip().lower()
    filtered: list[dict] = []
    for item in connections:
        if state.signal_filter != "ALL" and item.get("signal") != state.signal_filter:
            continue
        if query:
            haystack = " ".join(
                str(item.get(field, ""))
                for field in (
                    "process",
                    "remote_ip",
                    "hostname",
                    "provider",
                    "remote_port",
                )
            ).lower()
            if query not in haystack:
                continue
        filtered.append(item)
    return filtered


def filter_history(records: list[dict], state: TuiState) -> list[dict]:
    query = state.search_query.strip().lower()
    filtered: list[dict] = []
    for row in records:
        if (
            state.signal_filter != "ALL"
            and row.get("signal_level") != state.signal_filter
        ):
            continue
        if query:
            haystack = " ".join(
                str(row.get(field, ""))
                for field in ("process", "remote_ip", "hostname", "remote_port")
            ).lower()
            if query not in haystack:
                continue
        filtered.append(row)
    return filtered


def filter_whitelist(trusted: list[str], state: TuiState) -> list[str]:
    query = state.search_query.strip().lower()
    if not query:
        return trusted
    return [proc for proc in trusted if query in proc.lower()]


def _visible_slice(total: int, selected: int, max_rows: int) -> tuple[int, int]:
    if total <= max_rows:
        return 0, total
    half = max_rows // 2
    start = max(0, min(selected - half, total - max_rows))
    return start, start + max_rows


def _scroll_subtitle(total: int, start: int, end: int) -> str | None:
    if total <= 0 or (start == 0 and end >= total):
        return None
    arrows = []
    if start > 0:
        arrows.append("▲")
    if end < total:
        arrows.append("▼")
    suffix = f"  {''.join(arrows)}" if arrows else ""
    return f"[{C_DIM}]Showing {start + 1}–{end} of {total}{suffix}[/]"


def _signal_badge(level: str) -> Text:
    return Text(f"● {level}", style=f"bold {SIGNAL_COLORS.get(level, C_STANDBY)}")


def _append_kpi(
    text: Text, label: str, value: int, color: str, dot: bool = True
) -> None:
    if dot:
        text.append("● ", style=color)
    text.append(f"{label} ", style=C_DIM)
    text.append(str(value), style=f"bold {color}")
    text.append("   ")


def _mix_hex(start: str, end: str, progress: float) -> str:
    start_rgb = tuple(int(start[index : index + 2], 16) for index in (1, 3, 5))
    end_rgb = tuple(int(end[index : index + 2], 16) for index in (1, 3, 5))
    mixed = tuple(
        round(left + (right - left) * progress)
        for left, right in zip(start_rgb, end_rgb)
    )
    return "#" + "".join(f"{channel:02x}" for channel in mixed)


def _engine_palette(
    engine_name: str,
    engine_transition_from: str,
    engine_transition_progress: float,
) -> tuple[str, str]:
    engine_accent = C_RUST_ACCENT if engine_name == "rust" else C_ACCENT
    engine_secondary = C_RUST_SECONDARY if engine_name == "rust" else C_CYAN
    if engine_transition_from and engine_transition_progress < 1.0:
        old_accent = C_RUST_ACCENT if engine_transition_from == "rust" else C_ACCENT
        old_secondary = (
            C_RUST_SECONDARY if engine_transition_from == "rust" else C_CYAN
        )
        progress = max(0.0, min(1.0, engine_transition_progress))
        progress = 0.5 - 0.5 * math.cos(progress * math.pi)
        engine_accent = _mix_hex(old_accent, engine_accent, progress)
        engine_secondary = _mix_hex(old_secondary, engine_secondary, progress)
    return engine_accent, engine_secondary


def _build_header_panel(
    connections: list[dict],
    state: TuiState,
    interval: float = 1.0,
    engine_name: str = "python",
    scan_ms: float = 0.0,
    engine_transition_from: str = "",
    engine_transition_progress: float = 1.0,
    terminal_width: int = 120,
) -> Panel:
    counts = {"UNKNOWN": 0, "PORT-DRIFT": 0, "LOCKED": 0, "STANDBY": 0}
    total_sockets = 0
    for item in connections:
        sockets = int(item.get("count", 1))
        total_sockets += sockets
        signal = item.get("signal", "STANDBY")
        if signal in counts:
            counts[signal] += sockets

    engine_accent, engine_secondary = _engine_palette(
        engine_name, engine_transition_from, engine_transition_progress
    )

    top_row = Table.grid(expand=True)
    top_row.add_column(ratio=1, no_wrap=True, overflow="ellipsis")
    top_row.add_column(justify="right", no_wrap=True)

    left = Text()
    left.append(" BEACON ", style=f"bold {C_BG_TERM} on {engine_accent}")
    left.append(f" v{__version__} ", style=f"bold {engine_secondary}")
    left.append("  ")

    tabs = [
        ("live", "1", "LIVE" if terminal_width < 92 else "LIVE RADAR"),
        ("history", "2", "HISTORY" if terminal_width < 92 else "HISTORY DB"),
        ("whitelist", "3", "TRUST" if terminal_width < 92 else "WHITELIST"),
    ]
    for i, (view_id, num, label) in enumerate(tabs):
        if i:
            left.append(" ")
        is_active = state.view == view_id
        if is_active:
            left.append(f" {num} {label} ", style=f"bold {C_BG_TERM} on {engine_secondary}")
        else:
            left.append(f" [{num}] {label} ", style=f"{C_DIM} on {C_BG_PANEL}")

    right = Text()
    right.append(f" {engine_name.upper()}", style=f"bold {engine_accent}")
    if scan_ms > 0:
        right.append(f" {scan_ms:.1f}ms", style=C_DIM)
    right.append("  ")
    if state.paused:
        right.append(" ❚❚ PAUSED ", style=f"bold {C_BG_TERM} on {C_PORT_DRIFT}")
    else:
        right.append(f" ● LIVE {interval:.1f}s ", style=f"bold {C_LOCKED} on {C_BG_PANEL}")

    top_row.add_row(left, right)

    stats = Text()
    _append_kpi(stats, "SOCKETS", total_sockets, C_TEXT, dot=False)
    _append_kpi(stats, "UNKNOWN", counts["UNKNOWN"], C_UNKNOWN)
    _append_kpi(stats, "PORT-DRIFT", counts["PORT-DRIFT"], C_PORT_DRIFT)
    _append_kpi(stats, "LOCKED", counts["LOCKED"], C_LOCKED)
    _append_kpi(stats, "STANDBY", counts["STANDBY"], C_STANDBY)

    return Panel(
        Group(top_row, stats),
        title=f"[bold {engine_secondary}]BEACON // OUTBOUND PROCESS TELEMETRY[/]",
        title_align="left",
        box=box.ROUNDED,
        border_style=C_BORDER_BRIGHT,
        padding=(0, 1),
    )


def _build_filter_bar(state: TuiState, terminal_width: int = 120) -> Panel:
    grid = Table.grid(expand=True)
    grid.add_column(no_wrap=True, overflow="ellipsis")
    grid.add_column(justify="right", no_wrap=True)

    filters = Text()
    filters.append("FILTER [F]: ", style=C_DIM)
    for level in SIGNAL_ORDER:
        dot_color = SIGNAL_COLORS.get(level, C_CYAN)
        if state.signal_filter == level:
            filters.append(f" ● {level} ", style=f"bold {C_TEXT} on {C_BG_SEL}")
        else:
            filters.append(" ●", style=dot_color)
            filters.append(f" {level} ", style=C_DIM)

    search = Text()
    if state.search_active:
        search.append(
            f" / {state.search_query}▌ ", style=f"bold {C_PORT_DRIFT} on {C_BG_SEL}"
        )
    elif state.search_query:
        search.append(f" / {state.search_query} ", style=f"bold {C_CYAN} on {C_BG_SEL}")
    else:
        placeholder = (
            " / search... "
            if terminal_width < 120
            else " / Press '/' to filter by process, IP, host... "
        )
        search.append(placeholder, style=f"{C_DIM} on {C_BG_TERM}")

    grid.add_row(filters, search)
    return Panel(
        grid,
        box=box.ROUNDED,
        border_style=C_CYAN if state.search_active else C_BORDER_DIM,
        padding=(0, 1),
    )


def _build_error_banner(error_message: str) -> Panel:
    return Panel(
        Text(f"⚠ {error_message}", style=f"bold {C_UNKNOWN}"),
        box=box.ROUNDED,
        border_style=C_UNKNOWN,
        padding=(0, 1),
    )


def _render_table(
    cols: list[tuple[str, dict]],
    rows: list[tuple[bool, list]],
    empty_msg: str,
    *,
    title: str | None = None,
    subtitle: str | None = None,
    border_style: str = C_BORDER_BRIGHT,
) -> Panel:
    table = Table(
        box=box.HORIZONTALS,
        show_edge=False,
        expand=True,
        header_style=f"bold {C_DIM}",
        border_style=C_BORDER_DIM,
        padding=(0, 1),
    )
    for name, opts in cols:
        table.add_column(name, **opts)

    if not rows:
        cells = [""] * len(cols)
        cells[min(1, len(cols) - 1)] = Text(empty_msg, style=C_DIM)
        table.add_row(*cells)
    else:
        for is_selected, cells in rows:
            table.add_row(*cells, style=f"on {C_BG_SEL}" if is_selected else None)

    return Panel(
        table,
        title=title,
        title_align="left",
        subtitle=subtitle,
        subtitle_align="right",
        box=box.ROUNDED,
        border_style=border_style,
        padding=(0, 0),
    )


def _target_text(item: dict) -> Text:
    text = Text()
    if item.get("is_new"):
        text.append(" NEW ", style=f"bold {C_BG_TERM} on {C_PURPLE}")
        text.append(" ")
    host = item.get("hostname") or item["remote_ip"]
    text.append(f"{host}:{item['remote_port']}", style=C_TEXT)
    if item.get("provider"):
        text.append(f" [{item['provider']}]", style=C_DIM)
    return text


def _build_live_table(rows: list[dict], state: TuiState, max_rows: int) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("PID", {"justify": "right", "width": 7, "no_wrap": True}),
        ("PROCESS", {"ratio": 1, "min_width": 18, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 4, "no_wrap": True, "overflow": "ellipsis"}),
        ("SOCKETS", {"justify": "center", "width": 9, "no_wrap": True}),
        ("STATE", {"width": 13, "no_wrap": True}),
        ("SIGNAL", {"width": 14, "no_wrap": True}),
    ]
    title = f"[bold {C_TEXT}]ACTIVE CONNECTIONS[/] [{C_DIM}]({len(rows)})[/]"

    if not rows:
        return _render_table(cols, [], "No matching active connections", title=title)

    start, end = _visible_slice(len(rows), state.selected_idx, max_rows)
    rendered: list[tuple[bool, list]] = []
    for idx in range(start, end):
        item = rows[idx]
        is_selected = idx == state.selected_idx
        rendered.append(
            (
                is_selected,
                [
                    Text("▶", style=f"bold {C_CYAN}") if is_selected else Text(""),
                    Text(str(item["pid"]), style=C_DIM),
                    Text(item["process"], style=f"bold {C_TEXT}"),
                    _target_text(item),
                    Text(f"x{item['count']}", style=C_DIM),
                    Text(item["status"], style=C_DIM),
                    _signal_badge(item["signal"]),
                ],
            )
        )

    return _render_table(
        cols,
        rendered,
        "No matching active connections",
        title=title,
        subtitle=_scroll_subtitle(len(rows), start, end),
    )


def _build_history_table(rows: list[dict], state: TuiState, max_rows: int) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("PROCESS", {"ratio": 1, "min_width": 18, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 4, "no_wrap": True, "overflow": "ellipsis"}),
        ("HITS", {"justify": "right", "width": 7, "no_wrap": True}),
        ("FIRST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("LAST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("SIGNAL", {"width": 14, "no_wrap": True}),
    ]
    title = f"[bold {C_TEXT}]CONNECTION HISTORY[/] [{C_DIM}]({len(rows)})[/]"

    if not rows:
        return _render_table(cols, [], "No matching history records", title=title)

    start, end = _visible_slice(len(rows), state.selected_idx, max_rows)
    rendered: list[tuple[bool, list]] = []
    for idx in range(start, end):
        row = rows[idx]
        is_selected = idx == state.selected_idx

        provider_name = NetworkMonitor.get_provider(row["hostname"])
        target_item = {
            "hostname": row["hostname"],
            "remote_ip": row["remote_ip"],
            "remote_port": row["remote_port"],
            "provider": provider_name,
        }
        rendered.append(
            (
                is_selected,
                [
                    Text("▶", style=f"bold {C_CYAN}") if is_selected else Text(""),
                    Text(row["process"], style=f"bold {C_TEXT}"),
                    _target_text(target_item),
                    Text(str(row["hit_count"]), style=C_PORT_DRIFT),
                    Text(row["first_seen"], style=C_DIM),
                    Text(row["last_seen"], style=C_TEXT),
                    _signal_badge(row["signal_level"]),
                ],
            )
        )

    return _render_table(
        cols,
        rendered,
        "No matching history records",
        title=title,
        subtitle=_scroll_subtitle(len(rows), start, end),
    )


def _build_whitelist_table(
    trusted_list: list[str], state: TuiState, max_rows: int
) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("#", {"justify": "right", "width": 5, "no_wrap": True}),
        ("TRUSTED PROCESS", {"ratio": 3, "no_wrap": True, "overflow": "ellipsis"}),
        ("POLICY", {"ratio": 2, "no_wrap": True, "overflow": "ellipsis"}),
    ]
    title = f"[bold {C_TEXT}]TRUSTED PROCESSES[/] [{C_DIM}]({len(trusted_list)})[/]"

    if not trusted_list:
        return _render_table(cols, [], "Whitelist is empty", title=title)

    start, end = _visible_slice(len(trusted_list), state.selected_idx, max_rows)
    rendered: list[tuple[bool, list]] = []
    for idx in range(start, end):
        is_selected = idx == state.selected_idx
        rendered.append(
            (
                is_selected,
                [
                    Text("▶", style=f"bold {C_CYAN}") if is_selected else Text(""),
                    Text(str(idx + 1), style=C_DIM),
                    Text(trusted_list[idx], style=f"bold {C_LOCKED}"),
                    Text("LOCKED (80/443/53) · PORT-DRIFT (Other)", style=C_STANDBY),
                ],
            )
        )

    return _render_table(
        cols,
        rendered,
        "Whitelist is empty",
        title=title,
        subtitle=_scroll_subtitle(len(trusted_list), start, end),
    )


def _build_inspector(selected_item: dict | None, trusted_set: set[str]) -> Panel:
    if not selected_item:
        return Panel(
            Text(
                "No row selected. Use ↑/↓ to highlight a connection and press Enter to inspect.",
                style=C_DIM,
            ),
            title=f"[bold {C_CYAN}]SOCKET INSPECTOR[/]",
            box=box.ROUNDED,
            border_style=C_BORDER_BRIGHT,
            padding=(0, 1),
        )

    proc = selected_item.get("process", "Unknown")
    pid = selected_item.get("pid", "-")
    exe_path = (
        selected_item.get("exe_path")
        or "Unavailable (insufficient privileges or system process)"
    )
    remote_ip = selected_item.get("remote_ip", "-")
    remote_port = selected_item.get("remote_port", "-")
    hostname = selected_item.get("hostname", remote_ip)
    provider = (
        selected_item.get("provider")
        or NetworkMonitor.get_provider(hostname)
        or "Unidentified"
    )
    local_ports = selected_item.get("local_ports") or []
    local_ports_str = (
        ", ".join(str(p) for p in local_ports[:8]) if local_ports else "N/A"
    )
    if len(local_ports) > 8:
        local_ports_str += f" (+{len(local_ports) - 8} more)"
    first_seen = selected_item.get("first_seen") or "Current session"
    status = selected_item.get("status", "-")
    signal = selected_item.get("signal", selected_item.get("signal_level", "STANDBY"))
    trusted = proc.strip().lower() in trusted_set

    grid = Table.grid(expand=True, padding=(0, 2))
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")

    policy = (
        Text.assemble(("TRUSTED", f"bold {C_LOCKED}"), (" (T to untrust)", C_DIM))
        if trusted
        else Text.assemble(("UNTRUSTED", f"bold {C_UNKNOWN}"), (" (T to trust)", C_DIM))
    )

    grid.add_row(
        "Process:",
        Text.assemble((proc, "bold"), (f" (PID {pid})", C_DIM)),
        "Signal:",
        Text.assemble(_signal_badge(signal), (f"  ·  {status}", C_DIM)),
    )
    grid.add_row(
        "Executable:",
        exe_path,
        "Policy:",
        policy,
    )
    grid.add_row(
        "Remote:",
        f"{hostname} ({remote_ip}:{remote_port})",
        "Provider:",
        Text(provider, style=C_ACCENT),
    )
    grid.add_row(
        "Local Ports:",
        local_ports_str,
        "First Seen:",
        Text.assemble(
            (first_seen, C_TEXT),
            (
                f"  (x{selected_item.get('count', selected_item.get('hit_count', 1))})",
                C_DIM,
            ),
        ),
    )

    return Panel(
        grid,
        title=f"[bold {C_CYAN}]SOCKET INSPECTOR[/] [{C_DIM}](Enter/Esc to close)[/]",
        title_align="left",
        box=box.ROUNDED,
        border_style=C_CYAN,
        padding=(0, 1),
    )


def _build_footer(
    state: TuiState, total_items: int, terminal_width: int = 120
) -> Group:
    if terminal_width < 95:
        hints = [
            ("↑↓", "Move"),
            ("Enter", "Inspect"),
            ("T", "Trust"),
            ("F", "Filter"),
            ("E", "Engine"),
            ("Q", "Quit"),
        ]
    elif terminal_width < 126:
        hints = [
            ("↑↓", "Move"),
            ("Enter", "Inspect"),
            ("T", "Trust"),
            ("F", "Filter"),
            ("Tab", "View"),
            ("/", "Find"),
            ("E", "Engine"),
            ("Spc", "Pause"),
            ("Q", "Quit"),
        ]
    else:
        hints = [
            ("↑/↓/j/k", "Select"),
            ("PgUp/Dn", "Page"),
            ("Enter", "Inspect"),
            ("T", "Trust"),
            ("F", "Filter"),
            ("Tab", "View"),
            ("/", "Search"),
            ("E", "Engine"),
            ("Space", "Pause"),
            ("Q", "Quit"),
        ]

    pills = Text()
    for i, (key, desc) in enumerate(hints):
        if i:
            pills.append(" ")
        pills.append(f" {key} ", style=f"bold {C_TEXT} on {C_BORDER_BRIGHT}")
        pills.append(f" {desc} ", style=f"{C_DIM} on {C_BG_PANEL}")

    pos = (
        f"[{min(state.selected_idx + 1, total_items)}/{total_items}] "
        if total_items
        else "[0/0] "
    )
    status = Text()
    status.append(pos, style=f"bold {C_CYAN}")
    if state.flash_message:
        status.append(state.flash_message, style=f"bold {C_LOCKED}")
    else:
        status.append(
            "Ready — press E to switch engine, / to search, g/G for top/bottom, Q to quit",
            style=C_DIM,
        )

    return Group(pills, status)


def build_dashboard(
    connections: list[dict],
    *,
    state: TuiState | None = None,
    history_records: list[dict] | None = None,
    trusted_processes: set[str] | None = None,
    terminal_height: int = 32,
    terminal_width: int = 120,
    interval: float = 1.0,
    engine_name: str = "python",
    scan_ms: float = 0.0,
    engine_transition_from: str = "",
    engine_transition_progress: float = 1.0,
    error_message: str | None = None,
) -> Group:
    """Renders the Beacon TUI dashboard."""
    active_state = state or TuiState()
    trusted_set = trusted_processes or set()
    trusted_sorted = sorted(trusted_set)

    inspector_visible = active_state.inspector_open and active_state.view != "whitelist"
    reserved_lines = 13
    if inspector_visible:
        reserved_lines += 6
    if error_message:
        reserved_lines += 3
    if active_state.view == "whitelist":
        reserved_lines += 1

    max_rows = max(4, terminal_height - reserved_lines)

    subtitle: Text | None = None

    if active_state.view == "history":
        visible_rows = filter_history(history_records or [], active_state)
        total_items = len(visible_rows)
        active_state.selected_idx = max(
            0, min(active_state.selected_idx, max(0, total_items - 1))
        )
        body_panel = _build_history_table(visible_rows, active_state, max_rows)
        selected_item = (
            visible_rows[active_state.selected_idx] if visible_rows else None
        )
    elif active_state.view == "whitelist":
        visible_whitelist = filter_whitelist(trusted_sorted, active_state)
        total_items = len(visible_whitelist)
        active_state.selected_idx = max(
            0, min(active_state.selected_idx, max(0, total_items - 1))
        )
        subtitle = Text(
            "~/.beacon/whitelist.json  ·  Press [T] to remove selected process from trusted list",
            style=C_DIM,
        )
        body_panel = _build_whitelist_table(visible_whitelist, active_state, max_rows)
        selected_item = None
    else:
        visible_rows = filter_connections(connections, active_state)
        total_items = len(visible_rows)
        active_state.selected_idx = max(
            0, min(active_state.selected_idx, max(0, total_items - 1))
        )
        body_panel = _build_live_table(visible_rows, active_state, max_rows)
        selected_item = (
            visible_rows[active_state.selected_idx] if visible_rows else None
        )

    renderables = [
        _build_header_panel(
            connections,
            active_state,
            interval=interval,
            engine_name=engine_name,
            scan_ms=scan_ms,
            engine_transition_from=engine_transition_from,
            engine_transition_progress=engine_transition_progress,
            terminal_width=terminal_width,
        ),
        _build_filter_bar(active_state, terminal_width=terminal_width),
    ]
    if error_message:
        renderables.append(_build_error_banner(error_message))
    if subtitle is not None:
        renderables.append(subtitle)
    renderables.append(body_panel)
    if inspector_visible:
        renderables.append(_build_inspector(selected_item, trusted_set))
    renderables.append(_build_footer(active_state, total_items, terminal_width))

    return Group(*renderables)


def print_connections_table(
    connections: list[dict],
    console: Console,
    *,
    engine_name: str = "python",
    scan_ms: float = 0.0,
    error_message: str | None = None,
) -> None:
    if error_message:
        console.print(f"[bold red]⚠ {error_message}[/]")
    if not connections:
        if not error_message:
            console.print("[yellow]No active outbound connections found.[/]")
        return

    accent = C_RUST_ACCENT if engine_name == "rust" else C_CYAN
    title = (
        f"Beacon Active Outbound Connections "
        f"([{accent}]{engine_name}[/], {scan_ms:.2f}ms)"
    )
    table = Table(
        title=title,
        box=box.SIMPLE_HEAD,
        header_style=f"bold {C_CYAN}",
    )
    table.add_column("PID", justify="right", style=C_DIM, min_width=6, no_wrap=True)
    table.add_column(
        "Process", style=f"bold {C_TEXT}", no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Remote Target", style=C_CYAN, ratio=1, no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Sockets", justify="center", style=C_DIM, min_width=7, no_wrap=True
    )
    table.add_column("State", style=C_DIM, min_width=11, no_wrap=True)
    table.add_column("Signal", min_width=14, no_wrap=True)

    for item in connections:
        provider = f" [{item['provider']}]" if item.get("provider") else ""
        host = item.get("hostname") or item["remote_ip"]
        if host != item["remote_ip"]:
            target = (
                f"{host}{provider} [dim]({item['remote_ip']}:{item['remote_port']})[/]"
            )
        else:
            target = f"{item['remote_ip']}:{item['remote_port']}{provider}"

        table.add_row(
            str(item.get("pid", "-")),
            item["process"],
            target,
            f"x{item.get('count', 1)}",
            item.get("status", "-"),
            _signal_badge(item.get("signal", "STANDBY")),
        )

    console.print(table)


def print_history_table(records: list[dict], console: Console) -> None:
    if not records:
        console.print(
            "[yellow]No connection history found yet. Run `beacon` first to collect telemetry.[/]"
        )
        return

    table = Table(
        title="Beacon Connection History (UTC)",
        box=box.SIMPLE_HEAD,
        header_style=f"bold {C_CYAN}",
    )

    table.add_column(
        "Process", style=f"bold {C_TEXT}", no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Remote Target", style=C_CYAN, ratio=1, no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Hits", justify="right", style=C_PORT_DRIFT, min_width=5, no_wrap=True
    )
    table.add_column("First Seen", style=C_DIM, min_width=19, no_wrap=True)
    table.add_column("Last Seen", min_width=19, no_wrap=True)
    table.add_column("Signal", min_width=14, no_wrap=True)

    for row in records:
        provider_name = NetworkMonitor.get_provider(row["hostname"])
        provider = f" ({provider_name})" if provider_name else ""
        if row["hostname"] != row["remote_ip"]:
            target = f"{row['hostname']}{provider} [dim]({row['remote_ip']}:{row['remote_port']})[/]"
        else:
            target = f"{row['remote_ip']}:{row['remote_port']}"

        table.add_row(
            row["process"],
            target,
            str(row["hit_count"]),
            row["first_seen"],
            row["last_seen"],
            _signal_badge(row["signal_level"]),
        )

    console.print(table)
