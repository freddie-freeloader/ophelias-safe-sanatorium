#!/usr/bin/env bash
# Opens the image in a window on this Mac, as a new staff computer of the ward Moonflower. Its server is the Sanatorium of
# this Mac (`devenv up`). The Linux helper has to run for the first time, or after a change (dev/linux-helper/start.sh).
# `window.sh again` begins with a new computer. Everything is in .devenv/state/image/window.
set -euo pipefail
cd "$(dirname "$0")/.."
state="$PWD/.devenv/state/image"
helper="$PWD/.devenv/state/linux-helper"
house="$PWD/.devenv/state/sanatorium"
tools="$state/tools"
here="$state/window"
[ "${1:-}" != again ] || { rm -rf "$here"; shift; }

if [ ! -f "$here/disk" ]; then
    mkdir -p "$here/tpm"
    built=$(dev/linux-helper/build.sh --print-out-paths --file image mac.trial)
    nix build --file image tools --out-link "$tools"
    ssh -F "$helper/ssh_config" linux-helper "cat $built/*.raw" > "$here/image.raw"
    truncate -s 64M "$here/efi-vars"
    # The setup stick, with a token of its own.
    token=$(SANATORIUM_OWNER_URL="postgres://sanatorium@localhost/sanatorium?host=$house/run" target/debug/sanatorium computer "Window on the Mac" Moonflower)
    truncate -s 4M "$here/stick"
    "$tools/bin/mkfs.vfat" -n SANATORIUM "$here/stick" >/dev/null
    printf '%s\n' "$token" | "$tools/bin/mcopy" -i "$here/stick" - ::token
    "$tools/bin/qemu-img" create -q -f qcow2 -F raw -b "$here/image.raw" "$here/disk" 8G
fi

# Short, because the path of a socket may not be long.
chip=$(mktemp -d /tmp/chip.XXXXXX)
trap 'rm -rf "$chip"' EXIT
"$tools/bin/swtpm" socket --tpm2 --tpmstate "dir=$here/tpm" --ctrl "type=unixio,path=$chip/chip" --terminate &
until [ -S "$chip/chip" ]; do sleep 0.1; done

qemu=$(dirname "$(dirname "$(readlink -f "$tools/bin/qemu-img")")")
"$qemu/bin/qemu-system-aarch64" -name "Staff computer" -machine virt,accel=hvf -cpu host -smp 4 -m 2048 \
    -drive "if=pflash,format=raw,unit=0,readonly=on,file=$qemu/share/qemu/edk2-aarch64-code.fd" \
    -drive "if=pflash,format=raw,unit=1,file=$here/efi-vars" \
    -drive "if=virtio,file=$here/disk" \
    -nic user,model=virtio-net-pci \
    -chardev "socket,id=chip,path=$chip/chip" -tpmdev emulator,id=tpm,chardev=chip -device tpm-tis-device,tpmdev=tpm,ppi=off \
    -device virtio-gpu-pci,xres=1280,yres=800 -device virtio-rng-pci -device qemu-xhci -device usb-kbd -device usb-tablet \
    -drive "id=stick,if=none,format=raw,readonly=on,file=$here/stick" -device usb-storage,drive=stick \
    -serial "file:$here/log" -display "${DISPLAY_AS:-cocoa}" "$@"
