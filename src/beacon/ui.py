from __future__ import annotations

from dataclasses import dataclass

from rich import box
from rich.console import Console, Group
from rich.panel import Panel
from rich.table import Table
from rich.text import Text

from beacon import __version__
from beacon.monitor import NetworkMonitor

ROAST_ORDER = ("ALL", "BURNT", "CRISPY", "SIZZLING", "RAW")

# Палітра з макета (index.html)
C_BG_TERM = "#0c0e14"
C_BG_PANEL = "#11141d"
C_BG_SEL = "#1c2333"
C_BORDER_DIM = "#262d3d"
C_BORDER_BRIGHT = "#3d4861"
C_ACCENT = "#58a6ff"
C_TEXT = "#e6edf3"
C_DIM = "#7d8590"
C_BURNT = "#ff5555"
C_CRISPY = "#f1fa8c"
C_SIZZLING = "#50fa7b"
C_RAW = "#8b949e"
C_CYAN = "#8be9fd"
C_PURPLE = "#bd93f9"

ROAST_COLORS = {
    "BURNT": C_BURNT,
    "CRISPY": C_CRISPY,
    "SIZZLING": C_SIZZLING,
    "RAW": C_RAW,
}

NON_TRUSTABLE_PROCESSES = {"system / unknown", ""}


@dataclass
class TuiState:
    view: str = "live"          # "live" | "history" | "whitelist"
    selected_idx: int = 0
    roast_filter: str = "ALL"
    search_query: str = ""
    search_active: bool = False
    inspector_open: bool = False
    paused: bool = False
    flash_message: str = ""
    flash_expires_at: float = 0.0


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
        if state.roast_filter != "ALL" and item.get("roast") != state.roast_filter:
            continue
        if query:
            haystack = " ".join(
                str(item.get(field, ""))
                for field in ("process", "remote_ip", "hostname", "provider", "remote_port")
            ).lower()
            if query not in haystack:
                continue
        filtered.append(item)
    return filtered


def filter_history(records: list[dict], state: TuiState) -> list[dict]:
    query = state.search_query.strip().lower()
    filtered: list[dict] = []
    for row in records:
        if state.roast_filter != "ALL" and row.get("roast_level") != state.roast_filter:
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


def _roast_badge(level: str) -> Text:
    return Text(f"● {level}", style=f"bold {ROAST_COLORS.get(level, C_RAW)}")


def _append_kpi(text: Text, label: str, value: int, color: str) -> None:
    text.append(f"{label}: ", style=C_DIM)
    text.append(str(value), style=f"bold {color}")
    text.append("   ")


def _build_header_panel(connections: list[dict], state: TuiState, interval: float = 1.0) -> Panel:
    counts = {"BURNT": 0, "CRISPY": 0, "SIZZLING": 0, "RAW": 0}
    total_sockets = 0
    for item in connections:
        sockets = int(item.get("count", 1))
        total_sockets += sockets
        roast = item.get("roast", "RAW")
        if roast in counts:
            counts[roast] += sockets

    brand = Text()
    brand.append("🥓 BEACON ", style=f"bold {C_TEXT}")
    brand.append(f" v{__version__} ", style=f"bold {C_BG_TERM} on {C_SIZZLING}")

    tabs = [
        ("live", "1", "LIVE RADAR"),
        ("history", "2", "HISTORY DB"),
        ("whitelist", "3", "WHITELIST"),
    ]
    tab_panels = []
    for view_id, num, label in tabs:
        is_active = state.view == view_id
        color = C_CYAN if is_active else C_DIM
        tab_panels.append(
            Panel(
                Text(f"[{num}] {label}", style=f"bold {color}" if is_active else color),
                box=box.SQUARE,
                border_style=C_CYAN if is_active else C_BORDER_DIM,
                padding=(0, 1),
                expand=False,
            )
        )

    nav = Table.grid(padding=(0, 2))
    nav.add_column(no_wrap=True, vertical="middle")
    for _ in tab_panels:
        nav.add_column(no_wrap=True, vertical="middle")
    nav.add_row(brand, *tab_panels)

    stats = Text()
    _append_kpi(stats, "SOCKETS", total_sockets, C_TEXT)
    _append_kpi(stats, "BURNT", counts["BURNT"], C_BURNT)
    _append_kpi(stats, "CRISPY", counts["CRISPY"], C_CRISPY)
    _append_kpi(stats, "SIZZLING", counts["SIZZLING"], C_SIZZLING)
    _append_kpi(stats, "RAW", counts["RAW"], C_RAW)
    if state.paused:
        stats.append("❚❚ PAUSED", style=f"bold {C_BG_TERM} on {C_CRISPY}")
    else:
        stats.append(f"● LIVE {interval:.1f}s", style=f"bold {C_SIZZLING}")

    return Panel(
        Group(nav, stats),
        title=f"[bold {C_CYAN}]BEACON // OUTBOUND PROCESS RADAR[/]",
        title_align="left",
        box=box.SQUARE,
        border_style=C_BORDER_BRIGHT,
        padding=(0, 1),
    )


