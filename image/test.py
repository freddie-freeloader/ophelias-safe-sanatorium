# Starts the real image on this Mac and tries it: a new computer, someone who wants out, a server that goes down, a power
# cut. Run by test.sh with the test driver of NixOS (`subtest`, `create_machine`).
# ruff: noqa: F821
import hashlib
import json
import os
import subprocess
import time

work = os.environ["WORK"]
qemu = os.environ["QEMU"]
subprocess.run(
    [f"{qemu}/bin/qemu-img", "create", "-q", "-f", "qcow2", "-F", "raw", "-b", os.environ["IMAGE"], f"{work}/disk", "8G"],
    check=True,
)
os.makedirs(f"{work}/tpm")


def switch_on(extra=""):
    """The computer's security chip (TPM) keeps what it knows, and is switched on with it."""
    subprocess.Popen(
        [os.environ["SWTPM"], "socket", "--tpm2", "--tpmstate", f"dir={work}/tpm", "--ctrl", f"type=unixio,path={work}/chip", "--terminate"]
    )
    while not os.path.exists(f"{work}/chip"):
        time.sleep(0.1)
    machine.start_command._cmd = f"{command} {extra}"
    machine.start()


if os.environ["FROM"] == "usb":
    # Beside a disk that is somebody else's, as in a PC with Windows.
    drive = (
        f" -drive id=own,if=none,file={work}/disk -device qemu-xhci,id=usb0 -device usb-storage,bus=usb0.0,drive=own,bootindex=1"
        f" -drive if=virtio,format=raw,file={work}/foreign"
    )
else:
    drive = f" -drive if=virtio,file={work}/disk"

# Without a network card: nothing here needs one.
command = (
    f"{qemu}/bin/qemu-system-aarch64 -machine virt,accel=hvf -cpu host -smp 4 -m 2048 -nic none"
    f" -drive if=pflash,format=raw,unit=0,readonly=on,file={qemu}/share/qemu/edk2-aarch64-code.fd"
    f" -drive if=pflash,format=raw,unit=1,file={work}/efi-vars"
    f"{drive}"
    f" -chardev socket,id=chip,path={work}/chip -tpmdev emulator,id=tpm,chardev=chip -device tpm-tis-device,tpmdev=tpm,ppi=off"
    " -device virtio-gpu-pci -device virtio-rng-pci -device qemu-xhci,id=usb -device usb-kbd -device usb-tablet"
    f" -blockdev driver=raw,node-name=stick,read-only=on,file.driver=file,file.filename={work}/stick"
)
machine = create_machine(command, name="machine")

# The pages, by the colour of their lower left corner.
SANATORIUM = "the Sanatorium", (255, 170, 210)
COMPUTER = "the staff computer's own page", (250, 246, 238)
WAITING = "one moment, please", (251, 247, 244)


def screen():
    """The picture on the screen: its lower left corner, and all of it."""
    path = f"{work}/screen.ppm"
    machine.send_monitor_command(f"screendump {path}")
    with open(path, "rb") as file:
        picture = file.read()
    _, size, _, dots = picture.split(b"\n", 3)
    corner = 3 * int(size.split()[0]) * (int(size.split()[1]) - 5) + 3 * 5
    return tuple(dots[corner : corner + 3]), dots


def usb_disks():
    return [it for it in machine.succeed("ls /sys/block").split() if it.startswith("sd")]


def fingerprint(file):
    with open(f"{work}/{file}", "rb") as it:
        return hashlib.file_digest(it, "sha256").hexdigest()


def shows(page, seconds=60):
    name, colour = page
    for _ in range(seconds * 2):
        corner = screen()[0]
        if corner == colour:
            return
        time.sleep(0.5)
    machine.screenshot("lost")
    raise Exception(f"expected {name} {colour}, but the corner of the screen is {corner}")


if os.environ["FROM"] == "usb":
    foreign = fingerprint("foreign")
switch_on()

with subtest("A new computer waits for its setup stick"):
    machine.wait_for_unit("cage-tty1.service")
    shows(WAITING)
    machine.screenshot("1-new")
    own_disks = usb_disks()
    assert len(own_disks) == (1 if os.environ["FROM"] == "usb" else 0), own_disks
    if own_disks:
        machine.succeed("test -b /dev/disk/by-label/FOREIGN")
    machine.send_monitor_command("device_add usb-storage,bus=usb.0,drive=stick,id=stick1")

with subtest("It starts straight into the Sanatorium"):
    shows(SANATORIUM)
    machine.wait_until_succeeds("test -s /kept/staff-computer/copy.json")
    machine.screenshot("2-sanatorium")

with subtest("What is kept is encrypted, and only our program reads it"):
    machine.succeed("cryptsetup status kept | grep -q LUKS2")
    machine.fail("runuser -u staff -- cat /kept/token")
    machine.fail("runuser -u staff -- ls /kept/staff-computer")

