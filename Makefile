.PHONY: infra backend frontend docs matter-trust zwave-driver test
infra:
	docker compose up -d postgres mqtt
backend:
	cd backend && cargo run
frontend:
	cd frontend && npm run dev -- --host 0.0.0.0
docs:
	cd docs-site && npm run dev
matter-trust:
	./scripts/sync-matter-trust.sh
zwave-driver:
	cd zwave-driver && pnpm install
test:
	cd backend && cargo test && cargo clippy -- -D warnings
	cd zwave-driver && node --check driver.mjs
	cd frontend && npm run lint && npm run build
	cd docs-site && npm run lint && npm run test && npm run build
