.pragma library
// Store-specific palette helpers derived from Theme (with fallbacks for other angular themes).

const catTier = {
    Game: "premium",
    AudioVideo: "exclusive",
    Graphics: "ultra",
    Network: "select",
    Office: "deluxe",
    Development: "select",
    Education: "deluxe",
    Science: "ultra",
    System: "exclusive",
    Utility: "deluxe"
};

function tierOf(cat, Theme) {
    const key = catTier[cat] || "select";
    if (key === "deluxe") {
        return [
            Theme.pick("tierDeluxeTop", Theme.mix(Theme.tile, Theme.teal, 0.35)),
            Theme.pick("tierDeluxeLow", Theme.mix(Theme.tileLow, Theme.nav, 0.4)),
            Theme.pick("tierDeluxe", Theme.teal)
        ];
    }
    if (key === "premium") {
        return [
            Theme.pick("tierPremiumTop", Theme.mix(Theme.tile, Theme.red, 0.35)),
            Theme.pick("tierPremiumLow", Theme.mix(Theme.tileLow, Theme.nav, 0.4)),
            Theme.pick("tierPremium", Theme.red)
        ];
    }
    if (key === "exclusive") {
        return [
            Theme.pick("tierExclusiveTop", Theme.mix(Theme.tile, amber(Theme), 0.35)),
            Theme.pick("tierExclusiveLow", Theme.mix(Theme.tileLow, Theme.nav, 0.4)),
            Theme.pick("tierExclusive", amber(Theme))
        ];
    }
    if (key === "ultra") {
        return [
            Theme.pick("tierUltraTop", Theme.mix(Theme.tile, Theme.gold, 0.35)),
            Theme.pick("tierUltraLow", Theme.mix(Theme.tileLow, Theme.nav, 0.4)),
            Theme.pick("tierUltra", Theme.gold)
        ];
    }
    return [
        Theme.pick("tierSelectTop", Theme.mix(Theme.tile, Theme.edge, 0.45)),
        Theme.pick("tierSelectLow", Theme.mix(Theme.tileLow, Theme.nav, 0.4)),
        Theme.pick("tierSelect", Theme.mix(Theme.teal, Theme.cream, 0.35))
    ];
}

function amber(Theme) { return Theme.pick("amber", Theme.gold); }
function bar(Theme) { return Theme.pick("bar", Qt.darker(Theme.nav, 1.3)); }
function tealHi(Theme) { return Theme.mix(Theme.teal, Theme.white, 0.22); }
