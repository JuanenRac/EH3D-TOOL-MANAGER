<!-- =============================================================================
EH3D-TOOL-MANAGER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-TOOL-MANAGER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-TOOL-MANAGER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Le magasin d'outils de l'EH3D Fabrication Suite : outils, usure, avances et vitesses

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-FFB020.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui fonctionne aujourd'hui :** une bibliothèque Rust et un programme en ligne de commande (`eh3d-tools`) avec 353 tests exécutés sur un ordinateur : garde les outils avec leur géométrie et leur usure, les stocke en JSON ou CSV et calcule des avances et vitesses de départ par matériau. Une fenêtre (`eh3d-tools-gui`, compilée avec la fonctionnalité `gui`) est écrite et sa logique est testée, mais elle n'a pas été regardée sur un écran ; rien n'a été essayé sur une machine et rien n'a été vérifié sur une collection de fichiers réels.

---

> **État de sécurité :** ce programme ne commande aucune machine et n'est pas un système de sécurité. Ce qu'il produit doit être vérifié par une personne avant tout essai sur une machine ; rien ici n'a fonctionné sur du matériel réel.


## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.2.0` |
| Maturité | Échafaudage |
| Tests | 353 |
| Pile technique | Rust |
| Sur du matériel réel | Non essayé : rien ici n'a fonctionné sur une machine |

**Aller à  :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Cœur | 🟡 | garde les outils avec leur géométrie et leur usure, les stocke en JSON ou CSV et calcule des avances et vitesses de départ par matériau ; testé sur un ordinateur avec des entrées normales et abîmées, pas avec une collection de fichiers réels. |
| Ligne de commande | 🟡 | `eh3d-tools` exécute les mêmes fonctions que la bibliothèque et affiche le résultat ; chaque erreur revient sous forme de message et de code de sortie non nul. |
| Tests | 🟡 | 353 tests passent (`cargo test` + `cargo test --features common-machining`), avec des cas normaux, des cas limites et des entrées abîmées, et un poste simulé de travaux (rapports qui ne sont pas des nombres, outils disparus, sauvegardes qui échouent, fichier du magasin coupé en plein milieu) avec sa reprise. |
| Sécurité | 🟡 | Rust sûr et simple (`forbid(unsafe_code)`) : rien ne panique sur les fichiers reçus et une mauvaise valeur est une erreur avec sa raison ; pas de revue indépendante. |
| Fenêtre | 🟠 | Écrite (egui, `--features gui`, programme `eh3d-tools-gui`) : un tableau des outils que l'on ajoute, modifie et retire avec les vérifications de la ligne de commande, des filtres et une recherche, l'import et l'export CSV avec les erreurs de la bibliothèque et un calculateur d'avances et de vitesses qui montre ses formules et ses conditions ; sa logique est testée, mais elle n'a pas encore été regardée sur un écran. |
| Matériel réel | 🔴 | Non essayé : rien ici n'a été exécuté sur une machine. |
| Documentation | 🟡 | README en huit langues, le journal des modifications et les deux images dessinées depuis `docs/`. |

## 🎯 Présentation

* **Le magasin** (`src/model.rs`) : forets, fraises, fraises en V, gravures, lasers et buses avec diamètre, dents, longueur, angle de pointe et queue ; chaque valeur est vérifiée et un nom répété est refusé ; chaque outil reçoit son numéro. Un compteur d'usure ou un nombre de dents qui n'est pas entier est refusé avec le nom du champ, dans les fichiers et sur la ligne de commande.
* **L'usure** (`src/model.rs`) : heures, mètres et trous s'ajoutent après chaque travail ; avec une limite d'heures ou de trous, un outil est bon, à remplacer bientôt (dès 90 %) ou à remplacer, et `wear` liste les pires d'abord.
* **Stockage et avances et vitesses** (`src/store.rs`, `src/csv.rs`, `src/calc.rs`) : le magasin comme document JSON ou tableau CSV pour un tableur, lu avec soin et avec la ligne nommée dans chaque erreur ; vitesse de coupe et avance par dent pour FR4, aluminium, acrylique, bois et laiton, limitées par la broche.
* **La fenêtre** (`src/window.rs`, `src/gui.rs` ; `--features gui`, programme `eh3d-tools-gui`) : un tableau des outils avec un formulaire pour les ajouter, les modifier et les retirer avec les mêmes vérifications que la ligne de commande (le numéro d'un outil retiré n'est jamais redonné), des filtres et une recherche, l'utilisation d'un outil ajoutée à ses compteurs, l'import et l'export CSV avec les erreurs de la bibliothèque et un calculateur qui montre la formule et les conditions de chaque nombre ; les nombres avec lesquels il travaille (vitesses de coupe, avances par dent, facteurs) sont dans `tools.cfg` et peuvent être changés dans la fenêtre. L'état, les actions, les réglages et les mots sont du code simple avec des tests ; le dessin est mince. Écrite, pas encore vue sur un écran.

