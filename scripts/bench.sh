#!/usr/bin/env bash
# Benchmarks one engine binary against one model file and prints a table row.
#
#   scripts/bench.sh --engine /path/to/llama-cli --model /path/to/model.gguf \
#                    --threads 4 --tokens 64 [--label "my laptop"]
#
# Every number it prints comes from a run it just did. It refuses to print a row
# when a run fails, so an empty cell means "not measured", never "about this".
set -euo pipefail

ENGINE=""
MODEL=""
THREADS=""
TOKENS=64
LABEL=""
PROMPT="Explain in two sentences what a memory-mapped model file is."

while [ $# -gt 0 ]; do
    case "$1" in
        --engine) ENGINE="$2"; shift 2 ;;
        --model) MODEL="$2"; shift 2 ;;
        --threads) THREADS="$2"; shift 2 ;;
        --tokens) TOKENS="$2"; shift 2 ;;
        --label) LABEL="$2"; shift 2 ;;
        --prompt) PROMPT="$2"; shift 2 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

[ -n "$ENGINE" ] || { echo "need --engine" >&2; exit 2; }
[ -n "$MODEL" ] || { echo "need --model" >&2; exit 2; }
[ -x "$ENGINE" ] || { echo "engine is not executable: $ENGINE" >&2; exit 2; }
[ -f "$MODEL" ] || { echo "model file not found: $MODEL" >&2; exit 2; }

version="$("$ENGINE" --version 2>&1 | head -n1 || true)"
[ -n "$version" ] || { echo "engine did not report a version; refusing to record a number for it" >&2; exit 1; }

run_once() {
    local out
    out="$(timeout 300 "$ENGINE" -m "$MODEL" -p "$PROMPT" -n "$TOKENS" \
            --no-display-prompt -st -co off ${THREADS:+-t "$THREADS"} -c 2048 2>/dev/null \
            | grep -E 'Generation:' | tail -n1 || true)"
    if [ -z "$out" ]; then
        return 1
    fi
    printf '%s\n' "$out" | sed -E 's/.*Generation: ([0-9.]+) t\/s.*/\1/'
}

echo "engine: $version"
echo "model:  $(basename "$MODEL") ($(stat -c%s "$MODEL") bytes, sha256 $(sha256sum "$MODEL" | cut -d' ' -f1))"
echo "device: ${LABEL:-$(uname -srm)} ($(nproc) cpu, $(awk '/MemTotal/{printf "%.1f", $2/1048576}' /proc/meminfo) GiB ram)"
echo "threads: ${THREADS:-default}, tokens: $TOKENS"
echo

cold="$(run_once)" || { echo "cold run failed; no row printed" >&2; exit 1; }
echo "cold: $cold t/s"

total=0
count=0
for i in 1 2 3; do
    tps="$(run_once)" || { echo "warm run $i failed; no row printed" >&2; exit 1; }
    echo "warm $i: $tps t/s"
    total="$(awk -v a="$total" -v b="$tps" 'BEGIN{print a+b}')"
    count=$((count + 1))
done

mean="$(awk -v t="$total" -v c="$count" 'BEGIN{printf "%.1f", t/c}')"
echo
echo "| ${LABEL:-$(uname -srm)} | $version | $(basename "$MODEL") | $TOKENS tok | $mean t/s warm, $cold t/s cold | ${THREADS:-default} threads | $(date -u +%Y-%m-%d) |"
