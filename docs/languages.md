# Languages

The texts are written **in English in the code**. Every other language is one file, such as `languages/es.json`, with all the texts and their translation.
The screens (QML) and the engine (Rust) read the same file. The language is the system's (`LANGUAGE`, `LANG`): it is chosen in Settings and applies from the
next session. Whatever has no translation shows in English: nothing breaks.

## Writing a text

| Where | How |
|---|---|
| QML and JS | `qsTr("Save a copy")` |
| With data | `qsTr("%1 of %2 left").arg(a).arg(b)`, never `a + " of " + b + " left"`: the order changes from one language to another |
| One word with two meanings | `qsTr("Open", "schedule")`; in the file, `"Open": {"": "Abrir", "schedule": "Abierto"}` |
| Singular and plural | `Format.plural(n, qsTr("photo"), qsTr("photos"))`. Inside a sentence, the whole sentence in both forms |
| Rust | `t("Couldn't save")`; with data, `tr!("{n} files left", n = left)`. Crate `nakar-language` |
| Name, description and keywords in the launcher | In the `.desktop` file, in English only: `scripts/desktop-texts.py` adds the other languages when the package is built |
| Widgets, themes and wallpapers that come with NakarOS | The name in `widget.json` or `theme.json`, in English. What a person makes keeps the name they gave it |
| Fixed lists in JS | Inside a function, not in a constant of a `.js` file. Identifiers (`id`, `act`) are never translated |
| Not to be translated | `// untranslated` at the end of the line (or alone, on the line before), or everything between `// untranslated: from here` and `// untranslated: to here` |

- Whole sentences. Never in pieces, nor with plurals or capitals added on (`"photo" + (n > 1 ? "s" : "")`).
- Capitals in the angular design: `qsTr("Save").toUpperCase()`, so the text isn't there twice.
- The program **decides by `code`**, `id` or `act`, never by comparing the text on screen.
- Dates, numbers, currencies and sizes come from `Qt.locale()` or `Format`; a percentage is `qsTr("%1%")`. Never `"1,234.5"` or `"mm/dd"` by hand.
- Leave room: Spanish is a quarter longer than English and German a third. Buttons are as wide as their text.
- Plain words, as a person would say them. A translation says the same thing, not the same words.

## The languages there are

English (in the code), Spanish, French, German, Italian, Portuguese, Japanese, Korean, and Simplified Chinese. `pt.json` is written as in Brazil, and people from Portugal get it too: closer than English.
The boot menu only has Latin letters (`nix/menu.nix`): in the others it stays in English (`nix/words.nix`).

What Nako, the launcher and the calculator understand when typed or spoken is apart, in `rust/orders` and `rust/finder`: today, Spanish and English. In the other
languages the examples of what to say stay in English (“remind me in 10 minutes to call mom”), so that what is shown works.

## Adding a language

Copy `languages/es.json` to `languages/nl.json` (or `pt-BR.json`), translate the right-hand side, and add its countries to `nix/nakaros.nix`.

- Write what a good app made in that language would say on that button, not the English in other words. Look at where the text lives before translating a short word.
- Jokes and sayings of Nako are written again, on the same topic. Its name for things is that of everyone: see the table.
- Sentence case, even where the English is in capitals: the angular design makes its own.
- The typography of the language: quotes, spaces before `:` or `%`, decimal mark. Key names as printed on its keyboards.
- The notes of each version (`releases/`) are required in English and Spanish; the other languages show the English one when theirs is missing.

The same thing always has the same name:

| English | es (tú) | pt (você) | fr (tu) | de (du) | it (tu) |
|---|---|---|---|---|---|
| Settings | Ajustes | Ajustes | Réglages | Einstellungen | Impostazioni |
| Files (app) | Archivos | Arquivos | Fichiers | Dateien | File |
| Store (app) | Tienda | Loja | Boutique | Store | Store |
| Trash | Papelera | Lixeira | Corbeille | Papierkorb | Cestino |
| Start (launcher) | Inicio | Início | Démarrer | Start | Start |
| Control center | Centro de control | Central de controle | Centre de contrôle | Kontrollzentrum | Centro di controllo |
| Bar / dock | barra / dock | barra / dock | barre / dock | Leiste / Dock | barra / dock |
| Theme | tema | tema | thème | Design | tema |
| Wallpaper | fondo | papel de parede | fond d'écran | Hintergrundbild | sfondo |
| Lock screen | pantalla de bloqueo | tela de bloqueio | écran de verrouillage | Sperrbildschirm | schermata di blocco |
| Screensaver | salvapantallas | protetor de tela | économiseur d'écran | Bildschirmschoner | salvaschermo |
| Widget | widget | widget | widget | Widget | widget |
| App | aplicación | app | appli | App | app |
| Folder / file | carpeta / archivo | pasta / arquivo | dossier / fichier | Ordner / Datei | cartella / file |
| Archive (zip) | paquete | arquivo compactado | archive | Archiv | archivio |
| Notifications | notificaciones | notificações | notifications | Mitteilungen | notifiche |
| Do not disturb | No molestar | Não perturbe | Ne pas déranger | Nicht stören | Non disturbare |
| Night light | Luz nocturna | Luz noturna | Éclairage nocturne | Nachtlicht | Luce notturna |
| Screenshot | captura | captura de tela | capture d'écran | Screenshot | screenshot |
| Password | contraseña | senha | mot de passe | Passwort | password |
| Computer | equipo | computador | ordinateur | Computer | computer |
| Desktop (virtual / place) | escritorio | área de trabalho | bureau | Schreibtisch | scrivania |
| Save / Cancel / Delete | Guardar / Cancelar / Eliminar | Salvar / Cancelar / Excluir | Enregistrer / Annuler / Supprimer | Speichern / Abbrechen / Löschen | Salva / Annulla / Elimina |
| Undo / Redo | Deshacer / Rehacer | Desfazer / Refazer | Annuler / Rétablir | Rückgängig / Wiederholen | Annulla / Ripeti |
| Sign in / out | Iniciar sesión / Cerrar sesión | Entrar / Sair | Se connecter / Se déconnecter | Anmelden / Abmelden | Accedi / Esci |
| Restart / Shut down | Reiniciar / Apagar | Reiniciar / Desligar | Redémarrer / Éteindre | Neu starten / Ausschalten | Riavvia / Spegni |
| Friend (Social) | amigos | amigo → pessoa amiga if gender matters | ami | Freunde (plural when possible) | amici (plural when possible) |
| Letter in a bottle | carta en una botella | mensagem na garrafa | bouteille à la mer | Flaschenpost | messaggio in bottiglia |
| Quotes | «…» | "…" | « … » (non-breaking spaces) | „…“ | "…" |

