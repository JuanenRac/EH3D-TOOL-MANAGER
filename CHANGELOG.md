# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.2.1] - Nothing lost without asking, and no guessed units or figures

**Safety:** the window asks before it loses changes, a unit is never guessed, imports do not drop limits without saying so, and older backups are kept.

**New:** pages for the 2D profile, the sheets and the check, and the `outline` command.

### Fixed

- **The window asks before it loses something (fix):** closing it, opening another crib, starting a new one, restoring the backup or importing a table with changes that are not saved asks first, and offers to save where that makes sense; removing a tool, saving over another file that exists and an import that would lose limits, history or a profile ask too.
- **Figures that nobody typed can be told apart (fix):** the table, the form and the calculator of the window and `list` name them, and a value typed in the form is no longer marked as assumed.
- **A change of diameter or length does not leave a 2D profile that no longer fits the tool (fix):** it is refused until the profile is cleared.
- **A damaged crib ends with 1 and not with 2 (fix):** it is a failure of the work and not a wrong use of the command line; its message starts with `crib_invalid:`.
- **An older backup is kept (fix):** the backup before the last one stays as `FILE.json.bak.1`, the backups are written whole and nothing is saved when one cannot be written.
- **`export-tools` says what the format does not carry (fix).**
- **Two projects of the server with the same name are not chosen between (fix):** `push`, `pull` and `history` refuse and say so.
- **The messages of the server follow the language of `tools.cfg` (fix),** as the rest of the command line does.
- **The workflows build with `--locked` (fix):** a lock file that is behind fails the run instead of being completed on its own.
- Documents that contradicted the program are corrected (pages of the window, who reads the tables, maturity, exit code of a check that is not passed).
- The test of the explanation of the calculator expects no feed for a drill.
- **An import does not lose limits without saying so (fix):** `import-csv` of the console writes nothing when the limit of metres, the warning, the history or the profile of a tool would be lost because no row has its number and name; `--lose-kept` says that it is wanted.
- `show` names the values of a tool that are defaults nobody typed, and `check` without a list of needs warns of worn tools.
- Keys of the crib document this program does not know are kept when it is saved (fix).
- The window shows three decimals below 1000, so that a shank of 3.175 mm is read whole, and `calc` gives a drill a plunge and no feed (fix).
- **A unit is never guessed (fix):** a LinuxCNC table without `--units` is refused, and so is `--units` that contradicts the header of an Excellon file.
- **Defaults are not given to the catalog (fix):** the shank, the material and the flutes that nobody typed in `add` are marked as assumed and left out.
- **High speed steel gets no feeds and speeds (fix):** the cutting speeds are for carbide.
- **`import-csv` of the console does not give a removed number again (fix).**
- **A crib that fails to open leaves the box on the crib that is shown (fix),** so Save does not write it over the other file.
- **Saving through a symbolic link keeps the link (fix).**
- **A change of documents only runs the tests (fix),** because they read those documents.

### Changed

- **Pictures of the README:** taken again with the current window of the program.
- **The shared library is pinned again:** the workflows build against EH3D-COMMON v0.5.6, and the check of the third-party notices uses the tool of the same version.

### Added

- **Pages of the window for the 2D profile, the sheets and the check:** the profile of the selected tool is typed or taken from its kind and drawn; sheets are added and removed; the crib is checked with or without a table of needs. In the eight languages; nobody has looked at them on a screen.
- **The command `outline FILE.json ID`** shows, writes (`--points`, `--default`) and takes out (`--clear`) the 2D profile of a tool.

## [0.2.0] - Fixes and improvements

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Fixed

- **A wrong value of `--sort` ends with 2 (fix),** as a wrong `--kind` does; it ended with 1.
- **`--help` and `-h` after a command show the help and end with 0 (fix).** They were refused as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle. The term the suite already used most was taken; no native speaker reviewed it.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.1.9] - Exchange of tool tables and tool life

### Added

