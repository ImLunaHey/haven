-- Modelled load is useful live and forecast data, but it is not a recording.
-- Historical energy series retain only observations made by a meter.
UPDATE energy_samples
SET estimated_power_w = NULL
WHERE estimated_power_w IS NOT NULL;