def _build_filter_bar(state: TuiState) -> Panel:
    grid = Table.grid(expand=True)
    grid.add_column(ratio=3, no_wrap=True)
    grid.add_column(ratio=2, justify="right", no_wrap=True)

    filters = Text()
    filters.append("FILTER [F]: ", style=C_DIM)
    for level in ROAST_ORDER:
        if state.roast_filter == level:
            filters.append(f" {level} ", style=f"bold {C_TEXT} on {C_BG_SEL}")
        else:
            filters.append(f" {level} ", style=C_DIM)
        filters.append("  ")

    search = Text()
    if state.search_active:
        search.append(f" / {state.search_query}▌ ", style=f"bold {C_CRISPY} on {C_BG_SEL}")
    elif state.search_query:
        search.append(f" / {state.search_query} ", style=f"bold {C_CYAN} on {C_BG_SEL}")
    else:
        search.append(
            " / Press '/' to filter by process, IP, host... ",
            style=f"{C_DIM} on {C_BG_TERM}",
        )

    grid.add_row(filters, search)
    return Panel(
        grid,
        box=box.SQUARE,
        border_style=C_CYAN if state.search_active else C_BORDER_DIM,
        padding=(0, 1),
    )


def _render_table(
    cols: list[tuple[str, dict]],
    rows: list[tuple[bool, list]],
    empty_msg: str,
) -> Panel:
    """Одна Table на всі рядки: спільна сітка, тому колонки не розʼїжджаються."""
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

    return Panel(table, box=box.SQUARE, border_style=C_BORDER_BRIGHT, padding=(0, 0))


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
        ("PROCESS", {"ratio": 2, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 4, "no_wrap": True, "overflow": "ellipsis"}),
        ("SOCKETS", {"justify": "center", "width": 9, "no_wrap": True}),
        ("STATE", {"width": 13, "no_wrap": True}),
        ("ROAST", {"width": 13, "no_wrap": True}),
    ]

    if not rows:
        return _render_table(cols, [], "No matching active connections")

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
                    _roast_badge(item["roast"]),
                ],
            )
        )

    return _render_table(cols, rendered, "No matching active connections")


def _build_history_table(rows: list[dict], state: TuiState, max_rows: int) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("PROCESS", {"ratio": 2, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 4, "no_wrap": True, "overflow": "ellipsis"}),
        ("HITS", {"justify": "right", "width": 7, "no_wrap": True}),
        ("FIRST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("LAST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("ROAST", {"width": 13, "no_wrap": True}),
    ]

    if not rows:
        return _render_table(cols, [], "No matching history records")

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
                    Text(str(row["hit_count"]), style=C_CRISPY),
                    Text(row["first_seen"], style=C_DIM),
                    Text(row["last_seen"], style=C_TEXT),
                    _roast_badge(row["roast_level"]),
                ],
            )
        )

    return _render_table(cols, rendered, "No matching history records")


