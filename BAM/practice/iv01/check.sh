#!/usr/bin/env bash
# Runs your binary on input.txt and compares against expected_output.txt.
# Numeric lines must match exactly; ERROR lines only need the "ERROR" prefix.
cd "$(dirname "$0")"
actual=$(cargo run -q < input.txt) || exit 1
paste -d'|' <(echo "$actual") expected_output.txt | awk -F'|' '
  { n++; ok = ($2 ~ /^ERROR/) ? ($1 ~ /^ERROR/) : ($1 == $2)
    printf "%s line %d: got [%s] want [%s]\n", ok ? "PASS" : "FAIL", n, $1, $2; bad += !ok }
  END { exit bad > 0 }'