- **Tool tables of other programs:** `export-tools` and `import-tools` write and read the tool table of LinuxCNC (from its public documentation, in mm or inches), the tool list in the header of an Excellon drill file and `phoenix-cnc-tools.txt` of the milling program. An import adds tools and never replaces one; a tool keeps the number of the file when this crib never gave it; a line that cannot be used is named with its reason in the eight languages; what the file does not give is listed in the key `assumed` of the tool and `verified` is false. `help exchange` explains the commands in the eight languages. Checked with tests only: no table was loaded in LinuxCNC or in a machine.
- **The common catalog of tools:** `catalog-export` and `catalog-import` put the tools of the crib in a catalog of `eh3d-tools` of EH3D-COMMON and take them from one. The catalog starts empty, a figure that was only a default of this program is not given and nothing is marked verified. The workflows take EH3D-COMMON at the commit of its version 0.5.0.
- **Life of a tool:** a limit of metres beside the hours and holes; a warning of its own for each tool (50 to 99 % of a limit, 90 when none is set); the command `limits` changes the limits of a tool; `replace --note` and every replacement of a used tool keep what the counters said (the last 50, and the count of all), which `show` lists; `help life` explains it in the eight languages. The window has the two new boxes, which nobody has looked at on a screen. A crib that uses none of this is written as before.

### Fixed

- Editing a tool in the window no longer drops its 2D profile and the other keys the form does not show.
- Importing a CSV table keeps, for a tool with the same number and name, what the table has no column for.

### Other

- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.
- CI also runs the tests of `--features common-machining`.

### Fixed

- The documentation matches the code and the releases: there are 316 tests (four of them only with `--features common-machining`), the window is built by the release workflow and has not been looked at on a screen, and a download is listed in `eh3d-release.json` and signed.

## [0.1.8] - Threat model and architecture picture

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects (the integrity of the crib that the CAM programs and spreadsheets read), what it does not trust, the entry points (the crib and the tables with their limits, the values of a tool and a sheet, the calculator, the CSV and spreadsheets, writing and the previous copy, two writers, the window, the crib on the server and the check of a job), the controls that stand and what stays open, among it that the numbers are starting points that were not checked on a machine.

### Changed

- **The architecture picture names the language type where it comes from now:** the node of the window points at the re-export of the shared language kit in `src/lang.rs`, so that the check of the picture passes again.

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The builds of the checks and of the release binaries take the sibling EH3D-COMMON at the commit of its version 0.4.9 (the commit is fixed, as before), the first one that has the shared `eh3d-i18n` kit that the window now uses.

- The eight languages of the window (the list, the codes, the names, the reading of the language of the system and the filling of the places of a sentence) come from the shared `eh3d-i18n` kit of EH3D-COMMON instead of a copy of them in `src/lang.rs`; the sentences and their eight texts stay in this repository, and the tests of the order of the languages and of the places still run over them.

- The README now starts with the name and e-mail of the author.

- The count of tests in the README files (all eight languages) is the one of the code, 316.

- The Interfaces section of the README files lists the commands of the command line, as the help prints them; it held a second copy of the file tree.

- The README files say that a table of needs with no row ends `check` with 1, not 2, and that nothing goes over the network unless the server mode is asked for.

- The Repository Structure (text tree and picture) lists the server and sync modules, the third-party notices and every test file, and the README files link the third-party notices.

## [0.1.7] - The exit codes of the suite, and a dialog chooses the crib file and the CSV table

- The third-party notices list every dependency of this version again.

- **The exit codes follow the one convention of the suite (changes exit codes):** a `check` that was not passed (and a table of needs with no row) now ends with 1, it was 2; a mistake in what was asked (an unknown command or option, a value that does not make sense or something a command needs that is missing) now ends with 2, it was 1; a file that cannot be read or written stays 1. A script that tests for 1 or 2 must be changed. The help, the README files in the eight languages, the requirements and the tests say and check the new codes. Checked with the tests of the command line only.

