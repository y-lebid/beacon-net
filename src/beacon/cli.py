import argparse
import json
import math
import socket
import sys
import time
from rich.console import Console
from rich.live import Live

from beacon import __version__
from beacon.config import WHITELIST_PATH, add_trusted_process, load_whitelist
from beacon.database import DB_PATH, ConnectionHistoryDB
from beacon.monitor import NetworkMonitor
from beacon.ui import build_dashboard, print_history_table

console = Console()


def _positive_int(value: str) -> int:
    try:
        parsed = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("must be a positive integer") from exc
    if parsed <= 0:
        raise argparse.ArgumentTypeError("must be a positive integer")
    return parsed


def _positive_float(value: str) -> float:
    try:
        parsed = float(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("must be a positive finite number") from exc
    if not math.isfinite(parsed) or parsed <= 0:
        raise argparse.ArgumentTypeError("must be a positive finite number")
    return parsed


def _port_number(value: str) -> int:
    try:
        parsed = int(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("must be a port between 1 and 65535") from exc
    if not 1 <= parsed <= 65535:
        raise argparse.ArgumentTypeError("must be a port between 1 and 65535")
    return parsed


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="beacon",
        description="Real-time outbound process network monitor",
    )
    parser.add_argument(
        "--version",
        action="version",
        version=f"%(prog)s {__version__}",
    )
    parser.add_argument(
        "-i", "--interval",
        type=_positive_float,
        default=1.0,
        help="Refresh interval in seconds (default: 1.0)",
    )
    parser.add_argument(
        "--web",
        action="store_true",
        help="Start the local web dashboard",
    )
    parser.add_argument(
        "--port",
        type=_port_number,
        default=8765,
        help="Web dashboard port (default: 8765)",
    )
    parser.add_argument(
        "--trust",
        metavar="PROCESS",
        help="Add a process name to the trusted whitelist and exit",
    )
    parser.add_argument(
        "--whitelist",
        action="store_true",
        help="Show the current trusted whitelist path and entries",
    )
    parser.add_argument(
        "--history",
        action="store_true",
        help="Display recorded outbound connection history from SQLite",
    )
    parser.add_argument(
        "--suspicious",
        action="store_true",
        help="Filter --history output to show only BURNT and CRISPY entries",
    )
    parser.add_argument(
        "--limit",
        type=_positive_int,
        default=30,
        help="Maximum number of rows to display with --history (default: 30)",
    )
    return parser.parse_args()


def main() -> None:
    if len(sys.argv) == 3 and sys.argv[1] == "--beacon-internal-resolve-ip":
        try:
            hostname = socket.gethostbyaddr(sys.argv[2])[0]
        except OSError:
            hostname = ""
        print(json.dumps(hostname))
        return

    args = parse_args()

    if args.web:
        try:
            from beacon.web.app import run_web_dashboard
            run_web_dashboard(interval=args.interval, port=args.port)
        except ModuleNotFoundError as exc:
            web_modules = {
                "beacon.web", "beacon.web.app", "fastapi", "starlette", "uvicorn", "jinja2"
            }
            if exc.name not in web_modules:
                raise
            raise SystemExit(
                "The web dashboard is not included in the PyPI CLI package. "
                'Install Beacon from source with `pip install -e ".[web]"` or use a release binary.'
            ) from exc
        return

    if args.trust:
        updated = add_trusted_process(args.trust)
        console.print(f"[green]✓ Added [bold]{args.trust}[/bold] to whitelist ({len(updated)} total).[/]")
        return

    if args.whitelist:
        whitelist = load_whitelist()
        console.print(f"[cyan]Whitelist file:[/] {WHITELIST_PATH}")
        for proc in sorted(whitelist):
            console.print(f"  • {proc}")
        return

    whitelist = load_whitelist()
    db = ConnectionHistoryDB()

    if args.history:
        try:
            console.print(f"[dim]Database: {DB_PATH}[/]")
            records = db.get_recent_history(limit=args.limit, only_suspicious=args.suspicious)
            print_history_table(records, console)
        finally:
            db.close()
        return

    monitor = None
    try:
        monitor = NetworkMonitor(trusted_processes=whitelist)
        initial_scan = db.record_scan(monitor.scan())
        with Live(
            build_dashboard(initial_scan),
            refresh_per_second=1,
            screen=True,
            vertical_overflow="crop",
        ) as live:
            while True:
                time.sleep(args.interval)
                monitor.set_trusted_processes(load_whitelist())
                scanned = db.record_scan(monitor.scan())
                live.update(build_dashboard(scanned))
    except KeyboardInterrupt:
        console.print("\n[bold yellow]🥓 Beacon stopped. Stay safe![/]")
    finally:
        if monitor is not None:
            monitor.shutdown()
        db.close()


if __name__ == "__main__":
    main()
