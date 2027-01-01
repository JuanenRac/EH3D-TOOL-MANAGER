// =============================================================================
// EH3D-TOOL-MANAGER - src/exchange.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Tools in and out of the tables other programs use, and of the common catalog of the suite (`eh3d-tools` of EH3D-COMMON):
//!
//! * `linuxcnc`: the tool table of its public documentation (`T1 P1 D3.175 ;name`; the offsets are those of the machine and are neither written nor read);
//! * `excellon`: the tool list in the header of a drill file (`METRIC` or `INCH`, `T1C0.800`); only drills;
//! * `phoenix`: `phoenix-cnc-tools.txt` of the milling program of the suite.
//!
//! An import **adds** tools to the crib and never replaces one. No figure is made up: what a file does not say keeps the default of this program and is listed in
//! the key `assumed` of the tool, and every imported tool has `verified` = false. The catalog of the suite starts empty.

use crate::lang::{fill, Lang, Msg};
use crate::model::{Crib, Kind, Tool};
use eh3d_tool_catalog as common;

/// The largest table of a format that is read, in bytes.
pub const MAX_TABLE_BYTES: usize = 256 * 1024;
/// The largest catalog of the suite that is read.
pub const MAX_CATALOG_BYTES: u64 = common::catalog::MAX_BYTES as u64;
const MM_PER_INCH: f64 = 25.4;
/// The limits of the table of the milling program.
const PHOENIX_MAX_NUMBER: u32 = 255;
const PHOENIX_MAX_TOOLS: usize = 64;
const PHOENIX_MAX_LIFE_MIN: f64 = 100_000.0;

/// A table format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    LinuxCnc,
    Excellon,
    Phoenix,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::LinuxCnc, Format::Excellon, Format::Phoenix];

    pub fn key(self) -> &'static str {
        match self {
            Format::LinuxCnc => "linuxcnc",
            Format::Excellon => "excellon",
            Format::Phoenix => "phoenix",
        }
    }

    pub fn parse(text: &str) -> Result<Format, String> {
        Format::ALL
            .into_iter()
            .find(|f| f.key() == text.trim().to_ascii_lowercase())
            .ok_or_else(|| {
                format!("'{text}' is not a format (linuxcnc, excellon or phoenix) (see help)")
            })
    }
}

/// The unit of the lengths of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    Mm,
    Inch,
}

impl Units {
    pub fn parse(text: &str) -> Result<Units, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "mm" => Ok(Units::Mm),
            "in" | "inch" => Ok(Units::Inch),
            _ => Err(format!("'{text}' is not a unit (mm or in) (see help)")),
        }
    }

    fn mm(self, value: f64) -> f64 {
        match self {
            Units::Mm => value,
            // to a ten thousandth of a millimetre, so that the product has no tail of binary digits
            Units::Inch => (value * MM_PER_INCH * 10_000.0).round() / 10_000.0,
        }
    }

    fn of_mm(self, mm: f64) -> f64 {
        match self {
            Units::Mm => mm,
            Units::Inch => mm / MM_PER_INCH,
        }
    }
}

/// Why a record of a table, or the whole table, was left out.
#[derive(Debug, Clone, PartialEq)]
pub enum Reason {
    BadLine,
    NoNumber,
    NoDiameter,
    Invalid(String),
    SameTool,
    NameTaken(String),
    TooMany,
    NoUnits,
    NeedsKind,
    NeedsAngle,
    FileTooBig,
    UnitsConflict,
}

impl Reason {
    pub fn text(&self, lang: Lang) -> String {
        let plain = |m: Msg| m.tr(lang).to_string();
        match self {
            Reason::BadLine => plain(Msg::ExBadLine),
            Reason::NoNumber => plain(Msg::ExNoNumber),
            Reason::NoDiameter => plain(Msg::ExNoDiameter),
            Reason::Invalid(why) => fill(Msg::ExInvalid.tr(lang), &[why.as_str()]),
            Reason::SameTool => plain(Msg::ExSameTool),
            Reason::NameTaken(name) => fill(Msg::ExNameTaken.tr(lang), &[name.as_str()]),
            Reason::TooMany => plain(Msg::ExTooMany),
            Reason::NoUnits => plain(Msg::ExNoUnits),
            Reason::NeedsKind => plain(Msg::ExNeedsKind),
            Reason::NeedsAngle => plain(Msg::ExNeedsAngle),
            Reason::FileTooBig => plain(Msg::ExFileTooBig),
            Reason::UnitsConflict => plain(Msg::ExUnitsConflict),
        }
    }
}

