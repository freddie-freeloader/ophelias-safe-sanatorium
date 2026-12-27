#!/usr/bin/env bash
# Builds the image in the Linux helper, which has to run (dev/linux-helper/start.sh), and tries it on this Mac: test.py.
# Pictures of the screen end up in .devenv/state/image/pictures.
set -euo pipefail
cd "$(dirname "$0")/.."
state="$PWD/.devenv/state/image"
helper="$PWD/.devenv/state/linux-helper"
mkdir -p "$state"

built=$(dev/linux-helper/build.sh --print-out-paths --file image mac.tested)
if [ "$(cat "$state/tested.from" 2>/dev/null)" != "$built" ]; then
    rm -f "$state/tested.from"
    ssh -F "$helper/ssh_config" linux-helper "cat $built/*.raw" > "$state/tested.raw"
    echo "$built" > "$state/tested.from"
fi
nix build --file image tools --out-link "$state/tools"
export QEMU SWTPM IMAGE="$state/tested.raw"
tools="$state/tools"
QEMU=$(dirname "$(dirname "$(readlink -f "$tools/bin/qemu-img")")")
SWTPM="$tools/bin/swtpm"
rm -rf "$state/pictures"

# Tries it once, started from the disk `inside` the computer or from a `usb` drive.
try() (
    export FROM="$1" WORK
    # Short, because the path of a socket may not be long.
    WORK=$(mktemp -d /tmp/image.XXXXXX)
    trap 'rm -rf "$WORK"' EXIT
    truncate -s 64M "$WORK/efi-vars"
    truncate -s 4M "$WORK/stick"
    "$tools/bin/mkfs.vfat" -n SANATORIUM "$WORK/stick" >/dev/null
    echo invented-token | "$tools/bin/mcopy" -i "$WORK/stick" - ::token
    if [ "$FROM" = usb ]; then
        # Somebody else's disk, with a partition of its own and room left.
        hdiutil create -quiet -size 64m -layout GPTSPUD -fs FAT32 -volname FOREIGN "$WORK/foreign.dmg"
        mv "$WORK/foreign.dmg" "$WORK/foreign"
        truncate -s 2G "$WORK/foreign"
    fi

    mkdir -p "$state/pictures/$FROM"
    cat > "$WORK/driver.json" <<JSON
{ "vms": {}, "containers": {}, "vlans": [], "global_timeout": 900, "enable_ssh_backdoor": false, "test_script": "$WORK/test.py" }
JSON
    cat > "$WORK/test.py" <<PYTHON
try:
    exec(compile(open("$PWD/image/test.py").read(), "image/test.py", "exec"), globals())
finally:
    machine.process.kill()
PYTHON
    # Without a window: TERM_PROGRAM would open one.
    env -u TERM_PROGRAM XDG_RUNTIME_DIR="$WORK" TMPDIR="$WORK" "$tools/bin/nixos-test-driver" -c "$WORK/driver.json" -o "$state/pictures/$FROM"
)

# Both at the same time. What they say is in tested-inside.log and tested-usb.log.
try inside > "$state/tested-inside.log" 2>&1 &
inside=$!
try usb > "$state/tested-usb.log" 2>&1 &
usb=$!
failed=0
wait "$inside" || { failed=1; echo "Started from inside: FAILED, see $state/tested-inside.log" >&2; }
wait "$usb" || { failed=1; echo "Started from USB: FAILED, see $state/tested-usb.log" >&2; }
[ "$failed" = 0 ] && echo "Both passed: started from inside, and from a USB drive"
exit "$failed"
