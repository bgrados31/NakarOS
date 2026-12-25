// The battery, for a theme's view. Apart: without this module of Plasma, only this file fails to load.
import QtQuick
import org.kde.plasma.private.battery as Plasma

Item {
    readonly property var said: all.hasInternalBatteries ? { level: all.percent, charging: all.pluggedIn } : null
    Plasma.BatteryControlModel { id: all }
}
