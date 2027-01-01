<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Das Werkzeuglager der EH3D Fabrication Suite: Werkzeuge, Verschleiß, Vorschübe und Drehzahlen

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-tools`) mit 353 Tests, die auf einem Computer laufen: verwaltet die Werkzeuge mit Geometrie und Verschleiß, speichert sie als JSON oder CSV und berechnet Start-Vorschübe und Drehzahlen je Material. Ein Fenster (`eh3d-tools-gui`, mit dem Feature `gui` gebaut) ist geschrieben und seine Logik getestet, aber es wurde nicht auf einem Bildschirm angesehen; nichts wurde an einer Maschine ausprobiert und nichts an einer Sammlung echter Dateien geprüft.

---

> **Sicherheitsstatus:** Dieses Programm steuert keine Maschine und ist kein Sicherheitssystem. Was es erzeugt, muss ein Mensch prüfen, bevor etwas an einer Maschine läuft; nichts davon lief auf echter Hardware.


## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.2.0` |
| Reifegrad | Gerüst |
| Tests | 353 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Nicht erprobt: nichts davon lief an einer Maschine |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Kern | 🟡 | verwaltet die Werkzeuge mit Geometrie und Verschleiß, speichert sie als JSON oder CSV und berechnet Start-Vorschübe und Drehzahlen je Material; am Computer mit normalen und beschädigten Eingaben getestet, nicht mit einer Sammlung echter Dateien. |
| Kommandozeile | 🟡 | `eh3d-tools` führt dieselben Funktionen wie die Bibliothek aus und gibt das Ergebnis aus; jeder Fehler kommt als Meldung mit einem Exit-Code ungleich null zurück. |
| Tests | 🟡 | 353 Tests bestehen (`cargo test` + `cargo test --features common-machining`), mit Normalfällen, Grenzfällen und beschädigten Eingaben sowie einer simulierten Schicht von Aufträgen (Meldungen, die keine Zahlen sind, Werkzeuge, die es nicht mehr gibt, Speicherungen, die scheitern, eine mittendrin abgeschnittene Magazindatei) samt Wiederherstellung. |
| Sicherheit | 🟡 | Reines sicheres Rust (`forbid(unsafe_code)`): nichts gerät bei den übergebenen Dateien in Panik und ein schlechter Wert ist ein Fehler mit Begründung; keine unabhängige Prüfung. |
| Fenster | 🟠 | Geschrieben (egui, `--features gui`, Programm `eh3d-tools-gui`): eine Tabelle der Werkzeuge, die mit den Prüfungen der Kommandozeile hinzugefügt, geändert und entfernt werden, Filter und Suche, CSV-Import und -Export mit den Fehlern der Bibliothek und ein Rechner für Vorschübe und Drehzahlen, der seine Formeln und Bedingungen zeigt; seine Logik ist getestet, aber es wurde noch nicht auf einem Bildschirm angesehen. |
| Echte Hardware | 🔴 | Nicht erprobt: nichts davon wurde an einer Maschine ausgeführt. |
| Dokumentation | 🟡 | README in acht Sprachen, das Changelog und die zwei aus `docs/` gezeichneten Bilder. |

## 🎯 Überblick

