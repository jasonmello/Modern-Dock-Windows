# Modern-Dock-Windows

A macOS-style dock and menu bar that replaces the Windows 10/11 taskbar. Written in Rust on Win32 and Windows.UI.Composition.

[![CI](https://github.com/jasonmello/Modern-Dock-Windows/actions/workflows/ci.yml/badge.svg)](https://github.com/jasonmello/Modern-Dock-Windows/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

**English** · [Português](#português) · [Español](#español)

![Concept: a menu bar at the top and a magnifying dock at the bottom of a Windows desktop](docs/images/concept.svg)

<sub>Concept drawing, not a screenshot. The icon sizes come from the dock's real magnification math; the dock has no window yet.</sub>

## Status

Early work. What exists today is the platform-independent core: the math for magnification, motion, the genie effect, the app list, auto-hide and click-through, with unit tests that run in CI on Windows. **Nothing runs on a Windows desktop yet.** The taskbar takeover is the next milestone (M2).

There is no release to download.

## What it will do

- **Dock**: Apple-style glass with the macOS dock's motion: magnification under the cursor, launch and attention bounces, genie or scale minimize. Pinned and running apps with dots, groups, window previews, drag to reorder or remove, on the left, bottom or right edge.
- **Files**: drop files onto apps, a Downloads stack and the Recycle Bin at the end of the dock, a shortcuts folder menu.
- **Auto-hide**: always visible, hide until the pointer reaches the edge, or hide only when a window reaches under the dock. A fullscreen app always wins.
- **Menu bar**: app in front, clock, network, volume, battery, input language, microphone/camera in use, media, multiple displays.
- **Notch assistant**: hover the top centre of the screen, type a question without leaving the app you are in, and the answer streams right there. Uses your own Groq key or any OpenAI-compatible endpoint, including local ones; no server of ours in between.
- **Extras**: jump lists, unread badges, tray flyout, an AI-usage island, weather, accessory battery, system monitor.
- **Settings app** that applies changes to the running dock, with themes (Light, Dark, Frosted glass, Clear, Aurora), a wallpaper gallery and eight languages.

The full plan, one milestone per pull request, is in [docs/roadmap.md](docs/roadmap.md).

## How it works

### Magnification

![Eight icons at rest, then the same icons magnified around the cursor](docs/images/magnification.svg)

Each icon grows by a smooth bump centred on the cursor (`1 − 3d² + 2d³`, zero beyond three icons). Neighbours move apart by the integral of that bump, so icons never overlap and the dock widens evenly on both sides.

### Motion

![Two spring curves rising from 0 to 1 without overshoot](docs/images/spring.svg)

All motion uses one critically damped spring: it reaches its target as fast as possible and never overshoots. It uses the exact solution, so it looks the same at 60 Hz and 144 Hz. For show and hide, the whole motion is turned into cubic segments once and handed to the compositor, so the UI thread does no work while the dock slides.

### Genie minimize

![Four frames of a window pouring into its dock slot](docs/images/genie.svg)

The window image is cut into horizontal strips. Its sides bend into a funnel toward the dock slot, then the image slides down through it. Restore plays the same frames backwards.

### Click-through

![The dock window with its active area when shown and when hidden](docs/images/click-through.svg)

The dock window is bigger than what it draws, because magnified icons need room. Only the drawn part takes the pointer; clicks anywhere else reach the app behind. When the dock hides, the active area shrinks to a thin strip at the screen edge, but only after the slide finishes, so the motion is never cut off. The dock window never takes focus from the app you are using.

## Design rules

- **The taskbar always comes back**: on normal exit, crash, hang, or with `--restore`. A separate guard process watches the dock.
- **Calm when idle**: no animation and no CPU use when nothing changes.
- **Hardware rendering first**, with a software (WARP) fallback.
- **Undocumented Windows APIs** sit behind a capability that tests itself at startup and turns off on failure, with the reason shown in Settings.
- **Privacy**: no telemetry. Every network call will live in one crate, and [docs/privacy.md](docs/privacy.md) lists every address. Today the code makes no network calls.

## Project layout

![Workspace crates: dock-core is built; shell, config, net, dock and settings are planned](docs/images/architecture.svg)

| Path | What |
|---|---|
| `crates/dock-core` | Pure logic, no Windows calls. Unit-tested on any OS. |
| `docs/` | Architecture, decisions, privacy and roadmap. |
| `AGENTS.md` | Short map for contributors and coding agents. |
| `DESIGN.md` | Motion and interface rules taken from the code. |

## Build

You need the Rust toolchain pinned in `rust-toolchain.toml`.

```bash
cargo test --workspace --locked
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
node scripts/check-docs.mjs
```

CI on `windows-latest` runs formatting, Clippy, tests, the docs reference check and a secret scan on every pull request.

## Credits and license

Inspired by [Muelle](https://github.com/crafter-station/Muelle) (MIT). Window behaviour ideas studied in [notchbud](https://github.com/ankitdey01/notchbud) (Apache-2.0). The code here is our own; details in [NOTICE](NOTICE).

Licensed under the [GNU General Public License v3.0 or later](LICENSE). You may use, study, change and share it; if you distribute a changed version, it must stay under the same license with its source available. Contributions are accepted under the same license.

---

## Português

**Modern-Dock-Windows** é um dock e uma barra de menu no estilo do macOS que substituem a barra de tarefas do Windows 10 e 11. É escrito em Rust, sobre Win32 e Windows.UI.Composition.

**Estado atual:** o projeto está no começo. Hoje existe só o núcleo independente de plataforma: a matemática da ampliação dos ícones, das animações, do efeito genie, da lista de apps, do esconder automático e do clique que atravessa a janela, com testes que rodam no CI em Windows. **Ainda não roda na área de trabalho do Windows** e não há versão para baixar. O próximo marco (M2) é assumir o lugar da barra de tarefas.

**O que ele vai fazer:**
- Dock com vidro no estilo da Apple e as animações do dock do macOS: ampliação sob o cursor, ícone pulando ao abrir e ao pedir atenção, minimizar com genie ou escala. Apps fixados e abertos com pontinhos, grupos, prévias das janelas, arrastar para reordenar ou remover, na borda esquerda, de baixo ou direita.
- Arquivos: soltar arquivos nos apps, pilha de Downloads e Lixeira no fim do dock, pasta de atalhos como menu.
- Esconder automático: sempre visível, escondido até o mouse chegar à borda, ou escondido só quando uma janela encosta no dock. App em tela cheia sempre vence.
- Barra de menu com o app da frente, relógio, rede, volume, bateria, idioma do teclado, microfone e câmera em uso, mídia e vários monitores.
- Notch com assistente: passe o mouse no centro do topo da tela, digite uma pergunta sem sair do app em que está, e a resposta aparece ali mesmo. Usa a sua própria chave da Groq ou qualquer serviço compatível com a API da OpenAI, inclusive local, sem servidor nosso no meio.
- Listas de atalhos, contadores de não lidos, área de notificação, uma ilha com o uso de IA, clima, bateria de acessórios e monitor do sistema.
- App de configurações que aplica as mudanças no dock aberto, com temas (Claro, Escuro, Vidro fosco, Transparente, Aurora), galeria de papéis de parede e oito idiomas.

**Como funciona:** cada ícone cresce numa curva suave em volta do cursor, e os vizinhos se afastam para não se sobrepor (imagens acima). Todo movimento usa uma mola que chega ao destino sem passar dele. Na hora de mostrar e esconder, o movimento inteiro é entregue ao compositor do Windows, e o programa não gasta CPU enquanto o dock desliza. Ao minimizar, a imagem da janela é cortada em faixas que escorrem por um funil até o ícone. A janela do dock é maior do que o que ela desenha, e só a parte desenhada recebe o mouse: o resto deixa o clique passar para o app de trás. O dock nunca rouba o foco do app que você está usando.

**Regras do projeto:** a barra de tarefas sempre volta: ao sair, se o dock travar ou fechar com erro, ou com `--restore`. Sem telemetria: toda chamada de rede ficará num só lugar, listada em [docs/privacy.md](docs/privacy.md), e hoje o código não faz nenhuma. APIs não documentadas do Windows se testam ao iniciar e se desligam sozinhas se falharem, mostrando o motivo nas configurações.

**Para compilar:** instale o Rust na versão de `rust-toolchain.toml` e rode `cargo test --workspace --locked`. O plano completo está em [docs/roadmap.md](docs/roadmap.md).

**Licença:** [GPL-3.0 ou posterior](LICENSE). Você pode usar, estudar, alterar e compartilhar; se distribuir uma versão alterada, ela precisa continuar sob a mesma licença e com o código-fonte disponível. Créditos de terceiros no [NOTICE](NOTICE).

---

## Español

**Modern-Dock-Windows** es un dock y una barra de menú al estilo de macOS que reemplazan la barra de tareas de Windows 10 y 11. Está escrito en Rust, sobre Win32 y Windows.UI.Composition.

**Estado actual:** el proyecto está en sus inicios. Hoy solo existe el núcleo independiente de la plataforma: las matemáticas de la ampliación de los íconos, de las animaciones, del efecto genio, de la lista de apps, del ocultado automático y del clic que atraviesa la ventana, con pruebas que corren en el CI sobre Windows. **Todavía no funciona en el escritorio de Windows** y no hay versión para descargar. El próximo hito (M2) es tomar el lugar de la barra de tareas.

**Qué va a hacer:**
- Dock con vidrio al estilo de Apple y las animaciones del dock de macOS: ampliación bajo el cursor, ícono que salta al abrir y al pedir atención, minimizar con genio o escala. Apps ancladas y abiertas con puntos, grupos, vistas previas, arrastrar para reordenar o quitar, en el borde izquierdo, inferior o derecho.
- Archivos: soltar archivos en las apps, pila de Descargas y Papelera al final del dock, carpeta de accesos directos como menú.
- Ocultado automático: siempre visible, oculto hasta que el puntero llega al borde, u oculto solo cuando una ventana toca el dock. Una app en pantalla completa siempre gana.
- Barra de menú con la app al frente, reloj, red, volumen, batería, idioma del teclado, micrófono y cámara en uso, multimedia y varios monitores.
- Notch con asistente: pasa el puntero por el centro superior de la pantalla, escribe una pregunta sin salir de la app en la que estás y la respuesta aparece ahí mismo. Usa tu propia clave de Groq o cualquier servicio compatible con la API de OpenAI, incluso local, sin un servidor nuestro en el medio.
- Listas de accesos directos, contadores de no leídos, área de notificaciones, una isla con el uso de IA, clima, batería de accesorios y monitor del sistema.
- App de configuración que aplica los cambios al dock abierto, con temas (Claro, Oscuro, Vidrio esmerilado, Transparente, Aurora), galería de fondos de pantalla y ocho idiomas.

**Cómo funciona:** cada ícono crece en una curva suave alrededor del cursor y los vecinos se apartan para no superponerse (imágenes de arriba). Todo movimiento usa un resorte que llega al destino sin pasarse. Al mostrar y ocultar, el movimiento completo se entrega al compositor de Windows y el programa no gasta CPU mientras el dock se desliza. Al minimizar, la imagen de la ventana se corta en franjas que bajan por un embudo hasta el ícono. La ventana del dock es más grande que lo que dibuja, y solo la parte dibujada recibe el puntero: el resto deja pasar el clic a la app de atrás. El dock nunca le quita el foco a la app que estás usando.

**Reglas del proyecto:** la barra de tareas siempre vuelve: al salir, si el dock se cuelga o se cierra con error, o con `--restore`. Sin telemetría: toda llamada de red estará en un solo lugar, listada en [docs/privacy.md](docs/privacy.md), y hoy el código no hace ninguna. Las APIs no documentadas de Windows se prueban al iniciar y se apagan solas si fallan, mostrando el motivo en la configuración.

**Para compilar:** instala Rust en la versión de `rust-toolchain.toml` y ejecuta `cargo test --workspace --locked`. El plan completo está en [docs/roadmap.md](docs/roadmap.md).

**Licencia:** [GPL-3.0 o posterior](LICENSE). Puedes usarlo, estudiarlo, modificarlo y compartirlo; si distribuyes una versión modificada, debe seguir bajo la misma licencia y con el código fuente disponible. Créditos de terceros en el [NOTICE](NOTICE).
