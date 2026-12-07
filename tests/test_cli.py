import sys

import pytest

from beacon import __version__
from beacon import cli
from beacon.cli import parse_args


def test_history_options_are_parsed(monkeypatch):
    monkeypatch.setattr(
        sys,
        "argv",
        ["beacon", "--history", "--suspicious", "--limit", "12"],
    )

    args = parse_args()

    assert args.history is True
    assert args.suspicious is True
    assert args.limit == 12


def test_web_options_are_parsed(monkeypatch):
    monkeypatch.setattr(sys, "argv", ["beacon", "--web", "--port", "9000", "--interval", "2"])

    args = parse_args()

    assert args.web is True
    assert args.port == 9000
    assert args.interval == 2


@pytest.mark.parametrize("value", ["0", "-1", "nan", "inf", "-inf", "not-a-number"])
def test_scan_interval_rejects_non_positive_or_non_finite_values(monkeypatch, value):
    monkeypatch.setattr(sys, "argv", ["beacon", "--interval", value])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 2


def test_frozen_dns_helper_emits_json_hostname(monkeypatch, capsys):
    monkeypatch.setattr(sys, "argv", ["beacon.exe", "--beacon-internal-resolve-ip", "1.1.1.1"])
    monkeypatch.setattr(cli.socket, "gethostbyaddr", lambda ip: ("one.one.one.one", [], [ip]))

    cli.main()

    assert capsys.readouterr().out.strip() == '"one.one.one.one"'


def test_version_option_reports_package_version(monkeypatch, capsys):
    monkeypatch.setattr(sys, "argv", ["beacon", "--version"])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 0
    assert capsys.readouterr().out.strip() == f"beacon {__version__}"


@pytest.mark.parametrize("value", ["0", "-1", "not-a-number"])
def test_history_limit_rejects_invalid_values(monkeypatch, value):
    monkeypatch.setattr(sys, "argv", ["beacon", "--history", "--limit", value])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 2


@pytest.mark.parametrize("value", ["0", "65536", "not-a-port"])
def test_web_port_rejects_invalid_values(monkeypatch, value):
    monkeypatch.setattr(sys, "argv", ["beacon", "--web", "--port", value])

    with pytest.raises(SystemExit) as exc:
        parse_args()

    assert exc.value.code == 2
