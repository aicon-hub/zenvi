#!/usr/bin/env bash
# Runs every test in the workspace. Fails on the first failure.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --workspace --all-targets "$@"
echo "tests: ok"