## 🧩 Rôle dans EH3D

EH3D-TOOL-MANAGER est un programme de l'EH3D Fabrication Suite. Il fonctionne comme bibliothèque, comme ligne de commande et, compilé avec la fonctionnalité `gui`, comme fenêtre (`eh3d-tools-gui`) avec l'aspect commun aux autres programmes de la suite. Il lit et écrit des fichiers simples et peut donc s'utiliser seul ou entre les autres programmes.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-TOOL-MANAGER : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>


Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée depuis `docs/architecture.json` et vérifiée avec le code.

## 🖼️ Captures d'écran

<p align="center">
  <img src="images/screens/tool-manager-01-tools.png" alt="L'onglet Outils avec le magasin d'exemple" width="100%">
</p>

<p align="center"><em>L'onglet Outils avec le magasin d'exemple : neuf outils avec leur type, leur taille, leurs heures, leurs trous et leur usure, et le formulaire pour en ajouter un nouveau.</em></p>

<p align="center">
  <img src="images/screens/tool-manager-02-calc.png" alt="L'onglet Avances et vitesses avec un foret du magasin d'exemple" width="100%">
</p>

<p align="center"><em>L'onglet Avances et vitesses ouvert avec `--tab calc` : la vitesse, l'avance, la plongée et la profondeur de passe pour un foret de 0,8 mm dans du FR4, avec la formule de chaque nombre et la note indiquant que la broche limite la vitesse.</em></p>

## ✨ Fonctionnalités

