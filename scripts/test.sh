#!/usr/bin/env bash
# Runs every test in the workspace. Fails on the first failure.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# Incremental compilation writes thousands of small files under target/, and on
# the mounted folder that costs more than the compile saves: a debug build of
# the app crate took over two minutes with it on and 88 seconds with it off.
# Nothing here depends on it, so it is off for every gate run.
export CARGO_INCREMENTAL=0
cargo test --workspace --all-targets "$@"

echo "interface test app: the Rust core's text round trip"
( cd spikes/android-views/rust && cargo test --quiet )

echo "installer tests"
./install/test-install.sh

echo "style lint"
python3 scripts/style-lint.py PLAN.md README.md CHANGELOG.md AUDIT.md SECURITY.md STATUS.md ORCHESTRATOR.md tests/ledger_cases.md .github/copilot-instructions.md
echo "tests: ok"