def _build_whitelist_table(trusted_list: list[str], state: TuiState, max_rows: int) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("#", {"justify": "right", "width": 5, "no_wrap": True}),
        ("TRUSTED PROCESS", {"ratio": 3, "no_wrap": True, "overflow": "ellipsis"}),
        ("POLICY", {"ratio": 2, "no_wrap": True, "overflow": "ellipsis"}),
    ]

    if not trusted_list:
        return _render_table(cols, [], "Whitelist is empty")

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
                    Text(trusted_list[idx], style=f"bold {C_SIZZLING}"),
                    Text("SIZZLING (80/443/53) · CRISPY (Other)", style=C_RAW),
                ],
            )
        )

    return _render_table(cols, rendered, "Whitelist is empty")


def _build_inspector(selected_item: dict | None, trusted_set: set[str]) -> Panel:
    if not selected_item:
        return Panel(
            Text("No row selected. Use ↑/↓ to highlight a connection and press Enter to inspect.", style=C_DIM),
            title=f"[bold {C_CYAN}]SOCKET INSPECTOR[/]",
            box=box.SQUARE,
            border_style=C_BORDER_BRIGHT,
            padding=(0, 1),
        )

    proc = selected_item.get("process", "Unknown")
    pid = selected_item.get("pid", "-")
    exe_path = selected_item.get("exe_path") or "Unavailable (insufficient privileges or system process)"
    remote_ip = selected_item.get("remote_ip", "-")
    remote_port = selected_item.get("remote_port", "-")
    hostname = selected_item.get("hostname", remote_ip)
    provider = selected_item.get("provider") or NetworkMonitor.get_provider(hostname) or "Unidentified"
    local_ports = selected_item.get("local_ports") or []
    local_ports_str = ", ".join(str(p) for p in local_ports[:8]) if local_ports else "N/A"
    if len(local_ports) > 8:
        local_ports_str += f" (+{len(local_ports) - 8} more)"
    first_seen = selected_item.get("first_seen") or "Current session"
    trusted = proc.strip().lower() in trusted_set

    grid = Table.grid(expand=True, padding=(0, 2))
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")

    policy = (
        Text.assemble(("TRUSTED", f"bold {C_SIZZLING}"), (" (Press T to untrust)", C_DIM))
        if trusted
        else Text.assemble(("UNTRUSTED", f"bold {C_BURNT}"), (" (Press T to trust)", C_DIM))
    )

    grid.add_row(
        "Process:",
        Text.assemble((proc, "bold"), (f" (PID {pid})", C_DIM)),
        "Policy:",
        policy,
    )
    grid.add_row("Executable:", exe_path, "Provider:", Text(provider, style=C_ACCENT))
    grid.add_row("Remote:", f"{hostname} ({remote_ip}:{remote_port})", "First Seen:", first_seen)
    grid.add_row(
        "Local Ports:",
        local_ports_str,
        "Sockets:",
        str(selected_item.get("count", selected_item.get("hit_count", 1))),
    )

    return Panel(
        grid,
        title=f"[bold {C_CYAN}]SOCKET INSPECTOR[/] [{C_DIM}](Enter/Esc to close)[/]",
        box=box.SQUARE,
        border_style=C_CYAN,
        padding=(0, 1),
    )


