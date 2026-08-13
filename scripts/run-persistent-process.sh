#!/usr/bin/env bash
set -euo pipefail

process_name="${1:-}"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
log_dir="/Users/xo/Library/Logs/Haven"
mkdir -p "$log_dir"

run_forever() {
  local working_directory="$1"
  local log_path="$2"
  shift 2
  cd "$working_directory"
  while true; do
    set +e
    "$@" >>"$log_path" 2>&1
    exit_code=$?
    set -e
    printf '%s process exited with code %s; restarting in 2 seconds\n' "$(date -u +%FT%TZ)" "$exit_code" >>"$log_path"
    sleep 2
  done
}

case "$process_name" in
  backend)
    run_forever "$repo_root/backend" "$log_dir/backend.log" "$repo_root/backend/target/debug/backend"
    ;;
  frontend)
    run_forever "$repo_root/frontend" "$log_dir/frontend.log" npm run dev -- --host 0.0.0.0 --port 5173 --strictPort
    ;;
  *)
    echo "usage: $0 backend|frontend" >&2
    exit 2
    ;;
esac
