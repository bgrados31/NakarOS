import os,subprocess,time
from pathlib import Path
home=Path.home()
os.environ["NAKAR_DATA"]=str(home)
app=home/"apps/files"
app.mkdir(parents=True)
(app/"shell.qml").touch()
fake=home/"bin/quickshell"
fake.write_text('''#!/bin/sh
echo "$NAKAR_FILE|$NAKAR_PROPERTIES|$NAKAR_CHOOSE|$NAKAR_CHOOSE_NAME|$NAKAR_CHOOSE_SEVERAL|$NAKAR_CHOOSE_FILTERS" >> "$HOME/visits"
case "$NAKAR_CHOOSE_TITLE" in
 Espera) exec sleep 15;;
 Cancelar) exit 0;;
 Fallo) exit 1;;
esac
if [ -n "$NAKAR_CHOOSE" ]; then
  printf '{"paths":["/tmp/folder ñ"],"filter":0}' > "$NAKAR_CHOOSE_OUTPUT"
fi
''')
fake.chmod(0o700)
manager="org.freedesktop.FileManager1"
portal="org.freedesktop.impl.portal.desktop.nakar"
iface="org.freedesktop.impl.portal.FileChooser."
path="/org/freedesktop/portal/desktop"
def cmd(bus,path,method,*args):
    return ["gdbus","call","--session","--dest",bus,"--object-path",path,"--method",method,*args]
def call(*a):
    return subprocess.check_output(cmd(*a),text=True,timeout=5)
def wait(pred):
    for _ in range(100):
        if pred():return
        time.sleep(.025)
    raise AssertionError("timed out")
procs=[]
try:
    for op,bus in [("manager",manager),("picker",portal)]:
        procs.append(subprocess.Popen([os.environ["NAKAR"],"files",op]))
        subprocess.run(["gdbus","wait","--session","--timeout","4",bus],check=True)
    for m in ["ShowFolders","ShowItems","ShowItemProperties"]:
        call(manager,"/org/freedesktop/FileManager1",manager+"."+m,"['file:///tmp/uno%20dos']","")
    visits=home/"visits"
    wait(lambda:visits.exists() and len(visits.read_text().splitlines())>=3)
    assert "/tmp/uno dos|1|" in visits.read_text()
    assert "4" in call(portal,path,"org.freedesktop.DBus.Properties.Get",iface[:-1],"version")
    def choose(m,t,op="{}"):
        return [portal,path,iface+m,"/peticion/"+t,"app","",t,op]
    long=subprocess.Popen(cmd(*choose("OpenFile","Espera")),stdout=subprocess.PIPE,text=True)
    wait(lambda:"|open|" in visits.read_text())
    r=call(*choose("OpenFile","Abrir","{'multiple': <true>, 'filters': <[('Fotos', [(uint32 0, '*.jpg')])]>, 'choices': <[('id','A', [('a','B')], 'a')]>}"))
    assert "file:///tmp/folder%20%C3%B1" in r and "current_filter" in r and "choices" in r,r
    assert "|open||1|" in visits.read_text() and "*.jpg" in visits.read_text()
    call(portal,"/peticion/Espera","org.freedesktop.impl.portal.Request.Close")
    assert "uint32 1" in long.communicate(timeout=2)[0]
    assert "uint32 0" in call(*choose("SaveFile","Guardar","{'current_name': <'prueba.txt'>}"))
    assert "|save|prueba.txt|" in visits.read_text()
    assert "/uno" in call(*choose("SaveFiles","Varios","{'files': <[b'../uno', b'dos']>}"))
    assert "uint32 1" in call(*choose("OpenFile","Cancelar"))
    assert "uint32 2" in call(*choose("OpenFile","Fallo"))
    print("Manager, picker, filters, options, concurrent calls, Close, and cancellation OK")
finally:
    for p in procs:
        p.terminate()
        p.wait(timeout=3)
