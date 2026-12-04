from __future__ import annotations

import asyncio
import ipaddress
import json
import secrets
import sqlite3
import time
import webbrowser
from collections import deque
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Any

import psutil
from fastapi import FastAPI, Header, HTTPException, Query, Request, WebSocket, WebSocketDisconnect
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates
from pydantic import BaseModel

from beacon import __version__

BASE_DIR = Path(__file__).resolve().parent
TEMPLATES_DIR = BASE_DIR / "templates"
STATIC_DIR = BASE_DIR / "static"

BEACON_DIR = Path.home() / ".beacon"
WHITELIST_PATH = BEACON_DIR / "whitelist.json"
HISTORY_DB_PATH = BEACON_DIR / "history.db"

STANDARD_PORTS = {80, 443, 53}


class ProcessAction(BaseModel):
    process: str


def _load_whitelist() -> set[str]:
    if not WHITELIST_PATH.exists():
        return set()
    try:
        data = json.loads(WHITELIST_PATH.read_text(encoding="utf-8"))
        if isinstance(data, list):
            return {str(x).lower() for x in data}
        if isinstance(data, dict) and "trusted" in data:
            return {str(x).lower() for x in data["trusted"]}
    except Exception:
        pass
    return set()


def _save_whitelist(trusted: set[str]) -> None:
    BEACON_DIR.mkdir(parents=True, exist_ok=True)
    tmp_path = WHITELIST_PATH.with_suffix(".tmp")
    tmp_path.write_text(json.dumps(sorted(trusted), indent=2), encoding="utf-8")
    tmp_path.replace(WHITELIST_PATH)


def _is_public_ip(ip: str) -> bool:
    try:
        addr = ipaddress.ip_address(ip)
        return not (
            addr.is_private
            or addr.is_loopback
            or addr.is_link_local
            or addr.is_multicast
            or addr.is_reserved
        )
    except ValueError:
        return False


def _classify_roast(trusted: bool, port: int, status: str) -> str:
    if status != "ESTABLISHED":
        return "RAW"
    if not trusted:
        return "BURNT"
    if port not in STANDARD_PORTS:
        return "CRISPY"
    return "SIZZLING"


def _scan_sockets_sync(seen_targets: set[str]) -> dict[str, Any]:
    trusted_set = _load_whitelist()
    pid_name_cache: dict[int, str] = {}
    grouped: dict[tuple[int, str, str, int, str], dict[str, Any]] = {}

    try:
        conns = psutil.net_connections(kind="inet")
    except (psutil.AccessDenied, PermissionError):
        conns = []

    for conn in conns:
        if not conn.raddr:
            continue
        remote_ip, remote_port = conn.raddr.ip, conn.raddr.port
        if not _is_public_ip(remote_ip):
            continue

        pid = conn.pid or 0
        if pid not in pid_name_cache:
            if pid == 0:
                pid_name_cache[pid] = "System / Unknown"
            else:
                try:
                    pid_name_cache[pid] = psutil.Process(pid).name()
                except (psutil.NoSuchProcess, psutil.AccessDenied):
                    pid_name_cache[pid] = f"Restricted (PID {pid})"

        proc_name = pid_name_cache[pid]
        status = conn.status or "UNKNOWN"
        is_trusted = pid > 0 and proc_name.lower() in trusted_set
        roast = _classify_roast(is_trusted, remote_port, status)

        key = (pid, proc_name, remote_ip, remote_port, status)
        target_id = f"{proc_name}:{remote_ip}:{remote_port}"
        is_new = target_id not in seen_targets
        seen_targets.add(target_id)

        if key not in grouped:
            grouped[key] = {
                "pid": pid,
                "process": proc_name,
                "remote_ip": remote_ip,
                "remote_port": remote_port,
                "status": status,
                "roast": roast,
                "trusted": is_trusted,
                "sockets": 1,
                "is_new": is_new,
            }
        else:
            grouped[key]["sockets"] += 1

    priority = {"BURNT": 0, "CRISPY": 1, "SIZZLING": 2, "RAW": 3}
    rows = sorted(
        grouped.values(),
        key=lambda r: (
            0 if r["is_new"] else 1,
            priority.get(r["roast"], 9),
            -r["sockets"],
            r["process"].lower(),
        ),
    )

    counts = {"BURNT": 0, "CRISPY": 0, "SIZZLING": 0, "RAW": 0}
    proc_totals: dict[str, int] = {}
    new_count = 0

    for r in rows:
        cnt = r["sockets"]
        counts[r["roast"]] += cnt
        proc_totals[r["process"]] = proc_totals.get(r["process"], 0) + cnt
        if r["is_new"]:
            new_count += 1

    total_sockets = sum(counts.values())
    top_processes = sorted(proc_totals.items(), key=lambda x: x[1], reverse=True)[:3]

    return {
        "timestamp": time.time(),
        "total_sockets": total_sockets,
        "counts": counts,
        "new_targets": new_count,
        "top_processes": [{"name": name, "count": cnt} for name, cnt in top_processes],
        "connections": rows,
    }


