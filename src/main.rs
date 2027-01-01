// =============================================================================
// EH3D-TOOL-MANAGER - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-TOOL-MANAGER - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

mod cli_args;

use eh3d_tool_manager::calc::{feeds_speeds_traced_at, v_bit_width_mm, Material};
use eh3d_tool_manager::check;
use eh3d_tool_manager::lang::{fill, Lang, Msg};
use eh3d_tool_manager::model::{Crib, Kind, Selection, Sort, Tool, Wear};
use eh3d_tool_manager::settings::{data_dir, Settings};
use eh3d_tool_manager::sheet::Sheet;
use eh3d_tool_manager::{csv, exchange, files, server, store, sync};
use eh3d_tool_manager::{outline, pages};
use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

const HELP: &str = "eh3d-tools: the tool crib of the EH3D Fabrication Suite

  eh3d-tools init FILE.json
  eh3d-tools add FILE.json NAME KIND DIAMETER_MM [--flutes N] [--angle DEG] [--max-hours H] [--max-holes N] [--max-meters M] [--warn PERCENT]
  eh3d-tools limits FILE.json ID [--max-hours H] [--max-meters M] [--max-holes N] [--warn PERCENT]   the limits of a tool (0 is none) and the percent of a limit it warns at (50 to 99; 0 is 90)
  eh3d-tools list FILE.json [--kind KIND] [--worn] [--sort id|name|wear]
  eh3d-tools show FILE.json ID              every value of a tool and what is left before its limits
  eh3d-tools use FILE.json ID [--hours H] [--meters M] [--holes N]
  eh3d-tools replace FILE.json ID [--note TEXT]   a new tool in the place of a worn one: the counters go back to zero and what they said is kept (show lists it)
  eh3d-tools remove FILE.json ID            take a tool out of the crib (its number is never given again)
  eh3d-tools wear FILE.json                 the tools that are worn or about to be
  eh3d-tools stats FILE.json                what the tools add up to, by kind
  eh3d-tools export-csv FILE.json
  eh3d-tools import-csv FILE.json TABLE.csv            the tools of the table replace the tools; the sheets of the crib stay
                                                       (refused if limits or history of a tool would be lost, unless --lose-kept)
  eh3d-tools export-tools FILE.json FORMAT [--units mm|in] [--out NEWFILE]   the tools as a linuxcnc tool table, an excellon tool list (drills) or phoenix-cnc-tools.txt (phoenix)
  eh3d-tools import-tools FILE.json FORMAT TABLE [--kind KIND] [--angle DEG] [--units mm|in]   add the tools of such a file (none is replaced; linuxcnc and phoenix need --kind)
  eh3d-tools catalog-export FILE.json CATALOG.json   add the tools of the crib to a common catalog of the suite (made when it is not there)
  eh3d-tools catalog-import FILE.json CATALOG.json   add the tools of a common catalog to the crib
  eh3d-tools help exchange|life               these commands explained in the language of tools.cfg or of the system
  eh3d-tools add-sheet FILE.json NAME MATERIAL THICKNESS_MM [--reduction MM] [--kerf MM] [--min-aspect R] [--min-area R]
                                            a sheet of stencil material: the reduction of each aperture on each side, the kerf of the beam (0 takes it from a laser tool) and the least ratios (0 is no limit)
  eh3d-tools list-sheets FILE.json
  eh3d-tools remove-sheet FILE.json ID      take a sheet out (its number is never given again)
  eh3d-tools export-sheets-csv FILE.json    the sheets as a table (kind is always sheet); the table of the tools does not change
  eh3d-tools import-sheets-csv FILE.json TABLE.csv   the sheets of the table replace the sheets; the tools stay
  eh3d-tools check FILE.json [--needs TABLE.csv]   the tools and sheets a job needs are in the crib (the table has the columns name,kind,size_mm) and the crib agrees with itself; ends with the code 1 when it does not, or when the table has no row (inconclusive)
  eh3d-tools outline FILE.json ID [--points \"R Z;R Z;...\" | --default | --clear]   the 2D profile of a tool (radius and height from the tip up); with no option it shows the one that is kept
  eh3d-tools profile FILE.json ID MATERIAL_ID   the cutting profile of a tool in a material of the machining database (only in a build with --features common-machining); profile --materials lists them
  eh3d-tools restore FILE.json               put back FILE.json.bak (kept by the last save); the file it replaces is kept as FILE.json.damaged
  eh3d-tools calc KIND DIAMETER_MM MATERIAL MAX_RPM [--flutes N] [--angle DEG] [--depth MM]
  eh3d-tools vbit --depth MM [--angle DEG] [--flat MM]     the width of the cut of a V-bit at a depth
  eh3d-tools push FILE.json [--name NAME]     keep the crib on the EH3D server as a new revision of the project NAME (tool-crib by default); refused unless FILE.json starts from the last revision (pull first)
  eh3d-tools pull FILE.json [--name NAME] [--force]   read the last revision of the project back into FILE.json (a file that differs is kept unless --force; the old copy is kept as FILE.json.bak; the revision it starts from is noted in FILE.json.sync)
  eh3d-tools history [--name NAME]            the revisions of the project, the oldest first
  eh3d-tools server [status]                  the link to the EH3D server (server_address, server_token, server_machine, server_timeout_s, server_retries, server_mdns and server_max_answer_mib of tools.cfg) and what the server answers

KIND: drill, end-mill, v-bit, engraver, laser, nozzle. MATERIAL: fr4, aluminium, acrylic, wood, brass.
Exit codes: 0 done, 1 a check that was not passed or a file that cannot be read or written, 2 a mistake in what was asked (an unknown command or option, a value that does not make sense or something a command needs that is missing).
vbit works out 2 x depth x tan(angle / 2) + flat (the angle is 10 to 170 degrees, 60 and the flat 0.1 mm by default, both set in tools.cfg); calc --depth uses that width as the diameter a V-bit or an engraver works with.
The feeds and speeds are starting points to try on a scrap board, not a promise. The numbers they are worked out with can be changed in tools.cfg (see tools.cfg.example).";

fn flag(args: &mut Vec<String>, name: &str) -> Result<Option<f64>, String> {
    cli_args::flag(args, name)?
        .map(|value| cli_args::num(&value, name))
        .transpose()
}

/// A flag that takes a whole number of 0 or more (`--flutes 2.9` or `--max-holes -5` are errors).
fn whole_flag(args: &mut Vec<String>, name: &str) -> Result<Option<u64>, String> {
    cli_args::flag(args, name)?
        .map(|value| {
            value
                .parse::<u64>()
                .map_err(|_| format!("{name} '{value}' is not a whole number of 0 or more"))
        })
        .transpose()
}

/// One line of a list of tools; the figures that nobody typed are named at its end.
fn line(t: &Tool) -> String {
    let assumed = t.assumed();
    let mark = if assumed.is_empty() {
        String::new()
    } else {
        format!("  assumed: {}", assumed.join(", "))
    };
    format!(
        "{:>3}  {:<24} {:<9} {:>6.3} mm  {:>2} flutes  {:>7.1} h  {:>7} holes  {}{mark}",
        t.id,
        t.name,
        t.kind.key(),
        t.diameter_mm,
        t.flutes,
        t.hours,
        t.holes,
        describe(t.wear())
    )
}

/// Every value of a tool, one to a line, and what is left before each of its limits.
fn detail(t: &Tool) -> String {
    let left = t.remaining();
    let hours = match left.hours {
        Some(h) => format!("{} h ({h:.1} h left)", t.max_hours),
        None => "no limit".to_string(),
    };
    let holes = match left.holes {
        Some(h) => format!("{} ({h} left)", t.max_holes),
        None => "no limit".to_string(),
    };
    let mut life = String::new();
    if let Some(m) = left.meters {
        life.push_str(&format!(
            "\n  metre limit {} m ({m:.1} m left)",
            t.max_meters
        ));
    }
    if t.warn_percent != 0 {
        life.push_str(&format!("\n  warns at    {} %", t.warn_percent));
    }
    if t.replaced_count > 0 {
        life.push_str(&format!("\n  replaced    {} times", t.replaced_count));
        for r in &t.replacements {
            life.push_str(&format!(
                "\n    after {:.1} h, {:.1} m, {} holes{}{}",
                r.hours,
                r.meters,
                r.holes,
                if r.note.is_empty() { "" } else { ": " },
                r.note
            ));
        }
    }
    let names = t.assumed().join(", ");
    let assumed = if names.is_empty() {
        String::new()
    } else {
        format!("\n  assumed     {names} (defaults nobody typed, check them)")
    };
    let angle = t
        .tip_angle_deg
        .map(|a| format!("  tip angle   {a} degrees\n"))
        .unwrap_or_default();
    format!(
        "tool {}: {}\n  kind        {}\n  diameter    {} mm\n  flutes      {}\n  length      {} mm\n{angle}  shank       {} mm\n  material    {}\n  used        {:.1} h, {:.1} m, {} holes\n  hour limit  {hours}\n  hole limit  {holes}{life}\n  wear        {}{assumed}",
        t.id,
        t.name,
        t.kind.key(),
        t.diameter_mm,
        t.flutes,
        t.length_mm,
        t.shank_mm,
        t.material,
        t.hours,
        t.meters,
        t.holes,
        describe(t.wear())
    )
}

/// The number of a tool given as a word of the command line.
fn tool_number(text: &str) -> Result<u32, String> {
    text.parse::<u32>()
        .map_err(|_| format!("'{text}' is not a tool number"))
}

fn describe(w: Wear) -> String {
    match w {
        Wear::Good(f) => format!("good ({:.0} %)", f * 100.0),
        Wear::Soon(f) => format!("replace soon ({:.0} %)", f * 100.0),
        Wear::Replace => "REPLACE".to_string(),
    }
}

/// The largest crib or CSV file that is read: `max_file_mib` of `tools.cfg`.
fn max_mib() -> Result<u64, String> {
    Ok(Settings::load(&data_dir())?.max_file_mib)
}

/// The most rows read from a CSV table: `max_csv_rows` of `tools.cfg`.
fn max_rows() -> Result<usize, String> {
    Ok(Settings::load(&data_dir())?.max_csv_rows)
}

/// One line of a list of sheets.
/// The right to change the file, waited for as long as `lock_wait_s` of `tools.cfg` says. It is held from before the file is read until it is written.
fn editing(file: &Path) -> Result<files::EditLock, String> {
    let wait = Settings::load(&data_dir())?.lock_wait_s;
    files::lock_for_edit(file, Duration::from_secs(u64::from(wait)))
}

/// The same for a command that changes a crib that must be there: nothing is made beside a file that does not exist.
fn editing_existing(file: &Path) -> Result<files::EditLock, String> {
    std::fs::metadata(file)
        .map_err(|e| format!("{}: {}: {e}", files::UNREADABLE, file.display()))?;
    editing(file)
}

fn sheet_line(s: &Sheet) -> String {
    format!(
        "{:>3}  {:<24} {:<12} {:>6.3} mm  reduction {} mm  kerf {} mm  aspect >= {}  area >= {}",
        s.id,
        s.name,
        s.material,
        s.thickness_mm,
        s.reduction_mm,
        s.kerf_mm,
        s.min_aspect_ratio,
        s.min_area_ratio
    )
}

/// `outline FILE ID`: shows, writes or takes out the 2D profile of a tool.
fn outline_command(mut args: Vec<String>) -> Result<(), String> {
    let points = cli_args::flag(&mut args, "--points")?;
    let default = cli_args::switch(&mut args, "--default");
    let clear = cli_args::switch(&mut args, "--clear");
    if args.len() < 2 {
        return Err("outline needs a file and the number of a tool".into());
    }
    cli_args::finish(&args, 2)?;
    if usize::from(points.is_some()) + usize::from(default) + usize::from(clear) > 1 {
        return Err("outline takes one of --points, --default and --clear (see help)".into());
    }
    let id = args[1]
        .parse::<u32>()
        .map_err(|_| format!("the number '{}' is not a number of a tool", args[1]))?;
    let typed = points.as_deref().map(pages::parse_points).transpose()?;
    let file = Path::new(&args[0]);
    let changes = typed.is_some() || default || clear;
    let _held = if changes {
        Some(editing_existing(file)?)
    } else {
        None
    };
    let mut crib = store::load_with_limit(file, max_mib()?)?;
    let tool = crib
        .tools
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("there is no tool {id}"))?;
    if clear {
        if !outline::clear(tool) {
            println!("tool {id} has no profile");
            return Ok(());
        }
    } else if default {
        let shape = outline::default_for(tool)?;
        outline::set(tool, &shape)?;
    } else if let Some(shape) = typed {
        outline::set(tool, &shape)?;
    }
    let kept = outline::get(tool)?;
    if changes {
        store::save(&crib, file)?;
    }
    match kept {
        Some(shape) => println!("{}", pages::points_text(&shape)),
        None => println!("tool {id} has no profile"),
    }
    Ok(())
}

