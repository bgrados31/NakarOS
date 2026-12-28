    IpcHandler {
        target: "qa"
        function st(): string { const s = JSON.parse(ipcTerminal.status()); s.text = ipcTerminal.text().slice(-1500); return JSON.stringify(s); }
        function make(x: string): string { return String(new Function("win", "face", "ask", "return " + x)(win, face, ask)); }
    }
