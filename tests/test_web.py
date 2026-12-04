import time

import pytest
from fastapi.testclient import TestClient

from beacon.monitor import NetworkMonitor
from beacon.web import app as web_app


@pytest.fixture
def web_client(tmp_path, monkeypatch):
    monkeypatch.setattr(web_app, "WHITELIST_PATH", tmp_path / "whitelist.json")
    monkeypatch.setattr(web_app, "HISTORY_DB_PATH", tmp_path / "history.db")

    scanned_connections = [
        {
            "pid": 101,
            "process": "chrome.exe",
            "remote_ip": "142.250.72.14",
            "hostname": "a1.1e100.net",
            "remote_port": 443,
            "status": "ESTABLISHED",
            "roast": "SIZZLING",
            "count": 2,
        },
        {
            "pid": 202,
            "process": "unknown.exe",
            "remote_ip": "198.51.100.10",
            "hostname": "malicious.example",
            "remote_port": 4444,
            "status": "ESTABLISHED",
            "roast": "BURNT",
            "count": 1,
        },
    ]
    monkeypatch.setattr(
        NetworkMonitor,
        "scan",
        lambda self: [dict(connection) for connection in scanned_connections],
    )

    app = web_app.create_app(session_token="test-session-token", interval=60)
    with TestClient(app) as client:
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            history = client.get(
                "/api/history", headers={"X-Beacon-Token": "test-session-token"}
            ).json()["records"]
            if len(history) == len(scanned_connections):
                break
            time.sleep(0.01)
        yield client


def test_api_endpoints_require_session_token(web_client):
    assert web_client.get("/api/whitelist").status_code == 401
    assert web_client.post("/api/trust", json={"process": "chrome.exe"}).status_code == 401
    assert web_client.post("/api/untrust", json={"process": "chrome.exe"}).status_code == 401
    assert web_client.get("/api/history").status_code == 401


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