* **Das Lager** (`src/model.rs`): Bohrer, Fräser, V-Fräser, Gravierstichel, Laser und Düsen mit Durchmesser, Schneiden, Länge, Spitzenwinkel und Schaft; jeder Wert wird geprüft, ein doppelter Name abgelehnt; jedes Werkzeug bekommt seine Nummer. Ein Verschleißzähler oder eine Schneidenzahl, die keine ganze Zahl ist, wird mit dem Namen des Feldes abgelehnt, in den Dateien und in der Befehlszeile.
* **Der Verschleiß** (`src/model.rs`): Stunden, Meter und Bohrungen werden nach jedem Auftrag addiert; mit einem Limit für Stunden oder Bohrungen ist ein Werkzeug gut, bald zu wechseln (ab 90 %) oder zu wechseln, und `wear` listet die schlechtesten zuerst.
* **Speicherung und Vorschübe und Drehzahlen** (`src/store.rs`, `src/csv.rs`, `src/calc.rs`): das Lager als JSON-Dokument oder CSV-Tabelle für eine Tabellenkalkulation, sorgfältig gelesen und mit der Zeile in jedem Fehler; Schnittgeschwindigkeit und Zahnvorschub für FR4, Aluminium, Acryl, Holz und Messing, begrenzt durch die Spindel.
* **Das Fenster** (`src/window.rs`, `src/gui.rs`; `--features gui`, Programm `eh3d-tools-gui`): eine Werkzeugtabelle mit einem Formular zum Hinzufügen, Ändern und Entfernen mit denselben Prüfungen wie die Kommandozeile (die Nummer eines entfernten Werkzeugs wird nie wieder vergeben), Filtern und Suche, dem Einsatz eines Werkzeugs, der zu seinen Zählern addiert wird, CSV-Import und -Export mit den Fehlern der Bibliothek und einem Rechner, der die Formel und die Bedingungen jeder Zahl zeigt; die Zahlen, mit denen er arbeitet (Schnittgeschwindigkeiten, Zahnvorschübe, Faktoren), stehen in `tools.cfg` und lassen sich im Fenster ändern. Zustand, Aktionen, Einstellungen und Wörter sind einfacher Code mit Tests; das Zeichnen ist dünn. Geschrieben, noch nicht auf einem Bildschirm gesehen.

## 🧩 Rolle in EH3D

EH3D-TOOL-MANAGER ist ein Programm der EH3D Fabrication Suite. Es arbeitet als Bibliothek, als Kommandozeile und, mit dem Feature `gui` gebaut, als Fenster (`eh3d-tools-gui`) im gemeinsamen Aussehen der Suite. Es liest und schreibt einfache Dateien und lässt sich allein oder zwischen den anderen Programmen nutzen.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-TOOL-MANAGER: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>


Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="Der Reiter Werkzeuge mit dem Beispiel-Magazin" width="100%">
</p>

<p align="center"><em>Der Reiter Werkzeuge mit dem Beispiel-Magazin: neun Werkzeuge mit Art, Größe, Stunden, Bohrungen und Verschleiß sowie das Formular für ein neues Werkzeug.</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="Der Reiter Vorschübe und Drehzahlen mit einem Bohrer des Beispiel-Magazins" width="100%">
</p>

<p align="center"><em>Der Reiter Vorschübe und Drehzahlen, geöffnet mit `--tab calc`: Drehzahl, Vorschub, Eintauchen und Zustelltiefe für einen 0,8-mm-Bohrer in FR4, mit der Formel jeder Zahl und dem Hinweis, dass die Spindel die Drehzahl begrenzt.</em></p>

## ✨ Funktionen

