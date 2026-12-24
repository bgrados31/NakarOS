# Nako's ears and voice, offline: the `voice/` layer and, from sherpa-onnx and onnxruntime, only the two libraries
# it uses. The full packages pull in OpenVINO, twice as big as everything else combined, and it is not needed here.
{ stdenv, lib, sherpa-onnx, onnxruntime, patchelf, removeReferencesTo }:
stdenv.mkDerivation {
  pname = "nakar-voice";
  version = "0.1.0";
  src = ../voice;
  nativeBuildInputs = [ patchelf removeReferencesTo ];
  buildPhase = ''
    $CC -O2 -Wall -Werror -fPIC -shared -fvisibility=hidden -I${sherpa-onnx}/include voice.c \
      -L${sherpa-onnx}/lib -lsherpa-onnx-c-api -Wl,-rpath,'$ORIGIN' -o libnakar-voice.so
  '';
  installPhase = ''
    install -Dm755 -t "$out/lib" libnakar-voice.so
    install -Dm755 -t "$out/lib" ${sherpa-onnx}/lib/libsherpa-onnx-c-api.so
    install -Dm755 "$(readlink -f ${onnxruntime}/lib/libonnxruntime.so)" "$out/lib/libonnxruntime.so.1"
  '';
  # After trimming paths, keep it pointing at its neighbors
  postFixup = ''
    chmod u+w "$out"/lib/*
    r="$(patchelf --print-rpath "$out/lib/libsherpa-onnx-c-api.so" | tr ':' '\n' | grep -v onnxruntime | paste -sd:)"
    patchelf --set-rpath "\$ORIGIN:$r" "$out/lib/libsherpa-onnx-c-api.so"
    r="$(patchelf --print-rpath "$out/lib/libnakar-voice.so" | tr ':' '\n' | grep -v sherpa-onnx | paste -sd:)"
    patchelf --set-rpath "\$ORIGIN:$r" "$out/lib/libnakar-voice.so"
    for f in "$out"/lib/*; do
      remove-references-to -t ${onnxruntime} -t ${sherpa-onnx} $(tr -c 'a-z0-9./+-' '\n' <"$f" | grep -o '/nix/store/[a-z0-9]\{32\}-\(openvino\|espeak-ng\)[a-z0-9.+-]*' | sort -u | sed 's/^/-t /') "$f"
    done
  '';
  disallowedReferences = [ sherpa-onnx onnxruntime ];
  meta.license = [ lib.licenses.asl20 lib.licenses.mit lib.licenses.gpl3Plus ];    # sherpa-onnx, onnxruntime, and espeak-ng
}
