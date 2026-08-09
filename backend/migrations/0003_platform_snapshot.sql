CREATE TABLE IF NOT EXISTS platform_snapshots (
    snapshot_key TEXT PRIMARY KEY,
    document JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
