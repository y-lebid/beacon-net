from __future__ import annotations

import asyncio
import json
import logging
import secrets
import time
import webbrowser
from collections import deque
from contextlib import asynccontextmanager
from html import escape as html_escape
from pathlib import Path
from typing import Any

from fastapi import (
    FastAPI,
    Header,
    HTTPException,
    Query,
    Request,
    WebSocket,
    WebSocketDisconnect,
)
from fastapi.encoders import jsonable_encoder
from fastapi.exceptions import RequestValidationError
from fastapi.responses import HTMLResponse, JSONResponse, Response
from fastapi.staticfiles import StaticFiles
from fastapi.templating import Jinja2Templates
from pydantic import BaseModel, Field
from starlette.exceptions import HTTPException as StarletteHTTPException
from starlette.middleware.trustedhost import TrustedHostMiddleware

from beacon import __version__
from beacon.config import (
    WHITELIST_PATH,
    add_trusted_process,
    load_whitelist,
    remove_trusted_process,
)
from beacon.database import DB_PATH, ConnectionHistoryDB

BASE_DIR = Path(__file__).resolve().parent
TEMPLATES_DIR = BASE_DIR / "templates"
STATIC_DIR = BASE_DIR / "static"
LOGGER = logging.getLogger(__name__)

HISTORY_DB_PATH = DB_PATH


class ProcessAction(BaseModel):
    process: str = Field(max_length=255)


def _load_whitelist() -> set[str]:
    return load_whitelist(WHITELIST_PATH)


def _get_provider(hostname: str) -> str | None:
    try:
        from beacon.monitor import NetworkMonitor
    except Exception:
        return None
    return NetworkMonitor.get_provider(hostname)


class TelemetryBroadcaster:
    MAX_CLIENTS = 32

    def __init__(self, interval: float = 1.0, engine: str = "auto") -> None:
        self.interval = max(0.5, interval)
        self.engine = engine
        self.clients: set[WebSocket] = set()
        self.history_series: deque[int] = deque(maxlen=30)
        self.latest_snapshot: dict[str, Any] | None = None
        self._task: asyncio.Task[None] | None = None
        self.monitor: Any = None
        self.history_db: ConnectionHistoryDB | None = None
        self.monitor_error: str | None = None

    async def start(self) -> None:
        if self._task is None or self._task.done():
            try:
                self.history_db = ConnectionHistoryDB(HISTORY_DB_PATH)
            except Exception:
                LOGGER.exception("Could not initialize connection history database")
                self.history_db = None

            try:
                from beacon.monitor import NetworkMonitor

                self.monitor = NetworkMonitor(_load_whitelist(), engine=self.engine)
                self.monitor_error = None
            except Exception as exc:
                LOGGER.exception("Could not initialize network monitor")
                self.monitor = None
                self.monitor_error = self._error_message(exc)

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

    @staticmethod
    def _error_message(error: Exception) -> str:
        return f"{type(error).__name__}: {error}"[:240]

    def _empty_snapshot(self, error: str) -> dict[str, Any]:
        return {
            "timestamp": time.time(),
            "engine": self.monitor.engine_name if self.monitor else self.engine,
            "scan_ms": 0.0,
            "total_sockets": 0,
            "counts": {"UNKNOWN": 0, "PORT-DRIFT": 0, "LOCKED": 0, "STANDBY": 0},
            "new_targets": 0,
            "top_processes": [],
            "connections": [],
            "scanner_error": error,
        }

    async def _scan(self) -> dict[str, Any]:
        monitor = self.monitor
        if monitor is None:
            return self._empty_snapshot(
                self.monitor_error or "Network monitor is unavailable."
            )

        try:
            monitor.set_trusted_processes(_load_whitelist())
            scanned = await asyncio.to_thread(monitor.scan)
        except Exception as exc:
            error_message = self._error_message(exc)
            if error_message != self.monitor_error:
                LOGGER.exception("Network monitor scan failed")
            self.monitor_error = error_message
            return self._empty_snapshot(self.monitor_error)

        self.monitor_error = None
        history_db = self.history_db
        if history_db is not None:
            try:
                connections = history_db.record_scan(scanned)
            except Exception:
                LOGGER.exception("Could not write connection history")
                try:
                    history_db.close()
                except Exception:
                    LOGGER.exception("Could not close failed history database")
                self.history_db = None
                connections = scanned
        else:
            connections = scanned

        for connection in connections:
            connection.setdefault("is_new", False)
            connection.setdefault("first_seen", None)

        rows = [
            {
                **connection,
                "trusted": connection["pid"] > 0
                and connection["process"].lower() in monitor.trusted_processes,
                "sockets": connection["count"],
            }
            for connection in connections
        ]
        priority = {"UNKNOWN": 0, "PORT-DRIFT": 1, "LOCKED": 2, "STANDBY": 3}
        rows.sort(
            key=lambda row: (
                0 if row["is_new"] else 1,
                priority.get(row["signal"], 9),
                -row["sockets"],
                row["process"].lower(),
            )
        )

        counts = {"UNKNOWN": 0, "PORT-DRIFT": 0, "LOCKED": 0, "STANDBY": 0}
        process_totals: dict[str, int] = {}
        for row in rows:
            sig = row["signal"]
            if sig in counts:
                counts[sig] += row["sockets"]
            process_totals[row["process"]] = (
                process_totals.get(row["process"], 0) + row["sockets"]
            )
        top_processes = sorted(
            process_totals.items(), key=lambda item: item[1], reverse=True
        )[:3]

        return {
            "timestamp": time.time(),
            "engine": monitor.engine_name,
            "scan_ms": round(monitor.last_scan_ms, 2),
            "total_sockets": sum(counts.values()),
            "counts": counts,
            "new_targets": sum(1 for row in rows if row["is_new"]),
            "top_processes": [
                {"name": name, "count": count} for name, count in top_processes
            ],
            "connections": rows,
            "scanner_error": None,
        }

    async def _loop(self) -> None:
        while True:
            try:
                snapshot = await self._scan()
            except Exception as exc:
                error_message = self._error_message(exc)
                if error_message != self.monitor_error:
                    LOGGER.exception("Unexpected Beacon telemetry failure")
                self.monitor_error = error_message
                snapshot = self._empty_snapshot(self.monitor_error)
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


