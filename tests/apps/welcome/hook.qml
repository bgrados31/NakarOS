    IpcHandler {
        target: "qa"
        function st(): string { return JSON.stringify({ step: win.step, mode: win.mode, wallpaper: win.wallpaper, ready: win.ready, wallpapers: win.look ? win.look.wallpapers.length : 0 }); }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
    }
