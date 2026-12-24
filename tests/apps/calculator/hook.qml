    IpcHandler {
        target: "qa"
        function st(): string { return JSON.stringify({ page: win.page, expr: win.expr, before: win.before, answer: win.answer ? win.answer.text : "", wrong: win.wrong, list: prefs.list.length, unit: win.unit, ready: win.ready }); }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
        function keys(x: string): string { x.split(" ").forEach(k => win.press(k)); return ""; }
    }
