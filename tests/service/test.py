import json, os, socket, subprocess, sys, time
from pathlib import Path

home = Path.home()
assert os.environ["DBUS_SYSTEM_BUS_ADDRESS"] == os.environ["DBUS_SESSION_BUS_ADDRESS"]
assert os.environ["WAYLAND_DISPLAY"] == "nakar" and home / "run" == Path(os.environ["XDG_RUNTIME_DIR"])
sock = home / "run/nakar-shell.sock"
state = home / "state/nakar/service"

def wait(check):
    for _ in range(100):
        if check(): return
        time.sleep(.03)
    raise AssertionError(check)

def connect(msg=""):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(4)
    s.connect(str(sock))
    if msg: s.sendall(("subscribe " + msg + "\n").encode())
    return s.makefile("rwb", buffering=0)

def until(stream, check):
    while True:
        frame = json.loads(stream.readline())
        if check(frame): return frame

def call(method, ok=True, **args):
    ctl.write(f"call {method} {json.dumps(dict(args, id=17))}\n".encode())
    r = json.loads(ctl.readline())
    assert r["ok"] == ok and r["id"] == 17 and "only-probe" not in str(r), (method,r)

    return r

def start():
    p = subprocess.Popen([os.environ["NAKAR"], "service"], stderr=open(home/"log", "a"))
    wait(lambda: sock.is_socket() and sock.stat().st_mode & 0o777 == 0o600)
    return p

def copy(text, *args):
    subprocess.run(["wl-copy", *args],input=text.encode(),check=True)

supply = home/"supply/BAT0"
supply.mkdir(parents=True)
for name, what in dict(type="Battery", energy_full="46500000", energy_full_design="50000000", cycle_count="212", charge_control_end_threshold="100").items(): (supply/name).write_text(what + "\n")
os.environ["NAKAR_POWER_SUPPLY_DIR"] = str(supply.parent)
power = Path(os.environ["XDG_CONFIG_HOME"])/"nakar/power.json"
limit = lambda: (supply/"charge_control_end_threshold").read_text().strip()

p = start()
net = connect("network")
assert not json.loads(net.readline())["wifi"]["present"]
ctl = connect()
clip = connect("clipboard")
until(clip, lambda f:f["present"])
# With no other notification program the service receives them; mock.py takes them over later, as Plasma would.
bus = ["busctl", "--user", "--json=short", "call", "org.freedesktop.Notifications", "/org/freedesktop/Notifications", "org.freedesktop.Notifications"]
ids = [json.loads(subprocess.check_output(bus + ["Notify", "susssasa{sv}i", "a", n, "", "t", "b", "0", "0", "5"]))["data"][0] for n in ("0", "0", "7")]
assert ids == [1, 2, 7], ids
mock = subprocess.Popen([sys.executable, str(Path(__file__).with_name("mock.py").resolve())], cwd=home)
wait(lambda: (home/"ready").exists())
frame = until(net, lambda f:f["wifi"]["present"])
assert frame["wifi"]["ssid"] == "Prueba" and frame["accessPoints"][0]["saved"], frame
ctl.write(b"call network.wifiScan {}\n")
assert json.loads(ctl.readline())["ok"]
call("network.wifiSetEnabled",enabled=False)
until(net, lambda f:not f["wifi"]["enabled"])
# A scan on the same socket must finish before authentication.
ctl.write(b'call network.wifiConnect {"ssid":"Prueba","id":1,"bssid":"01:02:03:04:05:06"}\n')
wait(lambda:"ActivateConnection" in (home/"calls").read_text())
ctl.write(b'call network.wifiScan {"id":2}\n')
assert json.loads(ctl.readline())["id"]==2
reply=json.loads(ctl.readline())
assert reply["id"]==1 and reply["ok"]

call("network.wifiConnect",ssid="Prueba",password="only-probe")
assert (home/"updated").read_text()=="sae" and not (home/"added").exists()
(home/"duplicate").touch()
call("network.wifiForget",ssid="Prueba")
assert (home/"remaining").read_text()=="0"
(home/"remaining").unlink()
(home/"mixed").touch()
reply=call("network.wifiConnect",False,ssid="Prueba",password="wrong")
assert reply["error"]=="Contraseña incorrecta"
assert (home/"remaining").read_text()=="0" and (home/"added").read_text()=="wpa-psk"
assert "Save" not in (home/"calls").read_text().splitlines()
call("network.wifiConnect",ssid="Prueba",password="only-probe")
assert "Save" in (home/"calls").read_text().splitlines()
assert call("network.wifiConnect",False,ssid="Prueba",bssid="00:00:00:00:00:00")["error"]=="Fuera de alcance"
# This computer as a network for others: nothing of it stays afterwards
frame=until(net,lambda f:f["hotspot"]["can"])
assert frame["address"]=="192.168.1.24" and not frame["hotspot"]["on"],frame
call("network.hotspot",False,on=True,name="Ana",password="short")
call("network.hotspot",on=True,name="Ana",password="only-probe")
frame=until(net,lambda f:f["hotspot"]["on"])
assert frame["hotspot"]["name"]=="Ana" and frame["wifi"]["ssid"]=="",frame
call("network.hotspot",on=False)
until(net,lambda f:not f["hotspot"]["on"])
call("network.wifiDisconnect")
call("network.wifiSetEnabled",False,enabled="no")
assert "only-probe" not in Path(f"/proc/{p.pid}/cmdline").read_text() + (home/"log").read_text()
print("Red simulada correcta",flush=True)
# The battery stops charging where the person says, and goes back there if the computer forgets it
care=connect("care")
frame=json.loads(care.readline())
assert frame["health"]==93 and frame["cycles"]==212 and frame["canLimit"] and frame["limit"]==100 and not frame["auto"]["on"],frame
assert limit()=="100" and not power.exists()
call("care.limit",value=80)
until(care,lambda f:f["limit"]==80)
assert limit()=="80"
call("care.once",on=True)
assert until(care,lambda f:f["once"])["stops"]==100 and limit()=="100"
(supply/"charge_control_end_threshold").write_text("60")
call("care.once",on=False)
assert limit()=="80"
call("care.limit",False,value=20)
call("care.profile",source="battery",profile="performance")
call("care.auto",on=True)
assert until(care,lambda f:f["auto"]["on"])["auto"]=={"on":True,"ac":"balanced","battery":"performance"}
assert json.loads(power.read_text())["chargeLimit"]==80
print("Bateria simulada correcta",flush=True)
night=connect("nightlight")
until(night,lambda f:f["present"])
call("nightlight.set",on=True,temperature=4200)
until(night,lambda f:f["on"] and f["temperature"]==4200)
call("nightlight.toggle")
until(night,lambda f:not f["on"])
print("KWin correcto",flush=True)
for active,method in [(True,"Inhibit"),(False,"UnInhibit")]:
    (state/"tmp").write_text(json.dumps(dict(dnd=active,keepAwake=active)))
    (state/"tmp").replace(state/"flags.json")
    wait(lambda:(home/"calls").read_text().splitlines().count(method)==1)
    wait(lambda: "member="+method in (home/"screen").read_text())
