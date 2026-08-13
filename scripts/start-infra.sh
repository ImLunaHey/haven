#!/bin/sh
set -eu

if ! command -v docker >/dev/null 2>&1; then
  echo "Docker is required to start Haven's PostgreSQL and MQTT services." >&2
  exit 1
fi

if ! docker info >/dev/null 2>&1; then
  if command -v orbctl >/dev/null 2>&1; then
    echo "Starting OrbStack..."
    orbctl start
  else
    echo "Docker is installed but its daemon is not running." >&2
    exit 1
  fi
fi

echo "Starting Haven infrastructure and waiting for PostgreSQL..."
docker compose up -d --wait --wait-timeout 90 postgres mqtt