class TelemetryBroadcaster:
    def __init__(self, interval: float = 1.0) -> None:
        self.interval = max(0.5, interval)
        self.clients: set[WebSocket] = set()
        self.seen_targets: set[str] = set()
        self.history_series: deque[int] = deque(maxlen=30)
        self.latest_snapshot: dict[str, Any] | None = None
        self._task: asyncio.Task[None] | None = None

    async def start(self) -> None:
        if self._task is None or self._task.done():
            self._task = asyncio.create_task(self._loop())

    async def stop(self) -> None:
        if self._task:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass

    async def _loop(self) -> None:
        while True:
            snapshot = await asyncio.to_thread(_scan_sockets_sync, self.seen_targets)
            self.history_series.append(snapshot["total_sockets"])
            snapshot["series"] = list(self.history_series)
            self.latest_snapshot = snapshot

            if self.clients:
                payload = json.dumps(snapshot)
                dead: list[WebSocket] = []
                for ws in list(self.clients):
                    try:
                        await ws.send_text(payload)
                    except Exception:
                        dead.append(ws)
                for ws in dead:
                    self.clients.discard(ws)

            await asyncio.sleep(self.interval)


def _read_sqlite_history(suspicious_only: bool = False, limit: int = 100) -> list[dict[str, Any]]:
    if not HISTORY_DB_PATH.exists():
        return []
    try:
        conn = sqlite3.connect(f"file:{HISTORY_DB_PATH}?mode=ro", uri=True)
        conn.row_factory = sqlite3.Row
        cur = conn.cursor()
        if suspicious_only:
            cur.execute(
                "SELECT * FROM connections WHERE roast_level IN ('BURNT', 'CRISPY') "
                "ORDER BY last_seen DESC LIMIT ?",
                (limit,),
            )
        else:
            cur.execute("SELECT * FROM connections ORDER BY last_seen DESC LIMIT ?", (limit,))
        rows = [dict(r) for r in cur.fetchall()]
        conn.close()
        return rows
    except Exception:
        return []


def create_app(session_token: str | None = None, interval: float = 1.0) -> FastAPI:
    """Create and configure the local Beacon FastAPI application."""
    broadcaster = TelemetryBroadcaster(interval=interval)

    @asynccontextmanager
    async def lifespan(app: FastAPI):
        await broadcaster.start()
        try:
            yield
        finally:
            await broadcaster.stop()

    app = FastAPI(
        title="Beacon Local Web UI",
        version=__version__,
        docs_url=None,
        redoc_url=None,
        lifespan=lifespan,
    )
    app.state.session_token = session_token or secrets.token_urlsafe(32)

    app.mount("/static", StaticFiles(directory=str(STATIC_DIR)), name="static")
    templates = Jinja2Templates(directory=str(TEMPLATES_DIR))

    def verify_token(x_beacon_token: str | None) -> None:
        if not x_beacon_token or not secrets.compare_digest(x_beacon_token, app.state.session_token):
            raise HTTPException(status_code=401, detail="Invalid or missing session token")

    @app.get("/", response_class=HTMLResponse)
    async def index(request: Request) -> HTMLResponse:
        return templates.TemplateResponse(
            request=request,
            name="index.html",
            context={
                "version": __version__,
                "session_token": app.state.session_token,
            },
        )

    @app.websocket("/ws")
    async def websocket_endpoint(websocket: WebSocket, token: str = Query(default="")) -> None:
        if not token or not secrets.compare_digest(token, app.state.session_token):
            await websocket.close(code=4401, reason="Unauthorized")
            return

        await websocket.accept()
        broadcaster.clients.add(websocket)
        try:
            if broadcaster.latest_snapshot:
                await websocket.send_text(json.dumps(broadcaster.latest_snapshot))
            while True:
                await websocket.receive_text()
        except WebSocketDisconnect:
            pass
        finally:
            broadcaster.clients.discard(websocket)

    @app.post("/api/trust")
    async def trust_process(
        body: ProcessAction,
        x_beacon_token: str | None = Header(default=None),
    ) -> dict[str, Any]:
        verify_token(x_beacon_token)
        name = body.process.strip()
        if not name or name.startswith("Restricted") or name == "System / Unknown":
            raise HTTPException(status_code=400, detail="Cannot trust unknown or restricted PID")
        trusted = _load_whitelist()
        trusted.add(name.lower())
        _save_whitelist(trusted)
        return {"ok": True, "trusted": sorted(trusted)}

    @app.post("/api/untrust")
    async def untrust_process(
        body: ProcessAction,
        x_beacon_token: str | None = Header(default=None),
    ) -> dict[str, Any]:
        verify_token(x_beacon_token)
        trusted = _load_whitelist()
        trusted.discard(body.process.strip().lower())
        _save_whitelist(trusted)
        return {"ok": True, "trusted": sorted(trusted)}

    @app.get("/api/whitelist")
    async def get_whitelist(x_beacon_token: str | None = Header(default=None)) -> dict[str, Any]:
        verify_token(x_beacon_token)
        return {"path": str(WHITELIST_PATH), "trusted": sorted(_load_whitelist())}

    @app.get("/api/history")
    async def get_history(
        suspicious: bool = False,
        limit: int = 100,
        x_beacon_token: str | None = Header(default=None),
    ) -> dict[str, Any]:
        verify_token(x_beacon_token)
        safe_limit = max(1, min(limit, 500))
        records = await asyncio.to_thread(_read_sqlite_history, suspicious, safe_limit)
        return {"path": str(HISTORY_DB_PATH), "records": records}

    return app


def run_web_dashboard(
    interval: float = 1.0,
    port: int = 8765,
    open_browser: bool = True,
) -> None:
    """Start the local Uvicorn server bound strictly to 127.0.0.1."""
    import uvicorn

    token = secrets.token_urlsafe(32)
    app = create_app(session_token=token, interval=interval)
    url = f"http://127.0.0.1:{port}"

    if open_browser:
        webbrowser.open(url)

    uvicorn.run(app, host="127.0.0.1", port=port, log_level="warning")