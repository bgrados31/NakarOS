.pragma library
// File kinds: their name, icon, and color, consistent across all apps.

var info = {
    dir:     { get title() { return qsTr("FOLDERS"); },     get one() { return qsTr("FOLDER"); },    glyph: "folder",  tint: "#f0c975" },
    image:   { get title() { return qsTr("Images"); },     get one() { return qsTr("IMAGE"); },     glyph: "image",   tint: "#3ee6b4" },
    video:   { get title() { return qsTr("VIDEOS"); },       get one() { return qsTr("Video"); },      glyph: "video",   tint: "#ff6b7a" },
    audio:   { get title() { return qsTr("AUDIO"); },        get one() { return qsTr("AUDIO"); },      glyph: "music",   tint: "#d39cf2" },
    doc:     { get title() { return qsTr("DOCUMENTS"); },   get one() { return qsTr("Document"); },  glyph: "docs",    tint: "#c9ccd1" },
    code:    { get title() { return qsTr("Code"); },       get one() { return qsTr("Code"); },     glyph: "code",    tint: "#9fe870" },
    archive: { get title() { return qsTr("ARCHIVES"); },  get one() { return qsTr("COMPRESSED FILE"); }, glyph: "archive", tint: "#f5a35c" },
    app:     { get title() { return qsTr("APPLICATIONS"); }, get one() { return qsTr("Application"); }, glyph: "app",     tint: "#6ec6ff" },
    other:   { get title() { return qsTr("OTHER"); },        get one() { return qsTr("File"); },    glyph: "file",    tint: "#8b8e94" }
};
// the order groups appear in
var order = ["dir", "image", "video", "audio", "doc", "code", "archive", "app", "other"];

var byExt = (function () {
    const m = {};
    const add = (k, list) => list.split(" ").forEach(e => m[e] = k);
    // untranslated: from here
    add("image", "png jpg jpeg webp gif bmp svg avif heic heif tif tiff ico jxl xcf kra psd");
    add("video", "mp4 mkv webm mov avi m4v wmv flv mpg mpeg ogv 3gp ts");
    add("audio", "mp3 flac ogg oga opus wav m4a aac wma aiff mid midi");
    add("doc", "pdf doc docx odt ods odp rtf txt md xls xlsx ppt pptx csv epub djvu tex log");
    add("code", "py js tsx jsx qml lua sh bash fish zsh c h cpp hpp cc rs go java kt rb php html htm css scss json jsonc toml yaml yml xml ini conf cfg nix sql patch diff vim");
    add("archive", "zip tar gz tgz xz bz2 zst 7z rar lz4 lzma iso img dmg deb rpm");
    add("app", "desktop appimage exe msi apk flatpakref run bin jar");
    // untranslated: to here
    return m;
})();
function of(ext) { return byExt[ext] || "other"; }

// the color people recognize each format by (PDF red, Word blue…); falls back to its kind's color
var formatTint = {
    pdf: "#e5383b", epub: "#7fb069", djvu: "#c08552",
    doc: "#2f6bd8", docx: "#2f6bd8", odt: "#2f6bd8", rtf: "#2f6bd8",
    xls: "#1f9d55", xlsx: "#1f9d55", ods: "#1f9d55", csv: "#1f9d55",
    ppt: "#e2663a", pptx: "#e2663a", odp: "#e2663a",
    txt: "#a9adb5", log: "#a9adb5", md: "#c9ccd1", tex: "#3f8f8f",
    rar: "#c46bd6", iso: "#9aa5b1",
    py: "#4b8bbe", js: "#e8c547", html: "#e45d32", css: "#3c99dc"
};
function tint(cat, ext) { return formatTint[ext] || (info[cat] || info.other).tint; }
function glyph(cat) { return (info[cat] || info.other).glyph; }
