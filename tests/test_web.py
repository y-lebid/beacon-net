import json
import time

import pytest
from fastapi.testclient import TestClient

from beacon.config import WHITELIST_PATH
from beacon.database import DB_PATH
from beacon.monitor import NetworkMonitor
from beacon.web import app as web_app


@pytest.fixture
def web_client(tmp_path, monkeypatch):
    whitelist_path = tmp_path / "whitelist.json"
    whitelist_path.write_text("[]", encoding="utf-8")
    monkeypatch.setattr(web_app, "WHITELIST_PATH", whitelist_path)
    monkeypatch.setattr(web_app, "HISTORY_DB_PATH", tmp_path / "history.db")

    scanned_connections = [
        {
            "pid": 101,
            "process": "chrome.exe",
            "remote_ip": "142.250.72.14",
            "hostname": "a1.1e100.net",
            "remote_port": 443,
            "status": "ESTABLISHED",
            "signal": "LOCKED",
            "count": 2,
        },
        {
            "pid": 202,
            "process": "unknown.exe",
            "remote_ip": "198.51.100.10",
            "hostname": "malicious.example",
            "remote_port": 4444,
            "status": "ESTABLISHED",
            "signal": "UNKNOWN",
            "count": 1,
        },
    ]
    monkeypatch.setattr(
        NetworkMonitor,
        "scan",
        lambda self: [dict(connection) for connection in scanned_connections],
    )

    app = web_app.create_app(session_token="test-session-token", interval=60)
    with TestClient(app, base_url="http://127.0.0.1") as client:
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            history = client.get(
                "/api/history", headers={"X-Beacon-Token": "test-session-token"}
            ).json()["records"]
            if len(history) == len(scanned_connections):
                break
            time.sleep(0.01)
        yield client


def test_web_uses_cli_whitelist_defaults_when_file_is_missing(tmp_path, monkeypatch):
    monkeypatch.setattr(web_app, "WHITELIST_PATH", tmp_path / "whitelist.json")

    trusted = web_app._load_whitelist()

    assert "chrome.exe" in trusted
    assert "discord.exe" in trusted
    assert (tmp_path / "whitelist.json").is_file()


def test_web_uses_shared_cli_storage_paths():
    assert web_app.WHITELIST_PATH == WHITELIST_PATH
    assert web_app.HISTORY_DB_PATH == DB_PATH


def test_scanner_initialization_failure_keeps_dashboard_available(tmp_path, monkeypatch):
    monkeypatch.setattr(web_app, "WHITELIST_PATH", tmp_path / "whitelist.json")
    monkeypatch.setattr(web_app, "HISTORY_DB_PATH", tmp_path / "history.db")

    def fail_monitor_init(self, trusted_processes, engine="auto"):
        raise NameError("ThreadPoolExecutor is not defined")

    monkeypatch.setattr(NetworkMonitor, "__init__", fail_monitor_init)
    app = web_app.create_app(session_token="monitor-error-token", interval=60)

    with TestClient(app, base_url="http://127.0.0.1") as client:
        page = client.get("/")
        assert page.status_code == 200

        with client.websocket_connect(
            "/ws?token=monitor-error-token", headers={"host": "127.0.0.1"}
        ) as websocket:
            snapshot = json.loads(websocket.receive_text())

    assert snapshot["total_sockets"] == 0
    assert snapshot["counts"] == {
        "UNKNOWN": 0,
        "PORT-DRIFT": 0,
        "LOCKED": 0,
        "STANDBY": 0,
    }
    assert snapshot["connections"] == []
    assert snapshot["scanner_error"] == "NameError: ThreadPoolExecutor is not defined"


def test_api_endpoints_require_session_token(web_client):
    assert web_client.get("/api/whitelist").status_code == 401
    assert web_client.post("/api/trust", json={"process": "chrome.exe"}).status_code == 401
    assert web_client.post("/api/untrust", json={"process": "chrome.exe"}).status_code == 401
    assert web_client.get("/api/history").status_code == 401


def test_web_rejects_untrusted_host_header(web_client):
    response = web_client.get("/", headers={"Host": "attacker.example"})

    assert response.status_code == 400


def test_trust_and_untrust_endpoints_update_whitelist(web_client):
    headers = {"X-Beacon-Token": "test-session-token"}

    listed = web_client.get("/api/whitelist", headers=headers)
    assert listed.status_code == 200
    assert listed.json()["trusted"] == []

    trusted = web_client.post(
        "/api/trust", json={"process": " Chrome.EXE "}, headers=headers
    )
    assert trusted.status_code == 200
    assert trusted.json()["trusted"] == ["chrome.exe"]

    untrusted = web_client.post(
        "/api/untrust", json={"process": "CHROME.EXE"}, headers=headers
    )
    assert untrusted.status_code == 200
    assert untrusted.json()["trusted"] == []


@pytest.mark.parametrize("process", ["", "Restricted (PID 1)", "System / Unknown"])
def test_trust_endpoint_rejects_unknown_processes(web_client, process):
    response = web_client.post(
        "/api/trust",
        json={"process": process},
        headers={"X-Beacon-Token": "test-session-token"},
    )

    assert response.status_code == 400


def test_trust_endpoint_rejects_oversized_process_name(web_client):
    response = web_client.post(
        "/api/trust",
        json={"process": "x" * 256},
        headers={"X-Beacon-Token": "test-session-token"},
    )

    assert response.status_code == 422


def test_history_endpoint_returns_saved_records_and_suspicious_filter(web_client):
    headers = {"X-Beacon-Token": "test-session-token"}

    history = web_client.get("/api/history", headers=headers)
    assert history.status_code == 200
    records = history.json()["records"]
    assert {record["process"] for record in records} == {"chrome.exe", "unknown.exe"}
    google_record = next(record for record in records if record["process"] == "chrome.exe")
    assert google_record["provider"] == "Google"
    assert google_record["hit_count"] == 2

    suspicious = web_client.get("/api/history?suspicious=true", headers=headers)
    assert suspicious.status_code == 200
    assert [record["process"] for record in suspicious.json()["records"]] == ["unknown.exe"]
