    IpcHandler {
        target: "qa"
        function ver(x: string): string { return String(new Function("win", "return " + x)(win)); }
        function st(): string {
            return JSON.stringify({
                file: win.filePath,
                tool: win.tool,
                ops: win.ops.length,
                redo: win.redoStack.length,
                crop: win.cropRect,
                saved: win.savedPath,
                busy: win.busy
            });
        }
    }