- **A dialog to choose the crib file and the CSV table in the window:** a button Browse next to each box opens the list of files (the same one the other programs of the suite use, `src/browse.rs`): the folder of what is written in the box, its sub-folders first, the files of the kind (`.json` for the crib, `.csv` for the table) or every file, a field to type a path, and Up and Cancel. Choosing a crib puts its name in the box and reads it as the button Open does; choosing a table only puts its name in the box, nothing is imported until the person asks. The written path still works (requirement `TMGR-029`). The words are in the eight languages; the list and the choice are tested without a screen (`Window::choose_crib`, `Window::choose_csv`, `Window::folder_of`), and the drawing of the dialog has not been looked at on a screen.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.
- **The shared repository of the workflow is taken at a full commit id:** `rust.yml` and `release-binaries.yml` fetch `EH3D-COMMON` at the commit of its tag `v0.2.5` instead of cloning the tag, which can be moved.

## [0.1.6] - The 2D profile of a tool is kept in the crib

- **The 2D profile of a tool is kept in the crib:** `src/outline.rs` holds the half outline of the cutting end of a tool, from the tip upward, as a list of `[radius_mm, z_mm]` pairs under the key `profile_2d` of the tool. It is kept in the part of the tool that the program writes back without reading, so a version that does not know it still opens the crib and keeps it. `default_for` gives the shape a kind of tool is said to have (a drill with the point of 118 degrees, a flat end mill, a V-bit or an engraver with the angle of its tip; a laser and a nozzle have none), `set` refuses a profile whose widest radius is not the radius of the tool or that rises above its length, `get` tells a damaged profile instead of dropping it, and `radius_at`, `cut_width_at_depth_mm` and `volume_mm3` read it (the cut width of a V-bit agrees with the `vbit` command). A file with more than 64 points, a negative or not finite number or a profile that goes down is refused. Requirement `TMGR-028` is now implemented (the register and the status page count it). The profile is not a measure of any real tool and no window or command edits it yet. With 11 tests in the module and 5 in `tests/outline.rs` (seeded random profiles, hostile values, a crib saved and read back and cut at many places). Checked with `cargo clippy --all-targets -D warnings`, these tests and the tests of the register and of the README; the whole suite was not run, so the count of the README (16 more tests than before) is the sum of the new ones and not a recount.

