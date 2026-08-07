.PHONY: infra backend frontend test
infra:
	docker compose up -d postgres mqtt
backend:
	cd backend && DATABASE_URL=postgres://haven:haven@localhost:5432/haven cargo run
frontend:
	cd frontend && npm run dev -- --host 0.0.0.0
test:
	cd backend && cargo test && cargo clippy -- -D warnings
	cd frontend && npm run lint && npm run build
