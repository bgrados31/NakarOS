# Reads the text of a picture («Copy text» in the screenshots), here and without internet. It knows the 16 languages of NakarOS.
{ lib, fetchurl, linkFarm, tesseract5 }:
let
  known = {
    chi_sim = "sha256-pfy28NseHW2FIvOdtOhI8FmEZpFy5YTo12trMUHh9zA=";
    chi_tra = "sha256-UpxbV5fWSxJgZc1V8rtMf9exV5B5gJGx/yWZQagpMws=";
    deu = "sha256-GdIZu7ZnLIadIKljbGgWqB65pxeWy5Pr4MsVMOLNsi0=";
    eng = "sha256-fUMivSp3SXJIeWg/w5EstULxmQbIO8waUhMlVkJxcLI=";
    fra = "sha256-ztA3Vi6MgMExIt7OKN1HfTma+AkRooeRpmpjrB40Rco=";
    ind = "sha256-aXhpAdqHq4dmwep/uxCyjyEQwU2j9sjyc13xMfupXYg=";
    ita = "sha256-uPieHnhRGNrE1RrgQsAppk7bXD7kLvcwJ6bUEnSNiCc=";
    jpn = "sha256-H13pI20uhfX99LPFAPLUkm+NlEnyj1OURy2ejYO5G00=";
    kor = "sha256-a4XhHZu/B4Y7l7NSOxsRKETEPnE9+LZkGKCB/RBgs7I=";
    nld = "sha256-ztDl4EaoTJCKaqesy++aIyxKXZqCdmkbgcbuZNApY/Y=";
    pol = "sha256-xEds28DjPYmNMjRRIre+HL+FrOFfkg8Gx3FHVuHvebI=";
    por = "sha256-xJMrk3IHqVFLdRTVGLkxqZk4wCoopaWlU/hZntWLfes=";
    rus = "sha256-4W5eA2zOHZ7CsABjz4tURyYlueFNiToWnisN7etN8iU=";
    spa = "sha256-by4E0Cd0oY8BvtRLERHyzX87p6ydxDc80/iYpA6mtGQ=";
    tur = "sha256-c5M4ERHhFSQg/ECSy0Tu9CN1gNIbkr8w19IhqtGSxrc=";
    ukr = "sha256-1Z5T4r3tMvREXxJLSwAkD8rH6ARMADq4Isy5Tws9tZs=";
  };
  # The light ones: 45 MB all together, instead of 600, and faster
  one = name: hash: fetchurl { inherit hash; url = "https://github.com/tesseract-ocr/tessdata_fast/raw/4.1.0/${name}.traineddata"; };
in
tesseract5.override { tessdata = linkFarm "nakar-reader-languages" (lib.mapAttrs' (n: h: lib.nameValuePair "${n}.traineddata" (one n h)) known); }
