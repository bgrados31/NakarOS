# Emojis and symbols (Meta+.): Spanish catalog, tones, arrows, currencies, math, faces and recents.
ipc panel open emojis
check "opens the emojis and symbols panel" '"panel":"emojis"'
sleep .6; photo panel-emojis

# Test CLI engine directly (Spanish search, tone and recents)
OUT_BUS=$(nakar desktop emojis list --search heart)
echo "$OUT_BUS" | grep -q 'Corazón' && ok "searches emojis in Spanish" || ko "searches emojis in Spanish" "$OUT_BUS"

OUT_TONE=$(nakar desktop emojis list --cat gestures --tone 3)
echo "$OUT_TONE" | grep -q '👍🏽' && ok "applies Fitzpatrick skin tone" || ko "applies Fitzpatrick skin tone" "$OUT_TONE"

OUT_USE=$(nakar desktop emojis use "🚀")
echo "$OUT_USE" | grep -q '"recent":\["🚀"\]' && ok "persists recents in state" || ko "persists recents in state" "$OUT_USE"
