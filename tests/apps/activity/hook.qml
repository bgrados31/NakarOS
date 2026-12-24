    IpcHandler {
        target: "qa"
        function st(): string {
            return JSON.stringify({
                page: win.page,
                ready: win.ready,
                groups: win.rawGroups.length,
                rows: win.rowsModel.count,
                processes: win.totalProcesses,
                sortBy: win.sortBy,
                query: win.query,
                error: win.errorMsg,
                notice: win.noticeMsg,
                startup: win.visibleStartup.map(x => [x.name, !!x.enabled]),
                names: win.rawGroups.map(g => [g.name, g.amount, !!g.guarded, !!g.without_response]),
                cpu: win.systemData && win.systemData.cpu ? win.systemData.cpu.cores : 0,
                battery: win.systemData && win.systemData.battery ? win.systemData.battery.level : -1,
                hist: win.systemData && win.systemData.history && win.systemData.history.cpu ? win.systemData.history.cpu.length : 0
            });
        }
        function make(x: string): string { return String(new Function("win", "return " + x)(win)); }
    }
