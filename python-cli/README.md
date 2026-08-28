# cli-anything-agrus

Agent-native CLI harness for [Agrus Scanner](https://github.com/NYBaywatch/AgrusScanner) — network reconnaissance and AI/ML service detection from the terminal, for [CLI-Anything](https://github.com/HKUDS/CLI-Anything)-compatible agents (Claude Code, OpenClaw, Cursor, …).

It wraps Agrus's MCP server as plain Click commands with JSON output, so an agent can inventory a subnet or profile a host without speaking MCP directly.

## Requirements

- **Windows** with Agrus Scanner installed ([releases](https://github.com/NYBaywatch/AgrusScanner/releases)).
- The scanner running as an MCP server: `AgrusScanner.exe --mcp-only` (serves `http://localhost:8999/mcp`).

## Install

```bash
pip install "git+https://github.com/NYBaywatch/AgrusScanner.git#subdirectory=python-cli"
```

## Use

```bash
agrus doctor                                    # check the server is up
agrus presets                                   # list scan presets
agrus scan 192.168.1.0/24 --preset ai --human   # subnet inventory with AI detection
agrus probe 192.168.1.42 --ports ai             # deep-scan one host
agrus export results.csv                         # save the last scan
```

Default output is JSON; add `--human` for a table. Point at a non-default
endpoint with `--mcp-url` or the `AGRUS_MCP_URL` environment variable. Both
`agrus` and `cli-anything-agrus` are installed as command names.

## Develop / test

```bash
pip install -e . pytest
pytest                               # unit tests; e2e tests self-skip without a live server
```

See [`SKILL.md`](cli_anything/agrus/skills/SKILL.md) for the agent-facing usage guide.

## License

MIT
