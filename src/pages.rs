// =============================================================================
// EH3D-TOOL-MANAGER - src/pages.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The pages of the window for the 2D profile of a tool, the sheets of stencil material and the check of the crib, without any screen. Every check is the one of the library, the
//! same one the commands `outline`, `add-sheet`, `remove-sheet` and `check` make.

use crate::check::{self, Report};
use crate::files;
use crate::lang::Lang;
use crate::outline::{self, Outline, Point};
use crate::sheet::Sheet;
use crate::window::{Status, Window};
use std::path::Path;

/// The most characters of a profile typed in the window that are looked at.
const MAX_PROFILE_TEXT: usize = 8 * 1024;

/// The points written as text: one `radius height` pair for each point, the pairs apart by a new line or `;` and the two numbers by a space or `:`.
pub fn parse_points(text: &str) -> Result<Outline, String> {
    if text.len() > MAX_PROFILE_TEXT {
        return Err("the profile is too long".into());
    }
    let mut points = Vec::new();
    for pair in text
        .split([';', '\n'])
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let n = points.len() + 1;
        let numbers: Vec<&str> = pair
            .split(|c: char| c == ':' || c.is_whitespace())
            .filter(|w| !w.is_empty())
            .collect();
        let [radius, height] = numbers[..] else {
            return Err(format!(
                "point {n}: '{pair}' is not a point: it must be a radius and a height"
            ));
        };
        let number = |word: &str| {
            word.parse::<f64>()
                .map_err(|_| format!("point {n}: '{word}' is not a number"))
        };
        points.push(Point {
            radius_mm: number(radius)?,
            z_mm: number(height)?,
        });
    }
    Outline::new(points)
}

/// The points of a profile as the text `parse_points` reads, one point on each line.
pub fn points_text(outline: &Outline) -> String {
    outline
        .points()
        .iter()
        .map(|p| format!("{} {}", p.radius_mm, p.z_mm))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The form of a sheet, as texts; a blank reduction, kerf or ratio is 0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SheetDraft {
    pub name: String,
    pub material: String,
    pub thickness_mm: String,
    pub reduction_mm: String,
    pub kerf_mm: String,
    pub min_aspect_ratio: String,
    pub min_area_ratio: String,
}

impl SheetDraft {
    pub fn to_sheet(&self) -> Result<Sheet, String> {
        let number = |field: &str, text: &str, blank: Option<f64>| -> Result<f64, String> {
            match (text.trim(), blank) {
                ("", Some(v)) => Ok(v),
                (t, _) => t
                    .parse::<f64>()
                    .map_err(|_| format!("{field} '{t}' is not a number")),
            }
        };
        let mut s = Sheet::new(
            &self.name,
            &self.material,
            number("thickness_mm", &self.thickness_mm, None)?,
        );
        s.reduction_mm = number("reduction_mm", &self.reduction_mm, Some(0.0))?;
        s.kerf_mm = number("kerf_mm", &self.kerf_mm, Some(0.0))?;
        s.min_aspect_ratio = number("min_aspect_ratio", &self.min_aspect_ratio, Some(0.0))?;
        s.min_area_ratio = number("min_area_ratio", &self.min_area_ratio, Some(0.0))?;
        s.validate()?;
        Ok(s)
    }
}

/// What the last check of the window said.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Passed,
    Failed,
    /// The table of needs had no row: nothing was looked for.
    Inconclusive,
}

/// The state of the three pages.
#[derive(Debug, Clone, Default)]
pub struct Pages {
    /// The points of the profile, as typed.
    pub profile_text: String,
    /// The tool the text belongs to.
    pub profile_for: Option<u32>,
    pub sheet: SheetDraft,
    /// The table of needs, a file; blank checks the crib only.
    pub needs_file: String,
    pub report: Option<(Verdict, Report)>,
}

