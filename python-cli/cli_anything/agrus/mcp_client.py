"""Minimal MCP client for the Agrus Scanner Streamable-HTTP server.

Agrus runs ``AgrusScanner.exe --mcp-only``, exposing a Model Context Protocol
server on ``http://localhost:8999/mcp``. Each tool returns a JSON string in the
MCP ``content[0].text`` field; this client calls a tool and hands back that
parsed JSON so the CLI can format it.

The transport mirrors the proven OpenClaw plugin: a single JSON-RPC
``tools/call`` POST. Responses are accepted as either a plain JSON body or an
SSE ``data:`` stream, since Streamable-HTTP servers may answer with either.
"""

from __future__ import annotations

import json
import os
from typing import Any

import requests

DEFAULT_URL = "http://localhost:8999/mcp"


class AgrusError(RuntimeError):
    """Raised when the scanner cannot be reached or returns an error."""


def resolve_url(explicit: str | None = None) -> str:
    """CLI flag > AGRUS_MCP_URL env var > default localhost endpoint."""
    return explicit or os.environ.get("AGRUS_MCP_URL") or DEFAULT_URL


def _extract_result(payload: dict[str, Any]) -> Any:
    """Pull the tool's JSON out of an MCP JSON-RPC response envelope."""
    if payload.get("error"):
        raise AgrusError(f"MCP error: {payload['error'].get('message', payload['error'])}")
    result = payload.get("result", {})
    content = result.get("content") if isinstance(result, dict) else None
    if content:
        text = content[0].get("text")
        if text:
            try:
                return json.loads(text)
            except (ValueError, TypeError):
                return text
    return result


def parse_body(status_code: int, content_type: str, body: str) -> Any:
    """Parse a JSON or SSE response body into the tool's result.

    Split out from the network call so it can be unit-tested without a server.
    """
    if status_code >= 400:
        raise AgrusError(f"Scanner returned HTTP {status_code}: {body[:200]}")

    text = body.strip()
    if "text/event-stream" in (content_type or "") or text.startswith("event:"):
        # Concatenate the payload of every ``data:`` line in the SSE stream.
        data = "".join(
            line[len("data:"):].strip()
            for line in text.splitlines()
            if line.startswith("data:")
        )
        if not data:
            raise AgrusError("Empty SSE response from scanner")
        payload = json.loads(data)
    else:
        payload = json.loads(text)
    return _extract_result(payload)


def call_tool(tool: str, arguments: dict[str, Any], url: str | None = None,
              timeout: float = 600.0) -> Any:
    """Invoke an MCP tool and return its parsed JSON result."""
    endpoint = resolve_url(url)
    request = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {"name": tool, "arguments": arguments},
    }
    try:
        resp = requests.post(
            endpoint,
            json=request,
            headers={
                "Content-Type": "application/json",
                "Accept": "application/json, text/event-stream",
            },
            timeout=timeout,
        )
    except requests.exceptions.ConnectionError as exc:
        raise AgrusError(
            f"Could not reach Agrus Scanner at {endpoint}. "
            "Start it with:  AgrusScanner.exe --mcp-only"
        ) from exc
    except requests.exceptions.Timeout as exc:
        raise AgrusError(f"Scan timed out after {timeout}s at {endpoint}") from exc

    return parse_body(resp.status_code, resp.headers.get("Content-Type", ""), resp.text)