/// The cutting profile of a tool in a material of the machining database.
#[cfg(feature = "common-machining")]
fn profile_command(mut args: Vec<String>) -> Result<(), String> {
    use eh3d_tool_manager::profile;
    let db = profile::database()?;
    if cli_args::switch(&mut args, "--materials") {
        cli_args::finish(&args, 0)?;
        for id in profile::material_ids(&db) {
            println!("{id}");
        }
        return Ok(());
    }
    if args.len() < 3 {
        return Err("profile needs a file, a tool number and a material (or --materials)".into());
    }
    cli_args::finish(&args, 3)?;
    let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
    let id = tool_number(&args[1])?;
    let tool = crib
        .get(id)
        .ok_or_else(|| format!("there is no tool {id}"))?;
    let p = profile::cut_profile(&db, tool, &args[2])?;
    print!("{}", profile::describe(tool, &p));
    Ok(())
}

#[cfg(not(feature = "common-machining"))]
fn profile_command(_args: Vec<String>) -> Result<(), String> {
    Err("profile needs a build with the feature common-machining (cargo build --features common-machining), which reads the machining database of EH3D-COMMON".into())
}

/// The link to the EH3D server from `tools.cfg`, with an address and a token.
fn link() -> Result<eh3d_serverclient::Settings, String> {
    let settings = Settings::load(&data_dir())?.server;
    server::require(&settings)?;
    Ok(settings)
}