* **Une bibliothèque et une ligne de commande :** chaque commande de `eh3d-tools` est une fonction de la bibliothèque ; un autre programme de la suite peut l'appeler sans lancer de processus.
* **Tests avec entrées abîmées :** les tests fournissent aussi des fichiers vides, du bruit, des nombres énormes et des fichiers coupés, et aucun ne doit paniquer.
* **Sans deviner :** une valeur absurde est une erreur qui dit laquelle et pourquoi, jamais un résultat qui n'en a que l'air.
* **Limite de taille et écriture atomique des fichiers :** le fichier d'outils et la table CSV ne sont lus que s'ils ne dépassent pas `max_file_mib` de `tools.cfg` (16 Mio par défaut, de 1 à 1024), en ligne de commande et dans la fenêtre ; un fichier plus grand est refusé avec le code `file_too_large` et son nom, un fichier illisible avec `file_unreadable` et un fichier qui n'est pas du texte avec `file_not_text`, et rien n'est chargé. Le fichier d'outils et la table CSV sont écrits dans un fichier temporaire à côté du vrai puis renommés par-dessus, de sorte qu'une coupure ou un disque plein laisse l'ancien fichier intact (`file_unwritable` et le fichier temporaire est supprimé en cas d'échec) ; l'export CSV ne remplace toujours jamais un fichier sans l'accord de la personne.
* **Une modification à la fois :** une commande qui modifie un stock d'outils et l'enregistrement de la fenêtre tiennent un verrou depuis avant la lecture du fichier jusqu'après son écriture, de sorte que deux programmes sur le même stock ne perdent aucune modification ; un autre attend jusqu'à `lock_wait_s` de `tools.cfg` (5 secondes par défaut, de 0 à 60) puis est refusé avec le code `file_locked`. Le système libère le verrou quelle que soit la façon dont le programme se termine, il n'en reste donc aucun (le fichier vide `FILE.json.lock` demeure à côté du stock). La fenêtre refuse, avec `file_changed`, d'enregistrer par-dessus un stock qu'un autre programme a modifié depuis sa lecture.
* **Pas de code unsafe :** `#![forbid(unsafe_code)]` dans la bibliothèque et le programme.
* **Un magasin qui tient :** le numéro d'un outil retiré n'est jamais redonné (le magasin garde `next_id`), un id qui n'est pas un nombre entier est signalé comme tel, le CSV refuse du texte après un guillemet fermant, un texte qui commence comme une formule (`=`, `+`, `-`, `@`) est écrit comme texte pour que le tableur ne l'exécute pas, la matière a une limite, `--holes` est un nombre entier, une option inconnue est une erreur, et `calc` dit que le résultat pour une fraise en V ou un graveur n'est qu'un point de départ.
* **La largeur de coupe d'une fraise en V :** `eh3d-tools vbit --depth MM [--angle DEGRÉS] [--flat MM]` calcule `2 x profondeur x tan(angle / 2) + méplat` (une fraise de 60 degrés à 0,5 mm donne 0,5774 mm plus le méplat de 0,1 mm = 0,6774 mm) ; l'angle va de 10 à 170 degrés, la profondeur de 0 à 100 mm et le méplat de 0 à 5 mm, et ce qui n'est pas donné est la valeur de `tools.cfg`. `calc --depth MM` utilise cette largeur comme diamètre avec lequel une fraise en V ou un burin travaille dans les avances et vitesses, et le calculateur de la fenêtre a un champ pour la profondeur, montre la largeur de coupe et la formule avec ses nombres ; sans profondeur, les nombres sont ceux de toujours.
* **Remettre la fiche précédente :** `eh3d-tools restore FICHIER.json` remplace le fichier par `FICHIER.json.bak` (la fiche gardée par la dernière sauvegarde) après avoir vérifié que la copie se lit, garde le fichier remplacé sous `FICHIER.json.damaged` et avertit que ce qui a été enregistré après cette copie n'y figure pas ; la fenêtre a un bouton « Restaurer la copie » pour la même chose. Rien n'est jamais restauré tout seul. La sauvegarde précédente reste sous `FICHIER.json.bak.1`, et si la sauvegarde ne peut pas être écrite, rien n'est enregistré.
* **Lister, un outil en entier, remplacer, retirer et les sommes :** `eh3d-tools list FICHIER.json [--kind TYPE] [--worn] [--sort id|name|wear]` n'affiche qu'un type ou que les outils usés, par numéro, par nom ou les plus usés d'abord (et dit `no tool matches` quand aucun ne convient) ; `show FICHIER.json ID` affiche toutes les valeurs d'un outil et ce qui reste avant chaque limite ; `replace FICHIER.json ID` met un outil neuf à la place d'un outil usé (les compteurs repartent à zéro, le reste est conservé et l'outillage précédent est gardé en `.bak`) ; `remove FICHIER.json ID` retire un outil (son numéro n'est pas redonné) ; `stats FICHIER.json` additionne par type les outils, les heures, les mètres, les trous et les outils à remplacer. Chacune est une fonction de la bibliothèque (`Crib::select`, `Tool::remaining`, `Crib::replace_tool`, `Crib::summary`).
* **Feuilles de pochoir, un contrôle du magasin et un profil de coupe :** `add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]` garde une feuille à côté des outils (son matériau, son épaisseur, de combien chaque ouverture est réduite de chaque côté, le trait de coupe du faisceau, et le rapport d'aspect et le rapport de surface minimaux d'une ouverture, 0 pour aucune limite) ; `list-sheets`, `remove-sheet`, `export-sheets-csv` et `import-sheets-csv` les gèrent. La table des outils garde ses colonnes et ne contient aucune feuille, de sorte qu'un programme qui la lit la lit comme avant ; les feuilles ont une table à part dont le `kind` est toujours `sheet`, et un magasin qui a des feuilles est écrit au format 2, qu'un programme ne connaissant que le format 1 refuse au lieu de perdre les feuilles. `check FILE.json [--needs TABLE.csv]` vérifie que chaque outil (par nom et diamètre) et chaque feuille (par nom et épaisseur) dont un travail a besoin, écrit comme une table aux colonnes `name,kind,size_mm`, est dans le magasin et que le magasin est cohérent avec lui-même, et se termine par le code de sortie 1 s'il n'est pas réussi ou si un fichier est illisible, et par 2 pour une erreur dans ce qui était demandé. `max_csv_rows` et `check_tolerance_mm` de `tools.cfg` bornent les tables et les tailles, et une ligne fausse est désignée par son numéro. `profile FILE.json ID MATERIAL_ID`, dans une version compilée avec `--features common-machining`, lit le point de départ d'un outil dans un matériau depuis la base d'usinage d'EH3D-COMMON et dit d'abord que les valeurs n'ont pas été essayées sur une machine. Un tableau des besoins sans aucune ligne ne peut pas réussir : `check` écrit `CHECK=INCONCLUSIVE` et se termine par 1 ; `inconclusive_exit_zero = yes` dans `tools.cfg` le termine avec 0, et la sortie le dit toujours.
* La fenêtre a une page pour le profil 2D de l'outil choisi (saisi en points de rayon et de hauteur, ou la forme de son type, dessiné à mesure), une pour les feuilles de pochoir et une pour la vérification de l'outillage ; la commande `outline FILE.json ID` affiche, écrit (`--points`, `--default`) ou retire (`--clear`) le même profil. Un profil est un dessin écrit par quelqu'un ou la forme d'un type d'outil, pas une mesure de l'outil, et personne n'a regardé ces pages sur un écran.
* **Tables d'autres programmes et durée de vie d'un outil :** `export-tools` et `import-tools` écrivent et lisent la table d'outils de LinuxCNC (`linuxcnc`), la liste d'outils d'un fichier de perçage Excellon (`excellon`) et `phoenix-cnc-tools.txt` (`phoenix`) ; un import ajoute des outils et n'en remplace aucun, ce que le fichier ne dit pas est noté comme supposé et rien n'est marqué comme vérifié. `catalog-export` et `catalog-import` partagent des outils avec le catalogue commun de la suite (`eh3d-tools` d'EH3D-COMMON), vide au départ. Un outil peut avoir une limite d'heures, de trous et de mètres et son propre avertissement (50 à 99 % d'une limite, 90 par défaut), avec `add` ou `limits`, et `replace --note` conserve ce que disaient les compteurs. Les raisons d'une ligne écartée et `help exchange` et `help life` existent dans les huit langues. Vérifié par des tests seulement : aucune table n'a été chargée dans LinuxCNC ni dans une perceuse.
* **Le profil 2D d'un outil** (`src/outline.rs`) : le demi-contour de l'extrémité de coupe, de la pointe vers le haut, est gardé dans le magasin sous la clé `profile_2d` de l'outil (une liste de paires `[radius_mm, z_mm]`) et un programme qui ne le connaît pas le conserve tel quel. `default_for` donne la forme que l'on prête à un type d'outil (un foret à pointe de 118 degrés, une fraise plate, une fraise en V avec son angle) ; un profil qui ne convient pas à l'outil, qui descend ou qui a plus de 64 points est refusé. C'est la forme du type et non une mesure de l'outil.

