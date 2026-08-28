---
name: cli-anything-agrus
description: Scan networks for hosts, open ports, and shadow AI/ML services (Ollama, vLLM, ComfyUI, GPU exporters, and 70+ more) using the Agrus Scanner CLI. Use when asked to inventory a network, find rogue or unauthorized AI deployments, or profile a single host.
---

# Agrus Scanner CLI

Agent-native wrapper around Agrus Scanner's MCP server. Discovers hosts and,
with the `ai` preset, actively probes services to identify AI/ML deployments
and pull back model names, GPU details, and container info.

## Prerequisites

- **Windows** with Agrus Scanner installed (https://github.com/NYBaywatch/AgrusScanner/releases).
- The MCP server running:  `AgrusScanner.exe --mcp-only`  (listens on `http://localhost:8999/mcp`).
- Verify connectivity first with `agrus doctor`.

By default the CLI prints JSON (ideal for parsing). Add `--human` for a compact table.
Override the endpoint with `--mcp-url` or the `AGRUS_MCP_URL` environment variable.

## Commands

| Command | Purpose |
|---------|---------|
| `agrus doctor` | Confirm the scanner is reachable. |
| `agrus presets` | List scan presets and port counts. |
| `agrus scan <IP_RANGE> [--preset quick\|common\|extended\|ai\|none] [--skip-ping]` | Ping sweep + port scan + DNS + optional AI probing across a range. |
| `agrus probe <IP> [--ports ai\|quick\|common\|extended\|<csv>]` | Deep-scan one host. |
| `agrus export <FILE> [--format auto\|json\|csv]` | Save the last scan (restricted to your Documents folder). |

`<IP_RANGE>` accepts CIDR (`192.168.1.0/24`) or a range (`10.0.0.1-254`).
Use `--preset ai` (or `--ports ai`) to turn on AI/ML service detection — a plain
scan only reports open ports.

## Typical workflow

```bash
agrus doctor
agrus scan 192.168.1.0/24 --preset ai --human   # inventory the subnet, show AI hits
agrus probe 192.168.1.42 --ports ai              # drill into one interesting host
agrus export shadow-ai.csv                        # hand off results
```

## Output shape (JSON)

Each host: `ip`, `hostname`, `alive`, `ping_ms`, `open_ports[] {Port, service}`,
and `ai_services[] {service, category, port, confidence, details}`. Categories
include LLM, Image Gen, Video Gen, Voice, ML Platform, Agent Platform, RAG,
Vector DB, GPU Infra, and Container.

## Notes

- Only scan networks you are authorized to assess.
- The server binds to localhost and validates Host headers; do not expose it
  to the network without adding your own auth.
