#!/bin/sh
# A made-up mailbox for an assistant, to try Nimbra's views in it without any real mail:
# the command of a local (stdio) MCP server (src/mcp/demo.rs). Nothing is sent, and the
# mailbox starts afresh once no assistant has used it for ten minutes.
#
#   scripts/assistant-demo.sh build   builds it (first, and after a change)
#   scripts/assistant-demo.sh         what the assistant runs
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
kept="$root/target/assistant-demo"
if [ "${1:-}" = build ]; then
  cd "$root"
  built="$(cargo test --no-run --bin nimbra --message-format=json |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -1)"
  [ -n "$built" ] || { echo "assistant-demo: nothing was built" >&2; exit 1; }
  # New files: a Mac kills a program whose file was written over.
  rm -f "$kept" "$kept-window"
  cp "$built" "$kept"
  # The window that asks before a send is the app's own (src/send_window.rs).
  cargo build --bin nimbra
  cp "${CARGO_TARGET_DIR:-target}/debug/nimbra" "$kept-window"
  echo "Built. The command for the assistant: $root/scripts/assistant-demo.sh"
  exit
fi
[ -x "$kept" ] || { echo "assistant-demo: run '$0 build' first" >&2; exit 1; }
# A socket's path is short on a Mac (104 bytes): in the user's own temporary folder.
socket="${TMPDIR:-/tmp}/nimbra-assistant-demo.sock"
# (`nc -z` says no to a Unix socket on a Mac, even one that answers.)
answers() {
  perl -MIO::Socket::UNIX -e 'exit !IO::Socket::UNIX->new(Peer => $ARGV[0])' "$socket"
}
if ! answers; then
  rm -f "$socket"
  NIMBRA_DEMO_APP="$kept-window" NIMBRA_ASSISTANT_DEMO="$socket" nohup "$kept" --ignored --exact mcp::demo::assistant_demo \
    </dev/null >/dev/null 2>&1 &
  tries=0
  until [ -S "$socket" ]; do
    tries=$((tries + 1))
    [ "$tries" -lt 100 ] || { echo "assistant-demo: it didn't start" >&2; exit 1; }
    sleep 0.1
  done
fi
exec nc -U "$socket"
