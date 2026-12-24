    IpcHandler {
        target: "qa"
        function st(): string { return JSON.stringify({ page: win.page, alarmList: win.alarms.map(a => [a.hour, a.name, a.days.join(""), win.alive(a)]), countdowns: win.timers.map(t => [t.name, t.total, t.end > 0]), runs: win.running, turns: (win.watch.turns || []).length, ready: win.ready }); }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
    }
