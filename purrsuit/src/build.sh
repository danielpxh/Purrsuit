#!/bin/sh
cd "$(dirname "$0")"
mkdir -p dist
{ cat src/00_head.html; for f in src/0[1-7]_*.js; do cat "$f"; printf '\n'; done; cat src/99_tail.html; } > dist/index.html
