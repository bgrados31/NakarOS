    IpcHandler {
        target: "qa"
        function st(): string { return JSON.stringify({ page: face.page, opened: win.opened, ready: win.ready, reached: win.reached, offline: win.offline, trouble: win.trouble, busy: win.busy, mine: win.all.filter(p => p.mine).map(p => p.kind + ":" + p.id), on: win.all.filter(p => p.on).map(p => p.kind + ":" + p.id), people: win.published.length, found: win.found.length, toast: toastBar.text, ask: askDlg.shown ? askDlg.title : "", make: make.shown, share: share.shown ? (share.done ? "done" : "form") : "", error: make.error || share.error }); }
        function make(x: string): string { return String(new Function("win", "face", "make", "share", "return " + x)(win, face, make, share)); }
    }
