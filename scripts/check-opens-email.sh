#!/usr/bin/env bash
# Starts an installed Nimbra with an email open, on a virtual display, and checks that its web
# engine's processes start. Nimbra loads WPE WebKit only for its first email, and shows emails
# in its own reader when it can't: a package whose WPE WebKit is missing or broken still starts.
# Needs Xvfb, dbus-run-session, pgrep, and Mesa's software drivers. In CI, in each package's
# check:
#
#   scripts/check-opens-email.sh <the program to start>
set -euo pipefail
program=$1

# WPE WebKit's sandbox: bubblewrap needs user namespaces, which a container started without
# them (Docker's default seccomp profile, as in CI) refuses. Nimbra then keeps its own reader
# and never turns the sandbox off itself; for the check it is turned off here, which Nimbra
# honours, and the rest is checked.
if ! bwrap --ro-bind / / --unshare-all true 2>/dev/null; then
  echo "bubblewrap can't run in this container: WPE WebKit's sandbox is off for the check"
  export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
fi

# Started on a virtual display: Nimbra, and its web engine's processes. On the sample
# mail (NIMBRA_DEMO) with its first thread open (NIMBRA_OPEN), a web view: with no account, a
# release build opens on Welcome, which has none, and nothing opens by itself in a mailbox.
work="$(mktemp -d)"
export HOME="$work/home" DISPLAY=:99 NIMBRA_DEMO=1 NIMBRA_OPEN=0
mkdir -p "$HOME"
Xvfb :99 -screen 0 1440x900x24 >/dev/null 2>&1 &
sleep 2
dbus-run-session -- "$program" >"$work/out.log" 2>&1 &
session=$!
engines=(wpe-webkit-2.0/WPEWebProcess wpe-webkit-2.0/WPENetworkProcess)
ok=""
for _ in $(seq 1 30); do
  sleep 2
  ok=1
  for process in "${engines[@]}"; do
    pgrep -f "$process" >/dev/null || ok=""
  done
  [ -z "$ok" ] || break
done
pkill -P "$session" || true
if [ -z "$ok" ]; then
  echo "error: Nimbra or its web engine's processes did not start" >&2
  tail -n 20 "$work/out.log" "$HOME/.cache/nimbra/nimbra.log" >&2 2>/dev/null || true
  exit 1
fi
echo "Nimbra and its web engine's processes (${engines[*]}) start"
