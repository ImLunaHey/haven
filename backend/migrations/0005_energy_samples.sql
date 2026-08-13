CREATE TABLE IF NOT EXISTS energy_samples (
    scope_id UUID NOT NULL,
    scope_kind TEXT NOT NULL CHECK (scope_kind IN ('home', 'room')),
    recorded_at TIMESTAMPTZ NOT NULL,
    measured_power_w DOUBLE PRECISION NOT NULL,
    estimated_power_w DOUBLE PRECISION NOT NULL,
    PRIMARY KEY (scope_id, recorded_at)
);

CREATE INDEX IF NOT EXISTS energy_samples_forecast
    ON energy_samples (scope_id, recorded_at DESC);