- **The validation of the repository runs the check of the header of authorship:** when the repository has `tools/headers.py`, `tools/ci_validate.py` runs it with the other checks.
- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The example settings use an address of the documentation range:** the commented `server_address` of `tools.cfg.example` now reads `192.0.2.10:18200` instead of the address of a real machine.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` fails when a tracked file holds it, and asks for an address of the documentation range `192.0.2.0/24`.

## [0.1.5] - Two programs changing one crib no longer hold two locks, and an empty table of needs is not a pass

- **Two programs that change one crib at the same moment no longer fail or hold two different locks (fix):** the name of the lock file was asked to the system through the crib itself, which can answer with the name of the copy being replaced (`file_unwritable: ... Access is denied` on Windows). It is now made from the directory of the crib and its name.

- **A table of needs with no row is not a pass (fix, changes the exit code):** `check --needs` with a table that held only its header said `CHECK=PASS` and ended with 0 although nothing the job needs had been looked for. It now ends with 2 and says `CHECK=INCONCLUSIVE`. New setting `inconclusive_exit_zero` (no) of `tools.cfg` gives the exit code 0 back.
- **1 more test** of the Rust code, for the above.

- The columns of the two tables that the milling and stencil programs of the suite read (`export-csv` and `export-sheets-csv`) and the words of the kinds of tool are held by tests, and the register of requirements now says that those programs read them.
- **2 more tests** of the Rust code, for the above.

## [0.1.4] - Third-party notices in every package

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

## [0.1.3] - Two programs on the same crib no longer lose a change

- **Two programs on the same crib no longer lose a change (fix):** a command that changes a crib (`add`, `use`, `replace`, `remove`, the sheets, the imports, `restore`, `init`, `pull` and `push`) and the save of the window hold a lock from before they read the file until they have written it. Another one waits up to `lock_wait_s` of `tools.cfg` (5 seconds by default, 0 to 60) and is then refused with the code `file_locked`. The lock is held by the system, which lets it go however the program ends, so none is left behind; the empty file `FILE.json.lock` stays beside the crib. A window also refuses, with `file_changed`, to save over a crib that another program changed since it was read. Five new tests.
- **A damaged crib no longer takes the place of the good backup (fix):** an import, a `pull --force` or a save of the window over a file that did not read copied it to `FILE.json.bak`, losing the backup that `restore` needs. A file that does not read is kept as `FILE.json.damaged` instead and `.bak` stays as it was.
- **A push of an old copy no longer takes the place of what somebody else pushed (fix):** `push` followed whatever revision the server was at, so a copy that had not seen the last changes became the newest crib. The file `FILE.json.sync` now notes the revision a copy starts from (written by `pull` and `push`), and a push to a project with revisions is refused, before anything is sent, unless that is its last one. A copy made before this change has no such note: `pull` it again first. Two new tests.
- **Behaviour tests at the exact edge:** `tests/behaviour.rs` adds 51 deterministic tests without changing the behaviour: the cut and its limits (the spindle, the depth of a V-bit, the working diameter, the materials), the wear at 90 and 100 percent, the numbers of the crib up to the last one that fits, the order of the lists, the check and its report (tolerance, sheets, kerf, warnings before problems), the limits of the sheets, seeded random cribs that read back from the tables and the JSON document, documents cut at every position, the size limit and the atomic write of the files, the limits of the settings and the words of the eight languages.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.1.2] - Sheets of stencil material in the crib, a check of the crib that ends with the code 2, bounded reads of the tables and a cutting profile behind a feature

- **The pictures of the README are new:** they were written again by the picture mode (`--shot`) of the published program.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`TMGR-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.
- **Sheets of stencil material in the crib:** `eh3d-tools add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` keeps a sheet beside the tools with its material, its thickness (up to 50 mm), how much each aperture is made smaller on each side (up to 0.5 mm), the kerf of the beam (up to 1 mm, or 0 to take it from a laser tool of the crib) and the least aspect ratio and area ratio of an aperture (0 for no limit; no figure is a default). `list-sheets` and `remove-sheet FILE.json ID` complete it; a sheet has a number of its own that is never given again and a repeated name is refused. The library has `Sheet`, `Crib::add_sheet`, `Crib::remove_sheet`, `Sheet::ratios`, `Sheet::reduced` and `Sheet::check_aperture`, which says which limit an aperture does not meet.
- **The sheets have a table of their own and the table of the tools does not change:** `export-sheets-csv FILE.json` writes the header `id,name,kind,material,thickness_mm,reduction_mm,kerf_mm,min_aspect_ratio,min_area_ratio` with `kind` always `sheet`, and `import-sheets-csv FILE.json TABLE.csv` replaces the sheets and keeps the tools. `export-csv` keeps its 14 columns and holds no sheet, so ISOCAM and every other reader of the table of the tools read it exactly as before; `import-csv`, in the command line and in the window, keeps the sheets of the crib. A table of one kind given to the reader of the other is told as such.
- **A crib with sheets is format 2 and a crib with none is written as before:** the JSON document gets `sheets` and `next_sheet_id` and the format 2 only when the crib has had a sheet, so a program that only knows format 1 refuses the file instead of dropping the sheets when it saves; a crib with tools only is written byte for byte as it was. The keys of a sheet that the program does not know are kept.
- **`eh3d-tools check FILE.json [--needs TABLE.csv]`:** checks that every tool (by name and diameter) and every sheet (by name and thickness) that a job needs, written as a table with the columns `name,kind,size_mm`, is in the crib, that a kind that is asked is the kind of the tool, that every value of the crib makes sense and is not repeated, and that a sheet without a kerf of its own has a laser tool to take it from; a tool that reached a wear limit is a warning. The last line says `CHECK=PASS` or `CHECK=FAIL`, and a check that is not passed ends with the exit code 2 (1 stays for an error such as a file that cannot be read). `check_tolerance_mm` of `tools.cfg` (0.01 mm by default, 0.0001 to 1) is how far a size may be from the one asked.
- **Reads bounded by rows, with the row in every error:** `max_csv_rows` of `tools.cfg` (10000 by default, 1 to 100000) is the most rows read from a table of tools, sheets or needs, and a table with more is refused saying how many it has; an unclosed quote or text after a closing quote now names the row it is in. A crib file has at most 10000 sheets.
- **A fuzz with a fixed seed of the readers:** the tables of tools, sheets and needs and the JSON crib are fed thousands of copies of valid ones with a few edits (characters taken out, pieces put in, the end cut off, a line repeated) and 500 texts made of nothing but pieces; none may panic and whatever is read writes back to the same value. The generator reads no clock.
- **The cutting profile of a tool in a material, behind a feature:** `eh3d-tools profile FILE.json ID MATERIAL_ID` (and `profile --materials`), in a build with `--features common-machining`, reads the spindle speed, the feed, the plunge and the depth of a pass for a drill, an end mill, a V-bit or an engraver from the machining database of `EH3D-COMMON`, only at a diameter the table has or between two it has, and says in its first line that the figures were not tried on a machine unless every point they come from was. Nothing is copied into the crib and the feature is off by default; without it the command says so.

