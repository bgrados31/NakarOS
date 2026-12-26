# What is said before the desktop exists (boot menu, disk password), in the system's language: words "text in English".
{ config, lib }:
let
  language = lib.head (lib.splitString "_" config.i18n.defaultLocale);
  file = ../languages + "/${language}.json";
  # The boot menu brings its own letters (nix/menu.nix), only Latin ones: what is written with others stays in English there
  drawn = !lib.elem language [ "ja" "ko" "ru" "uk" "zh" ];
  said = if drawn && builtins.pathExists file then lib.importJSON file else { };
in text: let v = said.${text} or text; in if builtins.isAttrs v then v."" or text else v
