from pathlib import Path
from PIL import Image
import os, json, subprocess, time, shutil, xml.etree.ElementTree as ET
nakar=os.environ["NAKAR"]
root=Path.home()/"tests"
root.mkdir()
os.chdir(root)
def execute(*a,ok=True):
    r=subprocess.run([nakar,"files",*a],capture_output=True,timeout=20)
    v=json.loads(r.stdout)
    assert (v["ok"],r.returncode)==(ok,int(not ok)),(a,r,v)
    for line in r.stderr.splitlines():json.loads(line)
    return v
def rec(*args):
    return subprocess.check_output([nakar,"recent",*args],text=True)
def put(p,t):
    p.write_text(t)
    return p
src=root/"src"
dst=root/"dst"
src.mkdir()
dst.mkdir()
f=put(src/"-x\n🎮.txt","fresh")
d=put(dst/f.name,"old")
pol="--policy="+json.dumps({str(f):"replace"})
assert execute("copy",pol,dst,f)["replaced"]==[str(d)]
assert d.read_text()=="fresh"
tr=execute("trashinfo")["items"][0]
assert tr["orig"]==str(d) and tr["when"]>0 and tr["mtime"]>0,tr
assert "ya hay otro" in execute("restore",tr["path"],ok=False)["msg"]
d.unlink()
assert execute("restore",tr["path"])["made"]==[str(d)]
assert d.read_text()=="old"
execute("trash",d)
tr=execute("trashinfo")["items"][0]
execute("deltrash",tr["name"])
assert not Path(tr["path"]).exists()
execute("deltrash","../tests",ok=False)
raw=os.fsencode(src)+b"/\xff"
open(raw,"wb").write(b"data")
execute("copy",dst,raw)
assert open(os.fsencode(dst)+b"/\xff","rb").read()==b"data"
link=src/"link"
link.symlink_to("nonexistent")
execute("copy",dst,link)
assert (dst/link.name).readlink()==Path("nonexistent")
a=put(src/"one","a")
b=put(src/"two","b")
execute("renamemany",a,"two",b,"one")
assert a.read_text()=="b" and b.read_text()=="a"
execute("renamemany",a,"three",b,"three",ok=False)
assert a.read_text()=="b"
huge=root/"big"
with huge.open("wb") as h:h.truncate(shutil.disk_usage(dst).total+1)
assert execute("copy",dst,f,huge,ok=False)["nospace"]
assert not d.exists()
huge.unlink()
tree=root/"tree"
tree.mkdir()
for i in range(1000):(tree/str(i)).write_bytes(b"abcd")
def cancel(*args):
    proc=subprocess.Popen([nakar,"files",*args],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    assert json.loads(proc.stderr.readline()) is not None
    if args[0]=="copy":
        # Wait until part of the temp tree exists, with data already written.
        for _ in range(500):
            if next(dst.glob(".tmp*/datum/*"),None) is not None:break
            time.sleep(.001)
        else:raise AssertionError("could not cancel mid-copy")
    proc.terminate()
    out,err=proc.communicate(timeout=5)
    assert json.loads(out)["cancelled"],(out,err)
cancel("copy",dst,tree)
assert not (dst/tree.name).exists() and not list(dst.glob(".tmp*"))
assert len(list(tree.iterdir()))==1000
cancel("big",tree)
cancel("same",tree)
data=root/"data"
data.mkdir()
p=put(data/"a.txt","Una canción antigua")
q=put(data/"b.txt",p.read_text())
(data/"link").symlink_to(p)
os.link(q,data/"duro.txt")
put(data/".oculto.txt","canción")
put(data/"vacio.txt","")
v=execute("big",data)
assert v["size"]==2*p.stat().st_size+(data/".oculto.txt").stat().st_size,v
v=execute("same",data)
assert len(v["groups"])==1 and v["waste"]==p.stat().st_size,v
v=execute("content",data,"cancion")
assert v["index"]==False and len(v["items"])==3 and all("«canción»" in i["snip"] for i in v["items"]),v
rec("add",f,"Prueba & QA")
xbel=Path(os.environ["XDG_DATA_HOME"])/"recently-used.xbel"
xbel.write_text(xbel.read_text().replace("</bookmark>","<extra datum='1'/></bookmark>"))
rec("add",f,"Prueba & QA")
assert ET.parse(xbel).find(".//extra") is not None and 'count="2"' in xbel.read_text()
assert json.loads(rec("list"))[0]["path"]==str(f)
assert execute("recent")["items"][0]["used"]>0
rec("remove",f)
assert json.loads(rec("list"))==[]
apps=Path(os.environ["XDG_DATA_HOME"])/"applications"
apps.mkdir()
script=put(root/"open",'#!/bin/sh\nprintf "%s" "$1" > "$HOME/abierto"\n')
script.chmod(0o700)
for id in ("a","b"):
    put(apps/(id+".desktop"),f"[Desktop Entry]\nType=Application\nName={id}\nExec={script} %f\nMimeType=text/plain;\n")
put(apps/"mimeinfo.cache","[MIME Cache]\ntext/plain=a.desktop;b.desktop;\n")
execute("defaultapp","b.desktop",p)
assert execute("apps",p)["apps"][0]=={"id":"b.desktop","name":"b","default":True}
execute("defaultapp","z.desktop",p,ok=False)
execute("open",f)
for _ in range(100):
    if (Path.home()/"abierto").exists():break
    time.sleep(.01)
assert (Path.home()/"abierto").read_text()==str(f)
assert json.loads(rec("list"))[0]["path"]==str(f)
rec("clear")
assert not json.loads(rec("list"))
assert execute("open",apps/"b.desktop",ok=False)["noexec"]
assert execute("open",put(root/"nothing.xyzabc","\0"),ok=False)["noapp"]
img=root/"grande.jpg"
Image.effect_noise((3000,1800),80).convert("RGB").save(img,quality=99)
v=execute("thumbs",img)
assert len(v["made"])==1 and "Thumb::URI" in Image.open(v["files"][0][1]).info,v
v2=execute("thumbs",img)
assert not v2["made"] and v2["files"]==v["files"]
v=execute("shrink",img)
assert v["saved"]>0 and Image.open(v["made"][0]).width<=2560 and Path(v["made"][0]).stat().st_mtime_ns==img.stat().st_mtime_ns
cancel("shrink",img)
clip=root/"clip.mp4"
subprocess.run(["ffmpeg","-v","error","-f","lavfi","-i","testsrc2=size=640x480:rate=24","-f","lavfi","-i","sine=frequency=800","-t","1","-c:v","libx264","-crf","5","-c:a","aac",clip],check=True)
v=execute("shrink",clip)
assert v["saved"]>0
codecs=subprocess.check_output(["ffprobe","-v","error","-show_entries","stream=codec_name","-of","csv=p=0",v["made"][0]],text=True)
assert "h264" in codecs and "aac" in codecs
assert execute("thumbs",clip)["made"]==[str(clip)]
for cmd,body in [("lsblk",'''echo '{"blockdevices":[{"path":"/dev/falso","type":"disk","fstype":"vfat","rm":true,"size":3000000,"mountpoints":[null]}]}' '''),("udisksctl",'''echo "$@" >> "$HOME/usb"
echo "Mounted /dev/falso at /media/Prueba."''')]:
    tool=put(Path.home()/"bin"/cmd,"#!/bin/sh\n"+body+"\n")
    tool.chmod(0o700)
assert execute("drives")["drives"][-1]["dev"]=="/dev/falso"
assert execute("mount","/dev/falso")["path"]=="/media/Prueba"
execute("eject","/dev/falso")
assert "power-off" in (Path.home()/"usb").read_text()
print("Transfers, trash, names, cancellation, space, duplicates, content, XBEL, applications, thumbnails, shrinking, and mock USB OK")
for extension in ("zip","7z"):
    folder=root/("encrypted-"+extension)
    folder.mkdir()
    compressed=folder/("data."+extension)
    key="prueba $!" if extension=="zip" else "prueba ñ $!"
    cmd=["7z","a",*(["-mhe=on"] if extension=="7z" else ["-mem=AES256"]),compressed,p,q]
    # Only a synthetic password is used to build the fixture.
    subprocess.run([*cmd,"-p"],input=((key+"\n")*2).encode(),capture_output=True,check=True)
    for k in (None,"errónea",key):
        env=dict(os.environ)
        env.pop("NAKAR_KEY",None)
        if k is not None:env["NAKAR_KEY"]=k
        r=subprocess.run([nakar,"files","extract",compressed],env=env,capture_output=True,timeout=6)
        v=json.loads(r.stdout)
        if k==key:
            assert r.returncode==0 and (Path(v["path"])/p.name).read_bytes()==p.read_bytes(),v
        else:
            assert r.returncode==1 and v["locked"] and list(folder.iterdir())==[compressed],v
        assert key.encode() not in r.stdout+r.stderr
print("AES ZIP and 7z with encrypted names OK, with no password, wrong password, and right password")