## [0.1.1] - Push, pull and history of the tool table on the EH3D server

- **A server mode over the client of the suite:** `tools.cfg` takes the keys `server_address`, `server_token`, `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default), read with their ranges by `eh3d-serverclient` of EH3D-COMMON; a value out of its range or a space in the address is an error that says its line; the mode is off until `server_address` is set and the local work never depends on it. `tools.cfg.example` carries them as comments.
- **`eh3d-tools server status`:** shows the link (the token as `***`) and what the server answers at `/health`, with the refusals and the failures of the network told by their code in the language of the system (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`).
- **`eh3d-tools push` keeps the crib on the server:** the crib is kept as an artifact and as a new revision of a project of the server (`tool-crib` by default, `--name` chooses another; the project is made the first time), so the tool table can be read from another computer; the revision says which revision it follows, so a project that moved on since the last pull refuses the push instead of being overwritten.
- **`eh3d-tools pull` reads the last revision back:** the crib of the last revision is checked as a crib and written to the file; a file that differs is kept unless `--force` is given, the old copy of a replaced file stays as `.bak`, and a file that already is that revision is left alone and said so.
- **`eh3d-tools history` lists the revisions of the project:** the number, the artifact and who pushed it, the oldest first; a project that is not on the server, or has no revision yet, is told in words.
- **The manifest lists `EH3D-COMMON`:** the manifest is of the schema 1.1 with `depends_on`, and the CI and the release build check out `EH3D-COMMON` at `v0.2.5` beside the repository because the client of the server is a path dependency.

## [0.1.0] - Filtered lists, show, replace, remove and statistics of the tool crib

- **A list that shows only what you ask for:** `eh3d-tools list FILE.json [--kind KIND] [--worn] [--sort id|name|wear]` shows only the tools of a kind, only the ones that are worn or about to be, or both, by number (as before), by name without regard to upper and lower case or the most worn first (a tool to replace, then the ones at 95 %, and a tool with no limit last; ties go by number so the order is the same every time); a kind or a way to sort that does not exist is an error that names the choices, and a list that matches nothing says `no tool matches`. The library has it as `Crib::select` with `Selection` and `Sort`. Tested with every combination on a sample crib, the refusals and 25 seeded cribs whose order, filters and sums agree.

