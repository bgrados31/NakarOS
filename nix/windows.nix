# Window borders, their light, and ordering (windows/): three KWin modules built for the system's KWin version.
{ stdenv, cmake, ninja, kdePackages }:
stdenv.mkDerivation {
  pname = "nakar-windows";
  version = "0.1.0";
  src = ../windows;
  nativeBuildInputs = [ cmake ninja kdePackages.extra-cmake-modules ];
  buildInputs = with kdePackages; [ qtbase kcoreaddons kconfig kdecoration kwin ];
  dontWrapQtApps = true;
}
