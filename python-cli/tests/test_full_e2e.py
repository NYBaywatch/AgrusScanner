"""End-to-end tests against a live Agrus MCP server.

Skipped automatically unless a server is reachable. Point AGRUS_MCP_URL at a
running ``AgrusScanner.exe --mcp-only`` instance to exercise these.
"""

import os

import pytest

from cli_anything.agrus import mcp_client
from cli_anything.agrus.cli import main
from click.testing import CliRunner


def _server_reachable() -> bool:
    try:
        mcp_client.call_tool("list_presets", {}, timeout=5.0)
        return True
    except Exception:
        return False


pytestmark = pytest.mark.skipif(
    not _server_reachable(),
    reason="No Agrus MCP server reachable (set AGRUS_MCP_URL and run AgrusScanner.exe --mcp-only)",
)


def test_list_presets_live():
    data = mcp_client.call_tool("list_presets", {})
    names = {p["name"] for p in data}
    assert {"quick", "ai"} <= names


def test_doctor_live():
    result = CliRunner().invoke(main, ["doctor"])
    assert result.exit_code == 0
    assert "reachable" in result.output


def test_probe_localhost_live():
    # Loopback should at least return a well-formed host record.
    data = mcp_client.call_tool("probe_host", {"ip": "127.0.0.1", "ports": "quick"})
    assert "ip" in data
    assert data["ip"] == "127.0.0.1"
