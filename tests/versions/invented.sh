#!/usr/bin/env bash
# Prepares an invented version, one fix above the current one, to try updating to it: a copy of this folder with a visible
# change, passed through scripts/release.sh. Usage: invented.sh FOLDER
set -euo pipefail
out=$(realpath -m "$1"); cd "$(dirname "$0")/../.."
copy=$(mktemp -d); trap 'chmod -R u+w "$copy"; rm -rf -- "$copy"' EXIT
git ls-files -z --cached --others --exclude-standard | tar --null -T - -cf - | tar -C "$copy" -xf -
cd "$copy"; old=$(<VERSION); new=${old%.*}.$((${old##*.} + 1)); echo "$new" >VERSION
jq -n --arg v "$new" '{version: $v, date: "2027-01-08", important: false, text: {
    en: {summary: "Nako has learned to update.", new: ["Updates that say what they bring"]},
    es: {summary: "Nako ya sabe actualizarse.", new: ["Actualizaciones que cuentan lo que traen"]}}}' >"releases/$new.json"
sed -i 's/qsTr("Hi!/qsTr("Hi again!/' base/Phrases.qml
git init -q; git add -A
bash scripts/release.sh "$out"