/// What the person says about a table that does not say it itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    pub kind: Option<Kind>,
    pub angle_deg: Option<f64>,
    pub units: Option<Units>,
}

/// A tool read from a table: the line it was on, the number the file gives it (0 for none) and the tool.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub line: usize,
    pub number: u32,
    pub tool: Tool,
}

/// What a table holds and the records that were left out (line, reason).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parsed {
    pub tools: Vec<Found>,
    pub skipped: Vec<(usize, Reason)>,
}

/// A tool made from a file: the figures the file did not give are listed in `assumed`.
struct Record<'a> {
    name: &'a str,
    number: u32,
    kind: Kind,
    diameter_mm: f64,
    flutes: Option<u32>,
}

fn imported(record: &Record, options: &Options, from: &str) -> Result<Tool, Reason> {
    let name = if record.name.trim().is_empty() {
        format!("T{} {} mm", record.number, record.diameter_mm)
    } else {
        record.name.trim().to_string()
    };
    let mut tool = Tool::new(&name, record.kind, record.diameter_mm);
    tool.material = String::new();
    let mut assumed = vec!["shank_mm"];
    match record.flutes {
        Some(flutes) => tool.flutes = flutes,
        None => assumed.push("flutes"),
    }
    if matches!(record.kind, Kind::VBit | Kind::Engraver) {
        tool.tip_angle_deg = Some(options.angle_deg.ok_or(Reason::NeedsAngle)?);
    }
    tool.extra.insert("verified".into(), false.into());
    tool.extra.insert("imported_from".into(), from.into());
    tool.extra.insert("assumed".into(), assumed.into());
    tool.validate().map_err(Reason::Invalid)?;
    Ok(tool)
}

fn positive(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
}

fn number(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok().filter(|n| *n > 0)
}

/// Reads a table. An error is one that stops the whole file; a record that cannot be used is listed in `skipped`.
pub fn read(text: &str, format: Format, options: &Options) -> Result<Parsed, Reason> {
    if text.len() > MAX_TABLE_BYTES {
        return Err(Reason::FileTooBig);
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match format {
        Format::LinuxCnc => read_linuxcnc(text, options),
        Format::Excellon => read_excellon(text, options),
        Format::Phoenix => read_phoenix(text, options),
    }
}

fn read_linuxcnc(text: &str, options: &Options) -> Result<Parsed, Reason> {
    let kind = options.kind.ok_or(Reason::NeedsKind)?;
    // the format has no place for the unit and many tables are in inches: it is never guessed
    let units = options.units.ok_or(Reason::NoUnits)?;
    let mut out = Parsed::default();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let (words, comment) = raw.split_once(';').unwrap_or((raw, ""));
        if words.trim().is_empty() {
            continue;
        }
        let (mut tool_number, mut diameter, mut bad) = (None, None, false);
        for word in words.split_whitespace() {
            let mut chars = word.chars();
            let letter = chars.next().map(|c| c.to_ascii_uppercase());
            let value = chars.as_str();
            match letter {
                Some('T') => tool_number = number(value),
                Some('D') => diameter = positive(value),
                // the pocket, the offsets, the angles and the orientation are the machine's own
                Some(
                    'P' | 'X' | 'Y' | 'Z' | 'A' | 'B' | 'C' | 'U' | 'V' | 'W' | 'I' | 'J' | 'Q',
                ) if value.parse::<f64>().is_ok() => {}
                _ => bad = true,
            }
        }
        let found = if bad {
            Err(Reason::BadLine)
        } else {
            match (tool_number, diameter) {
                (None, _) => Err(Reason::NoNumber),
                (_, None) => Err(Reason::NoDiameter),
                (Some(n), Some(d)) => imported(
                    &Record {
                        name: comment,
                        number: n,
                        kind,
                        diameter_mm: units.mm(d),
                        flutes: None,
                    },
                    options,
                    "linuxcnc",
                )
                .map(|tool| Found {
                    line,
                    number: n,
                    tool,
                }),
            }
        };
        match found {
            Ok(f) => out.tools.push(f),
            Err(e) => out.skipped.push((line, e)),
        }
    }
    Ok(out)
}

