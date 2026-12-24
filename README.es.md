<div align="center">

<img src="brand/symbol-nacre.svg" width="96" alt="">

# NakarOS

**Un sistema de escritorio completo sobre NixOS, con apariencia propia, claro y oscuro, y temas que no rompen nada.**

**[Página web y descarga](https://nakaros.vercel.app/es/)**

[English](README.md) · [Arquitectura](docs/architecture.md) · [Crear un tema](docs/create-a-theme.md) · [Crear una aplicación](docs/create-an-app.md)

</div>

![El escritorio de NakarOS en modo claro](docs/img/es/desktop-light.jpg)

NakarOS es más que un tema: trae su menú de arranque, su pantalla de entrada, su escritorio, sus ventanas y sus aplicaciones.
Está pensado para que alguien que viene de Windows lo use sin aprender nada antes, y para que quien quiera cambiarlo entero pueda hacerlo.

> **En desarrollo.** Se prueba en máquinas virtuales y todavía no se ha usado a diario en un equipo de verdad.

## Cómo es

| | |
|---|---|
| ![Modo oscuro](docs/img/es/desktop-dark.jpg) | ![Inicio](docs/img/es/start.jpg) |
| **Claro y oscuro.** El oscuro es negro de verdad. Se cambia a mano o con la hora. | **Inicio.** Busca programas, archivos y ajustes, y hace cuentas. |
| ![Galería](docs/img/es/gallery.jpg) | ![Reproductor](docs/img/es/player.jpg) |
| **Galería.** Fotos por fecha, álbumes, favoritas y un editor. | **Reproductor.** Música y vídeo, con letras y cola. |
| ![Documentos](docs/img/es/documents.jpg) | ![Ajustes](docs/img/es/settings.jpg) |
| **Documentos.** Lee, anota y ordena PDF. | **Ajustes.** Todo el equipo en un sitio y en palabras llanas. |
| ![Centro de control](docs/img/es/control.jpg) | ![Menú de arranque](docs/img/es/boot.jpg) |
| **Centro de control.** Red, sonido, brillo y lo que suena. | **Arranque.** Convive con Windows y lo encuentra solo. |
| ![Nako con paraguas junto al widget del tiempo](docs/img/es/nako.jpg) | ![El creador de temas](docs/img/es/creator.jpg) |
| **Nako.** Avisa, ayuda y se abriga si llueve. | **Creador de temas.** Un color y sale todo lo demás. |

![La pantalla de entrada, oscura y clara](docs/img/es/input.jpg)

## Qué trae

- **Aplicaciones propias**: Colección (archivos), Galería, Reproductor, Música, Documentos, Paquetes (comprimidos), Tienda, Actividad, Reloj, Calculadora, Captura, Ajustes, Temas y Bienvenida.
- **Una sola forma para todas las ventanas**, también las de programas de fuera: la misma curva, la misma barra y los mismos botones.
- **Temas completos**: colores, letra, barra, dock, Inicio, widgets y hasta la cara de cada aplicación. Si un tema falla, el escritorio vuelve a uno neutro y todo sigue abierto.
- **Una galería de temas, fondos y pantallas de bloqueo**: mira cómo queda cada uno de día y de noche, consíguelo con un clic y comparte los tuyos desde la misma aplicación. [Más](docs/gallery.md)
- **Nako, un cangrejito que vive en la barra**: pasea, juega, avisa de alarmas, batería, descargas o lluvia, y hace lo que se le pide, escrito o hablado, sin internet. Se le suelta una foto y la achica, acompaña a estudiar, recuerda dónde está la llave, manda cartas en botella y guarda en su playa lo que encuentra. Con las cuentas de cada uno también pregunta a un agente de IA y avisa de GitHub. [Más](docs/mascot.md)
- **Widgets por tema**: cada tema recuerda los suyos, y uno puede tomar los de otro y darles su estilo.
- **Creador de temas**: de un color o de una foto salen todos los demás, de día y de noche, siempre legibles. Sin escribir código.
- **Actualizaciones que se explican**: Nako avisa cuando hay una versión nueva y cuenta lo que trae; si cambia algo importante, lo dice antes. No se instala nada hasta decir que sí, y siempre se puede volver a la anterior desde Ajustes o desde el menú de arranque. [Más](docs/updates.md)
- **Español e inglés**, con un archivo por idioma para añadir otros.
- **Preparado para agentes de IA**: una guía que Claude Code, Codex y otros leen para crear temas y aplicaciones sin romper el sistema.

## Probarlo

[Se descarga desde la página web](https://nakaros.vercel.app/es/#download), se graba en un USB y se arranca el equipo desde él. La página explica cada paso.

El disco arranca NakarOS sin tocar nada. Su [instalador](docs/installer.md) hace unas pocas preguntas, funciona sin internet y pone el controlador adecuado para tu gráfica.
En un equipo con Windows se elige instalar al lado, reemplazarlo o usar todo el disco, cifrado si se quiere. Conviene tener copia de los archivos antes.

**El arranque seguro (Secure Boot) tiene que estar apagado** por ahora: el disco no está firmado por Microsoft y un equipo con él encendido se niega a arrancarlo. [Cómo apagarlo](docs/installer.md#starting-the-disc).

![El instalador: el equipo con sus gráficas, y el reparto del disco con Windows](docs/img/es/installer.jpg)

Para construir el disco a mano, con [Nix](https://nixos.org/download/) y *flakes*:

```sh
nix build .#iso                                 # el disco de instalación, en result/iso
nix run .#vm -- live CARPETA result/iso/*.iso   # probarlo e instalarlo en una máquina virtual
nix run .#vm -- disk CARPETA                    # arrancar lo que se instaló
```

Quien ya use NixOS puede añadirlo a su sistema:

```nix
{
  inputs.nakaros.url = "github:bgrados31/NakarOS";
  outputs = { nixpkgs, nakaros, ... }: {
    nixosConfigurations.machine = nixpkgs.lib.nixosSystem {
      modules = [ ./configuration.nix nakaros.nixosModules.default ];
    };
  };
}
```

## Crear un tema

```sh
nakar theme new bosque "Bosque"     # crea la carpeta, que ya funciona
nakar theme test bosque             # lo abre en un escritorio aparte y deja fotos
nakar theme use bosque              # lo pone de verdad
```

La guía está en [docs/create-a-theme.md](docs/create-a-theme.md). No hace falta tocar el sistema ni otro tema.

### Con un agente

En **Ajustes › Actualizaciones › Para crear** se ponen de una vez T3 Code, Claude Code, Codex y las herramientas para programar.
Los agentes reciben la guía de NakarOS como una *skill* ([agents/nakaros](agents/nakaros/SKILL.md)), en el formato abierto
[Agent Skills](https://agentskills.io). Para conectarla a otros:

```sh
nakar agents                     # cuáles hay en este equipo y si la tienen
nakar agents connect             # se la da a todos los que encuentre
nakar agents connect other       # para cualquier agente que lea ~/.agents/skills
nakar agents obsidian ~/Notas    # como notas enlazadas en Obsidian
```

Después basta con pedirlo: «crea un tema para NakarOS inspirado en un bosque de noche».

## Cómo está hecho

NixOS pone el sistema, KWin las ventanas y [Quickshell](https://quickshell.org) dibuja. Lo que no es dibujar es un solo programa en Rust, `nakar`.

| Carpeta | Qué hay |
| --- | --- |
| `base/` | El motor del escritorio: carga temas, ofrece los datos del sistema y se recupera de fallos |
| `themes/tide/` | El tema de fábrica |
| `apps/`, `components/` | Las aplicaciones y las piezas que comparten |
| `windows/` | La curva, la sombra, la barra y los botones de cualquier programa |
| `login/`, `lock/` | La pantalla de entrada y la de bloqueo |
| `rust/` | El programa `nakar` |
| `language/`, `languages/` | La traducción y un archivo por idioma. El código está en inglés |
| `brand/` | Símbolo, letra, fondos, iconos y arranque |
| `nix/`, `installer/` | El sistema, sus actualizaciones y el disco de instalación |
| `site/` | La [página web](https://nakaros.vercel.app/es/), que se publica con `scripts/site.sh` |
| `agents/` | La guía para agentes de IA |
| `docs/` | [Arquitectura](docs/architecture.md), [reglas de diseño](docs/design-rules.md), [temas](docs/create-a-theme.md), [aplicaciones](docs/create-an-app.md) e [idiomas](docs/languages.md) |

## Desarrollo

```sh
nix develop                                         # el entorno
tests/base/run.sh                                # el escritorio, en pantallas virtuales
tests/apps/run.sh gallery themes/tide SALIDA
tests/languages/run.sh                             # que no quede ningún texto sin traducir
nix build .#probe-system .#probe-boot        # el sistema entero y el menú de arranque, en máquinas virtuales
scripts/check-iso.sh                                # lo que se instala es lo que lleva el disco, y sin datos personales
```

Ninguna prueba toca la sesión ni los aparatos de quien las lanza. Antes de cambiar algo, lee [AGENTS.md](AGENTS.md): vale para personas y para agentes.

## Licencia

NakarOS es software libre: se puede usar, estudiar, cambiar y compartir con la [GNU GPL, versión 3](LICENSE) o posterior. Quien comparta una versión cambiada tiene que compartir también sus cambios.

La letra Figtree tiene [su propia licencia](brand/type/OFL.txt) (SIL OFL), y los fondos y los dibujos de Nako son [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.es). Windows, NVIDIA y los demás nombres son de sus dueños, y NakarOS no tiene relación con ellos.