- **One tool in full, and what is left before its limits:** `eh3d-tools show FILE.json ID` prints every value of a tool (kind, diameter, flutes, length, tip angle, shank, material, hours, metres, holes) and, for each limit that is set, how much is left (`10 h (0.5 h left)`, `1000 (0 left)`) or `no limit`; the library has `Tool::remaining`, which never gives a negative number for a limit that was passed. Tested with a tool at 95 % of its hours, one with no limits, one at its hole limit and a tool or a number that does not exist.

- **A worn tool replaced in one step:** `eh3d-tools replace FILE.json ID` puts a new tool in the place of a worn one: the counters go back to zero and the number, the name, the limits and the keys the program does not know stay as they were, the previous crib is kept as `FILE.json.bak`, and the old counters are printed so they can be written down. A tool that does not exist changes nothing. The library has `Crib::replace_tool`, which the simulated shift now uses too. Tested with the file that is kept, the keys that survive and a missing tool.

- **A tool can be taken out from the command line:** `eh3d-tools remove FILE.json ID` removes a tool and says which one, and its number is not given again (the next tool added gets the next number, not the free one); a number that is not there or is not a number leaves the file exactly as it was. Until now only the window and the library could do this. Tested with the numbers that follow and the file left alone.

- **The sums by kind:** `eh3d-tools stats FILE.json` adds up, for each kind that has a tool, the tools, the hours, the metres, the holes and how many have to be replaced, with a total row; an empty crib says so, the sum of holes stops at the largest number instead of wrapping round, and the library has it as `Crib::summary`. Tested with the rows and the total of a sample crib, an empty crib, the largest numbers and the seeded cribs.

## [0.0.9] - Restoring the previous crib, unknown keys kept and a simulated shift

- **The window has a "Restore backup" button:** it puts back the crib that the last save kept as `<file>.bak` (checking first that it reads), keeps the file it replaces as `<file>.damaged` and says that whatever was saved after that backup is not in it, in the eight languages; without a backup it says so as a problem. Tested with two saves, the restore, the file that is kept and a folder with no backup.

- **The previous crib can be put back, on request:** `eh3d-tools restore FILE.json` replaces the file by `FILE.json.bak` (the crib that the last save kept), after checking that the backup reads, keeps the file it replaces as `FILE.json.damaged` and prints a warning that whatever was saved after the backup is not in it; nothing is ever restored by itself. Tested with a damaged file, a backup that does not read and a missing backup.

- **A key of a tool that the program does not know is kept:** a crib file touched by another tool, or written by a later version of the same schema, keeps the extra keys of each tool when it is loaded and saved again instead of losing them without a word. Tested with a file that has extra keys of several types.

- **A name that already starts with a quote mark and a formula character reads back exactly:** the table puts one more quote mark in front of a text that starts like a formula after any quote marks, and reading takes exactly one away, so `'=1+1` is no longer changed by an export and an import. **The crib is written durably and the previous one is kept:** the temporary file has a name of its own per program and call, is flushed to the disk before it replaces the file, and `<file>.bak` holds the crib that was there before each save.

- **A simulated shift (`sim`):** seeded job reports (hours, metres and holes of a tool) played into the crib as a machine would report them, with the crib saved after each one, a tool that reaches its limit replaced at once, and the failures that can happen with their recovery: a report that is not a number or is negative, a tool that was removed, saves that cannot be written (the file keeps the last good copy until the next save) and a crib file cut in the middle (refused at every place; the last good copy brings it back). Seven new tests (154 in all) cover them and 15 seeded campaigns. It has only run on a computer: no machine has reported its use to it.

## [0.0.8] - A size limit for the files read, a window that opens on the page you choose and shared validation tools

