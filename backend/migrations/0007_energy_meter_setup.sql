CREATE TABLE IF NOT EXISTS energy_meter_setup_history (
    id BIGSERIAL PRIMARY KEY,
    device_id UUID NOT NULL,
    placement TEXT NOT NULL CHECK (placement IN ('whole_home', 'panel', 'circuit', 'appliance')),
    label TEXT,
    parent_device_id UUID,
    room_name TEXT NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS energy_meter_setup_history_device_time_idx
    ON energy_meter_setup_history (device_id, recorded_at DESC);
