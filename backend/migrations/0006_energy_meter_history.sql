ALTER TABLE energy_samples
    DROP CONSTRAINT IF EXISTS energy_samples_scope_kind_check;

ALTER TABLE energy_samples
    ADD CONSTRAINT energy_samples_scope_kind_check
    CHECK (scope_kind IN ('home', 'room', 'device'));

CREATE TABLE IF NOT EXISTS energy_meter_topology_history (
    child_device_id UUID NOT NULL,
    parent_device_id UUID,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (child_device_id, recorded_at),
    CHECK (child_device_id IS DISTINCT FROM parent_device_id)
);

CREATE INDEX IF NOT EXISTS energy_meter_topology_history_lookup
    ON energy_meter_topology_history (child_device_id, recorded_at DESC);
