start_all()
for m in machines:
    m.wait_for_unit("multi-user.target")
    m.succeed("udevadm settle")

LOADED = "grep -q '^nakar_touchpad ' /proc/modules"
SEEN = "test -e /sys/bus/i2c/devices/i2c-ASUP1303:00"

with subtest("that model with that touchpad: ours comes first, and before the kernel's"):
    itself.succeed(SEEN, LOADED)
    said = itself.succeed("dmesg | grep -iE 'nakar|i2c.hid|ASUP' || true")
    print(said)
    ours, theirs = said.find("nakar-touchpad i2c-ASUP1303:00"), said.find("i2c_hid_acpi i2c-ASUP1303:00")
    assert ours >= 0, "ours did not even try it"
    assert theirs < 0 or ours < theirs, "the kernel's got there first"

with subtest("the same touchpad in another model: ours refuses, and the kernel's takes it"):
    cousin.succeed(SEEN)
    cousin.fail(LOADED)
    said = cousin.succeed("dmesg | grep -iE 'nakar|i2c.hid|ASUP' || true")
    print(said)
    assert "nakar-touchpad i2c" not in said
    assert "i2c_hid_acpi i2c-ASUP1303:00" in said

with subtest("any other computer: nothing of it"):
    other.fail(SEEN)
    other.fail(LOADED)
    assert "nakar" not in other.succeed("dmesg | grep -i touchpad || true").lower()

with subtest("a touchpad that answers: every movement arrives, and nobody serves its interrupt"):
    P = "/sys/module/fake_pad/parameters"
    real.succeed(LOADED, "modprobe fake-pad", "udevadm settle")
    real.succeed("test -e /sys/bus/i2c/drivers/nakar-touchpad/i2c-ASUP1303:00")
    real.succeed("dmesg | grep -q 'nakar-touchpad: watching its pin'")

    def moves(times):
        # What arrives where programs read it: one REL_X for each dot
        event = real.succeed("ls -d /sys/bus/i2c/devices/i2c-ASUP1303:00/*/input/input*/event* | head -1").strip().split("/")[-1]
        real.succeed(f"(timeout 3 evtest /dev/input/{event} >/tmp/seen 2>&1 || true) & sleep 1; echo {times} >{P}/touch; wait")
        seen = int(real.succeed("grep -c 'REL_X' /tmp/seen || true")) - int(real.succeed("grep -c 'Event code.*REL_X' /tmp/seen || true"))
        assert seen == times, f"{seen} of {times} arrived"

    moves(50)
    t.assertEqual(real.succeed(f"cat {P}/answered").strip(), "0")
    bus = "/sys/bus/i2c/devices/i2c-ASUP1303:00"
    t.assertEqual(real.succeed(f"cat {bus}/power/control").strip(), "on")

with subtest("asleep and back: it is started again and goes on"):
    before = int(real.succeed(f"cat {P}/woken"))
    real.succeed(f"echo 1 >{P}/nap")
    moves(20)
    real.succeed("systemctl start nakar-touchpad")
    assert int(real.succeed(f"cat {P}/woken")) > before
    moves(20)

with subtest("the kernel's got there first: ours takes its place"):
    real.succeed("rmmod nakar-touchpad", "modprobe i2c_hid_acpi", "echo i2c-ASUP1303:00 >/sys/bus/i2c/drivers/i2c_hid_acpi/bind")
    real.succeed("modprobe nakar-touchpad", "test -e /sys/bus/i2c/drivers/nakar-touchpad/i2c-ASUP1303:00")
    moves(20)

with subtest("taken away and back, a few times: nothing breaks"):
    real.succeed("for i in 1 2 3 4 5; do rmmod nakar-touchpad; modprobe nakar-touchpad; done")
    moves(20)
    real.succeed("test $(($(cat /proc/sys/kernel/tainted) & 640)) = 0", "! dmesg | grep -E 'BUG|Oops|WARNING|Call Trace'")

with subtest("nothing is left failed"):
    for m in [itself, cousin, other]:
        m.succeed("systemctl start nakar-touchpad", "test $(systemctl show -P ConditionResult nakar-touchpad) = no")
    for m in machines:
        m.succeed("test -z \"$(systemctl --failed --no-legend)\"")
