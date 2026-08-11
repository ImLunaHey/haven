.PHONY: infra backend frontend docs matter-trust apple-tv-helper zwave-driver test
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
apple-tv-helper:
	python3.12 -m venv backend/.venv-apple-tv
	backend/.venv-apple-tv/bin/pip install -r backend/helpers/apple_tv/requirements.txt
zwave-driver:
	cd zwave-driver && pnpm install
test:
	cd backend && cargo test && cargo clippy -- -D warnings
	cd zwave-driver && node --check driver.mjs
	cd frontend && npm run lint && npm run build
	cd docs-site && npm run lint && npm run test && npm run build
