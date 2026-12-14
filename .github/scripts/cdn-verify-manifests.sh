#!/usr/bin/env bash
#
# Check that the public CDN serves the root manifests exactly as uploaded, and
# purge again until it does. A purge can miss an edge: after v2.1.1 one edge
# kept serving the old latest.json beside the new latest.json.minisig, so every
# update check from that region failed signature verification (#375).
#
# Usage: cdn-verify-manifests.sh <base-url> <local-dir> <name> [<name> ...]
#   e.g. cdn-verify-manifests.sh "https://${PULLZONE}" cdn releases.json latest.json
#   Each <name> and its <name>.minisig are fetched from <base-url> and compared
#   byte for byte with <local-dir>/<name> and <local-dir>/<name>.minisig, the
#   signed files that were uploaded. A byte match means the served pair verifies.
#
# Only the edge serving this runner is checked; others may still be stale.
#
# Env knobs (optional): VERIFY_ATTEMPTS (default 5), VERIFY_BACKOFF (seconds,
# grows linearly per attempt, default 10), PURGE_SCRIPT (default bunny-purge.sh
# beside this script, which needs BUNNY_PURGE_API_KEY).
set -euo pipefail

[ "$#" -ge 3 ] || { echo "usage: cdn-verify-manifests.sh <base-url> <local-dir> <name> [<name> ...]" >&2; exit 1; }
base="${1%/}"
dir="$2"
shift 2

attempts="${VERIFY_ATTEMPTS:-5}"
backoff="${VERIFY_BACKOFF:-10}"
purge="${PURGE_SCRIPT:-$(dirname "$0")/bunny-purge.sh}"

files=()
for name in "$@"; do
  files+=("$name" "$name.minisig")
done
for f in "${files[@]}"; do
  [ -f "$dir/$f" ] || { echo "::error::cdn-verify: no such file: $dir/$f" >&2; exit 1; }
done

served=$(mktemp)
trap 'rm -f "$served"' EXIT

for ((try = 1; try <= attempts; try++)); do
  stale=()
  for f in "${files[@]}"; do
    # Cache-busting is deliberately absent: the point is to see what clients get.
    if ! curl -fsS --retry 3 --retry-delay 2 --connect-timeout 30 --max-time 60 \
      -o "$served" "$base/$f" || ! cmp -s "$served" "$dir/$f"; then
      stale+=("$base/$f")
    fi
  done
  if [ "${#stale[@]}" -eq 0 ]; then
    echo "CDN serves the uploaded manifests (attempt ${try}/${attempts})"
    exit 0
  fi
  echo "stale on CDN (attempt ${try}/${attempts}): ${stale[*]}" >&2
  if [ "$try" -lt "$attempts" ]; then
    bash "$purge" "${stale[@]}" || true
    sleep $((backoff * try))
  fi
done

echo "::error::cdn-verify: still stale after ${attempts} attempts: ${stale[*]}" >&2
exit 1
