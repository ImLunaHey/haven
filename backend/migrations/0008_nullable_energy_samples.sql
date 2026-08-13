ALTER TABLE energy_samples
    ALTER COLUMN measured_power_w DROP NOT NULL,
    ALTER COLUMN estimated_power_w DROP NOT NULL;

-- Older releases briefly wrote an all-zero snapshot while every live source
-- was unavailable during startup. A timestamp with no non-zero or estimated
-- value anywhere in the hierarchy contains no evidence of a measured zero.
UPDATE energy_samples AS sample
SET measured_power_w = NULL,
    estimated_power_w = NULL
WHERE sample.measured_power_w = 0
  AND sample.estimated_power_w = 0
  AND NOT EXISTS (
      SELECT 1
      FROM energy_samples AS peer
      WHERE peer.recorded_at = sample.recorded_at
        AND (peer.measured_power_w <> 0 OR peer.estimated_power_w <> 0)
  );
