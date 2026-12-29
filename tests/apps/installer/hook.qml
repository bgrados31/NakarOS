    IpcHandler {
        target: "qa"
        function st(): string {
            return JSON.stringify({ page: win.page, problem: win.problem, tongue: win.tongue, title: win.title, zone: win.zone, layout: win.layout, locale: win.locale, written: win.written, way: win.way, drive: win.drive, piece: win.piece,
                disks: win.disks ? win.disks.length : -1, ways: win.disk ? Object.keys(win.ways).filter(k => win.ways[k]) : [], byHand: win.byHand, gb: Math.round(win.mine / 1073741824), user: win.user, computer: win.computer ? [win.computer.nvidia && win.nvidia, win.computer.two && win.power].join(" ") : "", missing: win.missing.length, returning: win.returning, programs: win.programs.length, tried: win.tried, later: win.later, error: win.failure ? win.failure.error : "" });
        }
        // Words that are cut short, or out of the window. Empty: everything fits
        function cut(): string {
            const bad = [], W = win.contentItem.width, H = win.contentItem.height;
            const walk = (it, clipped) => {
                if (!it.visible || it.opacity < 0.3) return;
                if (typeof it.text === "string" && it.truncated !== undefined && it.text && it.width > 0) {
                    const a = it.mapToItem(null, 0, 0), b = it.mapToItem(null, it.width, it.height);
                    if (a.x < -900) return;      // the picture of the person, that nobody sees
                    if (it.truncated) bad.push("cut: " + it.text); else if (!clipped && (a.x < -1 || a.y < -1 || b.x > W + 1 || b.y > H + 1)) bad.push("outside: " + it.text);
                }
                for (const c of it.children) walk(c, clipped || it.clip);
            };
            walk(win.contentItem, false); return bad.join(" | ");
        }
        // Where something that can be pressed is, by the beginning of its name: "x y"
        function where(name: string): string {
            const find = it => {
                if (!it.visible) return null;
                if (typeof it.name === "string" && it.name.startsWith(name) && it.role !== undefined && it.enabled && it.width > 0) return it;
                for (const c of it.children) { const f = find(c); if (f) return f; }
                return null;
            }, it = find(win.contentItem);
            if (!it) return ""; const p = it.mapToItem(null, it.width / 2, it.height / 2); return Math.round(p.x) + " " + Math.round(p.y);
        }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
    }
