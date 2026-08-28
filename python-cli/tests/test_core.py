"""Unit tests — no running scanner required."""

import json

import pytest
from click.testing import CliRunner

from cli_anything.agrus import mcp_client
from cli_anything.agrus.cli import main


# ---- URL resolution ----

def test_resolve_url_precedence(monkeypatch):
    monkeypatch.delenv("AGRUS_MCP_URL", raising=False)
    assert mcp_client.resolve_url() == mcp_client.DEFAULT_URL
    monkeypatch.setenv("AGRUS_MCP_URL", "http://host:1234/mcp")
    assert mcp_client.resolve_url() == "http://host:1234/mcp"
    assert mcp_client.resolve_url("http://explicit/mcp") == "http://explicit/mcp"


# ---- response parsing ----

def _envelope(inner):
    return {"jsonrpc": "2.0", "id": 1,
            "result": {"content": [{"type": "text", "text": json.dumps(inner)}]}}


def test_parse_plain_json_body():
    body = json.dumps(_envelope([{"ip": "10.0.0.1", "alive": True}]))
    out = mcp_client.parse_body(200, "application/json", body)
    assert out == [{"ip": "10.0.0.1", "alive": True}]


def test_parse_sse_body():
    body = "event: message\ndata: " + json.dumps(_envelope({"ok": 1})) + "\n\n"
    out = mcp_client.parse_body(200, "text/event-stream", body)
    assert out == {"ok": 1}


def test_parse_multiline_sse():
    inner = _envelope({"n": 2})
    body = "event: message\ndata: " + json.dumps(inner) + "\n"
    out = mcp_client.parse_body(200, "text/event-stream", body)
    assert out == {"n": 2}


def test_parse_http_error_raises():
    with pytest.raises(mcp_client.AgrusError):
        mcp_client.parse_body(500, "application/json", "boom")


def test_parse_mcp_error_raises():
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "error": {"message": "bad range"}})
    with pytest.raises(mcp_client.AgrusError):
        mcp_client.parse_body(200, "application/json", body)


def test_extract_result_without_content():
    # Some tools may return a bare result object.
    assert mcp_client._extract_result({"result": {"exported": 3}}) == {"exported": 3}


# ---- CLI wiring (call_tool patched) ----

def test_scan_emits_json(monkeypatch):
    captured = {}

    def fake(tool, args, url=None, timeout=600.0):
        captured["tool"] = tool
        captured["args"] = args
        return [{"ip": "10.0.0.5", "hostname": "box", "ping_ms": 3,
                 "open_ports": [{"port": 11434, "service": "ollama"}],
                 "ai_services": [{"category": "LLM", "service": "Ollama",
                                  "port": 11434, "details": "llama3"}]}]

    monkeypatch.setattr("cli_anything.agrus.cli.call_tool", fake)
    result = CliRunner().invoke(main, ["scan", "10.0.0.0/24", "--preset", "ai"])
    assert result.exit_code == 0
    assert captured["tool"] == "scan_network"
    assert captured["args"] == {"ip_range": "10.0.0.0/24", "preset": "ai", "skip_ping": False}
    assert "11434" in result.output


def test_scan_human_output(monkeypatch):
    monkeypatch.setattr("cli_anything.agrus.cli.call_tool",
                        lambda *a, **k: [{"ip": "10.0.0.5", "hostname": "box",
                                          "ping_ms": 3, "open_ports": [], "ai_services": []}])
    result = CliRunner().invoke(main, ["--human", "scan", "10.0.0.0/24"])
    assert result.exit_code == 0
    assert "10.0.0.5" in result.output
    assert "box" in result.output


def test_probe_passes_ports(monkeypatch):
    captured = {}
    monkeypatch.setattr("cli_anything.agrus.cli.call_tool",
                        lambda tool, args, **k: captured.update(tool=tool, args=args) or {})
    result = CliRunner().invoke(main, ["probe", "10.0.0.9", "--ports", "8000,11434"])
    assert result.exit_code == 0
    assert captured["args"] == {"ip": "10.0.0.9", "ports": "8000,11434"}


def test_invalid_preset_rejected():
    result = CliRunner().invoke(main, ["scan", "10.0.0.0/24", "--preset", "bogus"])
    assert result.exit_code != 0


def test_human_handles_pascalcase_port(monkeypatch):
    # The C# server serializes the port number as "Port" (PascalCase); the
    # human renderer must not KeyError on real data.
    monkeypatch.setattr("cli_anything.agrus.cli.call_tool",
                        lambda *a, **k: {"ip": "127.0.0.1", "hostname": "h", "ping_ms": 0,
                                         "open_ports": [{"Port": 3389, "service": "rdp"}],
                                         "ai_services": []})
    result = CliRunner().invoke(main, ["--human", "probe", "127.0.0.1"])
    assert result.exit_code == 0
    assert "3389/rdp" in result.output


def test_string_result_is_surfaced_as_error(monkeypatch):
    # An MCP tool-level failure comes back as a bare string, not a host list.
    monkeypatch.setattr("cli_anything.agrus.cli.call_tool",
                        lambda *a, **k: "An error occurred invoking 'scan_network'.")
    result = CliRunner().invoke(main, ["scan", "127.0.0.1-2"])
    assert result.exit_code != 0
    assert isinstance(result.exception, mcp_client.AgrusError)
    assert "Scanner error" in str(result.exception)
