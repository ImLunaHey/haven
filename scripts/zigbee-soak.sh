#!/usr/bin/env bash
set -euo pipefail

base_url="${1:-http://localhost:8080}"
duration_seconds="${2:-86400}"
interval_seconds="${3:-30}"

if ! command -v curl >/dev/null || ! command -v jq >/dev/null; then
  echo "zigbee soak requires curl and jq" >&2
  exit 2
fi
if ! [[ "$duration_seconds" =~ ^[0-9]+$ && "$interval_seconds" =~ ^[0-9]+$ ]] || (( interval_seconds < 1 )); then
  echo "duration and interval must be positive whole seconds" >&2
  exit 2
fi

endpoint="${base_url%/}/api/integrations/zigbee/diagnostics"
started_at=$(date +%s)
deadline=$((started_at + duration_seconds))
first=$(curl --fail --silent --show-error "$endpoint")
initial_reports=$(jq -r '.reports_received' <<<"$first")
initial_reconnects=$(jq -r '.reconnect_attempts' <<<"$first")
error_samples=0

echo "$first" | jq -c '{sampled_at:(now|todate),controller_state,reconnect_attempts,reports_received,last_report_at,commands_succeeded,commands_failed,last_error}'
while (( $(date +%s) < deadline )); do
  sleep "$interval_seconds"
  sample=$(curl --fail --silent --show-error "$endpoint")
  state=$(jq -r '.controller_state' <<<"$sample")
  if [[ "$state" == "error" || "$state" == "connecting" ]]; then
    error_samples=$((error_samples + 1))
  fi
  echo "$sample" | jq -c '{sampled_at:(now|todate),controller_state,reconnect_attempts,reports_received,last_report_at,commands_succeeded,commands_failed,last_error}'
done

final=$(curl --fail --silent --show-error "$endpoint")
final_state=$(jq -r '.controller_state' <<<"$final")
final_reports=$(jq -r '.reports_received' <<<"$final")
final_reconnects=$(jq -r '.reconnect_attempts' <<<"$final")
report_delta=$((final_reports - initial_reports))
reconnect_delta=$((final_reconnects - initial_reconnects))

jq -n \
  --arg state "$final_state" \
  --argjson duration "$duration_seconds" \
  --argjson reports "$report_delta" \
  --argjson reconnects "$reconnect_delta" \
  --argjson error_samples "$error_samples" \
  '{result:"zigbee_soak",duration_seconds:$duration,final_state:$state,reports_received:$reports,reconnects:$reconnects,error_samples:$error_samples}'

if [[ "$final_state" != "ready" && "$final_state" != "commissioning" ]]; then
  echo "soak failed: coordinator did not finish ready" >&2
  exit 1
fi
if (( report_delta < 1 )); then
  echo "soak failed: no paired device reports arrived" >&2
  exit 1
fi
if (( error_samples > 0 || reconnect_delta > 0 )); then
  echo "soak failed: the coordinator disconnected during the sample window" >&2
  exit 1
fi
