ALTER TABLE energy_samples
    ADD COLUMN IF NOT EXISTS known_power_w DOUBLE PRECISION,
    ADD COLUMN IF NOT EXISTS recorded_coverage_percent DOUBLE PRECISION;

-- Existing complete measurements are also complete known-load observations.
-- Historical missing aggregates cannot be recovered without inventing data.
UPDATE energy_samples
SET known_power_w = measured_power_w,
    recorded_coverage_percent = CASE
        WHEN measured_power_w IS NOT NULL THEN 100.0
        ELSE recorded_coverage_percent
    END
WHERE known_power_w IS NULL;