/// The language of the messages: the one of `tools.cfg`, or else the one of the system.
fn language() -> Result<Lang, String> {
    Ok(Settings::load(&data_dir())?
        .language
        .unwrap_or_else(Lang::from_env))
}

/// The same language for the messages of the link to the server, whose library has its own list.
fn server_language() -> Result<eh3d_serverclient::Lang, String> {
    let code = language()?.code();
    Ok(eh3d_serverclient::Lang::from_tag(code).unwrap_or(eh3d_serverclient::Lang::En))
}

/// A reason that stops a whole table: what the person has to add ends with the code 2.
fn refused(file: &str, reason: &exchange::Reason, lang: Lang) -> String {
    use exchange::Reason;
    let usage = matches!(
        reason,
        Reason::NoUnits | Reason::UnitsConflict | Reason::NeedsKind | Reason::NeedsAngle
    );
    format!(
        "{file}: {}{}",
        reason.text(lang),
        if usage { " (see help)" } else { "" }
    )
}

/// Adds the tools of `parsed` to the crib of `file` (which keeps its previous copy) and says what was done.
fn add_parsed(file: &str, parsed: exchange::Parsed, lang: Lang) -> Result<(), String> {
    let target = Path::new(file);
    let _held = editing_existing(target)?;
    let mut crib = store::load_with_limit(target, max_mib()?)?;
    let done = exchange::add_to(&mut crib, parsed);
    for (line, reason) in &done.skipped {
        eprintln!(
            "{}",
            fill(
                Msg::ExLineSkipped.tr(lang),
                &[line.to_string().as_str(), reason.text(lang).as_str()]
            )
        );
    }
    if !done.ids.is_empty() {
        store::save(&crib, target)?;
    }
    for (was, is) in &done.renumbered {
        println!(
            "{}",
            fill(
                Msg::ExRenumbered.tr(lang),
                &[was.to_string().as_str(), is.to_string().as_str()]
            )
        );
    }
    let count = fill(
        Msg::ExImported.tr(lang),
        &[
            done.ids.len().to_string().as_str(),
            done.skipped.len().to_string().as_str(),
        ],
    );
    // nothing added because everything was there already is not a failure
    let failed = done.ids.is_empty()
        && !done
            .skipped
            .iter()
            .all(|(_, r)| *r == exchange::Reason::SameTool);
    if failed {
        return Err(count);
    }
    println!("{count}");
    if !done.ids.is_empty() {
        println!("{}", Msg::ExAssumed.tr(lang));
    }
    Ok(())
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    if args.len() == 2 && args[0] == "help" {
        let topic = match args[1].as_str() {
            "exchange" => Msg::HelpExchange,
            "life" => Msg::HelpLife,
            other => return Err(format!("help {other}: unknown (exchange or life)")),
        };
        println!("{}", topic.tr(language()?));
        return Ok(());
    }
    if args.is_empty() || args[0] == "help" || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = args.remove(0);
    let need = |args: &Vec<String>, n: usize, what: &str| -> Result<(), String> {
        if args.len() < n {
            Err(format!("{cmd} needs {what}"))
        } else {
            Ok(())
        }
    };
    match cmd.as_str() {
        "server" => {
            cli_args::finish(&args, 1)?;
            match args.first().map(String::as_str) {
                Some("status") | None => {}
                Some(other) => return Err(format!("server {other}: unknown (use: server status)")),
            }
            print!(
                "{}",
                server::status_report(Settings::load(&data_dir())?.server)?
            );
            Ok(())
        }
        "push" => {
            let name = cli_args::flag(&mut args, "--name")?
                .unwrap_or_else(|| sync::DEFAULT_NAME.to_string());
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let file = Path::new(&args[0]);
            // held until the revision is noted: a pull in between would leave the note of one copy beside the tools of another
            let _held = editing_existing(file)?;
            let crib = store::load_with_limit(file, max_mib()?)?;
            let mut client = server::connect(link()?);
            let done = sync::push(
                &mut client,
                &name,
                store::to_json(&crib).as_bytes(),
                sync::read_base(file).as_ref(),
                server_language()?,
            )?;
            sync::write_base(
                file,
                &sync::Base {
                    project_id: done.project_id.clone(),
                    revision: done.revision,
                },
            )?;
            println!(
                "pushed {} tools to the project '{}' of the server: revision {}{} (artifact {})",
                crib.tools.len(),
                name.trim(),
                done.revision,
                if done.created { ", new project" } else { "" },
                done.artifact_id
            );
            Ok(())
        }
        "pull" => {
            let name = cli_args::flag(&mut args, "--name")?
                .unwrap_or_else(|| sync::DEFAULT_NAME.to_string());
            let force = cli_args::switch(&mut args, "--force");
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let file = Path::new(&args[0]);
            let mut client = server::connect(link()?);
            let got = sync::pull(&mut client, &name, server_language()?)?;
            let crib = store::from_json(&got.text).map_err(|e| {
                format!(
                    "revision {} of '{}' is not a crib: {e}",
                    got.revision,
                    name.trim()
                )
            })?;
            let base = sync::Base {
                project_id: got.project_id.clone(),
                revision: got.revision,
            };
            let _held = editing(file)?;
            if file.exists() && !force {
                let same = store::load_with_limit(file, max_mib()?)
                    .map(|local| store::to_json(&local) == store::to_json(&crib))
                    .unwrap_or(false);
                if same {
                    sync::write_base(file, &base)?;
                    println!(
                        "{} is already revision {} of '{}'",
                        args[0],
                        got.revision,
                        name.trim()
                    );
                    return Ok(());
                }
                return Err(format!(
                    "{}: already exists and differs from revision {}; use --force to replace it (the old copy is kept as {}.bak)",
                    args[0], got.revision, args[0]
                ));
            }
            store::save(&crib, file)?;
            sync::write_base(file, &base)?;
            println!(
                "pulled revision {} of '{}' ({} tools) into {}",
                got.revision,
                name.trim(),
                crib.tools.len(),
                args[0]
            );
            Ok(())
        }
        "history" => {
            let name = cli_args::flag(&mut args, "--name")?
                .unwrap_or_else(|| sync::DEFAULT_NAME.to_string());
            cli_args::finish(&args, 0)?;
            let mut client = server::connect(link()?);
            let revisions = sync::history(&mut client, &name, server_language()?)?;
            if revisions.is_empty() {
                println!("the project '{}' has no revision yet", name.trim());
            }
            for r in revisions {
                println!(
                    "revision {}  artifact {}  by {}",
                    r.number, r.artifact_id, r.by
                );
            }
            Ok(())
        }
        "init" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let _held = editing(Path::new(&args[0]))?;
            if Path::new(&args[0]).exists() {
                return Err(format!(
                    "{}: already exists; nothing was overwritten",
                    args[0]
                ));
            }
            store::save(&Crib::default(), Path::new(&args[0]))
        }
        "add" => {
            let flutes = whole_flag(&mut args, "--flutes")?;
            let angle = flag(&mut args, "--angle")?;
            let max_hours = flag(&mut args, "--max-hours")?;
            let max_holes = whole_flag(&mut args, "--max-holes")?;
            let max_meters = flag(&mut args, "--max-meters")?;
            let warn = whole_flag(&mut args, "--warn")?;
            need(&args, 4, "a file, a name, a kind and a diameter")?;
            cli_args::finish(&args, 4)?;
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let diameter = args[3]
                .parse::<f64>()
                .map_err(|_| format!("the diameter '{}' is not a number", args[3]))?;
            let mut t = Tool::new(&args[1], Kind::parse(&args[2])?, diameter);
            // what nobody typed is a default of this program, and is not given to the catalog as a figure
            let mut assumed = vec!["shank_mm", "material"];
            if flutes.is_none() {
                assumed.push("flutes");
            }
            t.extra.insert("assumed".into(), assumed.into());
            if let Some(f) = flutes {
                t.flutes = u32::try_from(f).map_err(|_| format!("--flutes {f} is too large"))?;
            }
            t.tip_angle_deg = angle;
            t.max_hours = max_hours.unwrap_or(0.0);
            t.max_holes = max_holes.unwrap_or(0);
            t.max_meters = max_meters.unwrap_or(0.0);
            t.warn_percent = u32::try_from(warn.unwrap_or(0)).unwrap_or(u32::MAX);
            let id = crib.add(t)?;
            store::save(&crib, file)?;
            println!("tool {id} added");
            Ok(())
        }
        "list" => {
            let selection = Selection {
                kind: cli_args::flag(&mut args, "--kind")?
                    .map(|k| Kind::parse(&k))
                    .transpose()?,
                worn_only: cli_args::switch(&mut args, "--worn"),
                sort: cli_args::flag(&mut args, "--sort")?
                    .map(|s| Sort::parse(&s))
                    .transpose()?
                    .unwrap_or_default(),
            };
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let shown = crib.select(&selection);
            for t in &shown {
                println!("{}", line(t));
            }
            if shown.is_empty() && (selection.kind.is_some() || selection.worn_only) {
                println!("no tool matches");
            }
            Ok(())
        }
        "show" => {
            need(&args, 2, "a file and a tool number")?;
            cli_args::finish(&args, 2)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let id = tool_number(&args[1])?;
            let tool = crib
                .get(id)
                .ok_or_else(|| format!("there is no tool {id}"))?;
            println!("{}", detail(tool));
            Ok(())
        }
        "limits" => {
            let max_hours = flag(&mut args, "--max-hours")?;
            let max_holes = whole_flag(&mut args, "--max-holes")?;
            let max_meters = flag(&mut args, "--max-meters")?;
            let warn = whole_flag(&mut args, "--warn")?;
            need(&args, 2, "a file and a tool number")?;
            cli_args::finish(&args, 2)?;
            if max_hours.is_none() && max_holes.is_none() && max_meters.is_none() && warn.is_none()
            {
                return Err("limits needs --max-hours, --max-meters, --max-holes or --warn".into());
            }
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let id = tool_number(&args[1])?;
            let mut t = crib
                .get(id)
                .cloned()
                .ok_or_else(|| format!("there is no tool {id}"))?;
            t.max_hours = max_hours.unwrap_or(t.max_hours);
            t.max_holes = max_holes.unwrap_or(t.max_holes);
            t.max_meters = max_meters.unwrap_or(t.max_meters);
            if let Some(w) = warn {
                t.warn_percent = u32::try_from(w).unwrap_or(u32::MAX);
            }
            let wear = t.wear();
            crib.update(t)?;
            store::save(&crib, file)?;
            println!("tool {id}: {}", describe(wear));
            Ok(())
        }
        "replace" => {
            let note = cli_args::flag(&mut args, "--note")?.unwrap_or_default();
            need(&args, 2, "a file and a tool number")?;
            cli_args::finish(&args, 2)?;
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let id = tool_number(&args[1])?;
            let (hours, meters, holes) = crib.replace_tool_noted(id, &note)?;
            store::save(&crib, file)?;
            println!(
                "tool {id}: counters back to zero (they said {hours:.1} h, {meters:.1} m, {holes} holes)"
            );
            Ok(())
        }
        "remove" => {
            need(&args, 2, "a file and a tool number")?;
            cli_args::finish(&args, 2)?;
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let removed = crib.remove(tool_number(&args[1])?)?;
            store::save(&crib, file)?;
            println!(
                "tool {} ({}) removed; its number is not given again",
                removed.id, removed.name
            );
            Ok(())
        }
        "stats" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let rows = crib.summary();
            if rows.is_empty() {
                println!("the crib has no tool");
                return Ok(());
            }
            println!("kind       tools  hours   metres    holes  to replace");
            for r in &rows {
                println!(
                    "{:<9} {:>6} {:>6.1} {:>8.1} {:>8} {:>11}",
                    r.kind.key(),
                    r.tools,
                    r.hours,
                    r.meters,
                    r.holes,
                    r.to_replace
                );
            }
            println!(
                "{:<9} {:>6} {:>6.1} {:>8.1} {:>8} {:>11}",
                "total",
                rows.iter().map(|r| r.tools).sum::<usize>(),
                rows.iter().map(|r| r.hours).sum::<f64>(),
                rows.iter().map(|r| r.meters).sum::<f64>(),
                rows.iter().fold(0u64, |s, r| s.saturating_add(r.holes)),
                rows.iter().map(|r| r.to_replace).sum::<usize>()
            );
            Ok(())
        }
        "use" => {
            let hours = flag(&mut args, "--hours")?.unwrap_or(0.0);
            let meters = flag(&mut args, "--meters")?.unwrap_or(0.0);
            let holes = whole_flag(&mut args, "--holes")?.unwrap_or(0);
            need(&args, 2, "a file and a tool number")?;
            cli_args::finish(&args, 2)?;
            if holes > 1_000_000_000_000 {
                return Err(format!("--holes {holes} is not a count of holes"));
            }
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let id = args[1]
                .parse::<u32>()
                .map_err(|_| format!("'{}' is not a tool number", args[1]))?;
            let w = crib.record_use(id, hours, meters, holes)?;
            store::save(&crib, file)?;
            println!("tool {id}: {}", describe(w));
            Ok(())
        }
        "wear" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let list = crib.to_replace();
            if list.is_empty() {
                println!("no tool is worn");
            }
            for (t, w) in list {
                println!("{:>3}  {:<24} {}", t.id, t.name, describe(w));
            }
            Ok(())
        }
        "export-csv" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            print!(
                "{}",
                csv::to_csv(&store::load_with_limit(Path::new(&args[0]), max_mib()?)?)
            );
            Ok(())
        }
        "import-csv" => {
            let lose = match args.iter().position(|a| a == "--lose-kept") {
                Some(at) => {
                    args.remove(at);
                    true
                }
                None => false,
            };
            need(&args, 2, "a crib file and a CSV table")?;
            cli_args::finish(&args, 2)?;
            let text = files::read_text_limited(Path::new(&args[1]), files::mib(max_mib()?))?;
            let mut crib = csv::from_csv_limited(&text, max_rows()?)?;
            // the table that was there is kept beside the new one: an import replaces it; a table of tools has no sheets, so the sheets that were there stay
            let target = Path::new(&args[0]);
            let _held = editing(target)?;
            if let Ok(before) = store::load_with_limit(target, max_mib()?) {
                // a number that was given and taken out is not given again
                crib.next_id = crib.next_id.max(before.next_id);
                let lost = crib.lost_by_a_table(&before);
                if !lost.is_empty() && !lose {
                    return Err(format!(
                        "nothing written: the limit of metres, the warning, the history or the profile of {} would be lost, because no row has that number and name; correct the table, or give --lose-kept",
                        lost.join(", ")
                    ));
                }
                crib.keep_what_a_table_does_not_hold(&before);
                crib.extra = before.extra;
                crib.sheets = before.sheets;
                crib.next_sheet_id = before.next_sheet_id;
            }
            if let Some(kept) = store::keep_previous(target)? {
                println!("the previous crib is kept as {}", kept.display());
            }
            store::save(&crib, target)?;
            println!("{} tools written to {}", crib.tools.len(), args[0]);
            Ok(())
        }
        "export-tools" => {
            let units = cli_args::flag(&mut args, "--units")?
                .map(|u| exchange::Units::parse(&u))
                .transpose()?
                .unwrap_or(exchange::Units::Mm);
            let out = cli_args::flag(&mut args, "--out")?;
            need(&args, 2, "a file and a format")?;
            cli_args::finish(&args, 2)?;
            let format = exchange::Format::parse(&args[1])?;
            if format == exchange::Format::Phoenix && units != exchange::Units::Mm {
                return Err(
                    "--units in is unknown to phoenix-cnc-tools.txt, which is in mm".into(),
                );
            }
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let written = exchange::write(&crib, format, units);
            let lang = language()?;
            let dropped = exchange::not_carried(&crib, format);
            if !dropped.is_empty() {
                eprintln!(
                    "{}",
                    fill(
                        Msg::ExExportDropped.tr(lang),
                        &[dropped.join(", ").as_str()]
                    )
                );
            }
            if written.left_out > 0 {
                eprintln!(
                    "{}",
                    fill(
                        Msg::ExExportLeftOut.tr(lang),
                        &[written.left_out.to_string().as_str()]
                    )
                );
            }
            match out {
                Some(out) => {
                    let path = Path::new(&out);
                    if path.exists() {
                        return Err(format!("{out}: already exists; nothing was overwritten"));
                    }
                    files::write_atomic(path, written.text.as_bytes())?;
                    println!("{} tools written to {out}", written.tools);
                }
                None => print!("{}", written.text),
            }
            Ok(())
        }
        "import-tools" => {
            let options = exchange::Options {
                kind: cli_args::flag(&mut args, "--kind")?
                    .map(|k| Kind::parse(&k))
                    .transpose()?,
                angle_deg: flag(&mut args, "--angle")?,
                units: cli_args::flag(&mut args, "--units")?
                    .map(|u| exchange::Units::parse(&u))
                    .transpose()?,
            };
            need(&args, 3, "a crib file, a format and a table")?;
            cli_args::finish(&args, 3)?;
            let format = exchange::Format::parse(&args[1])?;
            let text = files::read_text_limited(Path::new(&args[2]), files::mib(max_mib()?))?;
            let lang = language()?;
            let parsed =
                exchange::read(&text, format, &options).map_err(|r| refused(&args[2], &r, lang))?;
            add_parsed(&args[0], parsed, lang)
        }
        "catalog-export" => {
            need(&args, 2, "a crib file and a catalog file")?;
            cli_args::finish(&args, 2)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            let target = Path::new(&args[1]);
            let _held = editing(target)?;
            let mut catalog = if target.exists() {
                let text = files::read_text_limited(target, exchange::MAX_CATALOG_BYTES)?;
                exchange::parse_catalog(&text).map_err(|e| format!("{}: {e}", args[1]))?
            } else {
                exchange::empty_catalog()
            };
            let (report, skipped) = exchange::to_catalog(&crib, &mut catalog)?;
            let lang = language()?;
            for (id, reason) in &skipped {
                eprintln!("tool {id}: {}", reason.text(lang));
            }
            if target.exists() {
                let kept = format!("{}.bak", args[1]);
                std::fs::copy(target, &kept).map_err(|e| format!("{kept}: {e}"))?;
            }
            files::write_atomic(target, catalog.to_json().as_bytes())?;
            println!(
                "{}",
                fill(
                    Msg::ExImported.tr(lang),
                    &[
                        report.added.to_string().as_str(),
                        (report.duplicates + skipped.len()).to_string().as_str()
                    ]
                )
            );
            Ok(())
        }
        "catalog-import" => {
            need(&args, 2, "a crib file and a catalog file")?;
            cli_args::finish(&args, 2)?;
            let text = files::read_text_limited(Path::new(&args[1]), exchange::MAX_CATALOG_BYTES)?;
            let catalog =
                exchange::parse_catalog(&text).map_err(|e| format!("{}: {e}", args[1]))?;
            add_parsed(&args[0], exchange::from_catalog(&catalog), language()?)
        }
        "add-sheet" => {
            let reduction = flag(&mut args, "--reduction")?;
            let kerf = flag(&mut args, "--kerf")?;
            let aspect = flag(&mut args, "--min-aspect")?;
            let area = flag(&mut args, "--min-area")?;
            need(&args, 4, "a file, a name, a material and a thickness")?;
            cli_args::finish(&args, 4)?;
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let thickness = args[3]
                .parse::<f64>()
                .map_err(|_| format!("the thickness '{}' is not a number", args[3]))?;
            let mut s = Sheet::new(&args[1], &args[2], thickness);
            s.reduction_mm = reduction.unwrap_or(0.0);
            s.kerf_mm = kerf.unwrap_or(0.0);
            s.min_aspect_ratio = aspect.unwrap_or(0.0);
            s.min_area_ratio = area.unwrap_or(0.0);
            let id = crib.add_sheet(s)?;
            store::save(&crib, file)?;
            println!("sheet {id} added");
            Ok(())
        }
        "list-sheets" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let crib = store::load_with_limit(Path::new(&args[0]), max_mib()?)?;
            for s in &crib.sheets {
                println!("{}", sheet_line(s));
            }
            if crib.sheets.is_empty() {
                println!("the crib has no sheet");
            }
            Ok(())
        }
        "remove-sheet" => {
            need(&args, 2, "a file and a sheet number")?;
            cli_args::finish(&args, 2)?;
            let file = Path::new(&args[0]);
            let _held = editing_existing(file)?;
            let mut crib = store::load_with_limit(file, max_mib()?)?;
            let id = tool_number(&args[1])?;
            let removed = crib.remove_sheet(id)?;
            store::save(&crib, file)?;
            println!(
                "sheet {} ({}) removed; its number is not given again",
                removed.id, removed.name
            );
            Ok(())
        }
        "export-sheets-csv" => {
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            print!(
                "{}",
                csv::to_sheets_csv(&store::load_with_limit(Path::new(&args[0]), max_mib()?)?)
            );
            Ok(())
        }
        "import-sheets-csv" => {
            need(&args, 2, "a crib file and a CSV table of sheets")?;
            cli_args::finish(&args, 2)?;
            let text = files::read_text_limited(Path::new(&args[1]), files::mib(max_mib()?))?;
            let sheets = csv::from_sheets_csv_limited(&text, max_rows()?)?;
            let target = Path::new(&args[0]);
            let _held = editing_existing(target)?;
            let mut crib = store::load_with_limit(target, max_mib()?)?;
            crib.next_sheet_id = crib.next_sheet_id.max(sheets.next_sheet_id);
            crib.sheets = sheets.sheets;
            store::save(&crib, target)?;
            println!(
                "{} sheets written to {} (the previous crib is kept as {}.bak)",
                crib.sheets.len(),
                args[0],
                args[0]
            );
            Ok(())
        }
        "check" => {
            let needs_file = cli_args::flag(&mut args, "--needs")?;
            need(&args, 1, "a file")?;
            cli_args::finish(&args, 1)?;
            let settings = Settings::load(&data_dir())?;
            let crib = store::load_with_limit(Path::new(&args[0]), settings.max_file_mib)?;
            // a table of needs that has no row was asked for and gave nothing to look for
            let mut empty_needs = false;
            let needs = match needs_file {
                Some(f) => {
                    let text =
                        files::read_text_limited(Path::new(&f), files::mib(settings.max_file_mib))?;
                    let needs = check::parse_needs(&text, settings.max_csv_rows)
                        .map_err(|e| format!("{f}: {e}"))?;
                    empty_needs = needs.is_empty();
                    needs
                }
                None => Vec::new(),
            };
            let report = check::check(&crib, &needs, settings.check_tolerance_mm);
            if report.passed() && empty_needs {
                print!(
                    "{}",
                    report.text().replace("CHECK=PASS", "CHECK=INCONCLUSIVE")
                );
                let lang = settings.language.unwrap_or_else(Lang::from_env);
                eprintln!("{}", Msg::VerdictInconclusive.tr(lang));
                return if settings.inconclusive_exit_zero {
                    Ok(())
                } else {
                    Err(format!(
                        "{}: inconclusive, the table of needs has no row",
                        check::VERIFICATION_FAILED
                    ))
                };
            }
            print!("{}", report.text());
            if report.passed() {
                Ok(())
            } else {
                Err(format!(
                    "{}: {} problems",
                    check::VERIFICATION_FAILED,
                    report.problems.len()
                ))
            }
        }
        "profile" => profile_command(args),
        "outline" => outline_command(args),
        "restore" => {
            need(&args, 1, "a crib file")?;
            cli_args::finish(&args, 1)?;
            let target = Path::new(&args[0]);
            let _held = editing(target)?;
            let tools = store::restore_from_backup(target, max_mib()?)?;
            println!(
                "WARNING: {} was replaced by its backup {}.bak ({tools} tools); whatever was saved after that backup is not in it. The file that was there is kept as {}.damaged",
                args[0], args[0], args[0]
            );
            Ok(())
        }
        "calc" => {
            let flutes = whole_flag(&mut args, "--flutes")?;
            let angle = flag(&mut args, "--angle")?;
            let depth = flag(&mut args, "--depth")?;
            need(&args, 4, "a kind, a diameter, a material and a maximum rpm")?;
            cli_args::finish(&args, 4)?;
            let diameter = args[1]
                .parse::<f64>()
                .map_err(|_| format!("the diameter '{}' is not a number", args[1]))?;
            let mut t = Tool::new("calc", Kind::parse(&args[0])?, diameter);
            if let Some(f) = flutes {
                t.flutes = u32::try_from(f).map_err(|_| format!("--flutes {f} is too large"))?;
            }
            t.tip_angle_deg = angle;
            let max_rpm = args[3]
                .parse::<f64>()
                .map_err(|_| format!("the maximum rpm '{}' is not a number", args[3]))?;
            // the surface speeds, the chip loads and the factors are the ones of tools.cfg (the defaults when there is none)
            let params = Settings::load(&data_dir())?.params;
            let (c, trace) =
                feeds_speeds_traced_at(&t, Material::parse(&args[2])?, max_rpm, &params, depth)?;
            let width = trace
                .v_width_mm
                .map(|w| format!(", V-bit cut width {w:.4} mm"))
                .unwrap_or_default();
            // a drill does not move sideways: a feed beside the plunge would be typed in its place
            let moves = if t.kind == Kind::Drill {
                format!("plunge {} mm/min", c.plunge_mm_min)
            } else {
                format!(
                    "feed {} mm/min, plunge {} mm/min",
                    c.feed_mm_min, c.plunge_mm_min
                )
            };
            println!(
                "{} rpm, {moves}, pass {} mm{}{}{}",
                c.rpm,
                c.pass_depth_mm,
                if c.rpm_limited {
                    " (the spindle limits the speed)"
                } else {
                    ""
                },
                width,
                if matches!(t.kind, Kind::VBit | Kind::Engraver) {
                    " - only a starting point: what a V-bit or an engraver cuts with depends on the depth, try it on a scrap board"
                } else {
                    ""
                }
            );
            Ok(())
        }
        "vbit" => {
            let depth = flag(&mut args, "--depth")?;
            let angle = flag(&mut args, "--angle")?;
            let flat = flag(&mut args, "--flat")?;
            cli_args::finish(&args, 0)?;
            let depth = depth.ok_or("vbit needs --depth MM")?;
            // the angle and the flat that are not given are the ones of tools.cfg (60 degrees and 0.1 mm without one)
            let params = Settings::load(&data_dir())?.params;
            let angle = angle.unwrap_or(params.v_bit_angle_deg);
            let flat = flat.unwrap_or(params.v_bit_flat_mm);
            let width = v_bit_width_mm(depth, angle, flat)?;
            println!(
                "cut width {width:.4} mm = 2 x depth {depth} x tan(angle {angle} / 2) + flat {flat}"
            );
            Ok(())
        }
        other => Err(format!("{other}: unknown command (see help)")),
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        // a check that was not passed is not a failure of the program: it ends with the code 1, like a failure of the work
        Err(e) if e.starts_with(check::VERIFICATION_FAILED) => {
            eprintln!("verification not passed: {e}");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(if is_usage(&e) { 2 } else { 1 })
        }
    }
}

/// Whether an error is a wrong use of the command line (an unknown command, option or setting, a value that does not make sense or something a command needs that
/// is missing), which ends with 2; every other error is a failure of the work (a file that cannot be read or written), which ends with 1.
fn is_usage(message: &str) -> bool {
    // a damaged file is a failure of the work, whatever words its reason has
    if message.starts_with("crib_invalid: ") {
        return false;
    }
    const USAGE: [&str; 18] = [
        "unknown ",
        "(see help)",
        "unexpected argument",
        " needs ",
        "is not a number",
        "is not a material",
        "is not a kind",
        "is not a way to sort",
        "is not a tool number",
        "is not a count",
        "a spindle turns at least",
        "it cannot be negative",
        ": it must be ",
        "the id must be",
        "whole number of 0 or more",
        "is not a setting",
        "has no value",
        "is given twice",
    ];
    USAGE.iter().any(|m| message.contains(m))
}
