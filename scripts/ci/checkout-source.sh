#!/usr/bin/env bash
set -euo pipefail

: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is required}"
: "${GITHUB_REF:?GITHUB_REF is required}"

git init --object-format=sha256 .
git remote add origin "https://github.com/${GITHUB_REPOSITORY}.git"
git fetch --depth 1 origin "$GITHUB_REF"
git checkout --detach FETCH_HEAD
