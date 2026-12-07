#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export SESSION_DRIVER=database CACHE_STORE=database
export CARGO_TARGET_DIR="$PWD/backend/target"
backend_pid=
frontend_pid=
cleanup() {
  [ -z "$backend_pid" ] || kill "$backend_pid" 2>/dev/null || true
  [ -z "$frontend_pid" ] || kill "$frontend_pid" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT TERM
(cd backend && exec cargo run --offline --locked -- serve --host 127.0.0.1 --port 8014) &
backend_pid=$!
(cd desktop && exec npm run dev -- --host 127.0.0.1) &
frontend_pid=$!
wait "$backend_pid"
