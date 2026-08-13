CREATE TABLE IF NOT EXISTS recording_interruptions (
    id UUID PRIMARY KEY,
    started_at TIMESTAMPTZ NOT NULL,
    ended_at TIMESTAMPTZ NOT NULL,
    reason TEXT NOT NULL CHECK (reason IN ('database_unavailable')),
    CHECK (ended_at >= started_at)
);

CREATE INDEX IF NOT EXISTS recording_interruptions_time_lookup
    ON recording_interruptions (started_at, ended_at);
