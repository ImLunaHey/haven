---
name: haven-integration-acceptance
description: Implement and review Haven device and provider integrations end to end across native Rust adapters, configuration, domain types, generated bindings, queries, UI, discovery, certification, and tests. Use when adding or changing an integration, protocol or provider adapter, discovered-device flow, integration settings, supported capabilities, or acceptance criteria.
---

# Haven Integration Acceptance

Ship an integration as a complete Haven capability, not merely a working protocol call. Apply `haven-product-boundaries`, `build-modular-rust`, and `build-native-extractable-code` alongside this skill when their triggers apply.

## Define the capability contract

Before editing, write down:

- The user-visible capability and the native protocol, open standard, or first-party provider API that supplies it.
- Whether the integration is local, cloud-backed, or hybrid, and what remains useful during an outage.
- Required configuration and credentials, discovery and stable-identity behavior, supported reads and controls, and explicit unsupported operations.
- The event, history, automation, health, and certification evidence the capability should produce.

Use comparison platforms only as research inputs. Keep their entities, services, configuration vocabulary, and dependencies out of Haven's product model.

## Trace the complete vertical slice

Inspect an existing integration with similar transport and lifecycle, then account for every applicable layer:

1. **Configuration:** Add a typed `haven.toml` shape, a complete `haven.example.toml` example, safe defaults, validation, secret redaction, and hot reload where the surrounding subsystem supports it.
2. **Adapter:** Keep protocol and provider details in a focused Rust module or crate with a narrow API. Run it in-process; do not shell out to an interpreter, CLI, or sidecar.
3. **Lifecycle:** Bound discovery, connection, polling, subscriptions, retries, and shutdown. Make cancellation and recovery explicit.
4. **Domain mapping:** Convert wire data into Haven devices, services, capabilities, metadata, availability, controls, and errors before it reaches shared application code.
5. **State pipeline:** Publish confirmed changes through the normal persistence, history, activity, automation, and realtime paths instead of creating a parallel state channel.
6. **API contract:** Add focused routes and Rust DTOs. Generate shared TypeScript bindings through `ts-rs`; do not hand-edit files in `shared/generated`.
7. **Frontend:** Add API functions, centralized query keys, query and mutation hooks, realtime invalidation, settings or commissioning UI, and device presentation where applicable.
8. **Discovery and claiming:** Use stable IDs, deduplicate repeated discovery, preserve unclaimed candidates, and make claim or pairing failures recoverable.
9. **Acceptance:** Add installation-observed certification checks for supported behaviors rather than assuming compatibility from a model name.
10. **Documentation:** Describe the native capability, privacy and credential behavior, limitations, and setup without comparison-platform language.

If a layer does not apply, record why rather than silently skipping it.

## Test failure boundaries

Cover the cases relevant to the integration:

- Disabled or incomplete configuration and invalid credentials.
- Timeouts, malformed responses, unavailable devices, rate limits, retries, reconnects, and recovery after restart.
- Duplicate discovery results, address changes, stable identity, claim retries, pairing cancellation, and credential replacement.
- Permission or capability differences across models and firmware; expose only observed or advertised controls.
- Read, write, and subscription paths, including confirmation that commanded state returns through the normal state pipeline.
- Secret-safe logs, APIs, diagnostics, fixtures, snapshots, generated artifacts, and error messages.
- Hot-reload changes without leaked tasks, duplicate subscriptions, or unnecessary restart where hot reload is supported.
- Backend unit and integration tests, generated-contract drift, frontend query and interaction tests, and certification evidence.

Do not claim support from a happy-path fixture alone. Keep model- or firmware-specific gaps explicit.

## Validate the repository contract

Use the narrowest checks while iterating, then run every affected suite before handoff. At minimum for a full-stack integration:

```sh
cd backend && cargo test
cd ../frontend && npm run lint && npm test && npm run build
```

`cargo test` refreshes the checked-in `ts-rs` output under `shared/generated`; review and commit the generated diff with its source DTO change. Also exercise the real setup, discovery, read, control, reconnect, and acceptance flows when hardware or a representative service is available. If it is not available, state exactly which behavior remains unverified.

Commit coherent, validated slices with Conventional Commit subjects. In the handoff, list supported capabilities, explicit limits, validation evidence, and hardware-dependent gaps.