for method in ["logout","reboot","shutdown","suspend"]:
    call("session."+method)
assert {"logout","Reboot","PowerOff","Suspend"} <= set((home/"calls").read_text().splitlines())
print("Mock inhibitors and session OK",flush=True)
copy("private","--sensitive")
time.sleep(.2)
copy("first")
entries=until(clip,lambda f:f["entries"] and f["entries"][0]["preview"]=="first")["entries"]
assert len(entries)==1,entries
entry=entries[0]["id"]
call("clipboard.star",entry=entry,starred=True)
import struct, zlib
def png(w,h):
    def chunk(kind,data):
        return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data))
    header=struct.pack(">IIBBBBB",w,h,8,2,0,0,0)
    data=zlib.compress((b"\0"+b"\xff\0\0"*w)*h)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",header)+chunk(b"IDAT",data)+chunk(b"IEND",b"")
for width,height in [(512,256),(10000,1)]:
    subprocess.run(["wl-copy","--type","image/png"],input=png(width,height),check=True)
    image=until(clip,lambda f:f["entries"] and f["entries"][0]["kind"]=="image")["entries"][0]
    if width==512:
        thumb=Path(image["thumb"])
        assert thumb.is_absolute() and thumb.stat().st_mode & 0o777 == 0o600
        assert struct.unpack(">II",thumb.read_bytes()[16:24])==(image["thumbW"],image["thumbH"])
        assert 0<image["thumbW"]<=256 and image["thumbW"]==2*image["thumbH"]
    else:
        assert not image.get("thumb")
    call("clipboard.delete",entry=image["id"])
    assert not thumb.exists()
    until(clip,lambda f:len(f["entries"])==1)
copy("second")
until(clip,lambda f:len(f["entries"])==2)
call("clipboard.copy",entry=entry)
assert subprocess.check_output(["wl-paste","-n"])==b"first"
until(clip,lambda f:f["entries"][0]["id"]==entry)
call("clipboard.clear")
index=state/"clipboard/index.json"
saved=json.loads(index.read_text())["entries"]
assert len(saved)==1 and saved[0]["starred"] and saved[0]["ts"]>10**18
assert not any(b"private" in path.read_bytes() for path in index.parent.iterdir())
p.terminate();p.wait()
sock.unlink(missing_ok=True)
p=start()
ctl=connect()
assert json.loads(connect("clipboard").readline())["entries"][0]["id"]==entry
call("clipboard.delete",entry=entry)
assert json.loads(index.read_text())["entries"]==[]
print("Historial correcto",flush=True)
time.sleep(.5)
proc=Path(f"/proc/{p.pid}")
def ticks(): return sum(map(int,(proc/"stat").read_text().split()[13:15]))
net=connect("network")
until(net,lambda f:f["wifi"]["present"])
night=connect("nightlight")
clip=connect("clipboard")
until(clip,lambda f:f["present"])
time.sleep(.3)
initial=(home/"calls").read_text()
before=ticks()
time.sleep(3)
print("CPU %.2f%%"%((ticks()-before)*100/os.sysconf("SC_CLK_TCK")/3),*[l for l in (proc/"smaps_rollup").read_text().splitlines() if l.startswith(("Rss:","Pss:"))])
assert (home/"calls").read_text()==initial
# The load of the computer is measured only while somebody looks
def threads(): return len(list((proc/"task").iterdir()))
quiet=threads()
busy=connect("load")
frame=until(busy,lambda f:f and f["present"])
assert 0<=frame["cpu"]<=1 and 0<frame["memory"]<1 and frame["temperature"]>=0, frame
assert threads()>quiet
busy.close()
wait(lambda: threads()<=quiet)
mock.terminate();mock.wait()
until(net,lambda f:not f["wifi"]["present"])
p.terminate();p.wait()
index.write_text("{")
sock.unlink(missing_ok=True)
p=start()
assert not json.loads(connect("clipboard").readline())["present"]
assert json.loads(connect("nightlight").readline())["present"]
assert index.read_text()=="{"
p.terminate();p.wait()
