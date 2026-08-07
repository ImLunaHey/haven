CREATE TABLE IF NOT EXISTS scheduled_runs (
    schedule_id TEXT NOT NULL,
    local_date DATE NOT NULL,
    executed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (schedule_id, local_date)
);