def _build_footer(state: TuiState, total_items: int) -> Group:
    hints = [
        ("↑/↓", "Select"),
        ("Enter", "Inspect"),
        ("T", "Trust/Untrust"),
        ("F", "Filter"),
        ("Tab", "Switch View"),
        ("/", "Search"),
        ("Space", "Pause"),
    ]

    pills = Text()
    for i, (key, desc) in enumerate(hints):
        if i:
            pills.append(" ")
        pills.append(f" {key} ", style=f"bold {C_TEXT} on {C_BORDER_BRIGHT}")
        pills.append(f" {desc} ", style=f"{C_DIM} on {C_BG_PANEL}")

    pos = f"[{min(state.selected_idx + 1, total_items)}/{total_items}] " if total_items else "[0/0] "
    status = Text()
    status.append(pos, style=f"bold {C_CYAN}")
    if state.flash_message:
        status.append(state.flash_message, style=f"bold {C_SIZZLING}")
    else:
        status.append(
            "Use ↑/↓ to navigate, Enter to inspect, or '/' to search",
            style=f"bold {C_SIZZLING}",
        )

    return Group(pills, status)


def build_dashboard(
    connections: list[dict],
    *,
    state: TuiState | None = None,
    history_records: list[dict] | None = None,
    trusted_processes: set[str] | None = None,
    terminal_height: int = 32,
    interval: float = 1.0,
) -> Group:
    """Рендерить TUI Beacon у вигляді макета з index.html."""
    active_state = state or TuiState()
    trusted_set = trusted_processes or set()
    trusted_sorted = sorted(trusted_set)

    inspector_visible = active_state.inspector_open and active_state.view != "whitelist"
    reserved_lines = 24 if inspector_visible else 17
    max_rows = max(3, (terminal_height - reserved_lines) // 2)

    subtitle: Text | None = None

    if active_state.view == "history":
        visible_rows = filter_history(history_records or [], active_state)
        total_items = len(visible_rows)
        active_state.selected_idx = max(0, min(active_state.selected_idx, max(0, total_items - 1)))
        body_panel = _build_history_table(visible_rows, active_state, max_rows)
        selected_item = visible_rows[active_state.selected_idx] if visible_rows else None
    elif active_state.view == "whitelist":
        visible_whitelist = filter_whitelist(trusted_sorted, active_state)
        total_items = len(visible_whitelist)
        active_state.selected_idx = max(0, min(active_state.selected_idx, max(0, total_items - 1)))
        subtitle = Text(
            "~/.beacon/whitelist.json — Press T or click to remove process from trusted list",
            style=C_DIM,
        )
        body_panel = _build_whitelist_table(visible_whitelist, active_state, max_rows)
        selected_item = None
    else:
        visible_rows = filter_connections(connections, active_state)
        total_items = len(visible_rows)
        active_state.selected_idx = max(0, min(active_state.selected_idx, max(0, total_items - 1)))
        body_panel = _build_live_table(visible_rows, active_state, max_rows)
        selected_item = visible_rows[active_state.selected_idx] if visible_rows else None

    renderables = [
        _build_header_panel(connections, active_state, interval=interval),
        _build_filter_bar(active_state),
    ]
    if subtitle is not None:
        renderables.append(subtitle)
    renderables.append(body_panel)
    if inspector_visible:
        renderables.append(_build_inspector(selected_item, trusted_set))
    renderables.append(_build_footer(active_state, total_items))

    return Group(*renderables)


def print_history_table(records: list[dict], console: Console) -> None:
    """Друкує історію підключень з SQLite."""
    if not records:
        console.print("[yellow]No connection history found yet. Run `beacon` first to collect telemetry.[/]")
        return

    table = Table(
        title="Beacon Connection History (UTC)",
        box=box.SIMPLE_HEAD,
        header_style=f"bold {C_CYAN}",
    )

    table.add_column("Process", style=f"bold {C_TEXT}", no_wrap=True, overflow="ellipsis")
    table.add_column("Remote Target", style=C_CYAN, ratio=1, no_wrap=True, overflow="ellipsis")
    table.add_column("Hits", justify="right", style=C_CRISPY, min_width=5, no_wrap=True)
    table.add_column("First Seen", style=C_DIM, min_width=19, no_wrap=True)
    table.add_column("Last Seen", min_width=19, no_wrap=True)
    table.add_column("Roast Level", min_width=14, no_wrap=True)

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
            _roast_badge(row["roast_level"]),
        )

    console.print(table)