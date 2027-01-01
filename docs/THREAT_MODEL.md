# Threat model - EH3D-TOOL-MANAGER

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been checked on a machine: the wear counters and the feeds and speeds are starting points, and the checks run on text, on files made by hand and on bytes in memory.

The crib is shared state: the CAM programs of the suite read its table of tools (the milling and stencil programs read it today, from a file exported by hand), a person opens its CSV in a spreadsheet, and another computer can read it back from the server. What the program protects is therefore the **integrity of the crib** and the people and machines that rely on its numbers.

## What is protected

* The crib: a tool is never lost, a number of a tool is never given again, a name is never repeated, a crib that was damaged or cut short is never taken for a good one, and a save that fails leaves the old crib whole.
* The people and machines that read the crib: a diameter, a speed or a feed that is not a sane number must not come out of it, and a wear counter must not say "good" for a tool that is worn.
* The computer of a person who opens an exported CSV in a spreadsheet: a text that starts like a formula must not be run.
* The secrets: the token of the server never reaches a screen, a log or a file.
* The memory and the time of the computer: a hostile file must not make the program allocate without end.

## What is not trusted

* The crib file (JSON) and every CSV table (the table of tools, the table of sheets, the table of what a job needs), whoever made them, also when it is the crib that this program wrote some time ago. They are data, size-limited and parsed with errors, never executed.
* The settings file (`tools.cfg`): every key is checked against its range.
* Another program that changes the crib at the same time, and another computer that pushes to the server at the same time.
* The answers of the EH3D server.

## Entry points

1. **The crib and the tables.** Read with a size limit (`max_file_mib` of `tools.cfg`, 16 MiB by default, from 1 to 1024) through `read_text_limited` (`src/files.rs`): at most one byte more than the limit is ever read, also when the file grows while it is read; a file that is not text is refused. The JSON of the crib is read with `serde_json`, which has a depth limit of its own, and every value is checked on reading (`from_json` in `src/store.rs`). A CSV has at most 10 000 rows by default (`max_csv_rows`, 1 to 100 000), and every error of a CSV names its row (`src/csv.rs`).
2. **The values of a tool and a sheet.** A name has 1 to 80 characters with no control character, a diameter is above 0 and at most 50 mm, a repeated name is refused, and a field that makes no sense with its name is refused (`src/model.rs`). A sheet of stencil material is limited in thickness (50 mm), reduction (0.5 mm), kerf (1 mm) and ratio (`src/sheet.rs`). An outline of a tool has at most 64 points, a height of at most 500 mm and a radius of at most 100 mm (`src/outline.rs`).
3. **The calculator.** Surface speed, chip load, working diameter, plunge, pass and the figures of a V-bit are each limited to a range, and the result is limited by the spindle (`max_rpm`, 24 000 by default, from 1000 to 400 000) (`src/calc.rs`, `src/settings.rs`). A value out of its range is an error, never changed silently. The profile of a tool in a material from the machining database of EH3D-COMMON is read only in a build with the feature `common-machining`, and says first that its figures were not tried on a machine.
4. **Spreadsheets.** A CSV is written so that a spreadsheet does not run a text that starts like a formula (`=`, `+`, `-`, `@`, a tab or a carriage return): one more quote mark goes in front, and reading takes exactly one away, so what was typed comes back unchanged (`src/csv.rs`).
5. **Writing.** The crib is written whole to a temporary file whose name is unique to the process and the call, made durable on the disk (`sync_all`) and renamed over the target; the temporary file is removed when anything fails (`write_atomic` in `src/files.rs`). The previous crib is kept beside it as `FILE.bak` and `restore` puts it back, keeping the file it replaces as `FILE.damaged` (`src/store.rs`, `src/main.rs`).
6. **Two writers.** Whoever reads a crib, changes it and writes it back holds a lock the system keeps on the empty file `NAME.lock` beside it, waiting up to `lock_wait_s` (0 to 60); the system lets the lock go when the program ends, however it ends, so none is left behind. A file that is not the one that was read any more is refused with `file_changed` (`src/files.rs`).
7. **The window.** Built with `--features gui`; it keeps its data in a folder named by `EH3D_TOOLS_DIR`, else `%APPDATA%\eh3d-tools`, else `~/.config/eh3d-tools`, and shows the same checks. Its picture mode (`--shot`) writes a PNG to a new file unless told otherwise and keeps the crib in memory only (`src/shot.rs`, `src/gui.rs`).
8. **The crib on the server** (`src/sync.rs`, `src/server.rs`). Off until `server_address` is set; the link is the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer; a `POST` is never sent twice); the token is never printed. The crib travels as an artifact of at most 8 MiB, and each revision of the project says which revision it follows, so two computers that push at the same time do not overwrite each other: the second is refused and has to pull first. `pull` does not replace a file that differs unless `--force` is given, keeps the old copy as `.bak` and notes the revision it starts from in `FILE.sync`.
9. **The check of a job** (`check`): the tools (by name and diameter) and the sheets (by name and thickness) that a job needs are looked for in the crib, and the command ends with 1 when one is missing or the crib does not agree with itself.

## Controls that stand

* Fail loud: every refusal of a file starts with a code that does not change (`file_too_large`, `file_unreadable`, `file_not_text`, `file_unwritable`, `file_locked`, `file_changed`).
* Numbers of tools only go up: a removed tool's number is never given again, so a program that stored a number never finds another tool behind it.
* Every limit is a constant or a key of the settings file with a range, and the defaults are the conservative ones.
* Tests: a fuzz with a fixed seed of the readers of tables and of the crib, which answer with a value or an error and never panic, and what they read writes back to the same value (`tests/fuzz.rs`); the size limit, the atomic write and the lock (`tests/files.rs`); the tables the CAM programs read (`tests/cam_tables.rs`); the crib and the sheets (`tests/crib.rs`, `tests/sheets.rs`); the check of a job (`tests/check.rs`).

## What is left open

* **The numbers are starting points.** A feed, a speed, a wear counter and a V-bit width are what a person typed or a typical value; no measuring of a real tool and no comparison with a machine has been made. A tool that is "good" is good according to the counter.
* **A person with the account can change the crib.** The lock, the previous copy and the revision of the server protect against two programs and against a mistake, not against someone who can write to the data folder.
* **The files `.lock`, `.bak`, `.damaged` and `.sync` stay beside the crib** and are not removed by the program (the lock file is never removed on purpose). Their folder is the folder of the crib.
* **The data folder comes from the environment** (`EH3D_TOOLS_DIR`, `APPDATA`, `HOME`). A person or a program that sets those for the window decides where the crib is kept.
* **The CSV protection is against spreadsheets that read a leading character.** A program that reads the CSV differently, or a person who removes the quote mark, is not protected.
* **The other CAM programs read only the CSV table of the tools** today; none reads the table of sheets yet.
* **Time.** The limits bound memory and the number of rows, but no clock stops a job that takes long on a very large file.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen and the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file, the crib or the data folder: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number, a second program and a wrong click.
