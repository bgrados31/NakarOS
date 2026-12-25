.pragma library
.import Nakar.Parts 1.0 as Parts

// What Gallery shows and how it names it: shared by the viewer (shell.qml, TitleMark) and the front page (Home.qml).

var imageExt = ["jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "svg", "tif", "tiff", "jxl"];
var videoExt = ["mp4", "webm", "mkv", "mov", "avi", "m4v", "wmv", "flv", "mpg", "mpeg", "ogv", "3gp", "ts"];

// what GIRAR / VOLTEAR (turn.sh) can save over: still pictures ImageMagick writes back faithfully
var turnExt = ["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"];
function turnable(p) { return turnExt.indexOf(ext(p)) >= 0; }

function ext(p) { return Parts.Format.ext(p); }
function isVideo(p) { return videoExt.indexOf(ext(p)) >= 0; }


// a screenshot, by its name: Print Screen, ryoshot, and the "_edited" copy of one (Satty, or ours: "_editada")
var shotName = /^\d{4}_\d{2}_\d{2}_\d{2}_\d{2}_\d{2}_screenshot/;
function isShot(p) { return shotName.test(Parts.Format.baseName(p || "")); }
// its title, "SCREENSHOT 08/10 · 12:30", from the file's time (ms): the stamp in the name is local time for
// Print Screen but UTC for ryoshot. Without a time, the name's stamp
function shotTitle(p, ms) {
    const two = n => ("0" + n).slice(-2);
    let d = ms ? new Date(ms) : null;
    if (!d) { const m = Parts.Format.baseName(p).match(/^(\d{4})_(\d{2})_(\d{2})_(\d{2})_(\d{2})/); d = new Date(m[1], m[2] - 1, m[3], m[4], m[5]); }
    const stamp = two(d.getDate()) + "/" + two(d.getMonth() + 1) + " · " + two(d.getHours()) + ":" + two(d.getMinutes());
    return /_(edited|editada)\.\w+$/.test(p) ? qsTr("Screenshot %1 · Edited").arg(stamp) : qsTr("Screenshot %1").arg(stamp);
}


