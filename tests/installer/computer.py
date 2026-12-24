"""A pretend computer (QEMU with KVM): the live disc installs on its disk, and then it starts from it. It never touches this one.

Nothing is added to the disk to be able to look inside: systemd accepts an extra service handed over by the machine itself (its
"credentials"), and that service answers orders through a virtual serial port. It works the same on the disc and once installed."""
import base64, json, os, re, shutil, signal, socket, struct, subprocess, tempfile, time

SHELL = """[Unit]
DefaultDependencies=no
After=systemd-tmpfiles-setup-dev.service
Conflicts=shutdown.target
StartLimitIntervalSec=0
[Service]
Restart=always
RestartSec=1
ExecStart=/run/current-system/sw/bin/bash -lc 'exec 3<>/dev/virtio-ports/probe; echo READY >&3; while read -r l <&3; do o=$(echo "$l" | base64 -d | bash 2>&1); c=$?; echo "$c $(printf %%s "$o" | base64 -w0)" >&3; done'
"""
WANTS = "[Unit]\nWants=probe-shell.service\n"
NIX = "nix build --no-link --print-out-paths --impure --expr"
# How each character is typed on a Latin American keyboard, by the position of the key
LATAM = {" ": "spc", "\n": "ret", "-": "slash", ".": "dot", ",": "comma", "ñ": "semicolon", "_": "shift-slash", "'": "minus", "/": "shift-7", "+": "bracket_right"}


def tool(package, program):
    out = subprocess.run(f"{NIX} '(builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux.{package}'", shell=True, check=True, capture_output=True, text=True).stdout.split()
    return next(f"{p}/{program}" for p in out if os.path.exists(f"{p}/{program}"))


