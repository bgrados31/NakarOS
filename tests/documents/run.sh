#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../language.sh"
cd "$(dirname "$0")"
source ../tools.sh
with python3 pdfium qpdf poppler-utils
export NAKAR_PDFIUM="$(dirname "$(command -v python3)")"
# Look for libpdfium.so in the nix shell environment or in the store
if [[ -z ${NAKAR_PDFIUM_LIB:-} ]]; then
    for d in ${PATH//:/ }; do
        cand="${d%/bin}/lib/libpdfium.so"
        if [[ -f $cand ]]; then export NAKAR_PDFIUM="$cand"; break; fi
    done
    if [[ ! -f ${NAKAR_PDFIUM:-} ]]; then
        pdf_out=$(nix eval --raw --impure --expr '(builtins.getFlake (toString ../..)).inputs.nixpkgs.legacyPackages.x86_64-linux.pdfium.outPath')
        export NAKAR_PDFIUM="$pdf_out/lib/libpdfium.so"
    fi
fi
python3 run.py
