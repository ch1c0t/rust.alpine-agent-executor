#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BINARY="${1:?usage: run-acceptance.sh EXECUTABLE}"

case "$BINARY" in
  /*) ;;
  *) BINARY="$ROOT/$BINARY" ;;
esac

if [[ ! -f "$BINARY" ]]; then
  echo "uploaded executable is missing: $BINARY" >&2
  exit 1
fi

chmod +x "$BINARY"
export ALPINE_AGENT_EXECUTOR="$BINARY"
test -x "$ALPINE_AGENT_EXECUTOR"

gem install --user-install rspec
GEM_BIN="$(ruby -e 'puts Gem.user_dir')/bin"
export PATH="$GEM_BIN:$PATH"

cd "$ROOT"
rspec
