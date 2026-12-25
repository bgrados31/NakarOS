// A window that says its KWin ID, and grows or closes when asked.
import QtQuick
import Quickshell
import Quickshell.Io
import org.kde.taskmanager as TM

ShellRoot {
    TM.TasksModel { id: tasks; filterByVirtualDesktop: false; filterByActivity: false }
    Timer {
        interval: 100; repeat: true; running: true
        onTriggered: {
            const id = tasks.count ? tasks.data(tasks.index(0, 0), TM.AbstractTasksModel.WinIdList)?.[0] : ""
            if (!id) return
            running = false
            console.log("window", id)
        }
    }
    IpcHandler {
        target: "probe"
        function grow(): void { win.implicitWidth = 501; win.implicitHeight = 301 }
        function close(): void { Qt.quit() }
    }
    FloatingWindow {
        id: win
        implicitWidth: 300; implicitHeight: 201
        color: "#00dd96"
        Rectangle { anchors { right: parent.right; top: parent.top; bottom: parent.bottom } width: parent.width / 2; color: "#fd7021" }
    }
}