## 🔒 Sécurité et protection

| Menace | Défense |
|---|---|
| Un fichier abîmé, coupé ou vide | pas de panique : les tests coupent une entrée valide à chaque position et fournissent du bruit |
| Un nombre absurde (négatif, non fini, démesuré) | refusé avec une erreur qui nomme la valeur ; rien n'est arrondi en quelque chose de plausible |
| Usage non sûr de la mémoire | Rust sûr et simple avec `forbid(unsafe_code)` |

**Ce qui n'est pas défendu :** un résultat produit sans erreur n'est pas un résultat vérifié. Rien ici ne connaît les limites d'une machine et le programme n'a pas eu de revue indépendante. Signalez une vulnérabilité en privé (voir [SECURITY.md](SECURITY.md)).

## 🔌 Interfaces

La bibliothèque est `eh3d_tool_manager` (`use eh3d_tool_manager::...`) ; la ligne de commande est `eh3d-tools`. Les commandes sont celles-ci ; chacune affiche son résultat sur la sortie standard et signale une erreur sur la sortie d'erreur avec un code de sortie non nul. Rien ne passe par le réseau sauf si le mode serveur est demandé (voir Configuration).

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

## ⚙️ Configuration

Le fichier de configuration est `tools.cfg` dans le dossier du programme (la variable `EH3D_TOOLS_DIR`, ou `%APPDATA%\eh3d-tools` sous Windows, ou `~/.config/eh3d-tools` ailleurs), lu par la fenêtre et par la commande `calc` : la langue et la taille de la fenêtre, le fichier de l'outillage, la vitesse de broche avec laquelle le calculateur démarre et chaque nombre avec lequel les avances et vitesses sont calculées (la vitesse de coupe et l'avance par dent de chaque matériau, les facteurs de la plongée et de la profondeur de passe, et `v_bit_angle_deg` et `v_bit_flat_mm`, l'angle (de 10 à 170 degrés, 60 par défaut) et la largeur du méplat de la pointe (de 0 à 5 mm, 0,1 par défaut) avec lesquels une fraise en V est calculée) sont des lignes `clé = valeur`, avec leurs limites vérifiées et une mauvaise ligne nommée dans l'erreur. `tools.cfg.example` liste chaque clé avec sa valeur par défaut. En dehors de cela, ce que la personne choisit est donné en arguments de la ligne de commande (voir Interfaces) et chaque valeur par défaut est écrite dans l'aide de la commande (`eh3d-tools help`). Les limites d'une valeur sont des constantes nommées dans le code, couvertes par des tests.