with subtest("Nobody gets out by keyboard"):
    before = screen()[1]
    for key in """ctrl-t ctrl-n ctrl-shift-n ctrl-shift-t ctrl-u ctrl-shift-i ctrl-shift-j ctrl-shift-c f12 ctrl-h ctrl-j ctrl-o ctrl-s
        ctrl-p ctrl-shift-p ctrl-d ctrl-shift-o ctrl-shift-delete ctrl-l alt-f alt-e f10 f1 f3 f6 f7 f11 shift-esc alt-spc alt-tab
        ctrl-alt-t ctrl-alt-f2 ctrl-alt-f3 alt-sysrq-k meta_l menu""".split():
        machine.send_key(key)
        time.sleep(0.5)
        # At most a message that this is blocked. Esc closes it, and all is as before.
        for _ in range(4):
            after = screen()[1]
            if after == before:
                break
            machine.screenshot(f"3-after-{key}")
            machine.send_key("esc")
            time.sleep(0.5)
        assert after == before, f"{key} changed the screen"
    assert machine.succeed("cat /sys/class/tty/tty0/active").strip() == "tty1"
    machine.fail("pgrep -x agetty")

with subtest("Nor by address"):
    for url in [
        "https://example.com/", "file:///etc/passwd", "chrome://settings/", "chrome://version/", "chrome://policy/", "about:blank",
        "view-source:http://sanatorium.localhost:8181/", "http://sanatorium.localhost:8182/", "data:text/html,hello", "devtools://devtools/bundled/inspector.html",
    ]:
        # Handed to the browser that is open, past all buttons.
        machine.succeed(f"runuser -u staff -- env HOME=/home/staff XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 chromium --ozone-platform=wayland '{url}' >&2")
        time.sleep(1.5)
        assert screen()[0] in (SANATORIUM[1], COMPUTER[1]), f"{url}: {screen()[0]}"
    shows(SANATORIUM, 10)

with subtest("A stick is ignored after the setup"):
    assert usb_disks() == own_disks
    machine.send_monitor_command("device_del stick1")
    time.sleep(1)
    machine.send_monitor_command("device_add usb-storage,bus=usb.0,drive=stick,id=stick2")
    time.sleep(4)
    machine.succeed("grep -qx 08 /sys/bus/usb/devices/*/bInterfaceClass >&2 || (grep . /sys/bus/usb/devices/*/product >&2; false)")
    machine.fail("test -e /dev/disk/by-label/SANATORIUM")
    assert usb_disks() == own_disks

with subtest("A stick stays ignored when it is plugged in before the start"):
    machine.crash()
    switch_on("-device usb-storage,bus=usb.0,drive=stick,id=stick2")
    shows(SANATORIUM)
    machine.fail("test -e /dev/disk/by-label/SANATORIUM")
    assert usb_disks() == own_disks

with subtest("Closed or crashed, the browser comes back"):
    before = machine.succeed("systemctl show -P NRestarts cage-tty1").strip()
    machine.send_key("alt-f4")
    machine.send_key("ctrl-w")
    time.sleep(3)
    shows(SANATORIUM)
    machine.succeed("pkill -KILL -u staff")
    time.sleep(3)
    shows(SANATORIUM)
    assert int(machine.succeed("systemctl show -P NRestarts cage-tty1")) > int(before)

with subtest("The server goes down, and the way leads to the emergency copy"):
    machine.succeed("systemctl stop pretend-server")
    machine.send_key("f5")
    shows(COMPUTER)
    machine.wait_until_succeeds("curl -sf http://localhost:8182/state | grep -q silent")
    time.sleep(4)
    machine.screenshot("4-outage")

with subtest("The ward board can still be read, and only with the key"):
    def open_copy(secret):
        body = json.dumps({"credential": "bmVsbA", "secret": secret})
        return machine.succeed(
            "curl -s -H 'origin: http://localhost:8182' -H 'content-type: application/json' "
            f"-d '{body}' http://localhost:8182/open"
        )
    assert "Billie" not in open_copy("CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg")
    board = open_copy("BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc")
    assert "Billie Bluebell" in board, board

with subtest("A power cut during the outage does not lose the copy"):
    machine.crash()
    switch_on()
    shows(SANATORIUM)
    machine.succeed("systemctl stop pretend-server")
    machine.send_key("f5")
    shows(COMPUTER)
    assert "Billie Bluebell" in open_copy("BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc")

with subtest("The server is back, and gets the looks"):
    machine.succeed("systemctl start pretend-server")
    machine.wait_until_succeeds("journalctl -u pretend-server | grep -c 'a look by nell' | grep -qx 2", timeout=60)

with subtest("Nothing failed on the way"):
    failed = machine.succeed("systemctl --failed --no-legend --plain").strip()
    assert failed == "", failed
    print(machine.succeed("systemd-analyze security staff-computer --no-pager | tail -1"))

with subtest("A disk in another computer tells nothing"):
    start = int(machine.succeed("cat /sys/class/block/$(basename $(readlink -f /dev/disk/by-partlabel/store))/start"))
    machine.crash()
    os.rename(f"{work}/tpm", f"{work}/tpm-of-the-first")
    os.makedirs(f"{work}/tpm")
    switch_on()
    shows(WAITING)
    time.sleep(5)
    shows(WAITING, 1)
    machine.fail("test -e /dev/mapper/kept")
    machine.fail("grep -c . /kept/token")

with subtest("A changed system does not start"):
    machine.crash()
    subprocess.run([f"{qemu}/bin/qemu-io", "-c", f"write -P 7 {start * 512} 1M", f"{work}/disk"], check=True)
    switch_on()
    time.sleep(25)
    corner = screen()[0]
    machine.screenshot("5-changed")
    assert corner not in (SANATORIUM[1], COMPUTER[1], WAITING[1]), corner

if os.environ["FROM"] == "usb":
    with subtest("The other disk is as it was"):
        machine.crash()
        assert fingerprint("foreign") == foreign
