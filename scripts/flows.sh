#!/usr/bin/env bash
# Plays the user flows (src/flow_tests.rs) in every language, several at once, and draws
# every step:
#   scripts/flows.sh            play them, and compare with the approved pictures
#   scripts/flows.sh approve    the last run's pictures are the approved ones
#   scripts/flows.sh whole      the same from a launch in each language, which takes longer:
#                               before a release, or once the flows' own code changed
#   scripts/flows.sh fit        say which texts are cut, shortened or over another, in every
#                               language, in the usual windows and in the smallest
#   scripts/flows.sh reply      only the flows whose name has `reply`
#   scripts/flows.sh /en-US     only in English
# The page is target/flows.noindex/index.html. FLOWS_JOBS=<n> sets how many run at once.
set -euo pipefail
cd "$(dirname "$0")/.."
# `.noindex`: Spotlight would read thousands of new pictures while the flows are played.
out="$PWD/target/flows.noindex"
if [ "${1:-}" = approve ]; then
    exec python3 scripts/flows.py approve "$out"
fi
do=play
if [ "${1:-}" = fit ]; then
    do=fit
    shift
fi
if [ "${1:-}" = whole ]; then
    export FLOWS_WHOLE=1
    shift
fi
bin=$(cargo test --profile flows --bin nimbra --no-run --message-format=json |
    python3 -c 'import json, sys
for line in sys.stdin:
    e = json.loads(line)
    if e.get("executable") and e["target"]["name"] == "nimbra": print(e["executable"])' | tail -1)
exec python3 scripts/flows.py "$do" "$bin" "$out" "${1:-}"
