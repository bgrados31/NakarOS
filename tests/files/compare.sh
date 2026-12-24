#!/usr/bin/env bash
source "$(dirname "$0")/environment.sh"
# The two engines get separate data and buses.
env -u NAKAR python3 qa_ops.py >"$tmp/original" & original=$!
python3 qa_ops.py >"$tmp/rust" & rust=$!
failure=0
wait "$original" || true         # the old one needs gvfs for trash: its failures are counted, but do not stop the run
wait "$rust" || failure=1
for f in original rust; do echo "$f $(grep -c '^OK' "$tmp/$f")"; grep FAIL "$tmp/$f" || true; done
((failure == 0)) || exit 1
dbus-run-session -- python3 compare.py
