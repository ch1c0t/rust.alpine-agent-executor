#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ARCHIVE="${1:?usage: run-acceptance.sh ARTIFACT_ARCHIVE}"

case "$ARCHIVE" in
  /*) ;;
  *) ARCHIVE="$ROOT/$ARCHIVE" ;;
esac
test -f "$ARCHIVE"

BINARY_DIR="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/executor-artifact"
mkdir -p "$BINARY_DIR"
tar -xzf "$ARCHIVE" -C "$BINARY_DIR"

export ALPINE_AGENT_EXECUTOR="$BINARY_DIR/alpine-agent-executor"
test -x "$ALPINE_AGENT_EXECUTOR"

gem install --user-install rspec
GEM_BIN="$(ruby -e 'puts Gem.user_dir')/bin"
export PATH="$GEM_BIN:$PATH"

cd "$ROOT"
rspec
