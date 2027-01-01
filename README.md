<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### The tool crib of the EH3D Fabrication Suite: tools, wear, feeds and speeds

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line program (`eh3d-tools`) with 353 tests that run on a computer: keeps the tools with their geometry and wear, stores them as JSON or CSV and works out starting feeds and speeds by material. A window (`eh3d-tools-gui`, built with the `gui` feature) is written and its logic is tested, but it has not been looked at on a screen; nothing has been tried on a machine and nothing has been checked against a collection of real files.

---

> **Safety and security status:** this program does not control any machine and is not a safety system. What it produces must be checked by a person before anything is run on a machine; nothing here has run on real hardware.


## 📋 At a glance

| | |
|---|---|
| Version | `0.2.0` |
| Maturity | Scaffolding |
| Tests | 353 |
| Stack | Rust |
| On real hardware | Not tried: nothing here has run on a machine |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Structure](#-repository-structure) · [Related](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Core | 🟡 | keeps the tools with their geometry and wear, stores them as JSON or CSV and works out starting feeds and speeds by material; tested on a computer with normal and damaged input, not with a collection of real files. |
| Command line | 🟡 | `eh3d-tools` runs the same functions as the library and prints the result; every error comes back as a message and a non-zero exit code. |
| Tests | 🟡 | 353 tests pass (`cargo test` + `cargo test --features common-machining`), with normal cases, edge cases and damaged input, and a simulated shift of jobs (reports that are not numbers, tools that are gone, saves that fail, a crib file cut in the middle) with its recovery. |
| Security | 🟡 | Plain safe Rust (`forbid(unsafe_code)`): nothing panics on the files it is given and a bad value is an error with its reason; no independent review. |
| Window | 🟠 | Written (egui, `--features gui`, program `eh3d-tools-gui`): a table of the tools that are added, changed and removed with the checks of the command line, filters and search, CSV import and export with the errors of the library, and a calculator of feeds and speeds that shows its formulas and conditions; its logic is tested, but it has not been looked at on a screen yet. |
| Real hardware | 🔴 | Not tried: nothing here has been run on a machine. |
| Documentation | 🟡 | README in eight languages, the changelog and the two pictures drawn from `docs/`. |

## 🎯 Overview

* **The crib** (`src/model.rs`): drills, end mills, V-bits, engravers, lasers and nozzles with diameter, flutes, length, tip angle and shank; every value is checked and a repeated name is refused; each tool gets its own number. A wear counter or a number of flutes that is not a whole number is refused with the name of the field, in the files and on the command line.
* **The wear** (`src/model.rs`): hours, metres and holes are added after each job; with a limit of hours or holes set, a tool is good, to replace soon (from 90 %) or to replace, and `wear` lists the worst first.
* **Storage and feeds and speeds** (`src/store.rs`, `src/csv.rs`, `src/calc.rs`): the crib as a JSON document or a CSV table for a spreadsheet, read with care and with the row named in every error; surface speed and chip load for FR4, aluminium, acrylic, wood and brass, limited by the spindle.
* **The window** (`src/window.rs`, `src/gui.rs`; `--features gui`, program `eh3d-tools-gui`): a table of the tools with a form to add, change and remove them with the same checks as the command line (the number of a removed tool is never given again), filters and search, the use of a tool added to its counters, CSV import and export with the errors of the library, and a calculator that shows the formula and the conditions of every number; the numbers it works with (surface speeds, chip loads, factors) are in `tools.cfg` and can be changed in the window. The state, the actions, the settings and the words are plain code with tests; the drawing is thin. Written, not seen on a screen yet.

## 🧩 Role in EH3D

EH3D-TOOL-MANAGER is one program of the EH3D Fabrication Suite. It works as a library, a command line and, built with the `gui` feature, a window (`eh3d-tools-gui`) in the look the other programs of the suite share. It reads and writes plain files, so it can be used on its own or between the other programs.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-TOOL-MANAGER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>


How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="The Tools tab with the example crib" width="100%">
</p>

<p align="center"><em>The Tools tab with the example crib: nine tools with their kind, size, hours, holes and wear, and the form to add a new one.</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="The Feeds and speeds tab with a drill of the example crib" width="100%">
</p>

<p align="center"><em>The Feeds and speeds tab opened with `--tab calc`: the speed, feed, plunge and depth of a pass for a 0.8 mm drill in FR4, with the formula of every number and the note that the spindle limits the speed.</em></p>

## ✨ Features

* **A library and a command line:** every command of `eh3d-tools` is a function of the library, so another program of the suite can call it without starting a process.
* **Tests with damaged input:** the tests also feed empty files, garbage, huge numbers and cut files, and none of them may panic.
* **No guessing:** a value that does not make sense is an error that says which value and why, never a result that only looks right.
* **Size limit and atomic write of the files:** the crib and the CSV table are read only when they are not larger than `max_file_mib` of `tools.cfg` (16 MiB by default, 1 to 1024), in the command line and in the window; a bigger file is refused with the code `file_too_large` and its name, a file that cannot be read with `file_unreadable` and one that is not text with `file_not_text`, and nothing is loaded. The crib and the CSV table are written to a temporary file beside the real one and renamed over it, so that a cut or a full disk leaves the old file whole (`file_unwritable` and the temporary file removed when it fails); the CSV export still never replaces a file unless the person says so.
* **One change at a time:** a command that changes a crib and the save of the window hold a lock from before they read the file until they have written it, so that two programs on one crib lose no change; another one waits up to `lock_wait_s` of `tools.cfg` (5 seconds by default, 0 to 60) and is then refused with the code `file_locked`. The system lets the lock go however the program ends, so none is left behind (the empty file `FILE.json.lock` stays beside the crib). The window refuses, with `file_changed`, to save over a crib that another program changed since it was read.
* **No unsafe code:** `#![forbid(unsafe_code)]` in the library and the program.
* **A crib that holds up:** the number of a removed tool is never given again (the crib keeps `next_id`), an id that is not a whole number is told as such, the CSV refuses text after a closing quote, a text that starts like a formula (`=`, `+`, `-`, `@`) is written as text so a spreadsheet does not run it, the material has a limit, `--holes` is a whole number, an unknown option is an error, and `calc` says that the result for a V-bit or an engraver is only a starting point.
* **The width of the cut of a V-bit:** `eh3d-tools vbit --depth MM [--angle DEG] [--flat MM]` works out `2 x depth x tan(angle / 2) + flat` (a 60 degree bit at 0.5 mm makes 0.5774 mm plus the flat of 0.1 mm = 0.6774 mm); the angle is 10 to 170 degrees, the depth 0 to 100 mm and the flat 0 to 5 mm, and what is not given is the value of `tools.cfg`. `calc --depth MM` uses that width as the diameter a V-bit or an engraver works with in the feeds and speeds, and the calculator of the window has a field for the depth, shows the width of the cut and the formula with its numbers; without a depth the numbers are the ones of always.
* **Putting the previous crib back:** `eh3d-tools restore FILE.json` replaces the file by `FILE.json.bak` (the crib that the last save kept) after checking that the backup reads, keeps the file it replaces as `FILE.json.damaged` and warns that whatever was saved after the backup is not in it; the window has a "Restore backup" button for the same. Nothing is ever restored by itself. The backup before that one stays as `FILE.json.bak.1`, and when a backup cannot be written nothing is saved.
* **Listing, one tool in full, replacing, removing and the sums:** `eh3d-tools list FILE.json [--kind KIND] [--worn] [--sort id|name|wear]` shows only a kind or only the worn tools, by number, by name or the most worn first (and says `no tool matches` when nothing does); `show FILE.json ID` prints every value of a tool and what is left before each limit; `replace FILE.json ID` puts a new tool in the place of a worn one (the counters go back to zero, the rest stays, and the previous crib is kept as `.bak`); `remove FILE.json ID` takes a tool out (its number is not given again); `stats FILE.json` adds up the tools, hours, metres, holes and tools to replace by kind. Each one is a function of the library (`Crib::select`, `Tool::remaining`, `Crib::replace_tool`, `Crib::summary`).
* **Sheets of stencil material, a check of the crib and a cutting profile:** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` keeps a sheet beside the tools (its material, its thickness, how much each aperture is made smaller on each side, the kerf of the beam, and the least aspect ratio and area ratio of an aperture, 0 for no limit); `list-sheets`, `remove-sheet`, `export-sheets-csv` and `import-sheets-csv` handle them. The table of the tools keeps its columns and holds no sheet, so a program that reads it reads it as before; the sheets have a table of their own whose `kind` is always `sheet`, and a crib that has sheets is written as format 2, which a program that only knows format 1 refuses instead of dropping the sheets. `check FILE.json [--needs TABLE.csv]` checks that every tool (by name and diameter) and every sheet (by name and thickness) that a job needs, written as a table with the columns `name,kind,size_mm`, is in the crib and that the crib agrees with itself, and ends with the exit code 1 when it is not passed or a file cannot be read, and with 2 for a mistake in what was asked. `max_csv_rows` and `check_tolerance_mm` of `tools.cfg` bound the tables and the sizes, and a row that is wrong is named by its number. `profile FILE.json ID MATERIAL_ID`, in a build with `--features common-machining`, reads the starting point of a tool in a material from the machining database of EH3D-COMMON and says first that the figures were not tried on a machine. A table of needs with no row cannot pass: `check` prints `CHECK=INCONCLUSIVE` and ends with 1; `inconclusive_exit_zero = yes` in `tools.cfg` ends it with 0, and the output still says it.
* The window has a page for the 2D profile of the selected tool (typed as radius and height points, or the shape of its kind, drawn as it is written), one for the sheets of stencil material and one for the check of the crib; the command `outline FILE.json ID` shows, writes (`--points`, `--default`) or takes out (`--clear`) the same profile. A profile is a drawing that somebody wrote or the shape of a kind of tool, not a measure of the tool, and nobody has looked at these pages on a screen.
* **Tables of other programs and the life of a tool:** `export-tools` and `import-tools` write and read the tool table of LinuxCNC (`linuxcnc`), the tool list of an Excellon drill file (`excellon`) and `phoenix-cnc-tools.txt` (`phoenix`); an import adds tools and never replaces one, what the file does not say is listed as assumed and nothing is marked verified. `catalog-export` and `catalog-import` share tools with the common catalog of the suite (`eh3d-tools` of EH3D-COMMON), which starts empty. A tool can have a limit of hours, holes and metres and its own warning (50 to 99 % of a limit, 90 by default), set with `add` or `limits`, and `replace --note` keeps what the counters said. The reasons for a line that is left out and `help exchange` and `help life` are in the eight languages. Checked with tests only: no table was loaded in LinuxCNC or in a drill machine.
* **The 2D profile of a tool** (`src/outline.rs`): the half outline of the cutting end, from the tip upward, is kept in the crib under the key `profile_2d` of the tool (a list of `[radius_mm, z_mm]` pairs) and a program that does not know it keeps it as it was. `default_for` gives the shape that a kind of tool is said to have (a drill with the point of 118 degrees, a flat end mill, a V-bit with its angle); a profile that does not fit the tool, that goes down or that has more than 64 points is refused. It is the shape of the kind and not a measure of the tool.

## 🔒 Security & Safety

| Threat | Defense |
|---|---|
| A damaged, truncated or empty file | no panic: the tests cut valid input at every position and feed garbage |
| A number that makes no sense (negative, not finite, absurdly large) | refused with an error that names the value; nothing is rounded into something plausible |
| Unsafe memory use | plain safe Rust with `forbid(unsafe_code)` |

**What is not defended:** a result that was produced cleanly is not a verified result. Nothing here knows the limits of a machine, and the program has had no independent review. Report a vulnerability privately (see [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

The library is `eh3d_tool_manager` (`use eh3d_tool_manager::...`); the command line is `eh3d-tools`. The commands are these; each prints its result on the standard output and reports an error on the standard error with a non-zero exit code. Nothing goes over the network unless the server mode is asked for (see Configuration).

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
eh3d-tools import-csv FILE.json TABLE.csv [--lose-kept]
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

## ⚙️ Configuration

The configuration file is `tools.cfg` in the folder of the program (the variable `EH3D_TOOLS_DIR`, or `%APPDATA%\eh3d-tools` on Windows, or `~/.config/eh3d-tools` elsewhere), read by the window and by the `calc` command: the language and the size of the window, the file of the crib, the spindle speed the calculator starts with and every number the feeds and speeds are worked out with (the surface speed and the chip load of each material, the factors of the plunge and of the depth of a pass, and `v_bit_angle_deg` and `v_bit_flat_mm`, the angle (10 to 170 degrees, 60 by default) and the width of the flat tip (0 to 5 mm, 0.1 by default) a V-bit is worked out with) are lines `key = value`, with their limits checked and a bad line named in the error. `tools.cfg.example` lists every key with its default. Apart from it, what a person chooses is given as arguments of the command line (see Interfaces) and every default is written in the help of the command (`eh3d-tools help`). The limits of a value are named constants of the code and are covered by tests.

**Server mode.** `push` keeps the crib on the EH3D server as a new revision of a project (`tool-crib` by default, `--name` chooses another), `pull` reads the last revision back into a file (a file that differs is kept unless `--force` is given, and its old copy stays as `.bak`) and `history` lists the revisions, so the tool table is the same on every computer of the workshop. The link is the one client of the suite (`eh3d-serverclient` of EH3D-COMMON) and its keys go in the settings file: `server_address` (`host:port`; empty means off), `server_token` (write-only, never shown), `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default). The refusals of the server are told by their code in the language of the system. `eh3d-tools server status` shows the settings (the token as `***`) and what the server answers. Nothing is sent without an address and the local work never depends on the server.

