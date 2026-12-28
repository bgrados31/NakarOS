# The engine of our terminal (apps/terminal): the one of Konsole, as a piece for our windows. What draws around it is ours.
# The patch adds what a terminal of today needs: colours from the theme, a transparent background, lines that fold again when the window
# changes size, blocks and lines without gaps, links, and knowing when a command begins and ends.
{ lib, stdenv, fetchFromGitHub, qt6 }:
stdenv.mkDerivation {
  pname = "nakar-terminal-engine";
  version = "2.0-2026-05-31";
  src = fetchFromGitHub {
    owner = "Swordfish90"; repo = "qmltermwidget"; rev = "8913504fa2ebd220ebe7c680c32954e1b3c035c5";
    hash = "sha256-Tm4ABLH4dquCNyee8vrlWN5S5ehtZBFU2rseW6IA/dw=";
  };
  patches = [ ./terminal.patch ];
  nativeBuildInputs = [ qt6.qmake ];
  buildInputs = [ qt6.qtbase qt6.qtdeclarative ];
  postPatch = ''substituteInPlace qmltermwidget.pro --replace-quiet '$$[QT_INSTALL_QML]' "$out/lib/qt-6/qml" '';
  dontWrapQtApps = true;
  meta = { description = "Terminal emulator for QML"; homepage = "https://github.com/Swordfish90/qmltermwidget"; license = lib.licenses.gpl2Plus; };
}
