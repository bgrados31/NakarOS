"""Isolated bus with a test network and two inhibitors."""
import asyncio
from pathlib import Path
from dbus_next import NameFlag, Message, MessageType, Variant
from dbus_next.aio import MessageBus

nm = "org.freedesktop.NetworkManager"
root = "/org/freedesktop/NetworkManager"
dev, ap, profile = root + "/Devices/1", root + "/AccessPoint/1", root + "/Settings/1"
props = {
    "WirelessEnabled": Variant("b", True), "DeviceType": Variant("u", 2),
    "State": Variant("u", 100), "ActiveAccessPoint": Variant("o", ap),
    "AccessPoints": Variant("ao", [ap]), "WirelessCapabilities": Variant("u", 0x40), "Mode": Variant("u", 2), "Interface": Variant("s", "wlan9"),
    "Ip4Config": Variant("o", root + "/IP4Config/1"), "AddressData": Variant("aa{sv}", [{"address": Variant("s", "192.168.1.24"), "prefix": Variant("u", 24)}]),
    "ActiveConnection": Variant("o", root + "/ActiveConnection/1"),
}
point = {"Ssid": Variant("ay", b"Prueba"), "HwAddress": Variant("s", "01:02:03:04:05:06"),
         "Frequency": Variant("u", 5200), "Strength": Variant("y", 80), "RsnFlags": Variant("u", 256)}

wireless = "802-11-wireless"
security = wireless + "-security"
active_iface = nm + ".Connection.Active"
profiles = {profile: {wireless: {"ssid": point["Ssid"]}, "ipv4": {"method": Variant("s","auto")}}}
states = {}
def activate(path):
    active = root + "/ActiveConnection/" + str(len(states)+1)
    states[active] = 1
    settings = profiles[path]
    secret = settings.get(security, {}).get("psk")
    bad = secret and secret.value == "wrong"
    def finish():
        states[active] = 4 if bad else 2
        bus.send(Message.new_signal(active,active_iface,"StateChanged","uu",[states[active],9 if bad else 1]))
    asyncio.get_running_loop().call_later(.35,finish)
    return active

def handle(m):
    if m.message_type != MessageType.METHOD_CALL:
        return
    def reply(sig="", *args):
        return Message.new_method_return(m, sig, list(args))
    if m.path in states:
        state = Variant("u",states[m.path])
        return reply("v",state) if m.member == "Get" else reply("a{sv}",{"State":state})
    if m.member == "Get":
        return reply("v", props[m.body[1]])
    if m.member == "GetAll":
        if m.path == ap:
            point["RsnFlags"] = Variant("u",1280 if Path("mixed").exists() else 1024)
        return reply("a{sv}", point if m.path == ap else props)
    if m.member == "Set":
        props[m.body[1]] = m.body[2]
        bus.send(Message.new_signal(root, "org.freedesktop.DBus.Properties", "PropertiesChanged",
                                    "sa{sv}as", [nm, {"WirelessEnabled": m.body[2]}, []]))
        return reply()
    if m.interface == "org.freedesktop.login1.Manager":
        if m.member == "CanSuspend": return reply("s", "yes")
        if m.member == "CanHibernate": return reply("s", "no")
        if m.member == "Inhibit":
            with open("calls", "a") as log:
                print("LoginInhibit", file=log)
            return reply()
    with open("calls", "a") as log:
        print(m.member, file=log)
    if m.member == "GetDevices": return reply("ao", [dev])
    if m.member == "ListConnections":
        if Path("duplicate").exists():
            profiles[profile+"2"] = profiles[profile]
            Path("duplicate").unlink()
        return reply("ao", list(profiles))
    if m.member == "GetSettings":
        return reply("a{sa{sv}}", profiles[m.path])
    if m.member == "Update":
        assert m.body[0]["ipv4"]["method"].value == "auto"
        assert m.body[0][security]["psk"].value == "only-probe"
        profiles[m.path] = m.body[0]
        Path("updated").write_text(m.body[0][security]["key-mgmt"].value)
        return reply()
    if m.member == "Delete":
        del profiles[m.path]
        Path("remaining").write_text(str(len(profiles)))
        return reply()
    if m.member == "ActivateConnection":
        return reply("o",activate(m.body[0]))
    if m.member == "AddAndActivateConnection2" and "mode" in m.body[0][wireless]:
        shared = m.body[0]
        assert m.body[2] == "/" and m.body[3]["persist"].value == "volatile" and shared["ipv4"]["method"].value == "shared", m.body
        assert shared[wireless]["mode"].value == "ap" and shared[security]["proto"].value == ["rsn"] and not shared["connection"]["autoconnect"].value
        point["Ssid"] = shared[wireless]["ssid"]; props["Mode"] = Variant("u", 3)
        bus.send(Message.new_signal(dev, "org.freedesktop.DBus.Properties", "PropertiesChanged", "sa{sv}as", [nm + ".Device.Wireless", {}, []]))
        profiles[profile] = shared
        return reply("ooa{sv}",profile,activate(profile),{})
    if m.member == "DeactivateConnection":
        point["Ssid"] = Variant("ay", b"Prueba"); props["Mode"] = Variant("u", 2); profiles.pop(profile, None)
        bus.send(Message.new_signal(dev, "org.freedesktop.DBus.Properties", "PropertiesChanged", "sa{sv}as", [nm + ".Device.Wireless", {}, []]))
        return reply()
    if m.member == "AddAndActivateConnection2":
        assert m.body[3]["persist"].value == "memory"
        profiles[profile] = m.body[0]
        Path("added").write_text(m.body[0][security]["key-mgmt"].value)
        return reply("ooa{sv}",profile,activate(profile),{})
    if m.member == "Inhibit": return reply("u", 123)
    if m.member == "UnInhibit": assert m.body == [123]
    return reply()

async def main():
    global bus
    bus = await MessageBus().connect()
    bus.add_message_handler(handle)
    for name in [nm, "org.freedesktop.Notifications", "org.freedesktop.login1", "org.kde.Shutdown"]:
        assert (await bus.request_name(name, NameFlag.REPLACE_EXISTING)).value == 1,name
    Path("ready").touch()
    await asyncio.Future()

asyncio.run(main())
