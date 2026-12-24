# What is said before the desktop exists (boot menu, disk password), in the system's language: words "text in English".
{ config, lib }:
let
  file = ../languages + "/${lib.head (lib.splitString "_" config.i18n.defaultLocale)}.json";
  said = if builtins.pathExists file then lib.importJSON file else { };
in text: let v = said.${text} or text; in if builtins.isAttrs v then v."" or text else v