def create_app(
    session_token: str | None = None,
    interval: float = 1.0,
    engine: str = "auto",
) -> FastAPI:
    """Create and configure the local Beacon FastAPI application."""
    broadcaster = TelemetryBroadcaster(interval=interval, engine=engine)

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
    app.add_middleware(TrustedHostMiddleware, allowed_hosts=["127.0.0.1", "localhost"])
    app.state.session_token = session_token or secrets.token_urlsafe(32)

    app.mount("/static", StaticFiles(directory=str(STATIC_DIR)), name="static")
    templates = Jinja2Templates(directory=str(TEMPLATES_DIR))

    def render_status(
        request: Request,
        *,
        mode: str,
        code: int | str,
        title: str,
        message: str,
        detail: str = "",
        reference: str = "",
        status_code: int = 200,
    ) -> HTMLResponse:
        return templates.TemplateResponse(
            request=request,
            name="status.html",
            context={
                "version": __version__,
                "mode": mode,
                "code": code,
                "title": title,
                "message": message,
                "detail": detail[:280],
                "reference": reference,
            },
            status_code=status_code,
            headers={"Cache-Control": "no-store"},
        )

    def error_copy(code: int) -> tuple[str, str]:
        messages = {
            400: ("Request rejected", "Check the submitted data and try again."),
            401: (
                "Session required",
                "The session token is missing or invalid. Return to the dashboard and try again.",
            ),
            403: (
                "Access denied",
                "This action is not available for the current request.",
            ),
            404: (
                "Page not found",
                "The address is incorrect or this route does not exist.",
            ),
            405: (
                "Action not supported",
                "This route does not accept that request method.",
            ),
            408: (
                "Request timed out",
                "The local service could not finish the request in time.",
            ),
            422: (
                "Could not validate data",
                "One or more fields have an invalid format.",
            ),
            429: ("Too many requests", "Wait a moment, then try again."),
            500: (
                "Beacon internal error",
                "The service encountered an unexpected error. Check the terminal using the incident ID.",
            ),
            502: (
                "Service temporarily unavailable",
                "The local server received an invalid response.",
            ),
            503: (
                "Beacon temporarily unavailable",
                "The service is paused or still starting up.",
            ),
            504: ("Service timed out", "The request took too long. Try again."),
        }
        return messages.get(
            code,
            (
                "Something went wrong",
                "Check the code and cause below, then return to the dashboard.",
            ),
        )

    def emergency_status_response(
        *,
        code: int,
        title: str,
        message: str,
        detail: str = "",
        reference: str = "",
        status_code: int = 500,
    ) -> HTMLResponse:
        safe_code = html_escape(str(code))
        safe_title = html_escape(title)
        safe_message = html_escape(message)
        cause_row = (
            f"<p><span>CAUSE</span><strong>{html_escape(detail[:280])}</strong></p>"
            if detail
            else ""
        )
        incident_row = (
            f"<p><span>INCIDENT ID</span><strong>{html_escape(reference)}</strong></p>"
            if reference
            else ""
        )
        page = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{safe_code} · {safe_title} · Beacon</title><style>
