"""Agent-native CLI for Agrus Scanner.

Wraps the four MCP tools (scan_network, probe_host, export_results,
list_presets) as Click subcommands. Every command prints JSON by default so
agents can parse it; ``--human`` renders a compact table for people.
"""

from __future__ import annotations

import json
import sys

import click

from . import __version__
from .mcp_client import AgrusError, call_tool, resolve_url


def _require_structured(data):
    """A bare string from a scan tool is an MCP-level error message, not data."""
    if isinstance(data, str):
        raise AgrusError(f"Scanner error: {data}")
    return data


def _emit(data, human: bool, human_renderer=None) -> None:
    if human and human_renderer is not None:
        human_renderer(data)
    else:
        click.echo(json.dumps(data, indent=2))


def _get(d: dict, *keys, default="?"):
    """First present key wins — the scanner serializes some fields PascalCase."""
    for k in keys:
        if k in d:
            return d[k]
    return default


def _render_hosts(data) -> None:
    hosts = data if isinstance(data, list) else [data]
    if not hosts:
        click.echo("No live hosts found.")
        return
    for h in hosts:
        ports = ", ".join(
            f"{_get(p, 'port', 'Port')}/{_get(p, 'service', 'ServiceName', default='?')}"
            for p in h.get("open_ports", [])
        )
        ai = ", ".join(
            f"[{_get(a, 'category', 'Category')}] "
            f"{_get(a, 'service', 'ServiceName')}:{_get(a, 'port', 'Port')}"
            + (f" ({_get(a, 'details', 'Details', default='')})"
               if _get(a, "details", "Details", default="") else "")
            for a in h.get("ai_services", [])
        )
        name = h.get("hostname") or ""
        ping = f"{h['ping_ms']}ms" if h.get("ping_ms") is not None else "-"
        click.echo(f"{h.get('ip', '?'):<16} {name:<28} {ping:>7}")
        if ports:
            click.echo(f"    ports: {ports}")
        if ai:
            click.secho(f"    AI:    {ai}", fg="cyan")


def _render_presets(data) -> None:
    for p in data:
        click.echo(f"{p['name']:<10} {p['port_count']:>6} ports")


@click.group(context_settings={"help_option_names": ["-h", "--help"]})
@click.version_option(__version__, prog_name="cli-anything-agrus")
@click.option("--mcp-url", default=None, envvar="AGRUS_MCP_URL",
              help="Agrus MCP endpoint (default: http://localhost:8999/mcp).")
@click.option("--human", is_flag=True, help="Human-readable output instead of JSON.")
@click.pass_context
def main(ctx: click.Context, mcp_url: str | None, human: bool) -> None:
    """Agrus Scanner — network recon and AI/ML service detection.

    Requires AgrusScanner.exe running in --mcp-only mode (Windows).
    """
    ctx.obj = {"url": mcp_url, "human": human}


@main.command()
@click.argument("ip_range")
@click.option("--preset", type=click.Choice(["quick", "common", "extended", "ai", "none"]),
              default="quick", help="Port preset (use 'ai' to run AI/ML probing).")
@click.option("--skip-ping", is_flag=True, help="Scan every IP even if it does not answer ping.")
@click.pass_context
def scan(ctx: click.Context, ip_range: str, preset: str, skip_ping: bool) -> None:
    """Scan an IP range (CIDR like 192.168.1.0/24 or range like 10.0.0.1-254)."""
    data = call_tool("scan_network",
                     {"ip_range": ip_range, "preset": preset, "skip_ping": skip_ping},
                     url=ctx.obj["url"])
    _emit(_require_structured(data), ctx.obj["human"], _render_hosts)


@main.command()
@click.argument("ip")
@click.option("--ports", default="ai",
              help="Comma-separated ports, or a preset name (quick/common/extended/ai).")
@click.pass_context
def probe(ctx: click.Context, ip: str, ports: str) -> None:
    """Deep-scan a single IP with port scan and AI/ML detection."""
    data = call_tool("probe_host", {"ip": ip, "ports": ports}, url=ctx.obj["url"])
    _emit(_require_structured(data), ctx.obj["human"], _render_hosts)


@main.command()
@click.pass_context
def presets(ctx: click.Context) -> None:
    """List scan presets and their port counts."""
    data = call_tool("list_presets", {}, url=ctx.obj["url"])
    _emit(data, ctx.obj["human"], _render_presets)


@main.command()
@click.argument("file_path")
@click.option("--format", "fmt", type=click.Choice(["auto", "json", "csv"]), default="auto",
              help="Export format (default: inferred from file extension).")
@click.pass_context
def export(ctx: click.Context, file_path: str, fmt: str) -> None:
    """Export the last scan results to a file (restricted to your Documents folder)."""
    data = call_tool("export_results", {"file_path": file_path, "format": fmt}, url=ctx.obj["url"])
    _emit(data, ctx.obj["human"], lambda d: click.echo(
        f"Exported {d.get('exported', '?')} record(s) to {d.get('path', file_path)}"))


@main.command()
@click.pass_context
def doctor(ctx: click.Context) -> None:
    """Check connectivity to the Agrus MCP server."""
    url = resolve_url(ctx.obj["url"])
    try:
        call_tool("list_presets", {}, url=ctx.obj["url"], timeout=10.0)
    except AgrusError as exc:
        click.secho(f"✗ {exc}", fg="red")
        sys.exit(1)
    click.secho(f"✓ Agrus Scanner reachable at {url}", fg="green")


def _run() -> None:
    try:
        main(standalone_mode=False)
    except AgrusError as exc:
        click.secho(str(exc), fg="red", err=True)
        sys.exit(1)
    except click.ClickException as exc:
        exc.show()
        sys.exit(exc.exit_code)


if __name__ == "__main__":
    _run()
