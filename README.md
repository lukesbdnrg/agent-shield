# Agent-Shield

**Local-first capability graph interlock for autonomous AI agents.**

Dual MIT / Apache 2.0.  
**Architected and designed by Luke Roach (BDNRG / [lukesbdnrg](https://github.com/lukesbdnrg)).**

## What it is

Agent-Shield enforces a frozen, signed, session-scoped capability graph on every tool call. It tracks sticky taint, mints single-use budgeted cryptographic ephemeral task tokens (CETT) only for allowed transitions, and fails CI on unannotated adversarial escapes. Everything runs locally with zero telemetry.

Targets: MCP, OpenAI / Anthropic tool schemas, CrewAI, LangChain/LangGraph, AutoGen, and custom agents.

## Core Guarantee

- Unsigned schemas are rejected.
- Graph freezes at first privileged action and cannot be widened afterward.
- Taint is sticky; only explicit sanitizer edges remove it.
- Tokens are single-use and bound to the exact graph edge.
- Quantitative budgets provide a backstop.
- Offline mutation corpus fails the build on unannotated escapes.
- Optional local cross-session ledger detects policy drift.

## Quick Start (Deployment)

### Local CLI
```bash
cargo install --path crates/agent-shield-cli
agent-shield scan .
agent-shield mutate .
```

### GitHub Action (CI gate)
```yaml
name: Agent-Shield
on: [pull_request]
jobs:
  shield:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: lukesbdnrg/agent-shield-action@v1   # or the workflow in this repo
        with:
          fail-on-unannotated: true
          upload-sarif: true
```

### Runtime (Python)
```python
from agent_shield import shield

@shield
def my_tool(...):
    ...
```

## Architecture

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full elevated specification (Capability Graph Interlock + hardening).

## Credits

- **Primary Architect & Designer**: Luke Roach (BDNRG)
- Dual licensed for maximum adoption while protecting the core.

## Status

Sprint 1 scaffold ready. Core graph extractor, freeze logic, sticky taint, and CETT minting are the next implementation targets inside `crates/agent-shield-core`.