class Computer:
    """`disk`: the qcow2 to install on. `live`: the disc's machine (`probe-installer`), or a disc image (.iso), which goes in as a USB stick; without it, it starts from the disk. `share`: a folder of this computer, to read."""

    def __init__(self, disk, folder, live=None, efi=True, internet=False, memory=4096, share=None):
        self.dir = tempfile.mkdtemp(prefix="nk", dir="/tmp"); self.folder = folder; os.makedirs(folder, exist_ok=True)
        self.shell = self.words = self.qmp = None
        credentials = []
        for name, text in (("systemd.extra-unit.probe-shell.service", SHELL), ("systemd.unit-dropin.sysinit.target", WANTS)):
            path = f"{self.dir}/{name}"
            with open(path, "w") as f: f.write(f"io.systemd.credential.binary:{name}={base64.b64encode(text.replace('%%', '%').replace('%', '%%').encode()).decode()}")
            credentials += ["-smbios", f"type=11,path={path}"]
        # The computer's own memory of what starts first: kept between one start and the next
        self.vars = f"{disk}.vars"; ovmf = tool("OVMF.fd", "FV/OVMF_CODE.fd")
        if efi and not os.path.exists(self.vars):
            shutil.copy(ovmf.replace("CODE", "VARS"), self.vars); os.chmod(self.vars, 0o644)
        common = credentials + ["-drive", f"file={disk},format=qcow2,if=none,id=hd,discard=unmap,detect-zeroes=unmap,cache=unsafe", "-device", "virtio-blk-pci,drive=hd,serial=PRETEND1" + ("" if live else ",bootindex=1"),
            "-device", "virtio-serial-pci", "-chardev", f"socket,id=sh,path={self.dir}/shell,server=on,wait=off", "-device", "virtserialport,chardev=sh,name=probe",
            "-qmp", f"unix:{self.dir}/control,server=on,wait=off", "-display", "none", "-serial", f"file:{os.path.abspath(folder)}/{'live' if live else 'installed'}.log"]
        env = dict(os.environ, TMPDIR=self.dir)
        image = live and str(live).endswith(".iso")
        if live and not image:
            script = next(f"{live}/bin/{f}" for f in os.listdir(f"{live}/bin") if f.startswith("run-"))
            net = "restrict=" + ("off" if internet else "on")
            env |= {"NIX_DISK_IMAGE": f"{self.dir}/root.qcow2", "NIX_EFI_VARS": self.vars, "QEMU_NET_OPTS": net}
            if not efi:
                # The same machine without UEFI
                text = open(script).read(); plain = re.sub(r"    -drive if=pflash[^\n]*\n", "", text).replace(",smm=on", "").replace("    -global \\\n    driver=cfi.pflash01,property=secure,value=on \\\n", "")
                script = f"{self.dir}/run"; open(script, "w").write(plain); os.chmod(script, 0o755); assert "pflash" not in plain
            order = [script] + common
        else:
            order = [tool("qemu_kvm", "bin/qemu-system-x86_64"), "-machine", "q35,accel=kvm", "-cpu", "host", "-smp", "4", "-m", str(memory), "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                "-nic", f"user,restrict={'off' if internet else 'on'},model=virtio-net-pci", "-device", "qemu-xhci", "-device", "usb-tablet"] + common
            if image: # the first disk is the probe's own in the other machine: here an empty one keeps the names
                blank = f"{self.dir}/blank"; open(blank, "wb").truncate(16 << 20)
                order = order[:-len(common)] + ["-drive", f"file={blank},format=raw,if=none,id=no", "-device", "virtio-blk-pci,drive=no", *common, "-drive", f"file={live},format=raw,if=none,id=stick,readonly=on", "-device", "usb-storage,drive=stick,removable=on,bootindex=0"]
                order[order.index("-m") + 1] = "5120"
            if share: order += ["-virtfs", f"local,path={os.path.abspath(share)},mount_tag=share,security_model=none,readonly=on"]
            if efi: order += ["-drive", f"if=pflash,format=raw,readonly=on,file={ovmf}", "-drive", f"if=pflash,format=raw,file={self.vars}"]
        self.log = open(f"{folder}/qemu.log", "a")
        self.process = subprocess.Popen(order, cwd=self.dir, env=env, stdout=self.log, stderr=self.log, stdin=subprocess.DEVNULL, start_new_session=True)
        end = time.monotonic() + 30
        while not os.path.exists(f"{self.dir}/control"):
            if self.process.poll() is not None or time.monotonic() > end:
                self.off(); raise RuntimeError(f"QEMU did not start: see {folder}/qemu.log")
            time.sleep(.1)
        s = socket.socket(socket.AF_UNIX); s.connect(f"{self.dir}/control"); self.qmp = s.makefile("rw"); json.loads(self.qmp.readline()); self.asks("qmp_capabilities")

    # ── screen, keys and mouse ──
    def asks(self, order, **args):
        self.qmp.write(json.dumps({"execute": order, "arguments": args}) + "\n"); self.qmp.flush()
        while True:
            r = json.loads(self.qmp.readline())
            if "return" in r: return r["return"]
            if "error" in r: raise RuntimeError(f"{order}: {r['error']['desc']}")

    def key(self, *combos):
        for c in combos:
            self.asks("send-key", keys=[{"type": "qcode", "data": k} for k in c.split("-")]); time.sleep(.09)

    def write(self, text):
        for c in text: self.key(("shift-" if c.isupper() else "") + LATAM.get(c.lower(), c.lower()))

    def press(self, x, y, size=(1280, 800)):
        self.asks("input-send-event", events=[{"type": "abs", "data": {"axis": a, "value": int(n / t * 32767)}} for a, n, t in (("x", x, size[0]), ("y", y, size[1]))]); time.sleep(.15)
        for down in (True, False): self.asks("input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}]); time.sleep(.08)

    def photo(self, name): self.asks("screendump", filename=os.path.abspath(f"{self.folder}/{name}.png"), format="png")

    # ── inside ──
    def connect(self, limit=120):
        for s in (self.words, self.shell):       # it may be another start of the same computer
            if s: s.close()
        self.words = self.shell = None
        end = time.monotonic() + limit
        while time.monotonic() < end:
            if self.process.poll() is not None: raise RuntimeError("the machine turned off")
            s = socket.socket(socket.AF_UNIX); s.settimeout(3)
            try:
                s.connect(f"{self.dir}/shell"); s.sendall(base64.b64encode(b"echo here") + b"\n"); got = b""
                while b"\n" not in got or b"aGVyZQ" not in got: got += s.recv(4096)
                self.shell = s; self.words = s.makefile("rb"); return self
            except (TimeoutError, OSError): s.close(); time.sleep(.5)
        self.photo("lost"); raise RuntimeError(f"no answer in {limit} s: see {self.folder}/lost.png")

    def tries(self, order, limit=60):
        """(code, what it says)"""
        self.shell.settimeout(limit); self.shell.sendall(base64.b64encode(order.encode()) + b"\n")
        code, _, said = self.words.readline().decode().strip().partition(" ")
        return int(code), base64.b64decode(said).decode(errors="replace")

    def says(self, order, limit=60):
        code, said = self.tries(order, limit)
        if code: raise RuntimeError(f"{order}\n→ {code}: {said}")
        return said.strip()

    def until(self, order, limit=60):
        end = time.monotonic() + limit
        while True:
            code, said = self.tries(order)
            if not code: return said.strip()
            if time.monotonic() > end: self.photo("late"); raise RuntimeError(f"not in {limit} s: {order}\n{said}")
            time.sleep(.5)

    def off(self):
        """Turns it off properly; pulls the plug if it takes too long."""
        if self.process.poll() is None:
            try: self.shell and self.tries("sync; systemctl poweroff", 5)
            except (OSError, ValueError): pass
            try: self.process.wait(45 if self.shell else 1)
            except subprocess.TimeoutExpired: os.killpg(self.process.pid, signal.SIGKILL); self.process.wait()      # and what hangs from it
        self.log.close(); shutil.rmtree(self.dir, ignore_errors=True)

    def __enter__(self): return self
    def __exit__(self, *_): self.off()