* **Bibliothek und Kommandozeile:** Jeder Befehl von `eh3d-tools` ist eine Funktion der Bibliothek, sodass ein anderes Programm der Suite ihn ohne Prozessstart aufrufen kann.
* **Tests mit beschädigten Eingaben:** Die Tests füttern auch leere Dateien, Datenmüll, riesige Zahlen und abgeschnittene Dateien; keiner darf in Panik geraten.
* **Kein Raten:** Ein unsinniger Wert ist ein Fehler, der sagt welcher und warum, nie ein Ergebnis, das nur richtig aussieht.
* **Größenlimit und atomares Schreiben der Dateien:** Die Werkzeugkartei und die CSV-Tabelle werden in der Kommandozeile und im Fenster nur gelesen, wenn sie nicht größer sind als `max_file_mib` in `tools.cfg` (standardmäßig 16 MiB, 1 bis 1024); eine größere Datei wird mit dem Code `file_too_large` und ihrem Namen abgelehnt, eine nicht lesbare mit `file_unreadable` und eine, die kein Text ist, mit `file_not_text`; es wird nichts geladen. Kartei und CSV-Tabelle werden in eine temporäre Datei neben der echten geschrieben und darüber umbenannt, sodass ein Abbruch oder eine volle Platte die alte Datei heil lassen (`file_unwritable` und die temporäre Datei wird entfernt, wenn es scheitert); der CSV-Export ersetzt weiterhin nie eine Datei, außer die Person sagt es.
* **Eine Änderung nach der anderen:** ein Befehl, der einen Werkzeugbestand ändert, und das Speichern im Fenster halten eine Sperre vom Lesen der Datei bis nach dem Schreiben, sodass zwei Programme an demselben Bestand keine Änderung verlieren; ein weiterer wartet bis zu `lock_wait_s` aus `tools.cfg` (Standard 5 Sekunden, 0 bis 60) und wird dann mit dem Code `file_locked` abgelehnt. Das System gibt die Sperre frei, wie auch immer das Programm endet, es bleibt also keine zurück (die leere Datei `FILE.json.lock` bleibt neben dem Bestand liegen). Das Fenster speichert nicht über einen Bestand, den ein anderes Programm seit dem Lesen geändert hat, und meldet `file_changed`.
* **Kein unsafe-Code:** `#![forbid(unsafe_code)]` in Bibliothek und Programm.
* **Ein Werkzeuglager, das hält:** die Nummer eines entfernten Werkzeugs wird nie wieder vergeben (das Lager merkt sich `next_id`), eine ID, die keine ganze Zahl ist, wird als solche gemeldet, das CSV lehnt Text nach einem schließenden Anführungszeichen ab, ein Text, der wie eine Formel beginnt (`=`, `+`, `-`, `@`), wird als Text geschrieben, damit die Tabellenkalkulation ihn nicht ausführt, das Material hat eine Grenze, `--holes` ist eine ganze Zahl, eine unbekannte Option ist ein Fehler, und `calc` sagt, dass das Ergebnis für einen V-Fräser oder Gravierstichel nur ein Ausgangspunkt ist.
* **Die Schnittbreite eines V-Fräsers:** `eh3d-tools vbit --depth MM [--angle GRAD] [--flat MM]` berechnet `2 x Tiefe x tan(Winkel / 2) + Spitzenfläche` (ein 60-Grad-Fräser bei 0,5 mm ergibt 0,5774 mm plus die flache Spitze von 0,1 mm = 0,6774 mm); der Winkel liegt zwischen 10 und 170 Grad, die Tiefe zwischen 0 und 100 mm und die flache Spitze zwischen 0 und 5 mm, und was nicht angegeben ist, ist der Wert aus `tools.cfg`. `calc --depth MM` nimmt diese Breite als Durchmesser, mit dem ein V-Fräser oder Gravierstichel in den Vorschüben und Drehzahlen arbeitet, und der Rechner des Fensters hat ein Feld für die Tiefe, zeigt die Schnittbreite und die Formel mit ihren Zahlen; ohne Tiefe sind die Zahlen die gewohnten.
* **Den vorherigen Stand zurückholen:** `eh3d-tools restore DATEI.json` ersetzt die Datei durch `DATEI.json.bak` (den Stand, den das letzte Speichern behielt), nachdem geprüft wurde, dass die Sicherung lesbar ist, behält die ersetzte Datei als `DATEI.json.damaged` und warnt, dass alles, was nach dieser Sicherung gespeichert wurde, nicht darin enthalten ist; das Fenster hat dafür die Schaltfläche "Sicherung wiederherstellen". Nichts wird je von selbst wiederhergestellt. Die Sicherung davor bleibt als `DATEI.json.bak.1`, und wenn keine Sicherung geschrieben werden kann, wird nichts gespeichert.
* **Auflisten, ein Werkzeug vollständig, Ersetzen, Entfernen und die Summen:** `eh3d-tools list DATEI.json [--kind ART] [--worn] [--sort id|name|wear]` zeigt nur eine Art oder nur die verschlissenen Werkzeuge, nach Nummer, nach Name oder die am stärksten verschlissenen zuerst (und meldet `no tool matches`, wenn keines passt); `show DATEI.json ID` gibt alle Werte eines Werkzeugs aus und was bis zu jeder Grenze noch bleibt; `replace DATEI.json ID` setzt ein neues Werkzeug an die Stelle eines verschlissenen (die Zähler gehen auf null zurück, alles andere bleibt, und die vorherige Werkzeugkartei wird als `.bak` aufbewahrt); `remove DATEI.json ID` nimmt ein Werkzeug heraus (seine Nummer wird nicht wieder vergeben); `stats DATEI.json` summiert Werkzeuge, Stunden, Meter, Löcher und zu ersetzende Werkzeuge nach Art. Jedes davon ist eine Funktion der Bibliothek (`Crib::select`, `Tool::remaining`, `Crib::replace_tool`, `Crib::summary`).
* **Schablonenbleche, eine Prüfung des Magazins und ein Schnittprofil:** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` legt ein Blech neben den Werkzeugen ab (Material, Dicke, wie viel jede Öffnung auf jeder Seite verkleinert wird, die Schnittfuge des Strahls sowie das kleinste Seitenverhältnis und Flächenverhältnis einer Öffnung, 0 für keine Grenze); `list-sheets`, `remove-sheet`, `export-sheets-csv` und `import-sheets-csv` verwalten sie. Die Tabelle der Werkzeuge behält ihre Spalten und enthält keine Bleche, ein Programm, das sie liest, liest sie also wie zuvor; die Bleche haben eine eigene Tabelle, deren `kind` immer `sheet` ist, und ein Magazin mit Blechen wird als Format 2 geschrieben, das ein Programm, das nur Format 1 kennt, ablehnt, statt die Bleche zu verlieren. `check FILE.json [--needs TABLE.csv]` prüft, dass jedes Werkzeug (nach Name und Durchmesser) und jedes Blech (nach Name und Dicke), das ein Auftrag braucht und das als Tabelle mit den Spalten `name,kind,size_mm` geschrieben ist, im Magazin ist und dass das Magazin in sich stimmig ist, und endet mit dem Exit-Code 1, wenn die Prüfung nicht bestanden ist oder eine Datei nicht gelesen werden kann, und mit 2 bei einem Fehler in dem, was verlangt wurde. `max_csv_rows` und `check_tolerance_mm` in `tools.cfg` begrenzen die Tabellen und die Größen, und eine falsche Zeile wird mit ihrer Nummer genannt. `profile FILE.json ID MATERIAL_ID` liest in einem Build mit `--features common-machining` den Startpunkt eines Werkzeugs in einem Material aus der Bearbeitungsdatenbank von EH3D-COMMON und sagt als Erstes, dass die Werte nicht an einer Maschine erprobt wurden. Eine Bedarfstabelle ohne Zeile kann nicht bestehen: `check` gibt `CHECK=INCONCLUSIVE` aus und endet mit 1; `inconclusive_exit_zero = yes` in `tools.cfg` beendet es mit 0, und die Ausgabe sagt es weiterhin.
* Das Fenster hat eine Seite für das 2D-Profil des gewählten Werkzeugs (als Punkte aus Radius und Höhe eingegeben oder als Form seiner Art, beim Schreiben gezeichnet), eine für die Schablonenfolien und eine für die Prüfung des Lagers; der Befehl `outline FILE.json ID` zeigt, schreibt (`--points`, `--default`) oder entfernt (`--clear`) dasselbe Profil. Ein Profil ist eine von jemandem geschriebene Zeichnung oder die Form einer Werkzeugart, keine Messung des Werkzeugs, und diese Seiten hat noch niemand auf einem Bildschirm angesehen.
* **Tabellen anderer Programme und Standzeit:** `export-tools` und `import-tools` schreiben und lesen die Werkzeugtabelle von LinuxCNC (`linuxcnc`), die Werkzeugliste einer Excellon-Bohrdatei (`excellon`) und `phoenix-cnc-tools.txt` (`phoenix`); ein Import fügt Werkzeuge hinzu und ersetzt keines, was die Datei nicht nennt, wird als angenommen vermerkt, und nichts gilt als geprüft. `catalog-export` und `catalog-import` teilen Werkzeuge mit dem gemeinsamen Katalog der Suite (`eh3d-tools` aus EH3D-COMMON), der anfangs leer ist. Ein Werkzeug kann ein Limit für Stunden, Bohrungen und Meter und eine eigene Warnung haben (50 bis 99 % eines Limits, 90 ab Werk), gesetzt mit `add` oder `limits`; `replace --note` behält den Stand der Zähler. Die Gründe für ausgelassene Zeilen sowie `help exchange` und `help life` gibt es in acht Sprachen. Nur mit Tests geprüft: keine Tabelle wurde in LinuxCNC oder eine Bohrmaschine geladen.
* **Das 2D-Profil eines Werkzeugs** (`src/outline.rs`): die halbe Kontur des Schneidendes, von der Spitze nach oben, wird im Magazin unter dem Schlüssel `profile_2d` des Werkzeugs gespeichert (eine Liste von Paaren `[radius_mm, z_mm]`), und ein Programm, das es nicht kennt, behält es unverändert. `default_for` liefert die Form, die man einer Werkzeugart zuschreibt (ein Bohrer mit 118 Grad Spitze, ein Schaftfräser mit flachem Ende, ein V-Fräser mit seinem Winkel); ein Profil, das nicht zum Werkzeug passt, nach unten geht oder mehr als 64 Punkte hat, wird abgelehnt. Es ist die Form der Art und keine Messung des Werkzeugs.

## 🔒 Sicherheit und Schutz

| Bedrohung | Schutz |
|---|---|
| Eine beschädigte, abgeschnittene oder leere Datei | keine Panik: die Tests schneiden gültige Eingaben an jeder Stelle ab und füttern Datenmüll |
| Eine unsinnige Zahl (negativ, nicht endlich, absurd groß) | wird mit einem Fehler abgelehnt, der den Wert nennt; nichts wird zu etwas Plausiblem gerundet |
| Unsichere Speichernutzung | reines sicheres Rust mit `forbid(unsafe_code)` |

**Was nicht abgesichert ist:** Ein fehlerfrei erzeugtes Ergebnis ist kein geprüftes Ergebnis. Nichts hier kennt die Grenzen einer Maschine, und das Programm hatte keine unabhängige Prüfung. Eine Schwachstelle bitte privat melden (siehe [SECURITY.md](SECURITY.md)).

## 🔌 Schnittstellen

Die Bibliothek ist `eh3d_tool_manager` (`use eh3d_tool_manager::...`); die Kommandozeile ist `eh3d-tools`. Die Befehle sind diese; jeder gibt sein Ergebnis auf der Standardausgabe aus und meldet einen Fehler auf der Fehlerausgabe mit einem Exit-Code ungleich null. Nichts geht über das Netzwerk, außer der Servermodus wird verlangt (siehe Konfiguration).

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

## ⚙️ Konfiguration

Die Konfigurationsdatei ist `tools.cfg` im Ordner des Programms (die Variable `EH3D_TOOLS_DIR`, unter Windows `%APPDATA%\eh3d-tools`, sonst `~/.config/eh3d-tools`), gelesen vom Fenster und vom Befehl `calc`: die Sprache und die Größe des Fensters, die Datei des Werkzeuglagers, die Spindeldrehzahl, mit der der Rechner startet, und jede Zahl, mit der Vorschübe und Drehzahlen berechnet werden (Schnittgeschwindigkeit und Zahnvorschub je Material, die Faktoren für das Eintauchen und die Zustelltiefe sowie `v_bit_angle_deg` und `v_bit_flat_mm`, der Winkel (10 bis 170 Grad, standardmäßig 60) und die Breite der flachen Spitze (0 bis 5 mm, standardmäßig 0,1), mit denen ein V-Fräser berechnet wird), sind Zeilen `Schlüssel = Wert`; ihre Grenzen werden geprüft und eine fehlerhafte Zeile wird im Fehler genannt. `tools.cfg.example` listet jeden Schlüssel mit Standardwert auf. Davon abgesehen: Was die Person wählt, wird als Argument der Kommandozeile angegeben (siehe Schnittstellen), und jeder Standardwert steht in der Hilfe des Befehls (`eh3d-tools help`). Die Grenzen eines Werts sind benannte Konstanten im Code und durch Tests abgedeckt.

**Servermodus.** `push` legt die Werkzeugtabelle als neue Revision eines Projekts auf dem EH3D-Server ab (standardmäßig `tool-crib`, `--name` wählt ein anderes), `pull` liest die letzte Revision in eine Datei zurück (eine abweichende Datei bleibt erhalten, solange `--force` fehlt, und ihre alte Kopie bleibt als `.bak`) und `history` listet die Revisionen auf, damit die Werkzeugtabelle auf jedem Rechner der Werkstatt dieselbe ist. Die Verbindung ist der eine Client der Suite (`eh3d-serverclient` aus EH3D-COMMON); ihre Schlüssel stehen in der Einstellungsdatei: `server_address` (`host:port`; leer bedeutet aus), `server_token` (nur schreibbar, wird nie angezeigt), `server_machine`, `server_timeout_s` (1 bis 120, Standard 15), `server_retries` (0 bis 5, Standard 2), `server_mdns` (Standard `off`) und `server_max_answer_mib` (1 bis 256, Standard 8). Die Ablehnungen des Servers werden anhand ihres Codes in der Sprache des Systems erklärt. `eh3d-tools server status` zeigt die Einstellungen (das Token als `***`) und die Antwort des Servers. Ohne Adresse wird nichts gesendet, und die lokale Arbeit hängt nie vom Server ab.

## 🚀 Schnellstart

Sie brauchen eine stabile Rust-Toolchain (1.95 oder neuer).

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# das Fenster (braucht das Feature gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

Um ein Bild des Fensters aufzunehmen, ohne es von Hand zu öffnen, starten Sie es mit `--shot DATEI.png` (auch `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace`): Es öffnet sich in dieser Größe, speichert das PNG, behält keine Einstellungen und schließt sich selbst (Exit-Code 0, wenn die Datei geschrieben wurde, 1, wenn nicht, 2 bei falschen Argumenten).

## 🧪 Tests

Die Suite hat 353 Tests (`cargo test` + `cargo test --features common-machining`, in der CI unter Windows und Linux). Sie prüfen Normalfälle, Grenzfälle und beschädigte Eingaben: leere Dateien, Datenmüll und abgeschnittene Dateien lösen nie eine Panik aus. Die CI führt außerdem `cargo fmt --check`, `cargo clippy` (auch mit `--features gui`) mit Warnungen als Fehlern und `python -I tools/ci_validate.py` aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`; jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` bauen das Programm, `test.bat` / `test.sh` führen die Tests aus und `run.bat` / `run.sh` starten es mit einem Beispiel. Releases erscheinen auf GitHub.

### Downloads

Jedes Release enthält das Kommandozeilenprogramm und das Fenster für Windows (64 und 32 Bit), Linux (64 Bit) und macOS (Apple Silicon und Intel) als `<Name>-<Version>-<System>.zip` (Windows) oder `.tar.gz` mit den beiden Programmen, der Lizenz, der Readme, dem Symbol und `tools.cfg.example`. Die Dateien werden von GitHub Actions gebaut stehen mit ihrem SHA-256 in `eh3d-release.json` und sind mit dem EH3D-Schlüssel signiert (die `.sig`-Datei neben jeder). Um einen Download zu prüfen, vergleichen Sie seinen Hash mit der danebenliegenden `.sha256`-Datei (`sha256sum -c`). Jede Version hat außerdem eine Datei `SHA256SUMS` mit dem SHA-256 aller ihrer Dateien (`sha256sum -c --ignore-missing SHA256SUMS`); Versionen, die vor der Einführung dieser Datei veröffentlicht wurden, haben sie nicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-TOOL-MANAGER" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                die Dateiliste des Fensters, das eine Datei wählt
│   ├── calc.rs                                  ein Teil der Logik
│   ├── check.rs                                 die Prüfung: Werkzeuge und Bleche eines Auftrags sind im Magazin
│   ├── cli_args.rs                              die Argumente der Befehlszeile, streng gelesen
│   ├── csv.rs                                   ein Teil der Logik
│   ├── exchange.rs                              die Tabellen anderer Programme und der gemeinsame Katalog der Suite
│   ├── files.rs                                 Dateien mit Größenlimit lesen, über eine temporäre schreiben
│   ├── gui.rs                                   das Fenster (egui, mit dem Feature gui): zeichnet den Zustand und gibt weiter, was die Person tut
│   ├── gui_main.rs                              das Fenster als eigenes Programm, unter Windows ohne Konsole
│   ├── lang.rs                                  die Wörter des Fensters in den acht Sprachen
│   ├── lib.rs                                   die Bibliothek: was jeder Befehl nutzt
│   ├── main.rs                                  die Kommandozeile
│   ├── model.rs                                 ein Teil der Logik
│   ├── outline.rs                               das 2D-Profil eines Werkzeugs: seine halbe Kontur, im Magazin gespeichert
│   ├── pages.rs                                 die Seiten für Profil, Folien und Prüfung, ohne Bildschirm
│   ├── profile.rs                               das Schnittprofil eines Werkzeugs in einem Material (Feature common-machining)
│   ├── server.rs                                der Servermodus: das Ergebnis des Programms wird als Artefakt auf dem EH3D-Server abgelegt
│   ├── settings.rs                              die Einstellungen aus tools.cfg: Sprache, Fenstergröße, Werkzeugdatei und die Zahlen der Berechnung
│   ├── sheet.rs                                 ein Schablonenblech: Dicke, Verkleinerung, Schnittfuge und Verhältnisse
│   ├── shot.rs                                  der Bildmodus des Fensters (--shot): seine Argumente, ohne Bildschirm gelesen und geprüft
│   ├── store.rs                                 ein Teil der Logik
│   ├── sync.rs                                  das Werkzeugmagazin auf dem EH3D-Server: eine Revision des Projekts pro Übertragung
│   └── window.rs                                der Zustand des Fensters ohne Bildschirm: Bestand, Formular, Filter und Rechner
├── tests/
│   ├── crib.rs                                  Tests von Bibliothek und Kommandozeile
│   ├── files.rs                                 Tests des Größenlimits und des atomaren Schreibens der Dateien
│   ├── pages.rs                                 Tests dieser Seiten und des Befehls outline
│   ├── shot_sample.rs                           Tests der Beispiel-Werkzeugkiste und des Fensters eines Bildes
│   ├── vbit.rs                                  Tests der Schnittbreite eines V-Fräsers: der Befehl, die Tiefe in calc und die Einstellungen
│   ├── check.rs                                 Tests der Prüfung, ihrer Exit-Codes und der Blech-Befehle
│   ├── fuzz.rs                                  ein Fuzz mit festem Seed der Tabellen- und Magazinleser
│   ├── outline.rs                               Tests des 2D-Profils: gespeichert, gelesen, abgelehnt und feindlich
│   ├── profile.rs                               Tests des Schnittprofils (Feature common-machining)
│   ├── sheets.rs                                Tests der Bleche: Modell, JSON, Tabelle und Lesegrenzen
│   ├── cam_tables.rs                            Tests der Spalten, die andere Programme aus den zwei Tabellen lesen
│   ├── exchange.rs                              Tests der Tabellen anderer Programme und des gemeinsamen Katalogs
│   ├── life.rs                                  Tests der Limits, der Warnung und der Wechsel
│   ├── reqs.rs                                  Tests des Anforderungsregisters
│   ├── behaviour.rs                             Tests der Bibliothek an der genauen Grenze jeder Regel: Schnitt, Verschleiß, Prüfung und Bleche
│   ├── more.rs                                  weitere Tests: die Arten, die Verschleißschwellen und der erfasste Einsatz
│   └── readme.rs                                Tests, die ausführen, was das README und die run-Skripte versprechen
├── examples/
│   └── crib.json                                ein Beispiel zum Ausprobieren
├── docs/
│   ├── architecture.json                        Daten des Architektur-Bildes
│   ├── NOT_YET.md                               gute Ideen außerhalb dieser Version, mit Grund und Zeitpunkt
│   ├── REQUIREMENTS.md                          das Register der Anforderungen: Stand, Nachweis und Test jeder einzelnen
│   ├── SCOPE.md                                 wofür es da ist, was es nicht tut und was es nie entscheidet
│   ├── STATUS.md                                was es gibt, was fehlt und was offen ist
│   ├── THREAT_MODEL.md                          das Bedrohungsmodell: was geschützt wird, wem nicht getraut wird
│   ├── structure.json                           Daten des Struktur-Bildes
│   └── THIRD_PARTY_NOTICES                      die Hinweise zu Drittanbietern: die Crates, mit denen das Programm gebaut wird, und ihre Lizenzen
├── tools/                                       CI-Prüfung, README-Prüfung und die Bildwerkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        der Workspace und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
└── tools.cfg.example                            alle Einstellungen von tools.cfg mit ihrem Standardwert
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Das Fenster ist geschrieben und seine Logik getestet, wurde aber noch nicht auf einem Bildschirm angesehen.
* Das Fenster hat einen Dialog zur Wahl der Werkzeugdatei und der CSV-Tabelle (`src/browse.rs`); seine Logik wird ohne Bildschirm getestet, und niemand hat ihn auf einem Bildschirm gesehen.
* Es wurde weder an einer Maschine noch mit einer Sammlung echter Dateien erprobt und hatte keine unabhängige Prüfung.
* Das Lager ist eine JSON-Datei, keine Datenbank; die Vorschübe und Drehzahlen sind Startwerte aus typischen Werten und an keiner Maschine geprüft; die Programme der Suite lesen das Lager noch nicht.

**Als Nächstes**

* DRILLPRO, ROUTEPRO und die CAM-Programme das Lager lesen lassen statt eigener Werkzeugtabellen und das 2D-Profil jedes Werkzeugs ergänzen.
* Das Fenster auf einem Bildschirm jedes Systems ansehen und das Gefundene anpassen.
* Mit echten Dateien und den anderen Programmen der Suite ausprobieren.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): der Projektcontainer und die gemeinsamen Typen der Suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): das Bohrprogramm
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): das Konturfräsprogramm
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): das Isolationsfräsen von Kupfer
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): Lasergravur und Laserschneiden
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): die Pick-and-Place-Bestückung
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): die Zentrale, die die Programme der Suite findet und startet

## 📚 Dokumentation

* [Changelog](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Bedrohungsmodell](docs/THREAT_MODEL.md): was das Programm schützt, wem es nicht traut und was offen bleibt.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.
* [Architektur- und Strukturdaten](docs/architecture.json): die Daten, aus denen die beiden Bilder gezeichnet werden.
* [Hinweise zu Drittanbietern](docs/THIRD_PARTY_NOTICES): die Crates, mit denen das Programm gebaut wird, ihre Lizenzen und Urheberrechtshinweise.

## 🤝 Mitwirken und Community

* Vor einem Pull Request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` und `python -I tools/ci_validate.py` ausführen: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Die README gibt es in acht Sprachen: Eine Textänderung erfolgt in allen acht Dateien, und die zwei Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Eine Schwachstelle privat melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
