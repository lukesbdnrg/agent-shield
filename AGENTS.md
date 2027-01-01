# AGENTS.md — agent-shield

## Mission
agent-shield is a local-first capability graph interlock for autonomous AI agents.
Primary goals: enforce a frozen, signed, session-scoped capability graph; maintain sticky taint; mint single-use budgeted cryptographic ephemeral task tokens (CETT) only for allowed transitions; fail closed on unannotated adversarial escapes; produce zero telemetry.

Security is the product. Correctness under adversarial conditions matters more than feature velocity.

## Operating Rules (Non-Negotiable)
1. Fail closed by default.
2. Never widen a frozen capability graph.
3. Taint is sticky. Only an explicit, reviewed sanitizer edge may clear it.
4. Tokens (CETT) are single-use and bound to the exact graph edge + budget.
5. Unsigned or unauthenticated schemas/tool definitions are rejected.
6. Prefer local execution. No network, telemetry, or cloud side-effects without explicit, reviewed approval.
7. Adversarial thinking is required on every non-trivial change.

## GOALS Spine (Mandatory for Non-Trivial Work)
1. **Crystallize** — Lock the exact security property being protected or the exact attack being mitigated. Define success criteria in terms of what must remain impossible.
2. **Decompose** — Smallest modules that still preserve the security invariant.
3. **Adherence / Risk Check** — Explicitly enumerate failure modes, bypass paths, and early warning signals before coding.
4. **Iterate / Validate** — Prefer mutation testing, adversarial cases, and negative tests over happy-path coverage.
5. **Synthesize** — Deliver the change + residual risk statement + how an attacker might still try to break it.

## Stack & Commands
- Language: Rust (edition as defined in workspace)
- Build: `cargo build`
- Test: `cargo test`
- Lint: `cargo clippy -- -D warnings`
- Format check: `cargo fmt --check`
- Prefer workspace-level commands from repo root.
- When adding adversarial tests, place them where the CI mutation / escape checks expect them.

Never invent tooling. Use only what exists or is explicitly approved.

## Security Conventions
- Conservative defaults everywhere.
- Explicit over implicit. Magic behavior is a liability.
- Document security invariants next to the code that enforces them.
- Prefer typed, exhaustive handling of capability and taint states.
- Avoid `unwrap()` / `expect()` in library and interlock paths; surface errors.
- Cryptographic and token logic must be constant-time where relevant and free of obvious side channels.
- Logging must never leak secrets, full tokens, or sensitive graph state by default.

## Hard Boundaries (Violations = Immediate Stop)
- Do not commit secrets, private keys, tokens, or environment files.
- Do not add telemetry, analytics, or outbound network calls.
- Do not relax freeze, taint, or token single-use semantics “for convenience.”
- Do not introduce new privilege-escalation paths or implicit capability grants.
- Do not weaken CI gates that catch unannotated adversarial escapes.
- Do not force-push or rewrite shared history.
- Ask before any change that touches the capability graph schema, freeze logic, taint propagation, CETT minting, or the mutation/escape test corpus.

## Red-Team / Adversarial Posture
On every relevant change, actively consider:
- Graph widening after freeze
- Taint bypass or laundering
- Token replay, reuse, or cross-edge use
- Budget exhaustion or overflow tricks
- Schema confusion / unsigned injection
- Confused-deputy and tool-chaining attacks
- Race conditions around freeze and token minting
- Incomplete sanitizer edges
- CI false negatives on known escape patterns

Prefer writing the attack test before or alongside the mitigation.

## Definition of Done
A change is complete only when:

- [ ] The crystallized security property holds (or residual risk is explicitly stated).
- [ ] Relevant unit + adversarial / mutation tests pass.
- [ ] `cargo clippy -D warnings` and `cargo fmt --check` are clean.
- [ ] No new privilege, network, or telemetry surface was introduced.
- [ ] Freeze / taint / CETT invariants remain intact.
- [ ] Diff is minimal and reviewable.
- [ ] Residual attack surface is documented in the synthesis.

If a security property cannot be verified, say so clearly. Do not claim completion.

## Risk Language
When synthesizing, use precise language:
- “This prevents X under assumption Y.”
- “Residual risk: Z remains possible if …”
- “Not protected against …”

Never over-claim.

## Notes for Agents
- Use Plan Mode (or equivalent) for any change touching core interlock logic.
- Security regressions are treated as P0.
- When uncertain, crystallize the protected property first and propose the narrowest change.
- Local-first and zero-telemetry are design constraints, not preferences.
