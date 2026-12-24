# The Qt module that translates texts (language/language.cpp).
{ stdenv, cmake, ninja, qt6 }:
stdenv.mkDerivation {
  pname = "nakar-language";
  version = "0.1.0";
  src = ../language;
  nativeBuildInputs = [ cmake ninja ];
  buildInputs = [ qt6.qtbase qt6.qtdeclarative ];
  dontWrapQtApps = true;
}