- **Renewed pictures in the README:** the picture of the Tools tab is taken again with the program built from this version and a second one shows the Feeds and speeds tab (`--tab calc`), both in the eight READMEs.
- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- A screenshot of the Tools tab in the README, taken with the published program and the example crib.
- **The files are read with a size limit and written whole:** the crib and the CSV table are read (every command of `eh3d-tools` that opens a crib file, `import-csv` for the table, and the window) only when they are not larger than the new key `max_file_mib` of `tools.cfg` (16 MiB by default, 1 to 1024, listed in `tools.cfg.example`, which a test keeps equal to the defaults); `tools.cfg` itself is read up to 1 MiB. A refusal starts with a code that does not change (`file_too_large`, `file_unreadable`, `file_not_text`) followed by the file name, and at most one byte more than the limit is ever read. The CSV export of the window now goes through a temporary file that is renamed over the target, as the crib already did (`files::write_atomic`, shared by both), so a cut or a full disk leaves the old file whole; a failure is `file_unwritable` and removes the temporary file, and a file is still replaced only when the person says so. Tests in `tests/files.rs`, `settings.rs` and `window.rs`.
- **The window opens on the page you choose:** `eh3d-tools-gui --tab tools|calc` (also together with `--shot`) opens the window on the table of the tools or on the calculator of feeds and speeds; a page that is not one of the two is an error that names the two, and without `--tab` the window opens on the table as before. The picture of the calculator is `--shot calc.png --tab calc`. The word is read by plain code with its tests.

## [0.0.7] - Picture mode for the window and a sample drawer of tools

