#!/usr/bin/env bash
# Draws the app's own screens to PNG files with no display, and puts them in
# renders/ so a claim about how a screen looks can be checked against a file.
# The images are committed; run this after a change to the interface.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# 6000 MB, so the memory lines in the images show what a 6 GB phone shows
# rather than what this machine has.
ZENVI_MEMORY_MB=6000 cargo run -q -p zenvi-app --bin zenvi-render -- renders 420 780