fn read_excellon(text: &str, options: &Options) -> Result<Parsed, Reason> {
    let kind = options.kind.unwrap_or(Kind::Drill);
    let mut units = None;
    let mut records: Vec<(usize, &str)> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.split(';').next().unwrap_or("").trim();
        let upper = line.to_ascii_uppercase();
        // the header ends here; what follows chooses tools and places holes
        if upper == "%" || upper == "M95" {
            break;
        }
        if upper.starts_with("METRIC") || upper == "M71" {
            units = Some(Units::Mm);
        } else if upper.starts_with("INCH") || upper == "M72" {
            units = Some(Units::Inch);
        } else if upper.starts_with('T') && upper.contains('C') {
            records.push((i + 1, line));
        }
    }
    if options
        .units
        .zip(units)
        .is_some_and(|(said, header)| said != header)
    {
        return Err(Reason::UnitsConflict);
    }
    let units = options.units.or(units).ok_or(Reason::NoUnits)?;
    let mut out = Parsed::default();
    for (line, text) in records {
        let body = &text[1..];
        let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let (head, mut rest) = body.split_at(digits);
        // after the number come letters with their values, in any order (diameter C, feed F, speed S...)
        let mut diameter = None;
        while let Some(letter) = rest.chars().next() {
            let value_on = &rest[letter.len_utf8()..];
            let end = value_on
                .find(|c: char| c.is_ascii_alphabetic())
                .unwrap_or(value_on.len());
            if letter.eq_ignore_ascii_case(&'C') {
                diameter = positive(&value_on[..end]);
            }
            rest = &value_on[end..];
        }
        let found = match (number(head), diameter) {
            (None, _) => Err(Reason::NoNumber),
            (_, None) => Err(Reason::NoDiameter),
            (Some(n), Some(d)) => imported(
                &Record {
                    name: "",
                    number: n,
                    kind,
                    diameter_mm: units.mm(d),
                    flutes: None,
                },
                options,
                "excellon",
            )
            .map(|tool| Found {
                line,
                number: n,
                tool,
            }),
        };
        match found {
            Ok(f) => out.tools.push(f),
            Err(e) => out.skipped.push((line, e)),
        }
    }
    Ok(out)
}

fn read_phoenix(text: &str, options: &Options) -> Result<Parsed, Reason> {
    let kind = options.kind.ok_or(Reason::NeedsKind)?;
    let mut out = Parsed::default();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        match phoenix_line(trimmed, kind, options) {
            Ok((n, tool)) => out.tools.push(Found {
                line,
                number: n,
                tool,
            }),
            Err(e) => out.skipped.push((line, e)),
        }
    }
    Ok(out)
}

fn phoenix_line(line: &str, kind: Kind, options: &Options) -> Result<(u32, Tool), Reason> {
    let mut parts = line.split('|');
    let (key, value) = parts
        .next()
        .and_then(|first| first.split_once('='))
        .ok_or(Reason::BadLine)?;
    if !key.trim().eq_ignore_ascii_case("tool") {
        return Err(Reason::BadLine);
    }
    let tool_number = number(value).ok_or(Reason::NoNumber)?;
    let (mut name, mut diameter, mut flutes, mut life, mut used) = ("", None, None, 0.0, 0.0);
    for part in parts {
        let (key, value) = part.split_once('=').ok_or(Reason::BadLine)?;
        let minutes = || {
            value
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && (0.0..=PHOENIX_MAX_LIFE_MIN).contains(v))
                .ok_or(Reason::BadLine)
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "name" => name = value,
            "diameter" => diameter = positive(value),
            "flutes" => flutes = Some(number(value).ok_or(Reason::BadLine)?),
            "life" => life = minutes()?,
            "used" => used = minutes()?,
            // the length offset and the reach are of the machine
            "length" | "reach" => {}
            _ => return Err(Reason::BadLine),
        }
    }
    let mut tool = imported(
        &Record {
            name,
            number: tool_number,
            kind,
            diameter_mm: diameter.ok_or(Reason::NoDiameter)?,
            flutes,
        },
        options,
        "phoenix",
    )?;
    tool.max_hours = life / 60.0;
    tool.hours = used / 60.0;
    Ok((tool_number, tool))
}

/// What an import did.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Added {
    /// The numbers the crib gave the new tools.
    pub ids: Vec<u32>,
    /// (number in the file, number in the crib) of the tools that could not keep their number.
    pub renumbered: Vec<(u32, u32)>,
    pub skipped: Vec<(usize, Reason)>,
}

