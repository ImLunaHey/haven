CREATE TABLE IF NOT EXISTS camera_events (
    id TEXT PRIMARY KEY,
    camera_id TEXT,
    camera_name TEXT,
    kind TEXT NOT NULL,
    detections JSONB NOT NULL DEFAULT '[]',
    score DOUBLE PRECISION,
    started_at TIMESTAMPTZ NOT NULL,
    ended_at TIMESTAMPTZ,
    has_thumbnail BOOLEAN NOT NULL DEFAULT false,
    has_clip BOOLEAN NOT NULL DEFAULT false,
    source_type TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS camera_events_camera_started_idx
    ON camera_events (camera_id, started_at DESC);
