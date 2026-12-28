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
SPARK_CHARS = "▁▂▃▄▅▆▇█"

# Flagship Studio Dark palette (aligned with Beacon Desktop v1.0.0)
C_BG_TERM = "#0E0F12"
C_BG_PANEL = "#14161C"
C_BG_CARD = "#191B22"
C_BG_SEL = "#1C2638"
C_BORDER_DIM = "#212530"
C_BORDER_BRIGHT = "#2F3545"
C_ACCENT = "#4B89FF"
C_ACCENT_SOFT = "#7CB0FF"
C_TEXT = "#F5F6F8"
C_SECONDARY = "#9CA3B0"
C_DIM = "#6B7280"
C_UNKNOWN = "#D96B6B"
C_PORT_DRIFT = "#E5A23C"
C_LOCKED = "#42C987"
C_STANDBY = "#8B93A4"
C_CYAN = "#60A5FA"
C_PURPLE = "#A78BFA"
C_RUST_ACCENT = "#F97316"
C_RUST_SECONDARY = "#FBBF24"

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
                    "status",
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
    return f"[{C_SECONDARY}]{start + 1}–{end} of {total}{suffix}[/]"


def _signal_badge(level: str) -> Text:
    color = SIGNAL_COLORS.get(level, C_STANDBY)
    return Text.assemble(("● ", color), (level, f"bold {color}"))


def _append_kpi(
    text: Text, label: str, value: int, color: str, dot: bool = True
) -> None:
    if dot:
        text.append("● ", style=color)
    text.append(f"{label} ", style=C_SECONDARY)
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
    engine_secondary = C_RUST_SECONDARY if engine_name == "rust" else C_ACCENT_SOFT
    if engine_transition_from and engine_transition_progress < 1.0:
        old_accent = C_RUST_ACCENT if engine_transition_from == "rust" else C_ACCENT
        old_secondary = (
            C_RUST_SECONDARY if engine_transition_from == "rust" else C_ACCENT_SOFT
        )
        progress = max(0.0, min(1.0, engine_transition_progress))
        progress = 0.5 - 0.5 * math.cos(progress * math.pi)
        engine_accent = _mix_hex(old_accent, engine_accent, progress)
        engine_secondary = _mix_hex(old_secondary, engine_secondary, progress)
    return engine_accent, engine_secondary


def _render_sparkline(values: list[int], width: int, color: str) -> Text:
    if width <= 0:
        return Text()
    samples = values[-width:] if values else [0]
    padded = ([0] * max(0, width - len(samples))) + samples
    peak = max(max(padded), 1)
    chars = []
    for val in padded:
        if val <= 0:
            chars.append("▁")
        else:
            idx = min(len(SPARK_CHARS) - 1, max(1, round((val / peak) * (len(SPARK_CHARS) - 1))))
            chars.append(SPARK_CHARS[idx])
    return Text("".join(chars), style=color)


def _render_distribution_bar(counts: dict[str, int], width: int) -> Text:
    total = sum(counts.values())
    if width <= 0:
        return Text()
    if total <= 0:
        return Text("─" * width, style=C_BORDER_BRIGHT)

    bar = Text()
    order = (
        ("UNKNOWN", C_UNKNOWN),
        ("PORT-DRIFT", C_PORT_DRIFT),
        ("LOCKED", C_LOCKED),
        ("STANDBY", C_STANDBY),
    )
    used = 0
    non_zero = [(k, c) for k, c in order if counts.get(k, 0) > 0]
    for i, (key, color) in enumerate(non_zero):
        if i == len(non_zero) - 1:
            seg = max(1, width - used)
        else:
            seg = max(1, round((counts[key] / total) * width))
            remaining_needed = len(non_zero) - i - 1
            seg = min(seg, max(1, width - used - remaining_needed))
        bar.append("━" * seg, style=color)
        used += seg
        if used >= width:
            break
    if used < width:
        bar.append("─" * (width - used), style=C_BORDER_DIM)
    return bar


