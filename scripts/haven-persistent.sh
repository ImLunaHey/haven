#!/usr/bin/env bash
set -euo pipefail

action="${1:-status}"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
session_name="haven"
user_id="$(id -u)"

stop_launch_agents() {
  launchctl bootout "gui/$user_id/dev.haven.backend" 2>/dev/null || true
  launchctl bootout "gui/$user_id/dev.haven.frontend" 2>/dev/null || true
  launchctl disable "gui/$user_id/dev.haven.backend" 2>/dev/null || true
  launchctl disable "gui/$user_id/dev.haven.frontend" 2>/dev/null || true
}

start_app() {
  stop_launch_agents
  if tmux has-session -t "$session_name" 2>/dev/null; then
    tmux kill-session -t "$session_name"
  fi
  tmux new-session -d -s "$session_name" -n backend "$repo_root/scripts/run-persistent-process.sh backend"
  tmux new-window -d -t "$session_name" -n frontend "$repo_root/scripts/run-persistent-process.sh frontend"
  echo "Haven started in the persistent tmux session '$session_name'."
}

case "$action" in
  start)
    start_app
    ;;
  restart)
    start_app
    ;;
  stop)
    if tmux has-session -t "$session_name" 2>/dev/null; then
      tmux kill-session -t "$session_name"
    fi
    echo "Haven stopped."
    ;;
  status)
    if tmux has-session -t "$session_name" 2>/dev/null; then
      tmux list-windows -t "$session_name" -F '#{window_name}: #{pane_current_command} (#{pane_dead_status})'
    else
      echo "Haven is not running in the persistent session."
      exit 1
    fi
    ;;
  *)
    echo "usage: $0 start|restart|stop|status" >&2
    exit 2
    ;;
esac
