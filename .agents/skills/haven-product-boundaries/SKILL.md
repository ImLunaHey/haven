---
name: haven-product-boundaries
description: Preserve Haven as a native, platform-independent home-automation product. Use for every Haven feature, integration, UI, API, configuration, or product-documentation change—especially when researching or comparing Home Assistant or another automation platform, translating its capabilities into Haven, adding device/provider support, or writing user-facing integration copy.
---

# Haven Product Boundaries

Treat other home-automation platforms as research inputs, not as Haven's product architecture or user-facing vocabulary.

## Apply the boundary

1. Identify the underlying user capability: device control, telemetry, tariff data, discovery, automation, or another domain concept.
2. Model that capability in Haven's protocol-independent domain language.
3. Implement it through a native device protocol, vendor/provider API, or open standard owned by the capability.
4. Expose Haven concepts in UI, APIs, configuration, logs, and errors.
5. Verify that the change remains useful without another home-automation platform installed.

## Keep comparison platforms out of the product

- Do not add platform-specific bridges, entities, selectors, API routes, configuration kinds, status panels, or promotional copy unless the user explicitly requests interoperability with that platform.
- Do not mention a comparison platform in everyday Haven UI, including claims that a feature works "without" it. Describe what Haven does directly.
- Do not copy another platform's architecture merely because its feature catalogue inspired the work. Translate the idea into Haven's existing device, capability, provider, history, and automation boundaries.
- Prefer direct local protocols and first-party provider APIs. If no native route exists, report the gap rather than silently introducing a platform dependency.
- Keep credentials and provider-specific wire formats below a focused adapter boundary. Return protocol-independent domain types to the rest of Haven.

## Allow research and compatibility evidence

- Use external platform documentation and catalogues to discover capability gaps, terminology, device classes, and test cases.
- Keep explicit comparisons in compatibility documentation and research tooling where comparison is the stated purpose.
- Support genuinely open or widely implemented wire standards even if another platform also supports or originated a convention. Name the standard only where users need it to configure interoperability.
- Preserve existing compatibility behaviour unless the requested work is specifically removing it; do not expand its product surface by default.

## Review every change

Before handoff:

1. Search changed product code and copy for comparison-platform names.
2. Justify every remaining occurrence as research, compatibility documentation, an open wire contract, or explicitly requested interoperability.
3. Remove platform-specific domain types and endpoints that have no explicit Haven requirement.
4. Confirm the UI describes native Haven capabilities and retains all useful data.

Examples:

- Turn an external platform's energy dashboard idea into Haven-native meters, tariffs, forecasts, and provider adapters.
- Add an electricity supplier through its own API, not through another automation platform's entity API.
- Keep a compatibility matrix that cites upstream capabilities, but do not surface that platform on Haven's Energy page.
