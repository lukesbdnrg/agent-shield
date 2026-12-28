# Agent-Shield Elevated Architecture

**Capability Graph Interlock + Hardening**  
Architected by Luke Roach (BDNRG).

## Core Method

Derive a session-scoped capability graph from attested tool schemas + history. Freeze it at the first privileged action. Track sticky taint. Verify every proposed call against the frozen graph. Mint a single-use budgeted CETT only on success. Fail CI if the offline mutation corpus finds an unannotated escape.

## Layers

1. **Schema Attestation** — Ed25519 signatures required. Unsigned schemas rejected.
2. **Graph Extractor & Freeze** — Directed graph of transitions, dependencies, rates, taint barriers. Freezes on first privileged call; post-freeze only narrowing allowed.
3. **Sticky Taint & Provenance** — Labels stick until an explicit sanitizer edge removes them and emits provenance.
4. **Capability Budget Tokens (CETT)** — Single-use, edge-hash-bound, with numeric budgets (calls/bytes/duration).
5. **MACA (graph-native)** — Priority matrix and cascade breaker encoded as graph constraints.
6. **Cross-Session Dependency Ledger** — Optional local append-only log of graph hashes for drift detection.
7. **Offline Mutation Engine** — Versioned corpus + `allow-sequences.toml`. Unannotated escapes fail build.
8. **Differential Graph Diff** — GitHub Action posts edge diffs and mutation changes on PRs.
9. **WASM Verifier** — Minimal graph check for browser/edge.
10. **Optional Formal Subset** — Alloy/TLA+ emitter for high-severity subgraphs.

## Security Properties

- Local-first, zero telemetry, zero network from core binary.
- Graph cannot be widened after freeze.
- Taint cannot be silently dropped.
- Tokens bound to exact allowed transition.
- CI enforces the mutation gate.

## Sprint Mapping

- Sprint 1: Core graph, freeze, taint, signatures, basic CETT, SARIF.
- Sprint 2: Budgets, mutation corpus, PyO3, WASM.
- Sprint 3: Action + diff, adapters, binaries.
- Sprint 4: Ledger, formal emitter, docs, sandbox, launch.

This specification is the source of truth for implementation.
