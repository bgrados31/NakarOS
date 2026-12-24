import QtQuick
import Nakar.Parts

// Grid layout: how many cards of roughly `want` fit in `width` and how wide they must be to fill it edge to
// edge. Several sections with the same Columns share columns; a large card spans `span`.
QtObject {
    property real width: 0
    property real want: 160
    property int least: 1                // minimum columns
    property int count: 0                // if there are only a few and always the same: distribute so the last row is not left with one item
    readonly property int fit: Math.max(least, 1, Math.floor((width + Theme.gutter) / (Math.max(1, Math.min(want, width)) + Theme.gutter) + 0.001))
    readonly property int n: count > 0 ? Math.max(least, Math.ceil(count / Math.ceil(count / fit))) : fit
    readonly property int w: Math.max(1, Math.floor((width - Theme.gutter * (n - 1)) / n))
    readonly property real gap: n < 2 ? 0 : (width - n * w) / (n - 1)       // not a single pixel left over on the right
    function across(span) { return Math.max(1, Math.floor(n / (span || 1))); }
    function colX(col) { return Math.round(col * (w + gap)); }
    function wide(span) { return colX(span - 1) + w; }
    // card number `i`, if each one spans `span`
    function cellX(i, span) { return colX((i % across(span)) * (span || 1)); }
    function cellY(i, h, span) { return Math.floor(i / across(span)) * (h + Theme.gutter); }
    function tall(count, h, span) { const r = Math.ceil(count / across(span)); return r ? r * (h + Theme.gutter) - Theme.gutter : 0; }
}