def _build_header_panel(
    connections: list[dict],
    state: TuiState,
    interval: float = 1.0,
    engine_name: str = "python",
    scan_ms: float = 0.0,
    engine_transition_from: str = "",
    engine_transition_progress: float = 1.0,
    terminal_width: int = 120,
    activity_history: list[int] | None = None,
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
    left.append(" ◉ BEACON ", style=f"bold {C_BG_TERM} on {engine_accent}")
    left.append(f" v{__version__} ", style=f"bold {engine_secondary}")
    left.append("  ")

    tabs = [
        ("live", "1", "Live" if terminal_width < 94 else "Live Radar"),
        ("history", "2", "History"),
        ("whitelist", "3", "Trust" if terminal_width < 94 else "Trust Ledger"),
    ]
    for i, (view_id, num, label) in enumerate(tabs):
        if i:
            left.append(" ")
        is_active = state.view == view_id
        if is_active:
            left.append(f" {num} · {label} ", style=f"bold {C_TEXT} on {C_BG_SEL}")
        else:
            left.append(f" {num} {label} ", style=f"{C_SECONDARY} on {C_BG_PANEL}")

    right = Text()
    engine_badge = f" {engine_name.upper()}"
    if scan_ms > 0:
        engine_badge += f" · {scan_ms:.1f}ms"
    engine_badge += " "
    right.append(engine_badge, style=f"bold {engine_accent} on {C_BG_CARD}")
    right.append(" ")
    if state.paused:
        right.append(" ❚❚ PAUSED ", style=f"bold {C_BG_TERM} on {C_PORT_DRIFT}")
    else:
        right.append(f" ● LIVE {interval:.1f}s ", style=f"bold {C_LOCKED} on {C_BG_CARD}")

    top_row.add_row(left, right)

    telemetry_row = Table.grid(expand=True)
    telemetry_row.add_column(ratio=1, no_wrap=True, overflow="ellipsis")
    telemetry_row.add_column(justify="right", no_wrap=True)

    stats = Text()
    _append_kpi(stats, "Sockets", total_sockets, C_TEXT, dot=False)
    _append_kpi(stats, "Review", counts["UNKNOWN"], C_UNKNOWN)
    _append_kpi(stats, "Drift", counts["PORT-DRIFT"], C_PORT_DRIFT)
    _append_kpi(stats, "Trusted", counts["LOCKED"], C_LOCKED)
    _append_kpi(stats, "Standby", counts["STANDBY"], C_STANDBY)

    viz = Text()
    if terminal_width >= 100:
        spark_w = 20 if terminal_width >= 122 else 12
        bar_w = 14 if terminal_width >= 122 else 10
        viz.append("Trace ", style=C_DIM)
        viz.append_text(
            _render_sparkline(activity_history or [total_sockets], spark_w, engine_secondary)
        )
        viz.append("   ")
        viz.append_text(_render_distribution_bar(counts, bar_w))
    elif terminal_width >= 82:
        viz.append_text(_render_distribution_bar(counts, 10))

    telemetry_row.add_row(stats, viz)

    return Panel(
        Group(top_row, telemetry_row),
        box=box.ROUNDED,
        border_style=C_BORDER_BRIGHT,
        padding=(0, 1),
    )


def _build_filter_bar(
    state: TuiState,
    terminal_width: int = 120,
    matched_count: int | None = None,
) -> Panel:
    grid = Table.grid(expand=True)
    grid.add_column(no_wrap=True, overflow="ellipsis")
    grid.add_column(justify="right", no_wrap=True)

    filters = Text()
    filters.append("SIGNAL ", style=f"bold {C_DIM}")
    for level in SIGNAL_ORDER:
        dot_color = SIGNAL_COLORS.get(level, C_ACCENT)
        if state.signal_filter == level:
            filters.append(f" ● {level} ", style=f"bold {C_TEXT} on {C_BG_SEL}")
        else:
            filters.append(" · ", style=C_DIM)
            filters.append("●", style=dot_color)
            filters.append(f" {level}", style=C_SECONDARY)

    search = Text()
    if state.search_active:
        search.append(
            f" / {state.search_query}▌ ", style=f"bold {C_PORT_DRIFT} on {C_BG_SEL}"
        )
    elif state.search_query:
        suffix = f" ({matched_count})" if matched_count is not None else ""
        search.append(
            f" / {state.search_query}{suffix} ",
            style=f"bold {C_ACCENT_SOFT} on {C_BG_SEL}",
        )
    else:
        placeholder = (
            " / search... "
            if terminal_width < 118
            else " / Search processes, sockets, endpoints... "
        )
        search.append(placeholder, style=f"{C_DIM} on {C_BG_PANEL}")

    grid.add_row(filters, search)
    return Panel(
        grid,
        box=box.ROUNDED,
        border_style=C_ACCENT if state.search_active else C_BORDER_DIM,
        padding=(0, 1),
    )


def _build_error_banner(error_message: str) -> Panel:
    return Panel(
        Text(f"⚠  {error_message}", style=f"bold {C_UNKNOWN}"),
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
        box=box.SIMPLE_HEAD,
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
        cells[min(1, len(cols) - 1)] = Text(empty_msg, style=C_SECONDARY)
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
    text.append(host, style=C_TEXT)
    text.append(f":{item['remote_port']}", style=C_SECONDARY)
    if item.get("provider"):
        text.append(f" [{item['provider']}]", style=C_ACCENT_SOFT)
    return text


def _build_live_table(rows: list[dict], state: TuiState, max_rows: int) -> Panel:
    cols = [
        ("", {"width": 2, "no_wrap": True}),
        ("PID", {"justify": "right", "width": 7, "no_wrap": True}),
        ("PROCESS", {"ratio": 2, "min_width": 18, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 3, "no_wrap": True, "overflow": "ellipsis"}),
        ("SOCKETS", {"justify": "center", "width": 8, "no_wrap": True}),
        ("STATE", {"width": 13, "no_wrap": True}),
        ("SIGNAL", {"width": 14, "no_wrap": True}),
    ]
    title = f"[bold {C_TEXT}]Connections[/] [{C_SECONDARY}]({len(rows)})[/]"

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
                    Text("▌", style=f"bold {C_ACCENT}") if is_selected else Text(""),
                    Text(str(item["pid"]), style=C_DIM),
                    Text(item["process"], style=f"bold {C_TEXT}"),
                    _target_text(item),
                    Text(f"×{item['count']}", style=C_SECONDARY),
                    Text(item["status"], style=C_SECONDARY),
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
        ("PROCESS", {"ratio": 2, "min_width": 18, "no_wrap": True, "overflow": "ellipsis"}),
        ("REMOTE TARGET", {"ratio": 3, "no_wrap": True, "overflow": "ellipsis"}),
        ("HITS", {"justify": "right", "width": 7, "no_wrap": True}),
        ("FIRST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("LAST SEEN (UTC)", {"width": 19, "no_wrap": True}),
        ("SIGNAL", {"width": 14, "no_wrap": True}),
    ]
    title = f"[bold {C_TEXT}]Connection History[/] [{C_SECONDARY}]({len(rows)})[/]"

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
                    Text("▌", style=f"bold {C_ACCENT}") if is_selected else Text(""),
                    Text(row["process"], style=f"bold {C_TEXT}"),
                    _target_text(target_item),
                    Text(str(row["hit_count"]), style=C_PORT_DRIFT),
                    Text(row["first_seen"], style=C_DIM),
                    Text(row["last_seen"], style=C_SECONDARY),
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
    title = f"[bold {C_TEXT}]Trust Ledger[/] [{C_SECONDARY}]({len(trusted_list)})[/]"

    if not trusted_list:
        return _render_table(cols, [], "Trust ledger is empty", title=title)

    start, end = _visible_slice(len(trusted_list), state.selected_idx, max_rows)
    rendered: list[tuple[bool, list]] = []
    for idx in range(start, end):
        is_selected = idx == state.selected_idx
        rendered.append(
            (
                is_selected,
                [
                    Text("▌", style=f"bold {C_ACCENT}") if is_selected else Text(""),
                    Text(str(idx + 1), style=C_DIM),
                    Text(trusted_list[idx], style=f"bold {C_LOCKED}"),
                    Text("LOCKED (80/443/53) · PORT-DRIFT (Other)", style=C_SECONDARY),
                ],
            )
        )

    return _render_table(
        cols,
        rendered,
        "Trust ledger is empty",
        title=title,
        subtitle=_scroll_subtitle(len(trusted_list), start, end),
    )


def _build_inspector(selected_item: dict | None, trusted_set: set[str]) -> Panel:
    if not selected_item:
        return Panel(
            Text(
                "No row selected. Use ↑/↓ to highlight a connection and press Enter to inspect.",
                style=C_SECONDARY,
            ),
            title=f"[bold {C_ACCENT_SOFT}]Inspector[/]",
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
    reason = selected_item.get("signal_reason") or ""
    trusted = proc.strip().lower() in trusted_set

    grid = Table.grid(expand=True, padding=(0, 2))
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")
    grid.add_column(style=C_DIM, width=13, no_wrap=True)
    grid.add_column(style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis")

    policy = (
        Text.assemble(("TRUSTED", f"bold {C_LOCKED}"), ("  (T to remove)", C_DIM))
        if trusted
        else Text.assemble(("UNTRUSTED", f"bold {C_UNKNOWN}"), ("  (T to trust)", C_DIM))
    )

    signal_cell = Text.assemble(_signal_badge(signal), (f"  ·  {status}", C_SECONDARY))
    remote_cell = (
        Text.assemble((hostname, C_TEXT), (f" ({remote_ip}:{remote_port})", C_SECONDARY))
        if hostname != remote_ip
        else Text.assemble((str(remote_ip), C_TEXT), (f":{remote_port}", C_SECONDARY))
    )

    grid.add_row(
        "Process",
        Text.assemble((proc, "bold"), (f"  PID {pid}", C_SECONDARY)),
        "Signal",
        signal_cell,
    )
    grid.add_row(
        "Executable",
        Text(exe_path, style=C_SECONDARY),
        "Policy",
        policy,
    )
    grid.add_row(
        "Remote",
        remote_cell,
        "Provider",
        Text(provider, style=f"bold {C_ACCENT_SOFT}"),
    )
    grid.add_row(
        "Local Ports",
        Text(local_ports_str, style=C_SECONDARY),
        "First Seen",
        Text.assemble(
            (first_seen, C_TEXT),
            (
                f"  (×{selected_item.get('count', selected_item.get('hit_count', 1))})",
                C_SECONDARY,
            ),
        ),
    )
    if reason:
        grid.add_row(
            "Reason",
            Text(reason, style=C_SECONDARY),
            "",
            Text(""),
        )

    return Panel(
        grid,
        title=f"[bold {C_ACCENT_SOFT}]Inspector[/] [{C_DIM}](Enter/Esc to close)[/]",
        title_align="left",
        box=box.ROUNDED,
        border_style=C_ACCENT,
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
        pills.append(f" {desc} ", style=f"{C_SECONDARY} on {C_BG_PANEL}")

    pos = (
        f"[{min(state.selected_idx + 1, total_items)}/{total_items}] "
        if total_items
        else "[0/0] "
    )
    status = Text()
    status.append(pos, style=f"bold {C_ACCENT_SOFT}")
    if state.flash_message:
        status.append(state.flash_message, style=f"bold {C_LOCKED}")
    else:
        status.append(
            "Ready · E switch engine · / search · g/G top/bottom · Q quit",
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
    activity_history: list[int] | None = None,
) -> Group:
    """Renders the Beacon TUI dashboard in Flagship Studio Dark."""
    active_state = state or TuiState()
    trusted_set = trusted_processes or set()
    trusted_sorted = sorted(trusted_set)

    inspector_visible = active_state.inspector_open and active_state.view != "whitelist"
    reserved_lines = 13
    if inspector_visible:
        reserved_lines += 7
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
            activity_history=activity_history,
        ),
        _build_filter_bar(
            active_state,
            terminal_width=terminal_width,
            matched_count=total_items if active_state.search_query else None,
        ),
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
        console.print(f"[bold {C_UNKNOWN}]⚠ {error_message}[/]")
    if not connections:
        if not error_message:
            console.print(f"[{C_PORT_DRIFT}]No active outbound connections found.[/]")
        return

    accent = C_RUST_ACCENT if engine_name == "rust" else C_ACCENT
    title = (
        f"[bold {C_TEXT}]Beacon Active Outbound Connections[/] "
        f"[{C_SECONDARY}]([{accent}]{engine_name}[/], {scan_ms:.2f}ms)[/]"
    )
    table = Table(
        title=title,
        box=box.SIMPLE_HEAD,
        header_style=f"bold {C_ACCENT_SOFT}",
        border_style=C_BORDER_BRIGHT,
    )
    table.add_column("PID", justify="right", style=C_DIM, min_width=6, no_wrap=True)
    table.add_column(
        "Process", style=f"bold {C_TEXT}", no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Remote Target", style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Sockets", justify="center", style=C_SECONDARY, min_width=7, no_wrap=True
    )
    table.add_column("State", style=C_SECONDARY, min_width=11, no_wrap=True)
    table.add_column("Signal", min_width=14, no_wrap=True)

    for item in connections:
        provider = f" [{C_ACCENT_SOFT}][{item['provider']}][/]" if item.get("provider") else ""
        host = item.get("hostname") or item["remote_ip"]
        if host != item["remote_ip"]:
            target = (
                f"{host}{provider} [{C_DIM}]({item['remote_ip']}:{item['remote_port']})[/]"
            )
        else:
            target = f"{item['remote_ip']}:{item['remote_port']}{provider}"

        table.add_row(
            str(item.get("pid", "-")),
            item["process"],
            target,
            f"×{item.get('count', 1)}",
            item.get("status", "-"),
            _signal_badge(item.get("signal", "STANDBY")),
        )

    console.print(table)


def print_history_table(records: list[dict], console: Console) -> None:
    if not records:
        console.print(
            f"[{C_PORT_DRIFT}]No connection history found yet. Run `beacon` first to collect telemetry.[/]"
        )
        return

    table = Table(
        title=f"[bold {C_TEXT}]Beacon Connection History (UTC)[/]",
        box=box.SIMPLE_HEAD,
        header_style=f"bold {C_ACCENT_SOFT}",
        border_style=C_BORDER_BRIGHT,
    )

    table.add_column(
        "Process", style=f"bold {C_TEXT}", no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Remote Target", style=C_TEXT, ratio=1, no_wrap=True, overflow="ellipsis"
    )
    table.add_column(
        "Hits", justify="right", style=C_PORT_DRIFT, min_width=5, no_wrap=True
    )
    table.add_column("First Seen", style=C_DIM, min_width=19, no_wrap=True)
    table.add_column("Last Seen", style=C_SECONDARY, min_width=19, no_wrap=True)
    table.add_column("Signal", min_width=14, no_wrap=True)

    for row in records:
        provider_name = NetworkMonitor.get_provider(row["hostname"])
        provider = f" [{C_ACCENT_SOFT}][{provider_name}][/]" if provider_name else ""
        if row["hostname"] != row["remote_ip"]:
            target = f"{row['hostname']}{provider} [{C_DIM}]({row['remote_ip']}:{row['remote_port']})[/]"
        else:
            target = f"{row['remote_ip']}:{row['remote_port']}{provider}"

        table.add_row(
            row["process"],
            target,
            str(row["hit_count"]),
            row["first_seen"],
            row["last_seen"],
            _signal_badge(row["signal_level"]),
        )

    console.print(table)
