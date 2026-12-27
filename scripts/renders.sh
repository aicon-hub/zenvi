#!/usr/bin/env bash
# Draws the app's own screens to PNG files with no display, and puts them in
# renders/ so a claim about how a screen looks can be checked against a file.
# The images are committed; run this after a change to the interface.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo run -q -p zenvi-app --bin zenvi-render -- renders 420 780
