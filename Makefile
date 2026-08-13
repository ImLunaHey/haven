.PHONY: dev infra backend backend-run frontend persistent-start persistent-stop persistent-status docs matter-trust zwave-driver test
dev: infra
	$(MAKE) --no-print-directory -j2 backend-run frontend
infra:
	./scripts/start-infra.sh
backend: infra
	$(MAKE) --no-print-directory backend-run
backend-run:
	cd backend && cargo run
frontend:
	cd frontend && npm run dev -- --host 0.0.0.0
persistent-start:
	./scripts/haven-persistent.sh start
persistent-stop:
	./scripts/haven-persistent.sh stop
persistent-status:
	./scripts/haven-persistent.sh status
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