impl Window {
    /// Puts in the box of the profile the one of the selected tool, when another tool was selected; a kept profile that does not read is said and its box stays empty.
    pub fn sync_profile(&mut self) {
        if self.pages.profile_for == self.selected {
            return;
        }
        self.pages.profile_for = self.selected;
        self.pages.profile_text.clear();
        let Some(tool) = self.selected.and_then(|id| self.crib.get(id)) else {
            return;
        };
        match outline::get(tool) {
            Ok(Some(o)) => self.pages.profile_text = points_text(&o),
            Ok(None) => {}
            Err(e) => self.status = Status::Failed(e),
        }
    }

    /// Writes in the box the shape the kind of the tool is said to have. The tool does not change.
    pub fn suggest_profile(&mut self) -> bool {
        let Some(tool) = self.selected.and_then(|id| self.crib.get(id)) else {
            self.status = Status::NoSelection;
            return false;
        };
        match outline::default_for(tool) {
            Ok(o) => {
                self.pages.profile_text = points_text(&o);
                self.pages.profile_for = self.selected;
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Keeps the profile of the box in the selected tool; one that does not make sense or does not fit the tool leaves the tool as it was.
    pub fn keep_profile(&mut self) -> bool {
        let text = self.pages.profile_text.clone();
        let Some(id) = self.selected else {
            self.status = Status::NoSelection;
            return false;
        };
        let Some(tool) = self.crib.tools.iter_mut().find(|t| t.id == id) else {
            self.status = Status::NoSelection;
            return false;
        };
        match parse_points(&text).and_then(|o| outline::set(tool, &o)) {
            Ok(()) => {
                self.dirty = true;
                self.status = Status::ProfileKept { id };
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Takes the profile out of the selected tool.
    pub fn clear_profile(&mut self) -> bool {
        let Some(id) = self.selected else {
            self.status = Status::NoSelection;
            return false;
        };
        let cleared = self
            .crib
            .tools
            .iter_mut()
            .find(|t| t.id == id)
            .is_some_and(outline::clear);
        if cleared {
            self.dirty = true;
            self.pages.profile_text.clear();
            self.status = Status::ProfileCleared { id };
        }
        cleared
    }

    /// Adds the sheet of the form to the crib.
    pub fn add_sheet(&mut self) -> bool {
        let added = self.pages.sheet.to_sheet().and_then(|s| {
            let name = s.name.clone();
            self.crib.add_sheet(s).map(|id| (id, name))
        });
        match added {
            Ok((id, name)) => {
                self.dirty = true;
                self.pages.sheet = SheetDraft::default();
                self.status = Status::SheetAdded { name, id };
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    pub fn remove_sheet(&mut self, id: u32) -> bool {
        match self.crib.remove_sheet(id) {
            Ok(s) => {
                self.dirty = true;
                self.status = Status::SheetRemoved { name: s.name, id };
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Checks the crib as it is in the window, with the table of needs when a file is named.
    pub fn run_check(&mut self) -> bool {
        self.pages.report = None;
        let file = self.pages.needs_file.trim().to_string();
        let needs = if file.is_empty() {
            Ok(None)
        } else {
            files::read_text_limited(Path::new(&file), files::mib(self.settings.max_file_mib))
                .and_then(|text| {
                    check::parse_needs(&text, self.settings.max_csv_rows)
                        .map(Some)
                        .map_err(|e| format!("{file}: {e}"))
                })
        };
        let needs = match needs {
            Ok(n) => n,
            Err(e) => {
                self.status = Status::Failed(e);
                return false;
            }
        };
        let empty = needs.as_ref().is_some_and(Vec::is_empty);
        let report = check::check(
            &self.crib,
            needs.as_deref().unwrap_or_default(),
            self.settings.check_tolerance_mm,
        );
        let verdict = if !report.passed() {
            Verdict::Failed
        } else if empty {
            Verdict::Inconclusive
        } else {
            Verdict::Passed
        };
        self.pages.report = Some((verdict, report));
        self.status = Status::Ready;
        true
    }
}

impl Verdict {
    /// The verdict in the language of the person.
    pub fn text(&self, lang: Lang) -> &'static str {
        use crate::lang::Msg;
        match self {
            Verdict::Passed => Msg::CheckPass,
            Verdict::Failed => Msg::CheckFail,
            Verdict::Inconclusive => Msg::VerdictInconclusive,
        }
        .tr(lang)
    }
}
