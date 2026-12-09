#!/usr/bin/env bash
# Integration test for self-hosted shell history: two fake home directories on one machine,
# synced through twin's local transport (TWIN_PEER_LOCAL=1). B is the hub and runs atuin-server;
# A registers the account, B logs in with the shared key, and a command from A's history
# turns up in B's. Then: a second sync reuses the account, and registration stays closed to
# anyone else.
#
# Needs atuin and atuin-server on PATH (atuin 18.x ships the server separately). Without them it
# skips, unless TWIN_REQUIRE_ATUIN=1 (CI sets it).
set -euo pipefail
cd "$(dirname "$0")/.."
for b in atuin atuin-server; do
  if ! command -v "$b" >/dev/null 2>&1; then
    [ -n "${TWIN_REQUIRE_ATUIN:-}" ] && { echo "history-selfhosted: $b is not installed" >&2; exit 1; }
    echo "history-selfhosted: skipped ($b is not installed)"
    exit 0
  fi
done
atuin --version
atuin-server --version 2>/dev/null || true

cargo build -q -p twin
TWIN="$PWD/target/debug/twin"
T=$(mktemp -d)
A="$T/homeA"; B="$T/homeB"; C="$T/homeC"
mkdir -p "$A/.twin" "$B/.twin" "$C"
export TWIN_ATUIN_PORT="${TWIN_ATUIN_PORT:-18888}" TWIN_NO_SYSTEMD=1 TWIN_PEER_LOCAL=1
unset ATUIN_CONFIG_DIR ATUIN_HOME ATUIN_SESSION XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME HISTFILE || true
export SHELL=/bin/bash

cleanup() {
  local pid
  pid=$(cat "$B/.twin/state/atuin-server.pid" 2>/dev/null || true)
  [ -n "$pid" ] && kill "$pid" 2>/dev/null || true
  rm -rf "$T"
}
fail() {
  echo "history-selfhosted: FAIL: $*" >&2
  echo "--- twin output"; cat "$T"/out*.jsonl 2>/dev/null || true
  echo "--- atuin-server log"; cat "$B/.twin/log/atuin-server.log" 2>/dev/null || true
  echo "--- A config"; cat "$A/.atuin/config.toml" 2>/dev/null || true
  echo "--- B server.toml"; cat "$B/.config/atuin/server.toml" 2>/dev/null || true
  exit 1
}
trap cleanup EXIT

# A already has a current-style atuin config in ~/.atuin that ends with a [sync] table. Twin must
# write there (not ~/.config/atuin) and keep its keys at the top level.
mkdir -p "$A/.atuin"
printf 'style = "compact"\nupdate_check = false\n\n[sync]\nrecords = true\n' > "$A/.atuin/config.toml"
printf 'echo twin-marker-from-A\nls -la\n' > "$A/.bash_history"
printf 'echo twin-marker-from-B\n' > "$B/.bash_history"

cat > "$A/.twin/config.toml" <<EOT
[peer]
name = "hub"
host = "localhost"
os = "linux"
user = "$USER"
home = "$B"
addr = "127.0.0.1"
hub = true
EOT
# the hub-side twin must resolve to this build
mkdir -p "$T/bin"; ln -s "$TWIN" "$T/bin/twin"
export TWIN_PEER_PATH_PREFIX="$T/bin"

HOME="$A" "$TWIN" sync history | tee "$T/out1.jsonl"
grep -q '"ev":"done","ok":true' "$T/out1.jsonl" || fail "sync did not finish"
grep -q '"id":"history","state":"ok"' "$T/out1.jsonl" || fail "history step is not ok"
grep -q '"id":"history:server","state":"ok"' "$T/out1.jsonl" || fail "server step is not ok"
grep -q "through its server" "$T/out1.jsonl" || fail "history did not go through the hub's server"

# Config: A's lives in ~/.atuin, points at the hub, and [sync] survived as a table.
grep -q "^sync_address = \"http://127.0.0.1:$TWIN_ATUIN_PORT\"" "$A/.atuin/config.toml" || fail "A sync_address"
[ ! -f "$A/.config/atuin/config.toml" ] || fail "A got a second config in ~/.config/atuin"
awk '/^\[sync\]/{t=1} t&&/^sync_address/{exit 1}' "$A/.atuin/config.toml" || fail "sync_address landed inside [sync]"
grep -q "^sync_address = \"http://127.0.0.1:$TWIN_ATUIN_PORT\"" "$B/.config/atuin/config.toml" || fail "B sync_address"
grep -q '^open_registration = false' "$B/.config/atuin/server.toml" || fail "registration left open"
[ "$(stat -c %a "$A/.twin/state/atuin.json" 2>/dev/null || stat -f %Lp "$A/.twin/state/atuin.json")" = 600 ] || fail "account file is not 0600"

# History from A reached B through the hub. (`atuin search` wants a shell session id; Twin's
# own atuin calls, import and sync, don't.)
search() { HOME="$1" ATUIN_SESSION=twin-test atuin search --cmd-only "$2"; }
search "$B" twin-marker-from-A | grep -q twin-marker-from-A || fail "A's history is not on B"

# Second sync: same account, no new registration, still ok.
before=$(cat "$A/.twin/state/atuin.json")
HOME="$A" "$TWIN" sync history | tee "$T/out2.jsonl"
grep -q '"id":"history","state":"ok"' "$T/out2.jsonl" || fail "second sync is not ok"
[ "$(cat "$A/.twin/state/atuin.json")" = "$before" ] || fail "second sync replaced the account"
search "$A" twin-marker-from-B | grep -q twin-marker-from-B || fail "B's history is not on A"

# Upgrading from Twin 0.1, whose account file has no "server": one made on the hosted server
# won't log in to the hub. Twin registers a new account there (the plain name is taken, so a
# suffixed one) instead of stopping, and closes registration again.
key=$(HOME="$A" atuin key)
printf '{"username":"%s-twin-abc123","password":"not-on-this-server","key":"%s"}' "$USER" "$key" > "$A/.twin/state/atuin.json"
HOME="$A" atuin logout >/dev/null 2>&1 || true
HOME="$A" "$TWIN" sync history | tee "$T/out3.jsonl"
grep -q '"id":"history","state":"ok"' "$T/out3.jsonl" || fail "sync with a 0.1 hosted account is not ok"
grep -q '"server": *"self-hosted"' "$A/.twin/state/atuin.json" || fail "the 0.1 account was not replaced"
grep -q '^open_registration = false' "$B/.config/atuin/server.toml" || fail "registration left open after replacing the account"
search "$B" twin-marker-from-A | grep -q twin-marker-from-A || fail "history lost after replacing the account"

# Nobody else can sign up on the hub.
mkdir -p "$C/.config/atuin"
printf 'sync_address = "http://127.0.0.1:%s"\n' "$TWIN_ATUIN_PORT" > "$C/.config/atuin/config.toml"
if HOME="$C" atuin register -u eve -p eve-password -e eve@example.com >/dev/null 2>&1 && HOME="$C" atuin status 2>/dev/null | grep -q eve; then
  fail "a third party could register on the hub"
fi

# No secrets in Twin's run logs.
pw=$(sed -n 's/.*"password": *"\([^"]*\)".*/\1/p' "$A/.twin/state/atuin.json")
[ -n "$pw" ] || fail "no password in the account file"
! grep -rqF "$pw" "$A/.twin/log" "$B/.twin/log" 2>/dev/null || fail "the password is in a run log"

echo "history-selfhosted: OK"