| English | ja | ko | zh-CN |
|---|---|---|---|
| Settings | 設定 | 설정 | 设置 |
| Files (app) / file / folder | ファイル / ファイル / フォルダ | 파일 / 파일 / 폴더 | 文件 / 文件 / 文件夹 |
| Store (app) | ストア | 스토어 | 应用商店 |
| Trash | ゴミ箱 | 휴지통 | 废纸篓 |
| Start (launcher) | スタート | 시작 | 开始 |
| Control center | コントロールセンター | 제어 센터 | 控制中心 |
| Bar / dock | バー / Dock | 바 / Dock | 顶栏 / 程序坞 |
| Theme / wallpaper | テーマ / 壁紙 | 테마 / 배경화면 | 主题 / 壁纸 |
| Lock screen / screensaver | ロック画面 / スクリーンセーバー | 잠금 화면 / 화면 보호기 | 锁屏 / 屏幕保护 |
| Widget / app | ウィジェット / アプリ | 위젯 / 앱 | 小组件 / 应用 |
| Archive (zip) | アーカイブ | 압축 파일 | 压缩包 |
| Notifications / Do not disturb | 通知 / おやすみモード | 알림 / 방해 금지 | 通知 / 勿扰模式 |
| Night light | 夜間モード | 야간 모드 | 夜览 |
| Screenshot | スクリーンショット | 스크린샷 | 截图 |
| Password / user name | パスワード / ユーザー名 | 암호 / 사용자 이름 | 密码 / 用户名 |
| Computer / desktop | パソコン / デスクトップ | 컴퓨터 / 데스크톱 | 电脑 / 桌面 |
| Save / Cancel / Delete | 保存 / キャンセル / 削除 | 저장 / 취소 / 삭제 | 保存 / 取消 / 删除 |
| Undo / Redo | 元に戻す / やり直す | 실행 취소 / 다시 실행 | 撤销 / 重做 |
| Sign in / out | サインイン / サインアウト | 로그인 / 로그아웃 | 登录 / 退出登录 |
| Restart / Shut down / Sleep | 再起動 / シャットダウン / スリープ | 다시 시작 / 시스템 종료 / 절전 | 重启 / 关机 / 睡眠 |
| Update / version | アップデート / バージョン | 업데이트 / 버전 | 更新 / 版本 |
| Friends (Social) | 友だち | 친구 | 好友 |
| Letter in a bottle | ボトルメール | 유리병 편지 | 漂流瓶 |
| Claws | ハサミ | 집게발 | 钳子 |

In Japanese the system speaks in です・ます and Nako casually; in Korean, 해요체; in Chinese, 你.

## Checking

`tests/languages/run.sh` fails if a text doesn't go through the translation, if a language lacks texts or has too many, or if a translation doesn't keep
its data (`%1`, `{n}`). `… loose FOLDER` lists the texts of a folder that don't go through it; `… lacking es`, the ones a language still needs, ready to fill in.
`tests/languages/pending.txt` says what hasn't been converted yet.

The tests of the desktop and the apps run in Spanish, so they also prove that the translation reaches the screen. In another language:
`NAKAR_LANGUAGE=en_US.UTF-8 tests/apps/run.sh …`.

If two branches changed the same file, `scripts/join-languages.py` merges it.

## How it works

Quickshell loads no translations. When `nakar` opens an app or the desktop it also loads a small Qt plug-in (`language/language.cpp`) that
sets them before any QML file is read. It is built with the package (`nix/language.nix`); without it, everything shows in English.
KDE opens the lock screen, which loads the same texts as a QML module (`language/lock.cpp`). The boot menu takes its own when it is built, and the installer changes language on the spot with the `speak` of that same module.
