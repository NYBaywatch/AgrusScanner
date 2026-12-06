# Competitive Coverage — comparable scanners and what they detect

**Updated:** 2026-12-06
**Purpose:** Reference list for the weekly update routine. These are the tools that do the same job as Agrus Scanner (active network probing for AI/MCP services) *and* publish their detection lists, so we can diff our catalog against theirs on a schedule.

## 1. Comparable tools with published signatures

| Tool | Vendor / author | Type | Where the signatures live |
|---|---|---|---|
| **Julius** | Praetorian (open source, Apache-2.0) | Active HTTP fingerprinter, 64 services | `probes/*.yaml` — https://github.com/praetorian-inc/julius |
| **AIMap** | Bishop Fox (open source) | Shodan + live HTTP probing, Nuclei templates | `templates/*.yaml`, `backend/app/services/live_probe.py` — https://github.com/BishopFox/aimap |
| **nmap-ai-recon** (`llm-info`, `mcp-info`, `mcp-enum` NSE) | NCC Group / insidetrust (submitted to nmap-dev, Q2 2026) | Nmap scripts | https://github.com/insidetrust/nmap-ai-recon |
| **shadow-mcp-scanner** | themsquared (open source) | MCP-only, read-only (`server/discover`, `initialize`, `GET /sse`, `tools/list`) | https://github.com/themsquared/shadow-mcp-scanner |
| **MCP-Scanner** | Knostic (open source) | Shodan filters + HTTP/SSE verification for MCP | `shodan_filters.json` — https://github.com/knostic/MCP-Scanner |
| **Ollama Scanner** | Derk van der Woude (blog + script) | Multi-port fingerprinter, honeypot detection | https://derkvanderwoude.medium.com/ollama-scanner-43f2270bb63f |
| **AI-Infra-Guard** | Tencent Zhuque Lab (open source, MIT) | Active HTTP fingerprinter (160 YAML templates) + ~1,600 CVE checks + MCP/agent-skill inspection | `data/fingerprints/*.yaml` — https://github.com/Tencent/ai-infra-guard |
| **SpooNMAP** | TrustedSec (open source) | masscan+nmap recon wrapper; added a dedicated "Local LLM" NSE detection category (per TrustedSec's Nov 2026 write-up) | `nse/ollama-detect.nse`, `nse/gradio-detect.nse`, `nse/koboldcpp-detect.nse` — https://github.com/trustedsec/spoonmap |

### Not comparable (no published signature list)

Noma Security, Lasso Security, Cisco AI Defense, Protect AI, Zenity, Nightfall, Harmonic, Nudge Security. These discover AI use through SaaS/API traffic, EDR/MDM agents, cloud-provider integrations or code repos, not by probing LAN hosts, and none of them publishes a per-service fingerprint list. runZero has AI-related fingerprints (e.g. the Ollama CVE-2026-7482 query) but the fingerprint database is not public. Skip these in the weekly check; revisit only if one publishes a list.

## 2. What they look for

### Julius (64 probes)
Self-hosted servers: Ollama, vLLM, SGLang, LocalAI, llama.cpp, HF TGI, NVIDIA NIM, NVIDIA TensorRT-LLM, NVIDIA Triton, BentoML, Ray Serve, Aphrodite Engine, Baseten Truss, DeepSpeed-MII, FastChat, GPT4All, Gradio, Jan, KoboldCpp, LM Studio, MLC LLM, Petals, PowerInfer, TabbyAPI, text-generation-webui.
Gateways/proxies: LiteLLM, Bifrost, Envoy AI Gateway, Helicone, Kong AI Gateway, OmniRoute, Portkey AI Gateway, TensorZero.
UIs/RAG/orchestration: AnythingLLM, AstrBot, BetterChatGPT, Dify, Flowise, h2oGPT, HuggingFace Chat UI, Langflow, LibreChat, LobeHub, NextChat, Onyx, OpenClaw, Open WebUI, PrivateGPT, Quivr, RAGFlow, SillyTavern.
MCP: generic MCP server. Generic: OpenAI-compatible.
Cloud (not network-probeable, ignore): AWS Bedrock, Azure OpenAI, Cloudflare AI Gateway, Databricks, Fireworks, Vertex AI, Groq, Modal, Replicate, Salesforce Einstein, Together AI.

### AIMap
MCP, Ollama (`/` → "Ollama is running"), vLLM (`/version`), LiteLLM (`/health`), LocalAI, LangServe/LangChain, OpenClaw/Clawdbot (18789), Open WebUI, LibreChat, Gradio, Streamlit, ComfyUI, Stable Diffusion, HF TGI, generic `/v1/models` with `WWW-Authenticate` classification. Planned: Triton health/model-repository, llama.cpp `/slots`.

### nmap-ai-recon
Ollama (`/api/tags`), vLLM, SGLang, LiteLLM, LocalAI, text-generation-webui (OpenAI-compatible), HF TGI, HF TEI, llama.cpp (`/props`), KoboldCpp (`/api/extra/version`), Triton/KServe v2, TorchServe, Anthropic API (`/v1/messages`), LM Studio. UIs: Open WebUI (`/api/config`), LibreChat, NextChat, LobeChat, Flowise, AnythingLLM. MCP: Streamable HTTP on ~15 paths incl. `/mcp`, `/`, `/api/mcp`; legacy `/sse`.

### shadow-mcp-scanner / Knostic MCP-Scanner
MCP Streamable HTTP (2026-07-28 `server/discover` with `MCP-Protocol-Version` + `Mcp-Method` headers, and `initialize` fallback), legacy HTTP+SSE `GET /sse`. Posture: OPEN / PROTECTED (bare Bearer) / PROTECTED (RFC 9728 `resource_metadata`).

### AI-Infra-Guard (160 fingerprints)
Self-hosted servers largely overlapping our existing catalog (Ollama, Gradio, Jan, Triton, Ray, CrewAI, Dynamo, ChromaDB, etc. under its own naming) plus a long tail of niche/regional tools (Chinese RAG platforms, individual MCP server implementations) and dev tools that aren't AI-specific (Jupyter, TensorBoard, Marimo). Also inspects ~1,600 CVEs and MCP servers/agent skills — out of scope for us (signature-only, no CVE/skill inspection in this catalog).

### SpooNMAP (new this pass)
TrustedSec's masscan+nmap wrapper added NSE scripts for Ollama (11434), Gradio (7860), and KoboldCpp (5001) under a "Local LLM — unauthenticated API access" finding category, confirmed directly in the repo's `nse/*.nse` sources (most recent commit 2026-11-05). All three services are already in our catalog with equal-or-better specificity (body/JSON match vs. NSE's port+banner checks); no gap.

## 3. Gap list as of 2026-12-06 (in a comparable tool, not in our catalog)

Our catalog: 145 probes / 120 services. MCP coverage is already at parity or better (we probe `server/discover`, `initialize`, root mount, `/sse`, `/messages`, the 406 fingerprint and Home Assistant).

**Added this pass** (verified against each service's own docs/source as self-hosted + unauthenticated-GET + distinctive, re-confirming and in some cases upgrading last pass's holds): Baseten Truss (`/openapi.json` title), TensorZero (`/metrics` → `tensorzero_inferences_total`, plus a `/status` → `config_hash` fallback added after review — see note below), HuggingFace Chat UI (`/api/v2/public-config` → `PUBLIC_APP_ASSETS`), Bifrost (`/health` → `db_pings`, confirmed unauthenticated by design via source, not just an artifact of a hosting template), LightLLM (`/get_server_info`, not the too-generic `/health`), MaxKB (`window.MaxKB` root marker), new-api (`/api/status` → `mj_notify_enabled`), BetterChatGPT (root page `bettergpt.chat` reference; no port hint — see note below). Also added Arize Phoenix (not from a comparable tool's own list — surfaced via direct research into the LLM-observability space these tools also cover) via its root page's "Arize Phoenix" branding, port 6006. See `signatures/catalog.json` and the December 2026 README entry.

**Post-merge review correction (CodeRabbit, same day):** three issues were caught and fixed before this landed. (1) GPUStack's `/version` → `git_commit` signature was pulled entirely: the existing generic vLLM probe (`/version` → `version`, specificity 90) also matches GPUStack's response body (it contains the word "version") and outranked GPUStack's specificity 75, so a GPUStack host would have been mislabeled vLLM — and even fixing the ranking wouldn't stop a Deep Scan (which ignores port hints) from mislabeling any unrelated `/version` endpoint that happens to return a `git_commit` field, which is a common build-info convention outside GPUStack. GPUStack's `/version` body is exactly `{"version":...,"git_commit":...}` with nothing more distinctive available, so it's moved back to the gap table below rather than re-added with a workaround. (2) BetterChatGPT's probe had `portHint: 3000` from its bare Dockerfile's `EXPOSE 3000`, but the project's own `docker-compose.yml` maps that to host port 5173 — the hint has been removed so both ports get probed. (3) TensorZero's `tensorzero_inferences_total` metric is only emitted after the gateway serves its first inference request (confirmed in `tensorzero/tensorzero@62eb8f6`), so a freshly started/idle gateway was undetected; added a second signature on `/status` (also unauthenticated by design, per `UNAUTHENTICATED_ROUTES` in `crates/gateway/src/router.rs`) matching its `config_hash` field, which is present from startup.

Remaining gap, checked and either held for a future pass or skipped with a verified reason:

| Service | Seen in | Default port | Notes |
|---|---|---|---|
| Langfuse | AI-Infra-Guard diff | 3000 | Verified via source (`web/src/pages/api/public/health.ts`): no auth check, returns `{"status":...,"version":...}`. Not added this pass — the JSON field names alone are generic (`status`/`version`), so confidence is medium; good candidate for next pass, possibly paired with a path-specific body check if a more distinctive field turns up |
| GPUStack | direct research (not in a comparable tool's list) | 30080 (API port; 80 is only the inference gateway) | Verified via source (`gpustack/routes/probes.py`): unauthenticated `GET /version` → exactly `{"version":...,"git_commit":...}`, nothing more distinctive. Added and then reverted the same day (caught in PR review before merge): the existing generic vLLM `/version`→`version` probe (specificity 90) also matches this body and outranks GPUStack's specificity, so it would mislabel the host as vLLM; worse, a Deep Scan ignores the port hint and would mislabel any unrelated `/version` endpoint that returns a `git_commit` field. **Skip** until GPUStack exposes (or we find) a body/header marker that isn't just `version`+`git_commit` |
| Petals | Julius | 5000 | **Skip** — the self-hosted swarm worker (`petals.cli.run_server`) has no local web page; Julius's HTML match belongs to the centralized `chat.petals.dev`/`health.petals.dev` demo apps, not what a LAN host runs |
| PowerInfer | Julius | 8080 | **Skip** — functionally indistinguishable from llama.cpp (identical `Server` header and `/props` shape); already caught by our generic llama.cpp probe, so a dedicated signature would just relabel an existing hit |
| Envoy AI Gateway | Julius | 80 | **Skip** — official docs describe gateway→provider auth policy but never document an "open by default" client-facing posture; typically fronted by the operator's own ingress auth |
| Kong AI Gateway | Julius | 8001 | **Skip** — Kong's own docs confirm the Admin API listens on `127.0.0.1:8001` (loopback-only) by default since Kong 0.12.0; not reachable from a LAN scan on a correctly configured instance |
| OmniRoute | Julius | 20128 | **Skip** — OmniRoute's own security docs classify both endpoints Julius's probe needs as `LOCAL_ONLY`/require-login by default; the signature only fires on a deliberately misconfigured install |
| LangServe | AIMap | 8000 | **Skip** — deprecated by LangChain since Nov 2024 in favor of LangGraph Platform; the signature is also weak (generic `/invoke`/`/playground` route names, not a hardcoded string) |
| Streamlit | AIMap | 8501 | **Skip** — no distinctive unauthenticated body marker found in Streamlit's own docs; even AIMap only fingerprints it passively via Shodan title/favicon, never an active probe |
| Pipecat | AI-Infra-Guard diff | n/a | **Skip** — confirmed it's a Python framework, not a distinct deployable service: its only "server" is a dev-only local runner (default port 7860) documented for local examples/testing, not a production default; the one fixed port 8080 seen anywhere is a third-party Railway template with its own auth, not upstream Pipecat |
| Mem0 | AI-Infra-Guard diff | n/a | **Skip** — confirmed via Mem0's current self-hosted REST API docs: auth is "On by default" (JWT for the dashboard, `X-API-Key` for clients); the docs explicitly note older builds allowed open access when `ADMIN_API_KEY` was unset, so stray reports of an open-by-default Mem0 describe a stale/older build, not the current one |

Also worth adding for parity: a `/slots` or `/props` probe for llama.cpp if ours only uses `/health`, and posture classification of `WWW-Authenticate` on 401 (RFC 9728 `resource_metadata` vs bare Bearer) for MCP results. (Note: our catalog already has both `/props` and `/slots` for llama.cpp, so that first item is done.)

## 4. How the weekly routine uses this

See the "Competitive coverage check" section in the routine instructions. Summary: once a month, re-read the signature sources in section 1, diff against `signatures/catalog.json`, add only services that expose an unauthenticated HTTP endpoint, respect the ~10-probe cap, and update section 3 of this file with what was added or what remains.
