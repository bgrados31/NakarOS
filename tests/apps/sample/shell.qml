//@ pragma AppId org.nakar.sample
import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Quickshell
import Quickshell.Io

// An example of sections in rows (docs/design-rules.md, 19), to test the components without an app and to copy from.
AppWindow {
    id: win
    implicitWidth: 1280; implicitHeight: 820
    Rectangle { anchors.fill: parent; color: Theme.dark ? "#000" : "#f3efe9" }
    Flickable {
        id: f
        anchors.fill: parent; contentHeight: col.height + 40
        Column {
            id: col
            x: Theme.rim; y: Theme.rim; width: win.contentItem.width - 2 * Theme.rim
            Pairs {
                Section {
                    title: "Mosaico y bordes"
                    Toggle { text: "Acomodar al arrastrar a los bordes"; hint: "Divide la pantalla en mitades o cuartos"; on: true }
                    Toggle { text: "Maximizar al arrastrar arriba"; on: true }
                    FieldRow { text: "Zona magnética"; value: "10 px"; Vessel { width: 140; value: 0.3 } }
                }
                Section {
                    title: "Escritorios virtuales"
                    FieldRow { text: "Número de escritorios"; Segments { even: true; pad: 10; current: "2"; options: ["1", "2", "3", "4", "6"].map(n => ({ id: n, label: n })) } }
                    FieldRow { text: "Filas"; Segments { even: true; pad: 10; current: "1"; options: ["1", "2", "3", "4"].map(n => ({ id: n, label: n })) } }
                    Toggle { text: "Wrap around at the end"; on: false }
                }
                Section {
                    title: "Esquinas activas"
                    // a drawing is 48 per row minus 16: so it ends where the neighboring rows do
                    FieldRow { below: Rectangle { width: parent.width; height: 176; radius: 16; color: Theme.creamA(0.05) } }
                }
                Section {
                    title: "Comportamiento"
                    PickRow { text: "Al abrir una ventana"; value: "En el centro" }
                    PickRow { text: "Hover"; value: "Do nothing" }
                    Toggle { text: "Remember size and position"; hint: "Each app opens where it was closed"; on: true }
                    FieldRow { text: "Restaurar"; RoundButton { size: 32; soft: true; label: "Factory defaults" } }
                }
                Section {
                    title: "When switching windows"; whole: true
                    FieldRow { text: "Estilo"; Segments { pad: 14; current: "a"; options: [{ id: "a", label: "Thumbnail row" }, { id: "b", label: "Rejilla" }, { id: "c", label: "Name list" }] } }
                }
            }
        }
    }
    IpcHandler {
        target: "sample"
        function open(a: string): string { return ""; }
    }
}