## 🚀 Quick start

You need a stable Rust toolchain (1.95 or newer).

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# the window (needs the gui feature)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

To take a picture of the window without opening it by hand, run it with `--shot FILE.png` (also `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace`): it opens at that size, saves the PNG, keeps no settings and closes by itself (exit code 0 when the file was written, 1 when it was not, 2 for wrong arguments).

## 🧪 Testing

The suite has 353 tests (`cargo test` + `cargo test --features common-machining`, run on Windows and Linux in the CI). They check the normal cases, the edge cases and damaged input: empty files, garbage and cut files never panic. The CI also runs `cargo fmt --check`, `cargo clippy` (also with `--features gui`) with warnings as errors and `python -I tools/ci_validate.py`.

## 🏗️ Build & Release

The version lives in `Cargo.toml` and in `eh3d.project.json`; each version has its entry in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` build the program, `test.bat` / `test.sh` run the tests and `run.bat` / `run.sh` run it with a sample. Releases are published on GitHub.

### Downloads

Each release has the command line program and the window for Windows (64 and 32 bits), Linux (64 bits) and macOS (Apple silicon and Intel), as `<name>-<version>-<system>.zip` (Windows) or `.tar.gz` with the two programs, the licence, the readme, the icon and `tools.cfg.example`. The files are built by GitHub Actions listed with their SHA-256 in `eh3d-release.json` and signed with the EH3D key (the `.sig` file next to each one). To check a download, compare its hash with the `.sha256` file next to it (`sha256sum -c`). Each release also has a `SHA256SUMS` file with the SHA-256 of all its files (`sha256sum -c --ignore-missing SHA256SUMS`); releases published before this file was added do not have it.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-TOOL-MANAGER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                the list of files of the window that chooses a file
│   ├── calc.rs                                  a part of the logic
│   ├── check.rs                                 the check: the tools and sheets a job needs are in the crib
│   ├── cli_args.rs                              the arguments of the command line, read strictly
│   ├── csv.rs                                   a part of the logic
│   ├── exchange.rs                              the tables of other programs and the common catalog of the suite
│   ├── files.rs                                 files read with a size limit, written through a temporary file
│   ├── gui.rs                                   the window (egui, with the gui feature): draws the state and passes on what the person does
│   ├── gui_main.rs                              the window as a program of its own, without a console on Windows
│   ├── lang.rs                                  the words of the window in the eight languages
│   ├── lib.rs                                   the library: what every command uses
│   ├── main.rs                                  the command line
│   ├── model.rs                                 a part of the logic
│   ├── outline.rs                               the 2D profile of a tool: its half outline, kept in the crib
│   ├── pages.rs                                 the pages of the profile, the sheets and the check, without a screen
│   ├── profile.rs                               the cutting profile of a tool in a material (feature common-machining)
│   ├── server.rs                                the server mode: the result of the program kept on the EH3D server as an artifact
│   ├── settings.rs                              the settings of tools.cfg: language, window size, crib file and the numbers of the calculation
│   ├── sheet.rs                                 a sheet of stencil material: thickness, reduction, kerf and ratios
│   ├── shot.rs                                  the picture mode of the window (--shot): its arguments, read and checked without a screen
│   ├── store.rs                                 a part of the logic
│   ├── sync.rs                                  the tool crib on the EH3D server: one revision of the project for each push
│   └── window.rs                                the state of the window, no screen needed: the crib, the form, the filters and the calculator
├── tests/
│   ├── crib.rs                                  tests of the library and the command line
│   ├── files.rs                                 tests of the size limit and of the atomic write of the files
│   ├── pages.rs                                 tests of those pages and of the command outline
│   ├── shot_sample.rs                           tests of the sample crib and of the window of a picture
│   ├── vbit.rs                                  tests of the width of the cut of a V-bit: the command, the depth in calc and the settings
│   ├── check.rs                                 tests of the check, its exit codes and the sheet commands
│   ├── fuzz.rs                                  a fuzz with a fixed seed of the table and crib readers
│   ├── outline.rs                               tests of the 2D profile of a tool: kept, read back, refused and hostile
│   ├── profile.rs                               tests of the cutting profile (feature common-machining)
│   ├── sheets.rs                                tests of the sheets: model, JSON, table and read limits
│   ├── cam_tables.rs                            tests of the columns that other programs read from the two tables
│   ├── exchange.rs                              tests of the tables of other programs and of the common catalog
│   ├── life.rs                                  tests of the limits, the warning and the replacements
│   ├── reqs.rs                                  tests of the register of requirements
│   ├── behaviour.rs                             tests of the library at the exact edge of each rule: the cut, the wear, the check and the sheets
│   ├── more.rs                                  more tests: the kinds, the wear thresholds and the use that is recorded
│   └── readme.rs                                tests that run what the README and the run scripts promise
├── examples/
│   └── crib.json                                a sample to try the program with
├── docs/
│   ├── architecture.json                        data of the Architecture picture
│   ├── NOT_YET.md                               good ideas that are left out of this version, with why and when
│   ├── REQUIREMENTS.md                          the register of requirements: state, evidence and the test of each
│   ├── SCOPE.md                                 what the program is for, what it will not do and what it never decides
│   ├── STATUS.md                                what exists, what is missing and what is still open
│   ├── THREAT_MODEL.md                          the threat model: what is protected, what is not trusted
│   ├── structure.json                           data of the Repository Structure picture
│   └── THIRD_PARTY_NOTICES                      the third-party notices: the crates the program is built with and their licences
├── tools/                                       CI check, README check and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and release workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── Cargo.toml Cargo.lock                        the workspace and its locked dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── CHANGELOG.md                                 what changed in each version
├── AGENTS.md                                    the rules for anyone who changes the repository
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
└── tools.cfg.example                            every setting of tools.cfg with its default
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* The window is written and its logic is tested, but it has not been looked at on a screen yet.
* The window has a dialog to choose the crib file and the CSV table (`src/browse.rs`); its logic is tested without a screen and no person has looked at it on a screen.
* It has not been tried on a machine nor with a collection of real files, and it has had no independent review.
* The crib is a JSON file, not a database; the feeds and speeds are starting points taken from typical values and have not been checked on a machine; the programs of the suite do not read the crib yet.

**Next**

* Let DRILLPRO, ROUTEPRO and the CAM programs read the crib instead of their own tool tables, and add the 2D profile of each tool.
* Look at the window on a screen of each system and adjust what is found.
* Try it with real files and with the other programs of the suite.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): the project container and the shared types of the suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): the drilling program
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): the contour milling program
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): isolation milling of copper
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): laser engraving and cutting
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): pick and place assembly
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): the hub that finds and starts the programs of the suite

## 📚 Documentation

* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Threat model](docs/THREAT_MODEL.md): what the program protects, what it does not trust and what stays open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.
* [Architecture and structure data](docs/architecture.json): the data the two pictures are drawn from.
* [Third-party notices](docs/THIRD_PARTY_NOTICES): the crates the program is built with, their licences and their copyright notices.

## 🤝 Contributing & Community

* Before a pull request run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `python -I tools/ci_validate.py`: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
