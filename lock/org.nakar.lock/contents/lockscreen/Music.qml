// What is playing, for a theme's view. Apart: without this module of Plasma, only this file fails to load.
import QtQuick
import org.kde.plasma.private.mpris as Mpris

Item {
    id: root
    readonly property var player: all.currentPlayer
    readonly property bool playing: !!player && player.playbackStatus === Mpris.PlaybackStatus.Playing
    readonly property var said: player && player.track ? {
        title: player.track, artist: player.artist || player.identity || "", playing: playing, canPrevious: player.canGoPrevious, canNext: player.canGoNext,
        progress: player.length > 0 ? Math.min(1, player.position / player.length) : 0
    } : null
    Mpris.Mpris2Model { id: all }
    // The position is only asked for while somebody can see it move
    Timer { interval: 1000; repeat: true; running: root.playing; onTriggered: root.player.updatePosition() }
    function previous() { if (player && player.canGoPrevious) player.Previous() }
    function toggle() { if (player) player.PlayPause() }
    function next() { if (player && player.canGoNext) player.Next() }
}