- **The width of the cut of a V-bit by its angle:** `v_bit_width_mm` works out `2 x depth x tan(angle / 2) + flat` (a 60 degree bit at 0.5 mm: 0.5774 mm plus the flat of 0.1 mm = 0.6774 mm), with the angle from 10 to 170 degrees, the depth from 0 to 100 mm and the flat from 0 to 5 mm; every value out of its range is an error that names it. The command `eh3d-tools vbit --depth MM [--angle DEG] [--flat MM]` prints it.
- **Two new keys in `tools.cfg`:** `v_bit_angle_deg` (60 by default, 10 to 170) and `v_bit_flat_mm` (0.1 by default, 0 to 5), checked with the number of their line; they are the angle and the flat that `vbit` uses when the options are not given, and the flat of every width. `tools.cfg.example` lists them.
- **The feeds and speeds of a V-bit or an engraver at a depth:** `calc ... --depth MM` (and `feeds_speeds_traced_at` in the library) works the speed and the feed with the width of the cut at that depth as the diameter (at most the diameter of the tool, never under 0.01 mm), using the angle of the tool; a depth for another kind of tool is an error. Without a depth the numbers are the same as before.
- **The window shows the width of the cut:** the calculator has a field for the depth, shows the width of the cut in the result and the formula with its numbers in the eight languages, and the numbers of the calculation include the angle and the flat.
- **A picture mode for the window:** `eh3d-tools-gui --shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and the crib file of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window reads and keeps no settings in this mode (it starts from the default ones and from the crib it is given, or an empty one, never from the files of the person), the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments. The arguments are read by plain code with its tests, and a sample crib (`examples/crib.json`) is the one the pictures show.

## [0.0.6] - The window with the tool table, the feeds and speeds calculator and its configuration file

- **A window:** built with the `gui` feature (egui, the look the other programs of the suite share), program `eh3d-tools-gui`, which opens without a console on Windows. A table of the tools with filters (a search, the kind, the wear) and a sort, a form to add, change and remove a tool with the same checks and numbers as the command line (the number of a removed tool is never given again), the use of a job added to the counters of a tool, the crib file opened and saved, CSV import and export with the errors of the library, and a calculator of feeds and speeds that shows the formula of every number and the conditions that applied, with the numbers it works with editable. All of it in the eight languages; the state and the actions live in a module with tests and the screen only draws them.
- **Settings in `tools.cfg`:** the language, the size of the window, the crib file, the spindle speed the calculator starts with and every number the feeds and speeds are worked out with (the surface speed and the chip load of each material and the factors of the plunge and of the depth of a pass) are lines of a file instead of constants of the code; a value that makes no sense is an error that names its line, and `tools.cfg.example` lists every key with its default. The `calc` command reads the same file, and without it gives the numbers it always gave.
- **A tool can be replaced by its number in the library:** `Crib::update` makes the same checks as `add` and keeps the number and the counter of numbers; `Wear::fraction` gives the fraction of the limits that is used.
- **Release binaries workflow:** builds the command line and the window for Windows (64 and 32 bits), Linux and macOS, with their hashes and attestations; the CI also runs the lints with the `gui` feature.

## [0.0.5] - Stricter CSV, numbers that are never given twice and the shared validation job

- **The picture of the architecture counts the tests the repository has:** its legend said 34 and the suite has 71.
- **The validation job is the shared one of the documentation hub:** the checks of the manifest, the documents and the pictures run through the reusable workflow, fixed to a full commit of EH3D-DOCS whose actions are pinned by commit.
- **A number that was given is not given again:** the crib keeps `next_id`, so removing the last tool and adding another does not reuse its number; an id that is not a whole positive number is told as such.
- **The CSV is stricter and safer:** text after a closing quote is an error, a flute count that is too large has its own message, and a text that starts like a formula is written with a quote mark in front so that a spreadsheet shows it as text.
- **The material has a limit:** at most 80 characters and no control character.
- **`--holes` is a whole number** like the other counters, and an unknown option or an extra word is an error.
- **`calc` says when the result is only a starting point:** for a V-bit and an engraver, whose cut depends on the depth.

## [0.0.4] - Audit fixes, the new reading limits, tests and the application icon

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **BOM in the crib:** a crib file saved with a byte order mark is read.
- **Safer crib file:** the file is written through a temporary file and renamed, `import-csv` keeps the previous table as `.bak`, and the last tool number gives an error instead of wrapping round to 0.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.
- **More tests:** the kinds, the wear thresholds, the use that is recorded, the order of the tools to replace, and the JSON and CSV files that are damaged or odd.

## [0.0.3] - CI hardening and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions and the Cargo dependencies.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **Wear counters that are not whole numbers are refused:** reading a crib with a negative or textual `holes` or `max_holes`, or a `flutes` that is not a whole number, is an error that names the tool and the field instead of reading the default; the command line also refuses `--flutes 2.9` and `--max-holes -5` instead of cutting them.

## [0.0.2] - More tests and counters that cannot overflow

- **V-bits and engravers:** the feed and the depth of a pass are worked out from the diameter the tool works with (the point), like the speed, not from the shank, so a V-bit entered with its shank diameter no longer gets a feed sixteen times too high.
- **The banner of the README** shows the role and the technologies of this program (it showed the text of the shared library).
- **More tests:** the crib is checked at the exact limits of wear (90 % and 100 %), with names that are not ASCII, with values that overflow, with damaged CSV and JSON fields and through every command of the command line; a counter that would grow past what a number can hold is now refused instead of being saved as an unreadable value.

## [0.0.1] - The tool crib with wear counters, JSON and CSV, and starting feeds and speeds

- **The crib:** drills, end mills, V-bits, engravers, lasers and nozzles; each value is checked, a repeated name is refused and every tool gets a number.
- **The wear:** hours, metres and holes are added per job; good, replace soon (from 90 % of a limit) and replace; the worst tools are listed first.
- **Storage:** a JSON document and a CSV table, read with care (a quote that is never closed, a number that is not a number, a repeated number or name are errors that name the tool or the row).
- **Feeds and speeds:** surface speed and chip load for five materials, limited by the maximum speed of the spindle; a laser or a nozzle has no cutting feed.
- **The command line** `eh3d-tools` with `init`, `add`, `list`, `use`, `wear`, `export-csv`, `import-csv` and `calc`.
- **12 tests** run on a computer, with damaged input.
