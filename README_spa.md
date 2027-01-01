<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### El almacén de herramientas de la EH3D Fabrication Suite: herramientas, desgaste, avances y velocidades

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que funciona hoy:** una biblioteca Rust y un programa de línea de comandos (`eh3d-tools`) con 353 pruebas que se ejecutan en un ordenador: guarda las herramientas con su geometría y desgaste, las almacena en JSON o CSV y calcula avances y velocidades de partida por material. Una ventana (`eh3d-tools-gui`, compilada con la característica `gui`) está escrita y su lógica está probada, pero no se ha mirado en una pantalla; nada se ha probado en una máquina y nada se ha comprobado con una colección de archivos reales.

---

> **Estado de seguridad:** este programa no controla ninguna máquina y no es un sistema de seguridad. Lo que produce debe revisarlo una persona antes de ejecutar nada en una máquina; nada de esto se ha ejecutado en hardware real.


## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.2.0` |
| Madurez | Andamiaje |
| Pruebas | 353 |
| Pila tecnológica | Rust |
| En hardware real | No probado: nada de esto se ha ejecutado en una máquina |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura](#-estructura-del-repositorio) · [Relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Núcleo | 🟡 | guarda las herramientas con su geometría y desgaste, las almacena en JSON o CSV y calcula avances y velocidades de partida por material; probado en un ordenador con entradas normales y dañadas, no con una colección de archivos reales. |
| Línea de comandos | 🟡 | `eh3d-tools` ejecuta las mismas funciones que la biblioteca e imprime el resultado; cada error vuelve como mensaje y un código de salida distinto de cero. |
| Pruebas | 🟡 | 353 pruebas pasan (`cargo test` + `cargo test --features common-machining`), con casos normales, casos límite y entradas dañadas, y un turno simulado de trabajos (informes que no son números, herramientas que ya no están, guardados que fallan, un archivo del almacén cortado a medias) con su recuperación. |
| Seguridad | 🟡 | Rust seguro y simple (`forbid(unsafe_code)`): nada entra en pánico con los archivos recibidos y un valor malo es un error con su motivo; sin revisión independiente. |
| Ventana | 🟠 | Escrita (egui, `--features gui`, programa `eh3d-tools-gui`): una tabla de herramientas que se añaden, cambian y quitan con las comprobaciones de la línea de comandos, filtros y búsqueda, importación y exportación de CSV con los errores de la biblioteca y una calculadora de avances y velocidades que muestra sus fórmulas y condiciones; su lógica está probada, pero aún no se ha mirado en una pantalla. |
| Hardware real | 🔴 | No probado: nada de esto se ha ejecutado en una máquina. |
| Documentación | 🟡 | README en ocho idiomas, el registro de cambios y las dos imágenes dibujadas desde `docs/`. |

## 🎯 Resumen

* **El almacén** (`src/model.rs`): brocas, fresas, fresas en V, grabadoras, láseres y boquillas con diámetro, labios, longitud, ángulo de punta y mango; cada valor se comprueba y un nombre repetido se rechaza; cada herramienta recibe su número. Un contador de desgaste o un número de filos que no sea entero se rechaza con el nombre del campo, en los archivos y en la línea de órdenes.
* **El desgaste** (`src/model.rs`): horas, metros y agujeros se suman tras cada trabajo; con un límite de horas o agujeros, una herramienta está bien, para cambiar pronto (desde el 90 %) o para cambiar, y `wear` lista las peores primero.
* **Almacenamiento y avances y velocidades** (`src/store.rs`, `src/csv.rs`, `src/calc.rs`): el almacén como documento JSON o tabla CSV para una hoja de cálculo, leído con cuidado y con la fila indicada en cada error; velocidad de corte y avance por diente para FR4, aluminio, acrílico, madera y latón, limitados por el husillo.
* **La ventana** (`src/window.rs`, `src/gui.rs`; `--features gui`, programa `eh3d-tools-gui`): una tabla de herramientas con un formulario para añadirlas, cambiarlas y quitarlas con las mismas comprobaciones que la línea de comandos (el número de una herramienta quitada no se vuelve a dar), filtros y búsqueda, el uso de una herramienta sumado a sus contadores, importación y exportación de CSV con los errores de la biblioteca y una calculadora que muestra la fórmula y las condiciones de cada número; los números con los que trabaja (velocidades de corte, avances por diente, factores) están en `tools.cfg` y se pueden cambiar en la ventana. El estado, las acciones, los ajustes y las palabras son código simple con pruebas; el dibujo es fino. Escrita, aún no vista en una pantalla.

## 🧩 Papel en EH3D

EH3D-TOOL-MANAGER es un programa de la EH3D Fabrication Suite. Funciona como biblioteca, como línea de comandos y, compilado con la característica `gui`, como ventana (`eh3d-tools-gui`) con el aspecto que comparten los demás programas de la suite. Lee y escribe archivos simples, así que puede usarse solo o entre los demás programas.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-TOOL-MANAGER: quién lo usa, qué contiene y de qué depende" width="100%">
</p>


Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba con el código.

## 🖼️ Capturas de pantalla

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="La pestaña Herramientas con el almacén de ejemplo" width="100%">
</p>

<p align="center"><em>La pestaña Herramientas con el almacén de ejemplo: nueve herramientas con su tipo, medida, horas, taladros y desgaste, y el formulario para añadir una nueva.</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="La pestaña de avances y velocidades con una broca del almacén de ejemplo" width="100%">
</p>

<p align="center"><em>La pestaña de avances y velocidades abierta con `--tab calc`: la velocidad, el avance, la penetración y la profundidad de pasada para una broca de 0,8 mm en FR4, con la fórmula de cada número y la nota de que el husillo limita la velocidad.</em></p>

## ✨ Funciones

* **Biblioteca y línea de comandos:** cada orden de `eh3d-tools` es una función de la biblioteca, así que otro programa de la suite puede llamarla sin lanzar un proceso.
* **Pruebas con entradas dañadas:** las pruebas también dan archivos vacíos, basura, números enormes y archivos cortados, y ninguna puede provocar un pánico.
* **Sin adivinar:** un valor que no tiene sentido es un error que dice cuál y por qué, nunca un resultado que solo lo parece.
* **Límite de tamaño y escritura atómica de los archivos:** el archivo de herramientas y la tabla CSV se leen solo si no pesan más que `max_file_mib` de `tools.cfg` (16 MiB por defecto, de 1 a 1024), en la línea de comandos y en la ventana; un archivo mayor se rechaza con el código `file_too_large` y su nombre, uno que no se puede leer con `file_unreadable` y uno que no es texto con `file_not_text`, y no se carga nada. El archivo de herramientas y la tabla CSV se escriben en un archivo temporal junto al real y se renombran encima, de modo que un corte o un disco lleno dejan entero el archivo anterior (`file_unwritable` y se borra el temporal si falla); la exportación a CSV sigue sin sustituir nunca un archivo salvo que la persona lo diga.
* **Un cambio cada vez:** una orden que cambia un inventario y el guardado de la ventana mantienen un candado desde antes de leer el archivo hasta haberlo escrito, de modo que dos programas sobre el mismo inventario no pierden ningún cambio; otro espera hasta `lock_wait_s` de `tools.cfg` (5 segundos por defecto, de 0 a 60) y entonces se rechaza con el código `file_locked`. El sistema suelta el candado acabe como acabe el programa, así que no queda ninguno huérfano (el archivo vacío `FILE.json.lock` permanece junto al inventario). La ventana se niega, con `file_changed`, a guardar sobre un inventario que otro programa cambió después de leerlo.
* **Sin código unsafe:** `#![forbid(unsafe_code)]` en la biblioteca y el programa.
* **Un almacén que aguanta:** el número de una herramienta retirada no se vuelve a dar (el almacén guarda `next_id`), un id que no es un número entero se dice así, el CSV rechaza texto tras unas comillas de cierre, un texto que empieza como una fórmula (`=`, `+`, `-`, `@`) se escribe como texto para que la hoja de cálculo no lo ejecute, el material tiene un límite, `--holes` es un número entero, una opción desconocida es un error y `calc` dice que el resultado de una fresa en V o de un grabador es solo un punto de partida.
* **El ancho del corte de una fresa en V:** `eh3d-tools vbit --depth MM [--angle GRADOS] [--flat MM]` calcula `2 x profundidad x tan(ángulo / 2) + punta plana` (una fresa de 60 grados a 0,5 mm da 0,5774 mm más la punta plana de 0,1 mm = 0,6774 mm); el ángulo va de 10 a 170 grados, la profundidad de 0 a 100 mm y la punta plana de 0 a 5 mm, y lo que no se da es el valor de `tools.cfg`. `calc --depth MM` usa ese ancho como el diámetro con el que trabaja una fresa en V o un grabador en los avances y velocidades, y la calculadora de la ventana tiene un campo para la profundidad, muestra el ancho del corte y la fórmula con sus números; sin profundidad los números son los de siempre.
* **Volver a poner la ficha anterior:** `eh3d-tools restore ARCHIVO.json` sustituye el archivo por `ARCHIVO.json.bak` (la ficha que guardó el último guardado) tras comprobar que la copia se lee, conserva el archivo sustituido como `ARCHIVO.json.damaged` y avisa de que lo guardado después de esa copia no está en ella; la ventana tiene un botón "Restaurar copia" para lo mismo. Nada se restaura nunca por sí solo. La copia anterior a esa queda como `ARCHIVO.json.bak.1`, y si no se puede escribir la copia no se guarda nada.
* **Listar, una herramienta completa, sustituir, quitar y las sumas:** `eh3d-tools list ARCHIVO.json [--kind TIPO] [--worn] [--sort id|name|wear]` muestra solo un tipo o solo las herramientas gastadas, por número, por nombre o las más gastadas primero (y dice `no tool matches` cuando no hay ninguna); `show ARCHIVO.json ID` imprime todos los valores de una herramienta y lo que queda antes de cada límite; `replace ARCHIVO.json ID` pone una herramienta nueva en el lugar de una gastada (los contadores vuelven a cero, lo demás se queda y la ficha anterior se guarda como `.bak`); `remove ARCHIVO.json ID` saca una herramienta (su número no se vuelve a dar); `stats ARCHIVO.json` suma por tipo las herramientas, horas, metros, agujeros y herramientas por sustituir. Cada una es una función de la biblioteca (`Crib::select`, `Tool::remaining`, `Crib::replace_tool`, `Crib::summary`).
* **Láminas de plantilla, una comprobación del almacén y un perfil de corte:** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` guarda una lámina junto a las herramientas (su material, su espesor, cuánto se reduce cada apertura por cada lado, el kerf del haz y la relación de aspecto y la relación de área mínimas de una apertura, 0 para no limitar); `list-sheets`, `remove-sheet`, `export-sheets-csv` e `import-sheets-csv` las manejan. La tabla de las herramientas conserva sus columnas y no lleva láminas, de modo que un programa que la lee la lee como antes; las láminas tienen una tabla propia cuyo `kind` es siempre `sheet`, y un almacén con láminas se escribe como formato 2, que un programa que solo conoce el formato 1 rechaza en vez de perder las láminas. `check FILE.json [--needs TABLE.csv]` comprueba que cada herramienta (por nombre y diámetro) y cada lámina (por nombre y espesor) que necesita un trabajo, escrito como una tabla con las columnas `name,kind,size_mm`, está en el almacén y que el almacén es coherente consigo mismo, y termina con el código de salida 1 si no se supera o un archivo no se puede leer, y con 2 para un error en lo que se pidió. `max_csv_rows` y `check_tolerance_mm` de `tools.cfg` acotan las tablas y los tamaños, y una fila errónea se nombra por su número. `profile FILE.json ID MATERIAL_ID`, en una compilación con `--features common-machining`, lee el punto de partida de una herramienta en un material de la base de datos de mecanizado de EH3D-COMMON y dice antes que nada que las cifras no se probaron en una máquina. Una tabla de necesidades sin ninguna fila no puede aprobarse: `check` escribe `CHECK=INCONCLUSIVE` y termina con 1; `inconclusive_exit_zero = yes` en `tools.cfg` lo termina con 0, y la salida lo sigue diciendo.
* La ventana tiene una página para el perfil 2D de la herramienta elegida (escrito como puntos de radio y altura, o la forma de su tipo, dibujado según se escribe), otra para las láminas de plantilla y otra para la comprobación del almacén; el comando `outline FILE.json ID` muestra, escribe (`--points`, `--default`) o quita (`--clear`) el mismo perfil. Un perfil es un dibujo que alguien escribió o la forma de un tipo de herramienta, no una medida de la herramienta, y nadie ha mirado estas páginas en una pantalla.
* **Tablas de otros programas y vida de la herramienta:** `export-tools` e `import-tools` escriben y leen la tabla de herramientas de LinuxCNC (`linuxcnc`), la lista de herramientas de un archivo de taladrado Excellon (`excellon`) y `phoenix-cnc-tools.txt` (`phoenix`); importar añade herramientas y nunca sustituye ninguna, lo que el archivo no dice queda anotado como supuesto y nada se marca como verificado. `catalog-export` y `catalog-import` comparten herramientas con el catálogo común de la suite (`eh3d-tools` de EH3D-COMMON), que empieza vacío. Una herramienta puede tener límite de horas, agujeros y metros y su propio aviso (50 a 99 % de un límite, 90 de fábrica), con `add` o `limits`, y `replace --note` guarda lo que decían los contadores. Los motivos de una línea descartada y `help exchange` y `help life` están en los ocho idiomas. Comprobado solo con pruebas: ninguna tabla se ha cargado en LinuxCNC ni en una taladradora.
* **El perfil 2D de una herramienta** (`src/outline.rs`): la media silueta del extremo de corte, de la punta hacia arriba, se guarda en el almacén bajo la clave `profile_2d` de la herramienta (una lista de pares `[radius_mm, z_mm]`) y un programa que no la conoce la conserva tal como estaba. `default_for` da la forma que se dice que tiene un tipo de herramienta (una broca con la punta de 118 grados, una fresa plana, una fresa en V con su ángulo); se rechaza un perfil que no encaja con la herramienta, que baja o que tiene más de 64 puntos. Es la forma del tipo y no una medida de la herramienta.

## 🔒 Seguridad y protección

| Amenaza | Defensa |
|---|---|
| Un archivo dañado, cortado o vacío | sin pánico: las pruebas cortan una entrada válida en cada posición y dan basura |
| Un número sin sentido (negativo, no finito, absurdamente grande) | se rechaza con un error que nombra el valor; nada se redondea hasta parecer plausible |
| Uso inseguro de memoria | Rust seguro y simple con `forbid(unsafe_code)` |

**Lo que no se defiende:** un resultado producido sin errores no es un resultado verificado. Nada de esto conoce los límites de una máquina y el programa no ha tenido revisión independiente. Informe de una vulnerabilidad en privado (véase [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La biblioteca es `eh3d_tool_manager` (`use eh3d_tool_manager::...`); la línea de comandos es `eh3d-tools`. Las órdenes son estas; cada una imprime su resultado por la salida estándar e informa de un error por la salida de errores con un código de salida distinto de cero. Nada sale por la red salvo que se pida el modo servidor (véase Configuración).

```text
eh3d-tools init FILE.json
eh3d-tools add FILE.json NAME KIND DIAMETER_MM [--flutes N] [--angle DEG] [--max-hours H] [--max-holes N] [--max-meters M] [--warn PERCENT]
eh3d-tools list FILE.json [--kind KIND] [--worn] [--sort id|name|wear]
eh3d-tools show FILE.json ID
eh3d-tools use FILE.json ID [--hours H] [--meters M] [--holes N]
eh3d-tools replace FILE.json ID [--note TEXT]
eh3d-tools remove FILE.json ID
eh3d-tools wear FILE.json
eh3d-tools stats FILE.json
eh3d-tools export-csv FILE.json
eh3d-tools import-csv FILE.json TABLE.csv
eh3d-tools limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENT]
eh3d-tools export-tools FILE.json FORMAT [--units mm|in] [--out NEWFILE]
eh3d-tools import-tools FILE.json FORMAT TABLE [--kind KIND] [--angle DEG] [--units mm|in]
eh3d-tools catalog-export FILE.json CATALOG.json
eh3d-tools catalog-import FILE.json CATALOG.json
eh3d-tools help exchange|life
eh3d-tools add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]
eh3d-tools list-sheets FILE.json
eh3d-tools remove-sheet FILE.json ID
eh3d-tools export-sheets-csv FILE.json
eh3d-tools import-sheets-csv FILE.json TABLE.csv
eh3d-tools check FILE.json [--needs TABLE.csv]
eh3d-tools outline FILE.json ID [--points "R Z;R Z;..." | --default | --clear]
eh3d-tools profile FILE.json ID MATERIAL_ID        (a build with --features common-machining; profile --materials lists them)
eh3d-tools restore FILE.json
eh3d-tools calc KIND DIAMETER_MM MATERIAL MAX_RPM [--flutes N] [--angle DEG] [--depth MM]
eh3d-tools vbit --depth MM [--angle DEG] [--flat MM]
eh3d-tools push FILE.json [--name NAME]
eh3d-tools pull FILE.json [--name NAME] [--force]
eh3d-tools history [--name NAME]
eh3d-tools server [status]
KIND: drill, end-mill, v-bit, engraver, laser, nozzle.  MATERIAL: fr4, aluminium, acrylic, wood, brass.
```

## ⚙️ Configuración

El archivo de configuración es `tools.cfg` en la carpeta del programa (la variable `EH3D_TOOLS_DIR`, o `%APPDATA%\eh3d-tools` en Windows, o `~/.config/eh3d-tools` en otros sistemas), leído por la ventana y por la orden `calc`: el idioma y el tamaño de la ventana, el archivo del almacén, la velocidad del husillo con la que arranca la calculadora y cada número con el que se calculan los avances y velocidades (la velocidad de corte y el avance por diente de cada material, los factores de la penetración y de la profundidad de pasada, y `v_bit_angle_deg` y `v_bit_flat_mm`, el ángulo (de 10 a 170 grados, 60 por defecto) y el ancho de la punta plana (de 0 a 5 mm, 0,1 por defecto) con que se calcula una fresa en V) son líneas `clave = valor`, con sus límites comprobados y una línea mala nombrada en el error. `tools.cfg.example` enumera cada clave con su valor por defecto. Aparte de eso, lo que elige la persona se da como argumentos de la línea de comandos (véase Interfaces) y cada valor por defecto está escrito en la ayuda de la orden (`eh3d-tools help`). Los límites de un valor son constantes con nombre del código y las pruebas los cubren.

**Modo servidor.** `push` guarda la tabla de herramientas en el servidor EH3D como una nueva revisión de un proyecto (`tool-crib` por defecto; `--name` elige otro), `pull` lee de vuelta la última revisión en un archivo (un archivo distinto se conserva si no se da `--force`, y su copia anterior queda como `.bak`) e `history` lista las revisiones, de modo que la tabla de herramientas sea la misma en todos los ordenadores del taller. El enlace es el cliente único de la suite (`eh3d-serverclient` de EH3D-COMMON) y sus claves van en el archivo de ajustes: `server_address` (`host:port`; vacío significa apagado), `server_token` (solo escritura, nunca se muestra), `server_machine`, `server_timeout_s` (1 a 120, 15 por defecto), `server_retries` (0 a 5, 2 por defecto), `server_mdns` (`off` por defecto) y `server_max_answer_mib` (1 a 256, 8 por defecto). Las negativas del servidor se explican por su código en el idioma del sistema. `eh3d-tools server status` muestra los ajustes (el token como `***`) y lo que responde el servidor. No se envía nada sin dirección y el trabajo local nunca depende del servidor.

## 🚀 Inicio rápido

Necesita una cadena de herramientas Rust estable (1.95 o más reciente).

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# la ventana (necesita la característica gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

Para sacar una captura de la ventana sin abrirla a mano, ejecútelo con `--shot ARCHIVO.png` (también `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace`): se abre con ese tamaño, guarda el PNG, no guarda ajustes y se cierra solo (código de salida 0 si se escribió el archivo, 1 si no, 2 si los argumentos están mal).

## 🧪 Pruebas

El conjunto tiene 353 pruebas (`cargo test` + `cargo test --features common-machining`, ejecutadas en Windows y Linux en el CI). Comprueban los casos normales, los casos límite y las entradas dañadas: archivos vacíos, basura y archivos cortados nunca provocan un pánico. El CI ejecuta además `cargo fmt --check`, `cargo clippy` (también con `--features gui`) con las advertencias como errores y `python -I tools/ci_validate.py`.

## 🏗️ Compilación y publicación

La versión está en `Cargo.toml` y en `eh3d.project.json`; cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilan el programa, `test.bat` / `test.sh` ejecutan las pruebas y `run.bat` / `run.sh` lo ejecutan con un ejemplo. Las versiones se publican en GitHub.

### Descargas

Cada versión trae el programa de línea de comandos y la ventana para Windows (64 y 32 bits), Linux (64 bits) y macOS (Apple silicon e Intel), como `<nombre>-<versión>-<sistema>.zip` (Windows) o `.tar.gz` con los dos programas, la licencia, el readme, el icono y `tools.cfg.example`. Los archivos los compila GitHub Actions van con su SHA-256 en `eh3d-release.json` y están firmados con la clave de EH3D (el archivo `.sig` junto a cada uno). Para comprobar una descarga, compare su hash con el archivo `.sha256` que la acompaña (`sha256sum -c`). Cada versión tiene además un archivo `SHA256SUMS` con el SHA-256 de todos sus archivos (`sha256sum -c --ignore-missing SHA256SUMS`); las versiones publicadas antes de añadir este archivo no lo tienen.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-TOOL-MANAGER" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                la lista de archivos de la ventana que elige un archivo
│   ├── calc.rs                                  una parte de la lógica
│   ├── check.rs                                 la comprobación: las herramientas y láminas de un trabajo están en el almacén
│   ├── cli_args.rs                              los argumentos de la línea de órdenes, leídos con rigor
│   ├── csv.rs                                   una parte de la lógica
│   ├── exchange.rs                              las tablas de otros programas y el catálogo común de la suite
│   ├── files.rs                                 archivos leídos con límite de tamaño y escritos por un temporal
│   ├── gui.rs                                   la ventana (egui, con la característica gui): dibuja el estado y transmite lo que hace la persona
│   ├── gui_main.rs                              la ventana como programa propio, sin consola en Windows
│   ├── lang.rs                                  las palabras de la ventana en los ocho idiomas
│   ├── lib.rs                                   la biblioteca: lo que usa cada orden
│   ├── main.rs                                  la línea de comandos
│   ├── model.rs                                 una parte de la lógica
│   ├── outline.rs                               el perfil 2D de una herramienta: su media silueta, guardada en el almacén
│   ├── pages.rs                                 las páginas del perfil, las láminas y la comprobación, sin pantalla
│   ├── profile.rs                               el perfil de corte de una herramienta en un material (feature common-machining)
│   ├── server.rs                                el modo servidor: el resultado del programa guardado en el servidor EH3D como artefacto
│   ├── settings.rs                              los ajustes de tools.cfg: idioma, tamaño de la ventana, archivo del almacén y los números del cálculo
│   ├── sheet.rs                                 una lámina de plantilla: espesor, reducción, kerf y relaciones
│   ├── shot.rs                                  el modo de captura de la ventana (--shot): sus argumentos, leídos y comprobados sin pantalla
│   ├── store.rs                                 una parte de la lógica
│   ├── sync.rs                                  el almacén de herramientas en el servidor EH3D: una revisión del proyecto por cada envío
│   └── window.rs                                el estado de la ventana sin pantalla: el almacén, el formulario, los filtros y la calculadora
├── tests/
│   ├── crib.rs                                  pruebas de la biblioteca y la línea de comandos
│   ├── files.rs                                 pruebas del límite de tamaño y de la escritura atómica de los archivos
│   ├── pages.rs                                 pruebas de esas páginas y del comando outline
│   ├── shot_sample.rs                           pruebas del cajón de muestra y de la ventana de una captura
│   ├── vbit.rs                                  pruebas del ancho del corte de una fresa en V: la orden, la profundidad en calc y los ajustes
│   ├── check.rs                                 pruebas de la comprobación, sus códigos de salida y las órdenes de láminas
│   ├── fuzz.rs                                  un fuzz con semilla fija de los lectores de tablas y almacén
│   ├── outline.rs                               pruebas del perfil 2D de una herramienta: guardado, leído, rechazado y hostil
│   ├── profile.rs                               pruebas del perfil de corte (feature common-machining)
│   ├── sheets.rs                                pruebas de las láminas: modelo, JSON, tabla y límites de lectura
│   ├── cam_tables.rs                            pruebas de las columnas que otros programas leen de las dos tablas
│   ├── exchange.rs                              pruebas de las tablas de otros programas y del catálogo común
│   ├── life.rs                                  pruebas de los límites, el aviso y las sustituciones
│   ├── reqs.rs                                  pruebas del registro de requisitos
│   ├── behaviour.rs                             pruebas de la biblioteca en el borde exacto de cada regla: el corte, el desgaste, la comprobación y las láminas
│   ├── more.rs                                  más pruebas: los tipos, los umbrales de desgaste y el uso registrado
│   └── readme.rs                                pruebas que ejecutan lo que prometen el README y los scripts run
├── examples/
│   └── crib.json                                una muestra para probar el programa
├── docs/
│   ├── architecture.json                        datos de la imagen de Arquitectura
│   ├── NOT_YET.md                               buenas ideas fuera de esta versión, con el porqué y el cuándo
│   ├── REQUIREMENTS.md                          el registro de requisitos: estado, evidencia y la prueba de cada uno
│   ├── SCOPE.md                                 para qué sirve, qué no hará y qué no decide nunca
│   ├── STATUS.md                                qué existe, qué falta y qué sigue abierto
│   ├── THREAT_MODEL.md                          el modelo de amenazas: qué se protege y de qué no se fía
│   ├── structure.json                           datos de la imagen de Estructura
│   └── THIRD_PARTY_NOTICES                      los avisos de terceros: las bibliotecas con las que se compila el programa y sus licencias
├── tools/                                       comprobación del CI y del README y herramientas de imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y de publicación, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── Cargo.toml Cargo.lock                        el workspace y sus dependencias fijadas
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── CHANGELOG.md                                 qué cambió en cada versión
├── AGENTS.md                                    las reglas para quien cambie el repositorio
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
└── tools.cfg.example                            todos los ajustes de tools.cfg con su valor por defecto
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* La ventana está escrita y su lógica está probada, pero aún no se ha mirado en una pantalla.
* La ventana tiene un diálogo para elegir el archivo del almacén y la tabla CSV (`src/browse.rs`); su lógica se prueba sin pantalla y nadie lo ha visto en una pantalla.
* No se ha probado en una máquina ni con una colección de archivos reales y no ha tenido revisión independiente.
* El almacén es un archivo JSON, no una base de datos; los avances y velocidades son puntos de partida de valores típicos y no se han comprobado en una máquina; los programas de la suite todavía no leen el almacén.

**Siguiente**

* Que DRILLPRO, ROUTEPRO y los programas CAM lean el almacén en vez de sus tablas propias, y añadir el perfil 2D de cada herramienta.
* Mirar la ventana en una pantalla de cada sistema y ajustar lo que se encuentre.
* Probarlo con archivos reales y con los demás programas de la suite.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): el contenedor de proyecto y los tipos compartidos de la suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): el programa de taladrado
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): el programa de fresado de contorno
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): el fresado de aislamiento del cobre
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): el grabado y corte por láser
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): el montaje pick and place
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): el centro que encuentra y arranca los programas de la suite

## 📚 Documentación

* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Modelo de amenazas](docs/THREAT_MODEL.md): qué protege el programa, de qué no se fía y qué queda abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.
* [Datos de arquitectura y estructura](docs/architecture.json): los datos con los que se dibujan las dos imágenes.
* [Avisos de terceros](docs/THIRD_PARTY_NOTICES): las bibliotecas con las que se compila el programa, sus licencias y sus avisos de derechos de autor.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecute `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `python -I tools/ci_validate.py`: todo debe pasar. Véanse [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio de texto se hace en los ocho archivos, y las dos imágenes se dibujan desde `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informe de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
