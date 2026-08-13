CREATE TABLE IF NOT EXISTS recording_sessions (
    id UUID PRIMARY KEY,
    started_at TIMESTAMPTZ NOT NULL,
    heartbeat_at TIMESTAMPTZ NOT NULL,
    ended_at TIMESTAMPTZ,
    CHECK (heartbeat_at >= started_at),
    CHECK (ended_at IS NULL OR ended_at >= started_at)
);

CREATE INDEX IF NOT EXISTS recording_sessions_time_lookup
    ON recording_sessions (started_at, heartbeat_at);
