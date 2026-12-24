"""GLib interoperability. Runs with Python and PyGObject."""
import json, os, subprocess
from pathlib import Path
from gi.repository import GLib
home=Path.home()
f=home/"100% 🎮.txt"
f.write_text("Hola")
nakar=os.environ["NAKAR"]
xbel=Path(os.environ["XDG_DATA_HOME"])/"recently-used.xbel"
subprocess.run([nakar,"recent","add",f,"Colección"],check=True)
b=GLib.BookmarkFile()
b.load_from_file(str(xbel))
u=GLib.filename_to_uri(str(f),None)
assert b.has_item(u) and b.get_mime_type(u)=="text/plain"
b.add_application(u,"Otra","'otra %u'")
b.to_file(str(xbel))
subprocess.run([nakar,"recent","add",f,"Colección"],check=True)
b.load_from_file(str(xbel))
assert set(b.get_applications(u))=={"Colección","Otra"}
print("XBEL compatible with GLib in both directions")

# A Files that fails on startup must hand the request off to KDE and then to GTK.
from gi.repository import Gio
import threading
bus=Gio.bus_get_sync(Gio.BusType.SESSION)
xml="""<node><interface name="org.freedesktop.impl.portal.FileChooser">
<method name="OpenFile"><arg type="o" direction="in"/><arg type="s" direction="in"/>
<arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="u" direction="out"/><arg type="a{sv}" direction="out"/></method></interface></node>"""
iface=Gio.DBusNodeInfo.new_for_xml(xml).interfaces[0]
target="/org/freedesktop/portal/desktop"
def respond(conn,sender,path,interface,method,args,invocation):
    invocation.return_value(GLib.Variant("(ua{sv})",(0,{"uris":GLib.Variant("as",["file:///alternativo"])})))
bus.register_object(target,iface,respond,None,None)
loop=GLib.MainLoop()
threading.Thread(target=loop.run,daemon=True).start()
portal="org.freedesktop.impl.portal.desktop."
h=subprocess.Popen([nakar,"files","picker"],env=dict(os.environ,NAKAR_DATA=str(home/"ausente")))
try:
    subprocess.run(["gdbus","wait","--session","--timeout","3",portal+"nakar"],check=True)
    for backend in ("kde","gtk"):
        owner=Gio.bus_own_name_on_connection(bus,portal+backend,Gio.BusNameOwnerFlags.NONE,None,None)
        subprocess.run(["gdbus","wait","--session","--timeout","3",portal+backend],check=True)
        v=subprocess.check_output(["gdbus","call","--session","--dest",portal+"nakar","--object-path",target,"--method",iface.name+".OpenFile","/prueba","app","","Prueba","{}"],text=True,timeout=5)
        assert "file:///alternativo" in v,v
        Gio.bus_unown_name(owner)
    print("Mock KDE and GTK fallback OK")
finally:
    h.terminate()
    h.wait()
    loop.quit()