*{{box-sizing:border-box}}html,body{{min-height:100%;margin:0}}body{{min-height:100vh;display:grid;place-items:center;overflow:auto;background:#090b0f;color:#fff;font-family:Consolas,monospace;text-align:center}}
body:before{{position:fixed;inset:0;content:"";background-image:linear-gradient(#ffffff09 1px,transparent 1px),linear-gradient(90deg,#ffffff09 1px,transparent 1px);background-size:32px 32px;pointer-events:none}}
body:after{{position:fixed;z-index:0;top:50%;left:50%;width:150vmin;aspect-ratio:1;border:1px solid #f8514922;border-radius:50%;content:"";transform:translate(-50%,-50%);background:repeating-radial-gradient(circle,transparent 0 15%,#f8514918 15.1% 15.25%,transparent 15.35% 25%);box-shadow:inset 0 0 100px #f8514910;pointer-events:none}}
main{{position:relative;z-index:1;width:min(100%,1140px);padding:36px}}.brand{{margin:0;font-size:clamp(48px,15vw,168px);font-weight:800;letter-spacing:.08em}}.label{{margin:30px 0 0;color:#ffffffd1;font-size:clamp(18px,3vw,24px);font-weight:700;letter-spacing:.15em}}h1{{margin:27px 0 0;font-size:clamp(25px,4.5vw,36px)}}.message{{margin:18px auto 0;color:#ffffffdf;font:21px/1.7 Arial,sans-serif}}.diagnostics{{display:grid;gap:14px;width:min(100%,900px);margin:27px auto 0;font-size:16px;text-align:left}}.diagnostics p{{display:grid;grid-template-columns:150px minmax(0,1fr);gap:21px;margin:0}}.diagnostics span{{color:#ffffff99}}.diagnostics strong{{overflow-wrap:anywhere}}a{{display:inline-flex;min-width:min(312px,100%);min-height:72px;align-items:center;justify-content:center;margin-top:45px;padding:20px 33px;border:1px solid #f0a51b;border-radius:3px;background:#e69513;color:#fff;font-weight:800;letter-spacing:.1em;text-decoration:none}}@media(max-width:520px){{main{{padding:24px 14px}}.brand{{font-size:clamp(48px,15vw,72px)}}.label{{margin-top:20px;font-size:clamp(13px,4vw,18px)}}h1{{margin-top:20px;font-size:clamp(22px,6vw,28px)}}.message{{font-size:17px}}.diagnostics{{gap:10px;margin-top:20px;font-size:12px}}.diagnostics p{{grid-template-columns:76px minmax(0,1fr);gap:10px}}a{{min-width:min(280px,100%);min-height:60px;margin-top:30px;padding:16px 20px;font-size:13px}}}}
</style></head><body><main><p class="brand">BEACON</p><p class="label">HTTP {safe_code} // SYSTEM ALERT</p><h1>{safe_title}</h1><p class="message">{safe_message}</p><section class="diagnostics">{cause_row}{incident_row}</section><a href="/">RETURN TO BEACON</a></main></body></html>"""
        return HTMLResponse(page, status_code=status_code)

    def safe_render_status(request: Request, **context: Any) -> HTMLResponse:
        try:
            return render_status(request, **context)
        except Exception as exc:
            reference = context.get("reference") or secrets.token_hex(4).upper()
            LOGGER.error(
                "Status template failed [%s]",
                reference,
                exc_info=(type(exc), exc, exc.__traceback__),
            )
            return emergency_status_response(
                code=500,
                title="Beacon status page unavailable",
                message="The status screen could not load. Check the terminal for the incident details.",
                detail=f"{type(exc).__name__}: {exc}",
                reference=reference,
            )

    async def handle_status_http_error(request: Request, exc: StarletteHTTPException):
        code = exc.status_code if 400 <= exc.status_code <= 599 else 500
        detail = exc.detail if isinstance(exc.detail, str) else str(exc.detail)
        title, message = error_copy(code)
        return safe_render_status(
            request,
            mode="error",
            code=code,
            title=title,
            message=message,
            detail=detail,
            status_code=code,
        )

    async def handle_status_validation_error(
        request: Request, exc: RequestValidationError
    ):
        title, message = error_copy(422)
        return safe_render_status(
            request,
            mode="error",
            code=422,
            title=title,
            message=message,
            detail="The status request contains invalid parameters.",
            status_code=422,
        )

    async def handle_status_unexpected_error(request: Request, exc: Exception):
        reference = secrets.token_hex(4).upper()
        LOGGER.error(
            "Status service failed [%s]",
            reference,
            exc_info=(type(exc), exc, exc.__traceback__),
        )
        return emergency_status_response(
            code=500,
            title="Beacon status service failed",
            message="The status service encountered an error. Check the terminal using the incident ID.",
            detail=f"{type(exc).__name__}: {exc}",
            reference=reference,
        )

    status_app = FastAPI(
        title="Beacon Status",
        docs_url=None,
        redoc_url=None,
        openapi_url=None,
    )
    status_app.add_exception_handler(StarletteHTTPException, handle_status_http_error)
    status_app.add_exception_handler(
        RequestValidationError, handle_status_validation_error
    )
    status_app.add_exception_handler(Exception, handle_status_unexpected_error)

    @status_app.get("/", response_class=HTMLResponse)
    async def status_page(request: Request) -> HTMLResponse:
        params = request.query_params
        mode = "paused" if params.get("mode") == "paused" else "error"
        if mode == "paused":
            return safe_render_status(
                request,
                mode="paused",
                code="PAUSED",
                title="Monitoring paused",
                message="",
            )

        try:
            code = int(params.get("code", "500"))
        except (TypeError, ValueError):
            code = 500
        code = code if 400 <= code <= 599 else 500
        title, message = error_copy(code)
        return safe_render_status(
            request,
            mode="error",
            code=code,
            title=title,
            message=message,
            detail=params.get("detail", ""),
            reference=params.get("reference", ""),
            status_code=code,
        )

    @status_app.get("/{path:path}", response_class=HTMLResponse)
    async def status_not_found(path: str) -> HTMLResponse:
        raise HTTPException(
            status_code=404, detail=f"Status route /{path} was not found"
        )

    app.mount("/status", status_app, name="status")

    def verify_token(x_beacon_token: str | None) -> None:
        if not x_beacon_token or not secrets.compare_digest(
            x_beacon_token, app.state.session_token
        ):
            raise HTTPException(
                status_code=401, detail="Invalid or missing session token"
            )

    @app.exception_handler(StarletteHTTPException)
    async def handle_http_error(request: Request, exc: StarletteHTTPException):
        detail = exc.detail if isinstance(exc.detail, str) else str(exc.detail)
        LOGGER.warning(
            "HTTP %s %s: %s", exc.status_code, request.url.path, detail or exc.detail
        )
        if request.url.path.startswith("/api/"):
            return JSONResponse(
                {"detail": exc.detail},
                status_code=exc.status_code,
                headers=exc.headers,
            )
        title, message = error_copy(exc.status_code)
        return safe_render_status(
            request,
            mode="error",
            code=exc.status_code,
            title=title,
            message=message,
            detail=detail,
            status_code=exc.status_code,
        )

    @app.exception_handler(RequestValidationError)
    async def handle_validation_error(request: Request, exc: RequestValidationError):
        LOGGER.warning("HTTP 422 %s: request validation failed", request.url.path)
        if request.url.path.startswith("/api/"):
            return JSONResponse(
                {"detail": jsonable_encoder(exc.errors())}, status_code=422
            )
        title, message = error_copy(422)
        return safe_render_status(
            request,
            mode="error",
            code=422,
            title=title,
            message=message,
            status_code=422,
        )

    @app.exception_handler(Exception)
    async def handle_unexpected_error(request: Request, exc: Exception):
        reference = secrets.token_hex(4).upper()
        detail = f"{type(exc).__name__}: {exc}" or type(exc).__name__
        LOGGER.error(
            "Unhandled web error [%s] on %s",
            reference,
            request.url.path,
            exc_info=(type(exc), exc, exc.__traceback__),
        )
        message = "The service encountered an unexpected error. Check the terminal using the incident ID."
        if request.url.path.startswith("/api/"):
            return JSONResponse(
                {"detail": detail, "reference": reference},
                status_code=500,
            )
        return safe_render_status(
            request,
            mode="error",
            code=500,
            title="Beacon internal error",
            message=message,
            detail=detail,
            reference=reference,
            status_code=500,
        )

    @app.get(
        "/.well-known/appspecific/com.chrome.devtools.json", include_in_schema=False
    )
    async def chrome_devtools_probe() -> Response:
        return Response(status_code=204)

    @app.get("/", response_class=HTMLResponse)
    async def index(request: Request) -> HTMLResponse:
        return templates.TemplateResponse(
            request=request,
            name="index.html",
            context={
                "version": __version__,
                "session_token": app.state.session_token,
                "status_beta_enabled": True,
            },
            headers={"Cache-Control": "no-store"},
        )

    @app.websocket("/ws")
    async def websocket_endpoint(
        websocket: WebSocket, token: str = Query(default="")
    ) -> None:
        await websocket.accept()
        if not token or not secrets.compare_digest(token, app.state.session_token):
            await websocket.close(code=4401, reason="Unauthorized")
            return
        if len(broadcaster.clients) >= broadcaster.MAX_CLIENTS:
            await websocket.close(code=1013, reason="Connection limit reached")
            return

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
            raise HTTPException(
                status_code=400, detail="Cannot trust unknown or restricted PID"
            )
        trusted = add_trusted_process(name, WHITELIST_PATH)
        return {"ok": True, "trusted": trusted}

    @app.post("/api/untrust")
    async def untrust_process(
        body: ProcessAction,
        x_beacon_token: str | None = Header(default=None),
    ) -> dict[str, Any]:
        verify_token(x_beacon_token)
        trusted = remove_trusted_process(body.process, WHITELIST_PATH)
        return {"ok": True, "trusted": trusted}

    @app.get("/api/whitelist")
    async def get_whitelist(
        x_beacon_token: str | None = Header(default=None),
    ) -> dict[str, Any]:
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
            {**record, "provider": _get_provider(record["hostname"])}
            for record in records
        ]
        return {"path": str(HISTORY_DB_PATH), "records": records}

    return app


def run_web_dashboard(
    interval: float = 1.0,
    port: int = 8765,
    open_browser: bool = True,
    engine: str = "auto",
) -> None:
    """Start the local Uvicorn server bound strictly to 127.0.0.1."""
    import uvicorn

    token = secrets.token_urlsafe(32)
    app = create_app(session_token=token, interval=interval, engine=engine)
    url = f"http://127.0.0.1:{port}"

    if open_browser:
        webbrowser.open(url)

    uvicorn.run(app, host="127.0.0.1", port=port, log_level="warning")
