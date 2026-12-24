    IpcHandler {
        target: "qa"
        function st(): string {
            return JSON.stringify({ page: win.page, problem: win.problem, tongue: win.tongue, title: win.title, zone: win.zone, layout: win.layout, locale: win.locale, written: win.written, way: win.way, drive: win.drive, piece: win.piece,
                disks: win.disks ? win.disks.length : -1, ways: win.disk ? Object.keys(win.ways).filter(k => win.ways[k]) : [], byHand: win.byHand, gb: Math.round(win.mine / 1073741824), user: win.user, computer: win.computer ? [win.computer.nvidia && win.nvidia, win.computer.two && win.power].join(" ") : "", later: win.later, error: win.failure ? win.failure.error : "" });
        }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
    }
