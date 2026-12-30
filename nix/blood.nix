# The pure logic of NakarOS apps (blood/nakar), compiled offline to libnakar.a with Blood 0.0.26.
{ stdenv, lib, fetchurl, fetchFromGitHub, autoPatchelfHook, clang, lld }:
let
  version = "0.0.26";
  toolchain = stdenv.mkDerivation {
    pname = "blood-toolchain";
    inherit version;
    src = fetchurl {
      url = "https://github.com/anomalyco/blood/releases/download/v${version}/blood-${version}-linux-x86_64.tar.gz";
      hash = "sha256-SNhVlUCDERKuNdVpnbmQ7sUXZWbu6OOsKVBf005iweY=";
    };
    nativeBuildInputs = [ autoPatchelfHook ];
    sourceRoot = ".";
    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
      mkdir -p "$out"
      cp -r * "$out/"
      chmod +x "$out/blood"
    '';
  };
  # Pinned source for Blood's first-party packages (`vt` and `ui.tokens`) listed in blood/nakar/package.lock
  bloodSrc = fetchFromGitHub {
    owner = "anomalyco";
    repo = "blood";
    rev = "5e39bf1df33b6f948a10ad29dc8060682bf0233d";
    hash = "sha256-HQdj0UvUekbx+k2jWiTTFpbZkV0RNyBfunzKDUxFvcw=";
  };
in
stdenv.mkDerivation {
  pname = "nakar-blood";
  version = "0.1.0";
  src = ../blood/nakar;
  nativeBuildInputs = [ clang lld ];
  dontConfigure = true;
  buildPhase = ''
    ws="$TMPDIR/ws"
    cache="$TMPDIR/cache"
    home="$TMPDIR/home"
    mkdir -p "$ws/nakar" "$ws/vt" "$ws/tokens" "$cache" "$home"
    cp -r . "$ws/nakar/"
    cp -r ${bloodSrc}/pkg/vt/. "$ws/vt/"
    cp -r ${bloodSrc}/pkg/ui/tokens/. "$ws/tokens/"
    chmod -R u+w "$ws"
    chmod -R go-w "$cache"
    rm -f "$ws/nakar/package.lock"
    cat > "$ws/workspace.blood" <<'EOF'
    Workspace {
        members: ["nakar", "vt", "tokens"]
    }
    EOF
    cat > "$ws/nakar/package.blood" <<'EOF'
    Package {
        name: "nakar"
        version: "0.1.0"
        ffi: Ffi { symbols: ["nakar_*"] }
        deps: [Dep { name: "vt", source: .Workspace }]
    }
    EOF
    cat > "$ws/vt/package.blood" <<'EOF'
    Package {
        name: "vt"
        src: "."
        deps: [Dep { name: "ui.tokens", source: .Workspace }]
        caps: []
    }
    EOF
    (
      cd "$ws/nakar"
      HOME="$home" XDG_CACHE_HOME="$cache" BLOOD_JOBS="$NIX_BUILD_CORES" \
        ${toolchain}/blood build --offline --release --emit staticlib -o "$TMPDIR/libnakar.a"
    )
  '';
  installPhase = ''
    install -Dm644 "$TMPDIR/libnakar.a" "$out/lib/libnakar.a"
  '';
  meta.license = lib.licenses.gpl3Plus;
}
