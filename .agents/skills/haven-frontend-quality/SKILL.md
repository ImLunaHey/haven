---
name: haven-frontend-quality
description: Build, refactor, and review Haven's React frontend with its established lifecycle, data, Tailwind, dialog, chart, accessibility, and validation conventions. Use for any change to frontend/src, React hooks, TanStack Query or Charts, dialogs or modals, styling, frontend tests, or React Doctor findings.
---

# Haven Frontend Quality

Keep Haven's frontend internally consistent while preserving native product language. Apply `haven-product-boundaries` alongside this skill for product-facing work.

## Inspect before changing

1. Read the nearest component, hook, query, and test before choosing a pattern.
2. Check `frontend/package.json` for the installed React and library APIs instead of assuming an older API.
3. Reuse shared primitives, query keys, dialogs, and chart components before adding a new abstraction.
4. Preserve user changes and split the work into focused Conventional Commits.

## Use React effects deliberately

- Put external synchronization and its cleanup in `useEffect`.
- Put effect-triggered callbacks that need the latest props or state but must not restart the effect in React's `useEffectEvent`. There is no React `useEventEffect` hook.
- Do not use an Effect Event to hide a genuinely reactive dependency.
- Derive render data during render or with `useMemo`; do not mirror derivable values into state.
- Let the component that owns a query read it directly. Do not use an effect to push query results into a parent.
- Use functional state updates when the next value depends on the previous value.
- Use lazy initializers for expensive `useState` defaults and stable domain identifiers for list keys.
- Keep setup and teardown paired for sockets, timers, listeners, observers, and subscriptions.

## Keep server state coherent

- Define every TanStack Query key in `frontend/src/queries/queryKeys.ts`.
- Update the narrow cached value when a realtime event contains the complete change; invalidate every related aggregate or detail key that can become stale.
- Keep mutation invalidation aligned with realtime invalidation so manual and pushed updates converge.
- Treat reconnect as a resynchronization boundary and refresh the affected root queries.
- Preserve loading, empty, stale, and error behavior when extracting query code.

## Use Tailwind for app-owned styling

- Keep `frontend/src/index.css` to exactly `@import "tailwindcss";`.
- Express app-owned styling in component `className` values. Do not add CSS modules, app stylesheets, `@layer` utilities, or custom utility declarations.
- Third-party package CSS imports are allowed when the package requires them.
- Reuse the existing CSS custom properties as values through Tailwind arbitrary-value classes, such as `text-[var(--text)]`.
- Scope explicit dark-theme variants with the established `[[data-theme=dark]_&]:...` form; do not depend only on operating-system preference.
- Preserve keyboard focus, reduced-motion behavior, readable contrast, responsive layouts, and semantic HTML during migrations.

## Centralize dialogs

- Put each substantial dialog or modal body in its own component file.
- Open dialogs through `@lucid-softworks/dialog-manager` and the shared Haven dialog helper. Do not build page-local overlay state or bespoke modal backdrops.
- Give every dialog an accessible label, a stable ID, explicit success and close behavior, and a safe native `<dialog>` layout.
- Keep business mutations in the owning feature or focused hooks; let the extracted dialog own only its fields and interaction state.
- Test dialog opening, cancellation, success, focus behavior where practical, and mutation/error paths.

## Use TanStack Charts

- Build charts with `@tanstack/charts` and `@tanstack/charts/react`; reuse `frontend/src/components/TimeSeriesChart.tsx` for time-series views.
- Preserve domain semantics when migrating: gaps remain gaps, confidence intervals remain intervals, and step, dashed, area, and point encodings retain their meaning.
- Supply an accessible label and useful description, keyboard interaction, units, time formatting, and legible tooltips.
- Keep data transformation outside the render-heavy chart surface when it can be tested independently.

## Review with React Doctor

1. Run React Doctor on the full frontend scope and inspect each finding in context.
2. Fix correctness, lifecycle, accessibility, and maintainability findings in code.
3. Suppress only a confirmed false positive or an intentional compatibility boundary, beside the relevant code and with a reason.
4. Keep rule-level configuration exceptional and documented; never lower the score by hiding substantive findings.

## Validate before handoff

Run from `frontend/`:

```sh
npm run lint
npm test
npm run build
npm run doctor -- --scope full --no-cache
```

Report the React Doctor score and finding count, tests run, build result, any justified suppressions, and any remaining warning.