fn same_tool(a: &Tool, b: &Tool) -> bool {
    let microns = |v: f64| (v * 1000.0).round() as i64;
    a.kind == b.kind
        && a.name.eq_ignore_ascii_case(&b.name)
        && microns(a.diameter_mm) == microns(b.diameter_mm)
        && a.tip_angle_deg.map(microns) == b.tip_angle_deg.map(microns)
}

/// Adds the tools of a table to the crib. A tool keeps the number of the file when that number was never given in this crib; a tool that is there already, or whose
/// name another tool has, is left out.
pub fn add_to(crib: &mut Crib, parsed: Parsed) -> Added {
    let mut out = Added {
        skipped: parsed.skipped,
        ..Added::default()
    };
    let mut tools = parsed.tools;
    tools.sort_by_key(|f| f.number);
    for found in tools {
        if crib.tools.iter().any(|t| same_tool(t, &found.tool)) {
            out.skipped.push((found.line, Reason::SameTool));
            continue;
        }
        if crib.tools.len() >= crate::store::MAX_TOOLS {
            out.skipped.push((found.line, Reason::TooMany));
            continue;
        }
        if crib
            .tools
            .iter()
            .any(|t| t.name.eq_ignore_ascii_case(&found.tool.name))
        {
            out.skipped
                .push((found.line, Reason::NameTaken(found.tool.name)));
            continue;
        }
        let used = crib.tools.iter().map(|t| t.id).max().unwrap_or(0);
        if found.number > used && found.number >= crib.next_id && found.number < u32::MAX {
            // `add` gives the number after `next_id - 1`
            crib.next_id = found.number;
        }
        match crib.add(found.tool) {
            Ok(id) => {
                out.ids.push(id);
                if found.number != 0 && found.number != id {
                    out.renumbered.push((found.number, id));
                }
            }
            Err(e) => out.skipped.push((found.line, Reason::Invalid(e))),
        }
    }
    out.skipped.sort_by_key(|(line, _)| *line);
    out
}

/// A table written in a format, and how many tools of the crib it does not hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Written {
    pub text: String,
    pub tools: usize,
    pub left_out: usize,
}