**Mode serveur.** `push` conserve la table des outils sur le serveur EH3D comme nouvelle révision d'un projet (`tool-crib` par défaut, `--name` en choisit un autre), `pull` relit la dernière révision dans un fichier (un fichier différent est conservé sans `--force`, et son ancienne copie reste en `.bak`) et `history` liste les révisions, pour que la table des outils soit la même sur chaque ordinateur de l'atelier. La liaison est le client unique de la suite (`eh3d-serverclient` d'EH3D-COMMON) et ses clés se trouvent dans le fichier de réglages : `server_address` (`host:port` ; vide signifie désactivé), `server_token` (en écriture seule, jamais affiché), `server_machine`, `server_timeout_s` (1 à 120, 15 par défaut), `server_retries` (0 à 5, 2 par défaut), `server_mdns` (`off` par défaut) et `server_max_answer_mib` (1 à 256, 8 par défaut). Les refus du serveur sont expliqués par leur code dans la langue du système. `eh3d-tools server status` affiche les réglages (le jeton sous la forme `***`) et la réponse du serveur. Rien n'est envoyé sans adresse et le travail local ne dépend jamais du serveur.

## 🚀 Démarrage rapide

Il faut une chaîne d'outils Rust stable (1.95 ou plus récente).

```bash
cargo build --release
cargo test
cargo run --release -- calc drill 0.8 fr4 24000
# la fenêtre (demande la fonctionnalité gui)
cargo build --release --features gui
cargo run --release --features gui --bin eh3d-tools-gui
cargo run --release --features gui --bin eh3d-tools-gui -- --shot screen.png --open examples/crib.json   # a picture of the window
```

Pour prendre une capture de la fenêtre sans l'ouvrir à la main, lancez-la avec `--shot FICHIER.png` (aussi `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--tab tools|calc|profile|sheets|check`, `--open FILE`, `--replace`) : elle s'ouvre à cette taille, enregistre le PNG, ne garde aucun réglage et se ferme toute seule (code de sortie 0 si le fichier a été écrit, 1 sinon, 2 si les arguments sont erronés).

## 🧪 Tests

La suite compte 353 tests (`cargo test` + `cargo test --features common-machining`, exécutés sous Windows et Linux dans le CI). Ils vérifient les cas normaux, les cas limites et les entrées abîmées : fichiers vides, bruit et fichiers coupés ne font jamais paniquer. Le CI exécute aussi `cargo fmt --check`, `cargo clippy` (aussi avec `--features gui`) avec les avertissements comme erreurs et `python -I tools/ci_validate.py`.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et `eh3d.project.json` ; chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent le programme, `test.bat` / `test.sh` lancent les tests et `run.bat` / `run.sh` l'exécutent avec un exemple. Les versions sont publiées sur GitHub.

### Téléchargements

Chaque version contient le programme en ligne de commande et la fenêtre pour Windows (64 et 32 bits), Linux (64 bits) et macOS (Apple silicon et Intel), sous la forme `<nom>-<version>-<système>.zip` (Windows) ou `.tar.gz` avec les deux programmes, la licence, le readme, l'icône et `tools.cfg.example`. Les fichiers sont construits par GitHub Actions listés avec leur SHA-256 dans `eh3d-release.json` et signés avec la clé d'EH3D (le fichier `.sig` à côté de chacun). Pour vérifier un téléchargement, comparez son empreinte avec le fichier `.sha256` voisin (`sha256sum -c`). Chaque version a aussi un fichier `SHA256SUMS` avec le SHA-256 de tous ses fichiers (`sha256sum -c --ignore-missing SHA256SUMS`) ; les versions publiées avant l'ajout de ce fichier ne l'ont pas.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-TOOL-MANAGER" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-TOOL-MANAGER/
├── src/
│   ├── browse.rs                                la liste de fichiers de la fenêtre qui choisit un fichier
│   ├── calc.rs                                  une partie de la logique
│   ├── check.rs                                 le contrôle : les outils et feuilles d'un travail sont dans le magasin
│   ├── cli_args.rs                              les arguments de la ligne de commande, lus strictement
│   ├── csv.rs                                   une partie de la logique
│   ├── exchange.rs                              les tables d'autres programmes et le catalogue commun de la suite
│   ├── files.rs                                 fichiers lus avec limite de taille, écrits par un temporaire
│   ├── gui.rs                                   la fenêtre (egui, avec la fonctionnalité gui) : dessine l'état et transmet ce que fait la personne
│   ├── gui_main.rs                              la fenêtre comme programme à part, sans console sous Windows
│   ├── lang.rs                                  les mots de la fenêtre dans les huit langues
│   ├── lib.rs                                   la bibliothèque : ce que chaque commande utilise
│   ├── main.rs                                  la ligne de commande
│   ├── model.rs                                 une partie de la logique
│   ├── outline.rs                               le profil 2D d'un outil : son demi-contour, gardé dans le magasin
│   ├── pages.rs                                 les pages du profil, des feuilles et de la vérification, sans écran
│   ├── profile.rs                               le profil de coupe d'un outil dans un matériau (feature common-machining)
│   ├── server.rs                                le mode serveur : le résultat du programme conservé sur le serveur EH3D comme artefact
│   ├── settings.rs                              les réglages de tools.cfg : langue, taille de la fenêtre, fichier de l'outillage et nombres du calcul
│   ├── sheet.rs                                 une feuille de pochoir : épaisseur, réduction, trait de coupe et rapports
│   ├── shot.rs                                  le mode capture de la fenêtre (--shot) : ses arguments, lus et vérifiés sans écran
│   ├── store.rs                                 une partie de la logique
│   ├── sync.rs                                  le magasin d'outils sur le serveur EH3D : une révision du projet à chaque envoi
│   └── window.rs                                l'état de la fenêtre sans écran : l'outillage, le formulaire, les filtres et le calculateur
├── tests/
│   ├── crib.rs                                  tests de la bibliothèque et de la ligne de commande
│   ├── files.rs                                 tests de la limite de taille et de l'écriture atomique des fichiers
│   ├── pages.rs                                 tests de ces pages et de la commande outline
│   ├── shot_sample.rs                           tests de la boîte à outils d'exemple et de la fenêtre d'une capture
│   ├── vbit.rs                                  tests de la largeur de coupe d'une fraise en V : la commande, la profondeur dans calc et les réglages
│   ├── check.rs                                 tests du contrôle, de ses codes de sortie et des commandes de feuilles
│   ├── fuzz.rs                                  un fuzz à graine fixe des lecteurs de tables et de magasin
│   ├── outline.rs                               tests du profil 2D : gardé, relu, refusé et hostile
│   ├── profile.rs                               tests du profil de coupe (feature common-machining)
│   ├── sheets.rs                                tests des feuilles : modèle, JSON, table et limites de lecture
│   ├── cam_tables.rs                            tests des colonnes que d'autres programmes lisent dans les deux tables
│   ├── exchange.rs                              tests des tables d'autres programmes et du catalogue commun
│   ├── life.rs                                  tests des limites, de l'avertissement et des remplacements
│   ├── reqs.rs                                  tests du registre des exigences
│   ├── behaviour.rs                             tests de la bibliothèque au bord exact de chaque règle : la coupe, l'usure, le contrôle et les feuilles
│   ├── more.rs                                  autres tests : les types, les seuils d'usure et l'usage enregistré
│   └── readme.rs                                tests qui exécutent ce que promettent le README et les scripts run
├── examples/
│   └── crib.json                                un exemple pour essayer le programme
├── docs/
│   ├── architecture.json                        données de l'image d'Architecture
│   ├── NOT_YET.md                               de bonnes idées hors de cette version, avec pourquoi et quand
│   ├── REQUIREMENTS.md                          le registre des exigences : état, preuve et test de chacune
│   ├── SCOPE.md                                 à quoi il sert, ce qu'il ne fera pas et ce qu'il ne décide jamais
│   ├── STATUS.md                                ce qui existe, ce qui manque et ce qui reste ouvert
│   ├── THREAT_MODEL.md                          le modèle de menaces : ce qui est protégé, ce dont on se méfie
│   ├── structure.json                           données de l'image de Structure
│   └── THIRD_PARTY_NOTICES                      les mentions des tiers : les crates avec lesquelles le programme est construit et leurs licences
├── tools/                                       contrôle de la CI et du README et outils d'images
├── images/                                      bannière et images d'Architecture et de Structure du dépôt
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── eh3d.project.json                            manifeste : version, rôle, maturité et commande de compilation
├── Cargo.toml Cargo.lock                        le workspace et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       signaler une vulnérabilité et poser des questions
├── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   contribuer, code de conduite et licence
└── tools.cfg.example                            tous les réglages de tools.cfg avec leur valeur par défaut
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* La fenêtre est écrite et sa logique est testée, mais elle n'a pas encore été regardée sur un écran.
* La fenêtre a une boîte de dialogue pour choisir le fichier de l'outillage et le tableau CSV (`src/browse.rs`) ; sa logique est testée sans écran et personne ne l'a vue sur un écran.
* Il n'a été essayé ni sur une machine ni avec une collection de fichiers réels, et n'a pas eu de revue indépendante.
* Le magasin est un fichier JSON, pas une base de données ; les avances et vitesses sont des points de départ tirés de valeurs typiques, non vérifiés sur une machine ; les programmes de la suite ne lisent pas encore le magasin.

**Ensuite**

* Faire lire le magasin par DRILLPRO, ROUTEPRO et les programmes CAM au lieu de leurs tables propres, et ajouter le profil 2D de chaque outil.
* Regarder la fenêtre sur un écran de chaque système et ajuster ce qui est trouvé.
* L'essayer avec des fichiers réels et avec les autres programmes de la suite.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): le conteneur de projet et les types partagés de la suite
* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): le programme de perçage
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO): le programme de fraisage de contour
* [EH3D-ISOCAM](https://github.com/JuanenRac/EH3D-ISOCAM): le fraisage d'isolation du cuivre
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): la gravure et la découpe laser
* [EH3D-PHOENIX-PNP](https://github.com/JuanenRac/EH3D-PHOENIX-PNP): l'assemblage pick and place
* [EH3D-SUITE-LAUNCHER](https://github.com/JuanenRac/EH3D-SUITE-LAUNCHER): le centre qui trouve et lance les programmes de la suite

## 📚 Documentation

* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Modèle de menaces](docs/THREAT_MODEL.md) : ce que le programme protège, ce dont il se méfie et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.
* [Données d'architecture et de structure](docs/architecture.json) : les données qui servent à dessiner les deux images.
* [Mentions des tiers](docs/THIRD_PARTY_NOTICES) : les crates avec lesquelles le programme est construit, leurs licences et leurs mentions de droit d'auteur.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées depuis `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
