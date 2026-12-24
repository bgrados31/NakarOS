import json, os, pathlib, subprocess, sys
p = pathlib.Path.home() / "contract"
p.mkdir()
f = p / "canción #🎮.txt"
f.write_text("abc\n")
(p / "sub").mkdir()
(p / "sub" / f.name).write_text("other")
(p / "roto").symlink_to("no existe")
cases = [
    ("access",p),("access",p/"no"),("isdir",f),("isdir","~"),
    ("stat",f,p),("broken",p),("info",p),("subdirs",p),("find",p,"song"),
    ("peek",p),("peek",f),("conflicts","copy",p,f),("conflicts","move",p,f),
    ("rename",f,".."),("touch",p,f.name),("mkdir",p,"a/b"),("chmod",f,"-1"),
    ("unmove",f),("copy",),("move",p/"no",f),("extract",p/"no"),("templates",),
]
for args in cases:
    def run(cmd):
        r = subprocess.run([*cmd,*args],capture_output=True,timeout=8)
        assert len(r.stdout.splitlines())==1, (args,r)
        return r.returncode,json.loads(r.stdout)
    old = run([sys.executable,"-I",os.environ["ARSENAL_OPS"]])
    new = run([os.environ["NAKAR"],"files"])
    # the new one may report more, never less or differently
    assert old[0]==new[0] and all(new[1].get(k)==v for k,v in old[1].items()),(args,old,new)
print(len(cases),"identical responses, field by field and exit code")
