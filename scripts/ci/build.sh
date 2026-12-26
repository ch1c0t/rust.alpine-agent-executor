#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

cargo test --all-targets
cargo build --release

mkdir -p "$ROOT/dist"
tar -czf "$ROOT/dist/alpine-agent-executor.tar.gz" \
  -C "$ROOT/target/release" alpine-agent-executor