/// A name with nothing that the lines of a format read as their own.
fn plain_name(name: &str) -> String {
    name.chars()
        .map(|c| if "|=#;".contains(c) { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// A length with at most four decimals and no zeros at the end.
fn short(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Writes the tools of the crib in a format.
pub fn write(crib: &Crib, format: Format, units: Units) -> Written {
    let mut text = String::new();
    if format == Format::Excellon {
        text.push_str("M48\n");
        text.push_str(if units == Units::Mm {
            "METRIC\n"
        } else {
            "INCH\n"
        });
    }
    let (mut tools, mut left_out) = (0, 0);
    for t in &crib.tools {
        let fits = match format {
            Format::LinuxCnc => !matches!(t.kind, Kind::Laser | Kind::Nozzle),
            Format::Excellon => t.kind == Kind::Drill,
            Format::Phoenix => {
                !matches!(t.kind, Kind::Laser | Kind::Nozzle)
                    && t.id <= PHOENIX_MAX_NUMBER
                    && tools < PHOENIX_MAX_TOOLS
            }
        };
        if !fits {
            left_out += 1;
            continue;
        }
        tools += 1;
        let diameter = short(units.of_mm(t.diameter_mm));
        match format {
            Format::LinuxCnc => text.push_str(&format!(
                "T{} P{} D{diameter} ;{}\n",
                t.id,
                t.id,
                plain_name(&t.name)
            )),
            Format::Excellon => text.push_str(&format!("T{}C{diameter}\n", t.id)),
            Format::Phoenix => {
                text.push_str(&format!(
                    "tool = {} | name={} | diameter={} | flutes={}",
                    t.id,
                    plain_name(&t.name),
                    short(t.diameter_mm),
                    t.flutes
                ));
                let minutes = |hours: f64| (hours * 60.0).min(PHOENIX_MAX_LIFE_MIN);
                if t.max_hours > 0.0 {
                    text.push_str(&format!(" | life={}", short(minutes(t.max_hours))));
                }
                if t.hours > 0.0 {
                    text.push_str(&format!(" | used={}", short(minutes(t.hours))));
                }
                text.push('\n');
            }
        }
    }
    if format == Format::Excellon {
        text.push_str("%\nM30\n");
    }
    Written {
        text,
        tools,
        left_out,
    }
}

/// The data of the tools of the crib that a format has no place for, by the name each has in the crib. Only what some tool really holds is named.
pub fn not_carried(crib: &Crib, format: Format) -> Vec<&'static str> {
    let phoenix = format == Format::Phoenix;
    let any = |holds: fn(&Tool) -> bool| crib.tools.iter().any(holds);
    [
        ("kind", !crib.tools.is_empty()),
        ("tip_angle_deg", any(|t| t.tip_angle_deg.is_some())),
        ("flutes", !phoenix && !crib.tools.is_empty()),
        ("length_mm", any(|t| t.length_mm > 0.0)),
        ("material", any(|t| !t.material.trim().is_empty())),
        ("max_hours", !phoenix && any(|t| t.max_hours > 0.0)),
        ("max_holes", any(|t| t.max_holes > 0)),
        ("max_meters", any(|t| t.max_meters > 0.0)),
        ("warn_percent", any(|t| t.warn_percent != 0)),
    ]
    .into_iter()
    .filter_map(|(name, lost)| lost.then_some(name))
    .collect()
}

/// Whether the tool says that this figure was a default of the program and not a figure of anybody.
fn assumed(tool: &Tool, key: &str) -> bool {
    tool.assumed().contains(&key)
}

/// Puts the tools of the crib in the common catalog of the suite. A figure that was only a default of this program is not given, and nothing is marked verified.
pub fn to_catalog(
    crib: &Crib,
    catalog: &mut common::Catalog,
) -> Result<(common::MergeReport, Vec<(u32, Reason)>), String> {
    let mut tools = Vec::new();
    let mut skipped = Vec::new();
    for t in &crib.tools {
        let Some(kind) = common::Kind::parse(t.kind.key()) else {
            continue;
        };
        let mut c = common::Tool::new(
            "import",
            &t.name,
            kind,
            t.diameter_mm,
            "crib of EH3D-TOOL-MANAGER",
        );
        let cuts = !matches!(t.kind, Kind::Laser | Kind::Nozzle);
        c.flutes = (cuts && !assumed(t, "flutes")).then_some(t.flutes);
        c.length_mm = (t.length_mm > 0.0).then_some(t.length_mm);
        c.tip_angle_deg = t.tip_angle_deg;
        // a shank thinner than half the tool is the default of the form that nobody changed, not a figure
        c.shank_mm = (cuts && !assumed(t, "shank_mm") && t.shank_mm * 2.0 >= t.diameter_mm)
            .then_some(t.shank_mm);
        c.material = (!assumed(t, "material") && !t.material.trim().is_empty())
            .then(|| t.material.trim().to_string());
        match c.validate() {
            Ok(()) => tools.push(c),
            Err(e) => skipped.push((t.id, Reason::Invalid(e.reason))),
        }
    }
    let report = catalog.merge(tools).map_err(|e| e.to_string())?;
    Ok((report, skipped))
}

/// The tools of the common catalog as records to add to a crib (`add_to`); the line of a record is its place in the catalog.
pub fn from_catalog(catalog: &common::Catalog) -> Parsed {
    let mut out = Parsed::default();
    for (i, c) in catalog.tools.iter().enumerate() {
        let line = i + 1;
        let Ok(kind) = Kind::parse(c.kind.key()) else {
            out.skipped.push((line, Reason::BadLine));
            continue;
        };
        let mut t = Tool::new(&c.name, kind, c.diameter_mm);
        let mut missing: Vec<&str> = Vec::new();
        match c.flutes {
            Some(v) => t.flutes = v,
            None => missing.push("flutes"),
        }
        match c.shank_mm {
            Some(v) => t.shank_mm = v,
            None => missing.push("shank_mm"),
        }
        t.length_mm = c.length_mm.unwrap_or(0.0);
        t.tip_angle_deg = c.tip_angle_deg;
        t.material = c.material.clone().unwrap_or_default();
        t.extra.insert("verified".into(), c.verified.into());
        t.extra
            .insert("imported_from".into(), c.source.clone().into());
        t.extra.insert("assumed".into(), missing.into());
        match t.validate() {
            Ok(()) => out.tools.push(Found {
                line,
                number: 0,
                tool: t,
            }),
            Err(e) => out.skipped.push((line, Reason::Invalid(e))),
        }
    }
    out
}

/// Reads a common catalog of the suite.
pub fn parse_catalog(text: &str) -> Result<common::Catalog, String> {
    common::Catalog::parse(text).map_err(|e| format!("{}: {}", e.code.code(), e.reason))
}

/// A common catalog with no tool.
pub fn empty_catalog() -> common::Catalog {
    common::Catalog::seed()
}
