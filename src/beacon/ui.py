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

ROAST_BADGES = {
    "BURNT": "[bold red]● BURNT[/]",
    "CRISPY": "[yellow]● CRISPY[/]",
    "SIZZLING": "[green]● SIZZLING[/]",
    "RAW": "[dim]○ RAW[/]",
}

NON_TRUSTABLE_PROCESSES = {"system / unknown", ""}


@dataclass
class TuiState:
    view: str = "live"          # "live" | "history" | "whitelist"
    selected_idx: int = 0
    roast_filter: str = "ALL"
    search_query: str = ""
    search_active: bool = False
    inspect_open: bool = False
    paused: bool = False
    flash_message: str = ""
    flash_expires_at: float = 0.0


def build_dashboard(connections: list[dict]) -> Panel:
    """Renders active connections into a Rich terminal panel."""
    total_sockets = sum(item["count"] for item in connections)

    table = Table(
        box=box.SIMPLE_HEAD,
        expand=True,
        header_style="bold cyan",
    )

    table.add_column("PID", justify="right", style="dim", width=6, no_wrap=True)
    table.add_column("Process", style="bold white", ratio=2, no_wrap=True, overflow="ellipsis")
    table.add_column("Remote Target", style="bright_cyan", ratio=4, no_wrap=True, overflow="ellipsis")
    table.add_column("Sockets", justify="center", width=7, no_wrap=True)
    table.add_column("Status", width=11, no_wrap=True)
    table.add_column("Roast Level", width=20, no_wrap=True)

    for item in connections:
        new_tag = "[bold magenta][NEW][/] " if item.get("is_new") else ""
        provider = f" ({item['provider']})" if item.get("provider") else ""
        if item["hostname"] != item["remote_ip"]:
            target = f"{new_tag}{item['hostname']}{provider} [dim]({item['remote_ip']}:{item['remote_port']})[/]"
        else:
            target = f"{new_tag}{item['remote_ip']}:{item['remote_port']}"

        count_badge = f"[bold yellow]x{item['count']}[/]" if item["count"] > 1 else "[dim]1[/]"
        roast_badge = ROAST_BADGES.get(item["roast"], ROAST_BADGES["RAW"])

        table.add_row(
            str(item["pid"]),
            item["process"],
            target,
            count_badge,
            item["status"],
            roast_badge,
        )

    title = (
        f"🥓 [bold yellow]BEACON[/] — Unique Targets: [bold green]{len(connections)}[/] "
        f"[dim](Total Sockets: {total_sockets})[/]"
    )
    subtitle = "[dim]Press Ctrl+C to stop sizzling[/]"

    return Panel(table, title=title, subtitle=subtitle, border_style="bright_black")


def print_history_table(records: list[dict], console: Console) -> None:
    """Prints historical connection baselines from SQLite."""
    if not records:
        console.print("[yellow]No connection history found yet. Run `beacon` first to collect telemetry.[/]")
        return

    table = Table(
        title="📜 Beacon Connection History (UTC)",
        box=box.SIMPLE_HEAD,
        header_style="bold cyan",
    )

    table.add_column("Process", style="bold white", no_wrap=True, overflow="ellipsis")
    table.add_column("Remote Target", style="bright_cyan", ratio=1, no_wrap=True, overflow="ellipsis")
    table.add_column("Hits", justify="right", style="yellow", min_width=5, no_wrap=True, overflow="ellipsis")
    table.add_column("First Seen", style="dim", min_width=19, no_wrap=True, overflow="ellipsis")
    table.add_column("Last Seen", min_width=19, no_wrap=True, overflow="ellipsis")
    table.add_column("Roast Level", min_width=23, no_wrap=True, overflow="ellipsis")

    for row in records:
        provider_name = NetworkMonitor.get_provider(row["hostname"])
        provider = f" ({provider_name})" if provider_name else ""
        if row["hostname"] != row["remote_ip"]:
            target = f"{row['hostname']}{provider} [dim]({row['remote_ip']}:{row['remote_port']})[/]"
        else:
            target = f"{row['remote_ip']}:{row['remote_port']}"

        roast_badge = ROAST_BADGES.get(row["roast_level"], ROAST_BADGES["RAW"])
        table.add_row(
            row["process"],
            target,
            str(row["hit_count"]),
            row["first_seen"],
            row["last_seen"],
            roast_badge,
        )

    console.print(table)
