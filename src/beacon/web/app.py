from __future__ import annotations

import asyncio
import json
import secrets
import time
import webbrowser
from collections import deque
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Any

from fastapi import FastAPI, Header, HTTPException, Query, Request, WebSocket, WebSocketDisconnect
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates
from pydantic import BaseModel

from beacon import __version__
from beacon.database import ConnectionHistoryDB
from beacon.monitor import NetworkMonitor

BASE_DIR = Path(__file__).resolve().parent
TEMPLATES_DIR = BASE_DIR / "templates"
STATIC_DIR = BASE_DIR / "static"

BEACON_DIR = Path.home() / ".beacon"
WHITELIST_PATH = BEACON_DIR / "whitelist.json"
HISTORY_DB_PATH = BEACON_DIR / "history.db"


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


class TelemetryBroadcaster:
    def __init__(self, interval: float = 1.0) -> None:
        self.interval = max(0.5, interval)
        self.clients: set[WebSocket] = set()
        self.history_series: deque[int] = deque(maxlen=30)
        self.latest_snapshot: dict[str, Any] | None = None
        self._task: asyncio.Task[None] | None = None
        self.monitor: NetworkMonitor | None = None
        self.history_db: ConnectionHistoryDB | None = None

    async def start(self) -> None:
        if self._task is None or self._task.done():
            self.history_db = ConnectionHistoryDB(HISTORY_DB_PATH)
            self.monitor = NetworkMonitor(_load_whitelist())
            self._task = asyncio.create_task(self._loop())

    async def stop(self) -> None:
        if self._task:
            self._task.cancel()
            try:
                await self._task
            except asyncio.CancelledError:
                pass
        if self.monitor:
            self.monitor.shutdown()
            self.monitor = None
        if self.history_db:
            self.history_db.close()
            self.history_db = None

    async def _scan(self) -> dict[str, Any]:
        monitor = self.monitor
        history_db = self.history_db
        if monitor is None or history_db is None:
            raise RuntimeError("Telemetry broadcaster has not started")

        monitor.set_trusted_processes(_load_whitelist())
        scanned = await asyncio.to_thread(monitor.scan)
        connections = history_db.record_scan(scanned)

        rows = [
            {
                **connection,
                "trusted": connection["pid"] > 0
                and connection["process"].lower() in monitor.trusted_processes,
                "sockets": connection["count"],
            }
            for connection in connections
        ]
        priority = {"BURNT": 0, "CRISPY": 1, "SIZZLING": 2, "RAW": 3}
        rows.sort(
            key=lambda row: (
                0 if row["is_new"] else 1,
                priority.get(row["roast"], 9),
                -row["sockets"],
                row["process"].lower(),
            )
        )

        counts = {"BURNT": 0, "CRISPY": 0, "SIZZLING": 0, "RAW": 0}
        process_totals: dict[str, int] = {}
        for row in rows:
            counts[row["roast"]] += row["sockets"]
            process_totals[row["process"]] = process_totals.get(row["process"], 0) + row["sockets"]
        top_processes = sorted(process_totals.items(), key=lambda item: item[1], reverse=True)[:3]

        return {
            "timestamp": time.time(),
            "total_sockets": sum(counts.values()),
            "counts": counts,
            "new_targets": sum(1 for row in rows if row["is_new"]),
            "top_processes": [
                {"name": name, "count": count} for name, count in top_processes
            ],
            "connections": rows,
        }

    async def _loop(self) -> None:
        while True:
            snapshot = await self._scan()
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
        history_db = broadcaster.history_db
        records = (
            history_db.get_recent_history(limit=safe_limit, only_suspicious=suspicious)
            if history_db is not None
            else []
        )
        records = [
            {**record, "provider": NetworkMonitor.get_provider(record["hostname"])}
            for record in records
        ]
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
