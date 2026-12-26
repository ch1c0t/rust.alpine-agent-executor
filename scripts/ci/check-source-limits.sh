#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

find src spec -type f -print0 | while IFS= read -r -d '' file; do
  awk '
    length($0) >= 74 {
      printf "%s:%d: line has %d characters\n",
        FILENAME, NR, length($0)
      failed = 1
    }
    END {
      if (NR >= 37) {
        printf "%s: file has %d lines\n", FILENAME, NR
        failed = 1
      }
      exit failed
    }
  ' "$file" || exit 1
done
