from __future__ import annotations

import re
import urllib.error
import urllib.request
from dataclasses import dataclass

BASE_URL = "http://127.0.0.1:8765"

ERROR_CODES = [400, 401, 403, 404, 405, 408, 422, 429, 500, 502, 503, 504]


@dataclass
class CheckResult:
    name: str
    url: str
    expected_status: int
    actual_status: int
    ok: bool
    notes: str = ""


def fetch(
    url: str,
    method: str = "GET",
    data: bytes | None = None,
    headers: dict | None = None,
) -> tuple[int, str, dict]:
    req = urllib.request.Request(url, data=data, headers=headers or {}, method=method)
    try:
        with urllib.request.urlopen(req, timeout=5) as resp:
            body = resp.read().decode("utf-8", errors="replace")
            return resp.status, body, dict(resp.headers)
    except urllib.error.HTTPError as exc:
        body = exc.read().decode("utf-8", errors="replace")
        return exc.code, body, dict(exc.headers)


def check_css_assets(html: str, page_name: str) -> list[str]:
    issues: list[str] = []
    # Перевіряємо всі підключені <link rel="stylesheet" href="...">
    css_links = re.findall(
        r'<link[^>]+rel=["\']stylesheet["\'][^>]+href=["\']([^"\']+)["\']',
        html,
        flags=re.IGNORECASE,
    )
    if not css_links and "<style>" not in html:
        issues.append(f"[{page_name}] Не знайдено жодного CSS (<link> або <style>)")
        return issues

    for href in css_links:
        if href.startswith("http://") or href.startswith("https://"):
            continue
        css_url = f"{BASE_URL}{href if href.startswith('/') else '/' + href}"
        status, css_body, _ = fetch(css_url)
        if status != 200:
            issues.append(f"[{page_name}] CSS {href} повернув HTTP {status}")
            continue
        if len(css_body.strip()) < 50:
            issues.append(
                f"[{page_name}] CSS {href} майже порожній ({len(css_body)} байт)"
            )
        if css_body.count("{") != css_body.count("}"):
            issues.append(
                f"[{page_name}] Незбалансовані дужки в {href}: '{{'={css_body.count('{')}, '}}'={css_body.count('}')}"
            )
    return issues


def main() -> None:
    results: list[CheckResult] = []
    css_issues: list[str] = []

    # 1. Головна сторінка
    status, html, _ = fetch(f"{BASE_URL}/")
    results.append(
        CheckResult("Dashboard /", f"{BASE_URL}/", 200, status, status == 200)
    )
    css_issues.extend(check_css_assets(html, "Dashboard /"))
    if "beacon-status-beta" in html:
        css_issues.append(
            "[Dashboard /] У HTML ще залишився meta-тег beacon-status-beta!"
        )

    # 2. Режим паузи
    paused_url = f"{BASE_URL}/status?mode=paused"
    status, html, _ = fetch(paused_url)
    has_paused = "Monitoring paused" in html or "PAUSED" in html
    results.append(
        CheckResult(
            "Status PAUSED", paused_url, 200, status, status == 200 and has_paused
        )
    )
    css_issues.extend(check_css_assets(html, "Status PAUSED"))

    # 3. Усі HTTP коди через /status?code=...
    for code in ERROR_CODES:
        url = (
            f"{BASE_URL}/status?code={code}"
            f"&detail=Simulated+HTTP+{code}+diagnostic+message+for+layout+check"
            f"&reference=DEAD{code:04d}"
        )
        status, html, _ = fetch(url)
        has_code = str(code) in html
        has_return = 'href="/"' in html
        ok = status == code and has_code and has_return
        note = "" if ok else f"has_code={has_code}, has_return={has_return}"
        results.append(CheckResult(f"/status?code={code}", url, code, status, ok, note))
        if code in (404, 500):
            css_issues.extend(check_css_assets(html, f"Status {code}"))

    # 4. Реальні HTTP-помилки на роутах
    # 404 на неіснуючу сторінку (має віддати HTML status.html, а не JSON!)
    status, body, headers = fetch(f"{BASE_URL}/non-existent-route-test")
    is_html = "text/html" in headers.get("Content-Type", "")
    results.append(
        CheckResult(
            "Real 404 HTML",
            f"{BASE_URL}/non-existent-route-test",
            404,
            status,
            status == 404 and is_html,
            f"Content-Type={headers.get('Content-Type')}",
        )
    )

    # 405 Method Not Allowed на /
    status, body, headers = fetch(f"{BASE_URL}/", method="POST", data=b"{}")
    is_html = "text/html" in headers.get("Content-Type", "")
    results.append(
        CheckResult(
            "Real 405 HTML",
            "POST /",
            405,
            status,
            status == 405 and is_html,
            f"Content-Type={headers.get('Content-Type')}",
        )
    )

    # 401 на API (має лишитися JSON, а не HTML!)
    status, body, headers = fetch(f"{BASE_URL}/api/whitelist")
    is_json = "application/json" in headers.get("Content-Type", "")
    results.append(
        CheckResult(
            "Real 401 API JSON",
            "GET /api/whitelist",
            401,
            status,
            status == 401 and is_json,
            f"Content-Type={headers.get('Content-Type')}",
        )
    )

    # 422 на API (невалідний JSON body)
    status, body, headers = fetch(
        f"{BASE_URL}/api/trust",
        method="POST",
        data=b'{"wrong_field": 123}',
        headers={"Content-Type": "application/json"},
    )
    is_json = "application/json" in headers.get("Content-Type", "")
    results.append(
        CheckResult(
            "Real 422 API JSON",
            "POST /api/trust (invalid)",
            422,
            status,
            status == 422 and is_json,
            f"Content-Type={headers.get('Content-Type')}",
        )
    )

    print("\n=== STATUS ROUTES CHECK ===")
    failed = 0
    for r in results:
        mark = "PASS" if r.ok else "FAIL"
        if not r.ok:
            failed += 1
        print(
            f"[{mark}] {r.name:<24} expected={r.expected_status} actual={r.actual_status} {r.notes}"
        )

    print("\n=== CSS & HTML ASSETS CHECK ===")
    if not css_issues:
        print("[PASS] Усі CSS-файли завантажились без синтаксичних помилок дужок.")
    else:
        for issue in css_issues:
            print(f"[WARN] {issue}")

    print(f"\nПідсумок: {len(results) - failed}/{len(results)} перевірок пройдено.")


if __name__ == "__main__":
    main()
