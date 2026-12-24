.pragma library
// Keyboard shortcuts for Music.

function handle(win, ev) {
    if (win.asking) return false;
    const ctrl = !!(ev.modifiers & Qt.ControlModifier);
    const alt = !!(ev.modifiers & Qt.AltModifier);
    const shift = !!(ev.modifiers & Qt.ShiftModifier);

    if (ev.key === Qt.Key_Escape) {
        if (win.nowPlaying) { win.nowPlaying = false; return true; }
        if (win.canGoBack) { win.goBack(); return true; }
        return false;
    }
    if (ev.key === Qt.Key_F11) { win.toggleFull(); return true; }
    if (ctrl && ev.key === Qt.Key_F) { win.focusSearch(""); return true; }
    if (ctrl && ev.key === Qt.Key_O) { win.chooseFiles(); return true; }
    if (ctrl && ev.key === Qt.Key_U) { win.openUrlDialog(); return true; }
    if (ctrl && ev.key === Qt.Key_Q) { win.quit(); return true; }
    if (ctrl && shift && ev.key === Qt.Key_Z) { win.redoDetailPlaylist(); return true; }
    if (ctrl && !shift && ev.key === Qt.Key_Z) { win.undoDetailPlaylist(); return true; }
    if (ctrl && ev.key === Qt.Key_Y) { win.redoDetailPlaylist(); return true; }
    if (alt && ev.key === Qt.Key_Left && win.canGoBack) { win.goBack(); return true; }

    if (ctrl && !shift && !alt) {
        if (ev.key === Qt.Key_1) { win.go("start"); return true; }
        if (ev.key === Qt.Key_2) { win.go("library"); return true; }
        if (ev.key === Qt.Key_3) { win.go("radios"); return true; }
        if (ev.key === Qt.Key_4) { win.go("podcasts"); return true; }
    }

    if (!ctrl && !alt) {
        if (ev.key === Qt.Key_Slash) { win.focusSearch(""); return true; }
        if (ev.key === Qt.Key_Space || ev.key === Qt.Key_K || ev.key === Qt.Key_MediaPlay || ev.key === Qt.Key_MediaTogglePlayPause) {
            win.togglePlay();
            return true;
        }
        if (ev.key === Qt.Key_MediaPause) { win.pause(); return true; }
        if (ev.key === Qt.Key_MediaStop) { win.stopPlayback(); return true; }
        if (ev.key === Qt.Key_Right || ev.key === Qt.Key_L) { win.seekBy(5000); return true; }
        if (ev.key === Qt.Key_Left || ev.key === Qt.Key_J) { win.seekBy(-5000); return true; }
        if (ev.key === Qt.Key_N || ev.key === Qt.Key_PageDown || ev.key === Qt.Key_MediaNext) { win.nextTrack(); return true; }
        if (ev.key === Qt.Key_P || ev.key === Qt.Key_PageUp || ev.key === Qt.Key_MediaPrevious) { win.prevTrack(); return true; }
        if (ev.key === Qt.Key_Up) { win.stepVolume(0.05); return true; }
        if (ev.key === Qt.Key_Down) { win.stepVolume(-0.05); return true; }
        if (ev.key === Qt.Key_M) { win.toggleMute(); return true; }
        if (ev.key === Qt.Key_S) { win.toggleShuffle(); return true; }
        if (ev.key === Qt.Key_R) { win.cycleRepeat(); return true; }
        if (ev.key === Qt.Key_D) { win.toggleLikeCurrent(); return true; }
        if (ev.key === Qt.Key_BracketRight) { win.stepRate(0.25); return true; }
        if (ev.key === Qt.Key_BracketLeft) { win.stepRate(-0.25); return true; }
        if (ev.key === Qt.Key_Equal) { win.setRate(1.0); return true; }
        if (ev.key === Qt.Key_Backspace && win.canGoBack) { win.goBack(); return true; }
    }
    return false;
}
