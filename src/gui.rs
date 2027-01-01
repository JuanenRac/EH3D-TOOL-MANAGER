// =============================================================================
// EH3D-TOOL-MANAGER - src/gui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window itself (built with the `gui` feature): it draws the state of `window::Window` and passes on what the person does. Everything that can be decided without a screen is
//! decided there, in code that is tested. The window has five pages: the tools with their form, the calculator of feeds and speeds, the 2D profile, the sheets and the check.

use crate::browse::{self, Browser};
use crate::calc::{
    CHIP_FRACTION_LIMITS, DRILL_PLUNGE_LIMITS, MATERIALS, MAX_PASS_LIMITS, PASS_FRACTION_LIMITS,
    PLUNGE_RATIO_LIMITS, SURFACE_SPEED_LIMITS, V_BIT_ANGLE_LIMITS, V_BIT_FLAT_LIMITS,
    WORKING_LIMITS,
};
use crate::lang::{fill, Lang, Msg};
use crate::model::{Wear, KINDS};
use crate::outline::Outline;
use crate::pages::{parse_points, Verdict};
use crate::settings::MIN_WINDOW;
use crate::shot::{ShotRequest, ShotTheme, PATIENCE_FRAMES};
use crate::window::{
    fmt_num, kind_msg, material_msg, wear_text, Answer, SortKey, Tab, WearFilter, Window,
};
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Stroke};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// the colours of the theme Forge, the one the other programs of the suite start with: amber on charcoal
const PANEL: Color32 = Color32::from_rgb(0x17, 0x13, 0x10);
const RAISED: Color32 = Color32::from_rgb(0x22, 0x1c, 0x17);
const TEXT: Color32 = Color32::from_rgb(0xf4, 0xec, 0xe0);
const DIM: Color32 = Color32::from_rgb(0x9c, 0x8d, 0x7a);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const OK: Color32 = Color32::from_rgb(0x9b, 0xe3, 0x4a);
const DANGER: Color32 = Color32::from_rgb(0xff, 0x54, 0x70);

const PROGRAM_NAME: &str = "EH3D-TOOL-MANAGER";

struct App {
    win: Window,
    /// The picture mode, while the window is there only to be photographed.
    shot: Option<ShotState>,
    /// The window of files, while the person is choosing one.
    dialog: Option<Dialog>,
}

/// The box a chosen file goes into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Crib,
    Csv,
}

/// What the window of files answered.
enum Outcome {
    Cancel,
    Pick(PathBuf),
}

/// The window that chooses a file.
struct Dialog {
    browser: Browser,
    target: Target,
}

/// Draws the window that chooses a file and says what the person chose.
fn show_dialog(ctx: &egui::Context, d: &mut Dialog, lang: Lang) -> Option<Outcome> {
    let mut outcome = None;
    let mut open = true;
    let title = match d.target {
        Target::Crib => Msg::OpenCribTitle,
        Target::Csv => Msg::OpenCsvTitle,
    };
    egui::Window::new(title.tr(lang))
        .open(&mut open)
        .collapsible(false)
        .default_size([620.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(Msg::Up.tr(lang)).clicked() {
                    d.browser.up();
                }
                let edit = egui::TextEdit::singleline(&mut d.browser.path_text)
                    .desired_width(ui.available_width());
                let response = ui.add(edit);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(p) = d.browser.go_typed() {
                        outcome = Some(Outcome::Pick(p));
                    }
                }
            });
            if let Some(e) = &d.browser.error {
                ui.colored_label(DANGER, e.as_str());
            }
            if ui
                .checkbox(&mut d.browser.show_all, Msg::AllFiles.tr(lang))
                .changed()
            {
                d.browser.refresh();
            }
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    if d.browser.entries.is_empty() {
                        ui.label(egui::RichText::new(Msg::EmptyFolder.tr(lang)).color(DIM));
                    }
                    for e in d.browser.entries.clone() {
                        let label = if e.is_dir {
                            format!("{}/", e.name)
                        } else {
                            format!("{}    ({})", e.name, browse::size_text(e.size))
                        };
                        if !ui.selectable_label(false, label).clicked() {
                            continue;
                        }
                        if let Some(p) = d.browser.enter(&e.name) {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                });
            ui.separator();
            if ui.button(Msg::Cancel.tr(lang)).clicked() {
                outcome = Some(Outcome::Cancel);
            }
        });
    if !open && outcome.is_none() {
        outcome = Some(Outcome::Cancel);
    }
    outcome
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).strong().color(ACCENT));
}

/// A label and a box to write in, side by side (two cells of a grid).
fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String) {
    ui.label(label);
    ui.add(egui::TextEdit::singleline(value).desired_width(150.0));
}

/// A label and a number that is changed by dragging or by writing, kept inside its limits (one row of a grid).
fn number_row(ui: &mut egui::Ui, label: &str, value: &mut f64, limits: (f64, f64), speed: f64) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(value)
            .speed(speed)
            .range(limits.0..=limits.1)
            .max_decimals(4),
    );
    ui.end_row();
}

/// The half profile and its mirror image, the tip at the bottom.
fn draw_profile(ui: &mut egui::Ui, outline: &Outline) {
    let (response, painter) = ui.allocate_painter(egui::vec2(320.0, 320.0), egui::Sense::hover());
    let rect = response.rect.shrink(8.0);
    let (radius, height) = (outline.max_radius_mm(), outline.height_mm());
    let scale = (f64::from(rect.width()) / (2.0 * radius).max(1e-6))
        .min(f64::from(rect.height()) / height.max(1e-6));
    let at = |r: f64, z: f64| {
        egui::pos2(
            rect.center().x + (r * scale) as f32,
            rect.bottom() - (z * scale) as f32,
        )
    };
    let ink = Stroke::new(1.5, ACCENT);
    for side in [1.0, -1.0] {
        for w in outline.points().windows(2) {
            painter.line_segment(
                [
                    at(side * w[0].radius_mm, w[0].z_mm),
                    at(side * w[1].radius_mm, w[1].z_mm),
                ],
                ink,
            );
        }
    }
    if let Some(top) = outline.points().last() {
        painter.line_segment(
            [at(-top.radius_mm, top.z_mm), at(top.radius_mm, top.z_mm)],
            ink,
        );
    }
    painter.line_segment([at(0.0, 0.0), at(0.0, height)], Stroke::new(1.0, DIM));
}

impl App {
    fn new(win: Window) -> App {
        App {
            win,
            shot: None,
            dialog: None,
        }
    }

    /// Opens the window of files for the crib or for the CSV table, in the folder of what is written in its box.
    fn ask(&mut self, target: Target) {
        let (text, extensions): (&str, &[&'static str]) = match target {
            Target::Crib => (&self.win.file_text, &["json"]),
            Target::Csv => (&self.win.csv_text, &["csv"]),
        };
        let folder = Window::folder_of(text)
            .filter(|f| f.is_dir())
            .unwrap_or_else(browse::start_dir);
        self.dialog = Some(Dialog {
            browser: Browser::new(folder, extensions),
            target,
        });
    }

    fn dialog_window(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        match show_dialog(ctx, &mut dialog, self.win.lang) {
            None => self.dialog = Some(dialog),
            Some(Outcome::Cancel) => {}
            Some(Outcome::Pick(path)) => match dialog.target {
                Target::Crib => self.win.choose_crib(&path),
                Target::Csv => self.win.choose_csv(&path),
            },
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(PROGRAM_NAME)
                        .strong()
                        .size(18.0)
                        .color(ACCENT),
                );
                ui.separator();
                for tab in Tab::ALL {
                    ui.selectable_value(&mut self.win.tab, tab, tab.msg().tr(lang));
                }
                if self.win.dirty {
                    ui.separator();
                    ui.label(egui::RichText::new(Msg::Unsaved.tr(lang)).color(ACCENT));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.win.lang.name())
                        .show_ui(ui, |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.win.lang, l, l.name());
                            }
                        });
                    ui.label(egui::RichText::new(Msg::Language.tr(lang)).color(DIM));
                });
            });
        });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::bottom("status").show(ui, |ui| {
            let colour = if self.win.status.is_problem() {
                DANGER
            } else {
                OK
            };
            ui.label(egui::RichText::new(self.win.status.text(lang)).color(colour));
        });
    }

    fn files_section(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.horizontal(|ui| {
            ui.label(Msg::CribFile.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.file_text).desired_width(420.0));
            if ui.button(Msg::Browse.tr(lang)).clicked() {
                self.ask(Target::Crib);
            }
            if ui.button(Msg::Open.tr(lang)).clicked() {
                self.win.request_open();
            }
            if ui.button(Msg::Save.tr(lang)).clicked() {
                self.win.request_save();
            }
            if ui.button(Msg::RestoreBackup.tr(lang)).clicked() {
                self.win.request_restore();
            }
            if ui.button(Msg::NewCrib.tr(lang)).clicked() {
                self.win.request_new();
            }
        });
        ui.horizontal(|ui| {
            ui.label(Msg::CsvFile.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.csv_text).desired_width(420.0));
            if ui.button(Msg::Browse.tr(lang)).clicked() {
                self.ask(Target::Csv);
            }
            if ui.button(Msg::ImportCsv.tr(lang)).clicked() {
                self.win.request_import();
            }
            if ui.button(Msg::ExportCsv.tr(lang)).clicked() {
                self.win.export_csv();
            }
            ui.checkbox(&mut self.win.overwrite_csv, Msg::Overwrite.tr(lang));
        });
    }

    fn filters_section(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.horizontal_wrapped(|ui| {
            ui.label(Msg::Search.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.search).desired_width(160.0));
            let kind_text = match self.win.kind_filter {
                Some(k) => kind_msg(k).tr(lang),
                None => Msg::AllKinds.tr(lang),
            };
            egui::ComboBox::from_id_salt("kind_filter")
                .selected_text(kind_text)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.win.kind_filter, None, Msg::AllKinds.tr(lang));
                    for k in KINDS {
                        ui.selectable_value(
                            &mut self.win.kind_filter,
                            Some(k),
                            kind_msg(k).tr(lang),
                        );
                    }
                });
            ui.label(Msg::WearLabel.tr(lang));
            egui::ComboBox::from_id_salt("wear_filter")
                .selected_text(self.win.wear_filter.msg().tr(lang))
                .show_ui(ui, |ui| {
                    for f in WearFilter::ALL {
                        ui.selectable_value(&mut self.win.wear_filter, f, f.msg().tr(lang));
                    }
                });
            ui.label(Msg::SortBy.tr(lang));
            egui::ComboBox::from_id_salt("sort_key")
                .selected_text(self.win.sort.msg().tr(lang))
                .show_ui(ui, |ui| {
                    for s in SortKey::ALL {
                        ui.selectable_value(&mut self.win.sort, s, s.msg().tr(lang));
                    }
                });
            ui.checkbox(&mut self.win.descending, Msg::Descending.tr(lang));
        });
    }

    fn table(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let rows = self.win.visible();
        let total = self.win.crib.tools.len();
        let shown = fill(
            Msg::Showing.tr(lang),
            &[rows.len().to_string().as_str(), total.to_string().as_str()],
        );
        ui.label(egui::RichText::new(shown).color(DIM));
        if total == 0 {
            ui.label(egui::RichText::new(Msg::NoTools.tr(lang)).color(DIM));
        } else if rows.is_empty() {
            ui.label(egui::RichText::new(Msg::NoMatch.tr(lang)).color(DIM));
        }
        let selected = self.win.selected;
        let (mut choose, mut edit, mut remove): (Option<u32>, Option<u32>, Option<u32>) =
            (None, None, None);
        egui::Grid::new("tools")
            .striped(true)
            .num_columns(11)
            .show(ui, |ui| {
                for head in [
                    Msg::ColId,
                    Msg::ColName,
                    Msg::KindLabel,
                    Msg::ColDiameter,
                    Msg::ColFlutes,
                    Msg::ColAngle,
                    Msg::ColHours,
                    Msg::ColHoles,
                    Msg::WearLabel,
                ] {
                    ui.label(egui::RichText::new(head.tr(lang)).color(DIM));
                }
                ui.label("");
                ui.label("");
                ui.end_row();
                for &i in &rows {
                    let Some(t) = self.win.crib.tools.get(i) else {
                        continue;
                    };
                    if ui
                        .selectable_label(selected == Some(t.id), t.id.to_string())
                        .clicked()
                    {
                        choose = Some(t.id);
                    }
                    let assumed = t.assumed();
                    if assumed.is_empty() {
                        ui.label(t.name.as_str());
                    } else {
                        let names = assumed.join(", ");
                        ui.label(format!("{} *", t.name))
                            .on_hover_text(fill(Msg::AssumedFields.tr(lang), &[names.as_str()]));
                    }
                    ui.label(kind_msg(t.kind).tr(lang));
                    ui.label(fmt_num(t.diameter_mm));
                    ui.label(t.flutes.to_string());
                    ui.label(t.tip_angle_deg.map(fmt_num).unwrap_or_default());
                    ui.label(fmt_num(t.hours));
                    ui.label(t.holes.to_string());
                    let wear = t.wear();
                    let colour = match wear {
                        Wear::Good(_) => OK,
                        Wear::Soon(_) => ACCENT,
                        Wear::Replace => DANGER,
                    };
                    ui.label(egui::RichText::new(wear_text(wear, lang)).color(colour));
                    if ui.small_button(Msg::Edit.tr(lang)).clicked() {
                        edit = Some(t.id);
                    }
                    if ui.small_button(Msg::Remove.tr(lang)).clicked() {
                        remove = Some(t.id);
                    }
                    ui.end_row();
                }
            });
        if let Some(id) = choose {
            self.win.selected = Some(id);
        }
        if let Some(id) = edit {
            self.win.edit(id);
        }
        if let Some(id) = remove {
            self.win.request_remove(id);
        }
    }

    fn form(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let editing = self.win.draft.id != 0;
        let title = if editing {
            fill(
                Msg::FormEdit.tr(lang),
                &[self.win.draft.id.to_string().as_str()],
            )
        } else {
            Msg::FormNew.tr(lang).to_string()
        };
        heading(ui, &title);
        ui.separator();
        if let Some(t) = self.win.crib.get(self.win.draft.id) {
            let names = t.assumed().join(", ");
            if !names.is_empty() {
                let text = fill(Msg::AssumedFields.tr(lang), &[names.as_str()]);
                ui.label(egui::RichText::new(text).color(ACCENT));
            }
        }
        let d = &mut self.win.draft;
        egui::Grid::new("form").num_columns(4).show(ui, |ui| {
            text_field(ui, Msg::ColName.tr(lang), &mut d.name);
            ui.label(Msg::KindLabel.tr(lang));
            egui::ComboBox::from_id_salt("form_kind")
                .selected_text(kind_msg(d.kind).tr(lang))
                .show_ui(ui, |ui| {
                    for k in KINDS {
                        ui.selectable_value(&mut d.kind, k, kind_msg(k).tr(lang));
                    }
                });
            ui.end_row();
            text_field(ui, Msg::ColDiameter.tr(lang), &mut d.diameter_mm);
            text_field(ui, Msg::ColFlutes.tr(lang), &mut d.flutes);
            ui.end_row();
            text_field(ui, Msg::FTipAngle.tr(lang), &mut d.tip_angle_deg);
            text_field(ui, Msg::FLength.tr(lang), &mut d.length_mm);
            ui.end_row();
            text_field(ui, Msg::FShank.tr(lang), &mut d.shank_mm);
            text_field(ui, Msg::FMaterial.tr(lang), &mut d.material);
            ui.end_row();
            text_field(ui, Msg::ColHours.tr(lang), &mut d.hours);
            text_field(ui, Msg::FMeters.tr(lang), &mut d.meters);
            ui.end_row();
            text_field(ui, Msg::ColHoles.tr(lang), &mut d.holes);
            text_field(ui, Msg::FMaxHours.tr(lang), &mut d.max_hours);
            ui.end_row();
            text_field(ui, Msg::FMaxHoles.tr(lang), &mut d.max_holes);
            text_field(ui, Msg::FMaxMeters.tr(lang), &mut d.max_meters);
            ui.end_row();
            text_field(ui, Msg::FWarnPercent.tr(lang), &mut d.warn_percent);
            ui.end_row();
        });
        let apply_text = if editing {
            Msg::SaveChanges
        } else {
            Msg::AddTool
        };
        ui.horizontal(|ui| {
            if ui.button(apply_text.tr(lang)).clicked() {
                self.win.apply_draft();
            }
            if ui.button(Msg::ClearForm.tr(lang)).clicked() {
                self.win.clear_form();
            }
        });
    }

    fn use_section(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let Some(id) = self.win.selected_tool().map(|t| t.id) else {
            return;
        };
        heading(
            ui,
            &fill(Msg::UseTitle.tr(lang), &[id.to_string().as_str()]),
        );
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(Msg::ColHours.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.use_hours).desired_width(70.0));
            ui.label(Msg::FMeters.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.use_meters).desired_width(70.0));
            ui.label(Msg::ColHoles.tr(lang));
            ui.add(egui::TextEdit::singleline(&mut self.win.use_holes).desired_width(70.0));
            if ui.button(Msg::AddUse.tr(lang)).clicked() {
                self.win.record_use();
            }
        });
    }

    fn tools_page(&mut self, ui: &mut egui::Ui, lang: Lang) {
        self.files_section(ui, lang);
        ui.separator();
        self.filters_section(ui, lang);
        ui.add_space(4.0);
        self.table(ui, lang);
        ui.add_space(12.0);
        self.form(ui, lang);
        ui.add_space(12.0);
        self.use_section(ui, lang);
    }

    fn calc_inputs(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.label(egui::RichText::new(Msg::CalcIntro.tr(lang)).color(DIM));
        let mut pick = None;
        egui::ComboBox::from_id_salt("calc_from_crib")
            .selected_text(Msg::FromCrib.tr(lang))
            .show_ui(ui, |ui| {
                for t in &self.win.crib.tools {
                    if ui
                        .selectable_label(false, format!("{} {}", t.id, t.name))
                        .clicked()
                    {
                        pick = Some(t.id);
                    }
                }
            });
        if let Some(id) = pick {
            self.win.selected = Some(id);
            self.win.calc_from_selected();
        }
        let c = &mut self.win.calc;
        egui::Grid::new("calc_inputs")
            .num_columns(4)
            .show(ui, |ui| {
                ui.label(Msg::KindLabel.tr(lang));
                egui::ComboBox::from_id_salt("calc_kind")
                    .selected_text(kind_msg(c.kind).tr(lang))
                    .show_ui(ui, |ui| {
                        for k in KINDS {
                            ui.selectable_value(&mut c.kind, k, kind_msg(k).tr(lang));
                        }
                    });
                text_field(ui, Msg::ColDiameter.tr(lang), &mut c.diameter_mm);
                ui.end_row();
                text_field(ui, Msg::ColFlutes.tr(lang), &mut c.flutes);
                text_field(ui, Msg::FTipAngle.tr(lang), &mut c.tip_angle_deg);
                ui.end_row();
                ui.label(Msg::WorkMaterial.tr(lang));
                egui::ComboBox::from_id_salt("calc_material")
                    .selected_text(material_msg(c.material).tr(lang))
                    .show_ui(ui, |ui| {
                        for m in MATERIALS {
                            ui.selectable_value(&mut c.material, m, material_msg(m).tr(lang));
                        }
                    });
                text_field(ui, Msg::MaxRpm.tr(lang), &mut c.max_rpm);
                ui.end_row();
                text_field(ui, Msg::CutDepth.tr(lang), &mut c.depth_mm);
                ui.end_row();
            });
    }

    fn calc_result(&self, ui: &mut egui::Ui, lang: Lang) {
        heading(ui, Msg::Result.tr(lang));
        ui.separator();
        let calculation = match self.win.calc.compute() {
            Ok(c) => c,
            Err(e) => {
                ui.colored_label(DANGER, e.as_str());
                return;
            }
        };
        let cut = calculation.cut;
        egui::Grid::new("calc_result")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(egui::RichText::new(Msg::ResRpm.tr(lang)).color(DIM));
                ui.label(format!("{} rpm", fmt_num(cut.rpm)));
                ui.end_row();
                // a drill does not move sideways: it has a plunge and no feed
                if calculation.trace.kind != crate::model::Kind::Drill {
                    ui.label(egui::RichText::new(Msg::ResFeed.tr(lang)).color(DIM));
                    ui.label(format!("{} mm/min", fmt_num(cut.feed_mm_min)));
                    ui.end_row();
                }
                ui.label(egui::RichText::new(Msg::ResPlunge.tr(lang)).color(DIM));
                ui.label(format!("{} mm/min", fmt_num(cut.plunge_mm_min)));
                ui.end_row();
                ui.label(egui::RichText::new(Msg::ResPass.tr(lang)).color(DIM));
                ui.label(format!("{} mm", fmt_num(cut.pass_depth_mm)));
                ui.end_row();
                if let Some(width) = calculation.trace.v_width_mm {
                    ui.label(egui::RichText::new(Msg::ResVWidth.tr(lang)).color(DIM));
                    ui.label(format!("{} mm", fmt_num(width)));
                    ui.end_row();
                }
            });
        if cut.rpm_limited {
            ui.colored_label(ACCENT, Msg::SpindleLimits.tr(lang));
        }
        if calculation.trace.uses_point {
            ui.label(egui::RichText::new(Msg::PointNote.tr(lang)).color(DIM));
        }
        ui.add_space(8.0);
        heading(ui, Msg::Formulas.tr(lang));
        ui.separator();
        for line in calculation.explain(lang) {
            ui.label(egui::RichText::new(line).monospace());
        }
    }

    fn calc_params(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let mut reset = false;
        ui.collapsing(Msg::Parameters.tr(lang), |ui| {
            let p = &mut self.win.calc.params;
            egui::Grid::new("calc_materials")
                .striped(true)
                .num_columns(3)
                .show(ui, |ui| {
                    ui.label("");
                    ui.label(egui::RichText::new(Msg::ParSurface.tr(lang)).color(DIM));
                    ui.label(egui::RichText::new(Msg::ParChip.tr(lang)).color(DIM));
                    ui.end_row();
                    for (k, m) in MATERIALS.into_iter().enumerate() {
                        ui.label(material_msg(m).tr(lang));
                        ui.add(
                            egui::DragValue::new(&mut p.surface_speed[k])
                                .speed(1.0)
                                .range(SURFACE_SPEED_LIMITS.0..=SURFACE_SPEED_LIMITS.1),
                        );
                        ui.add(
                            egui::DragValue::new(&mut p.chip_fraction[k])
                                .speed(0.001)
                                .range(CHIP_FRACTION_LIMITS.0..=CHIP_FRACTION_LIMITS.1)
                                .max_decimals(4),
                        );
                        ui.end_row();
                    }
                });
            egui::Grid::new("calc_factors")
                .num_columns(2)
                .show(ui, |ui| {
                    number_row(
                        ui,
                        Msg::ParWorkingMin.tr(lang),
                        &mut p.working_min_mm,
                        WORKING_LIMITS,
                        0.01,
                    );
                    number_row(
                        ui,
                        Msg::ParWorkingMax.tr(lang),
                        &mut p.working_max_mm,
                        WORKING_LIMITS,
                        0.01,
                    );
                    number_row(
                        ui,
                        Msg::ParMinWorking.tr(lang),
                        &mut p.min_working_mm,
                        WORKING_LIMITS,
                        0.01,
                    );
                    number_row(
                        ui,
                        Msg::ParDrillPlunge.tr(lang),
                        &mut p.drill_plunge,
                        DRILL_PLUNGE_LIMITS,
                        0.001,
                    );
                    number_row(
                        ui,
                        Msg::ParPlungeRatio.tr(lang),
                        &mut p.plunge_ratio,
                        PLUNGE_RATIO_LIMITS,
                        0.01,
                    );
                    number_row(
                        ui,
                        Msg::ParPassFraction.tr(lang),
                        &mut p.pass_fraction,
                        PASS_FRACTION_LIMITS,
                        0.01,
                    );
                    number_row(
                        ui,
                        Msg::ParMaxPass.tr(lang),
                        &mut p.max_pass_mm,
                        MAX_PASS_LIMITS,
                        0.05,
                    );
                    number_row(
                        ui,
                        Msg::ParVAngle.tr(lang),
                        &mut p.v_bit_angle_deg,
                        V_BIT_ANGLE_LIMITS,
                        1.0,
                    );
                    number_row(
                        ui,
                        Msg::ParVFlat.tr(lang),
                        &mut p.v_bit_flat_mm,
                        V_BIT_FLAT_LIMITS,
                        0.01,
                    );
                });
            if ui.button(Msg::ResetParams.tr(lang)).clicked() {
                reset = true;
            }
        });
        if reset {
            self.win.reset_params();
        }
    }

    fn calc_page(&mut self, ui: &mut egui::Ui, lang: Lang) {
        self.calc_inputs(ui, lang);
        if !self.win.calc.tool_assumed.is_empty() {
            let text = fill(
                Msg::AssumedFields.tr(lang),
                &[self.win.calc.tool_assumed.as_str()],
            );
            ui.label(egui::RichText::new(text).color(ACCENT));
        }
        ui.add_space(8.0);
        self.calc_result(ui, lang);
        ui.add_space(8.0);
        self.calc_params(ui, lang);
    }

    fn profile_page(&mut self, ui: &mut egui::Ui, lang: Lang) {
        self.win.sync_profile();
        let Some((id, name)) = self.win.selected_tool().map(|t| (t.id, t.name.clone())) else {
            ui.label(egui::RichText::new(Msg::ProfileSelect.tr(lang)).color(DIM));
            return;
        };
        heading(ui, &format!("{id}  {name}"));
        ui.label(egui::RichText::new(Msg::ProfileHint.tr(lang)).color(DIM));
        ui.add(
            egui::TextEdit::multiline(&mut self.win.pages.profile_text)
                .desired_rows(6)
                .desired_width(220.0),
        );
        ui.horizontal(|ui| {
            if ui.button(Msg::ProfileDefault.tr(lang)).clicked() {
                self.win.suggest_profile();
            }
            if ui.button(Msg::ProfileKeep.tr(lang)).clicked() {
                self.win.keep_profile();
            }
            if ui.button(Msg::ProfileClear.tr(lang)).clicked() {
                self.win.clear_profile();
            }
            if ui.button(Msg::Save.tr(lang)).clicked() {
                self.win.request_save();
            }
        });
        match parse_points(&self.win.pages.profile_text) {
            Ok(outline) => draw_profile(ui, &outline),
            Err(e) if !self.win.pages.profile_text.trim().is_empty() => {
                ui.colored_label(DANGER, e);
            }
            Err(_) => {}
        }
    }

    fn sheets_page(&mut self, ui: &mut egui::Ui, lang: Lang) {
        let mut remove = None;
        if self.win.crib.sheets.is_empty() {
            ui.label(egui::RichText::new(Msg::NoSheets.tr(lang)).color(DIM));
        }
        egui::Grid::new("sheets")
            .striped(true)
            .num_columns(4)
            .show(ui, |ui| {
                for s in &self.win.crib.sheets {
                    ui.label(s.id.to_string());
                    ui.label(format!("{}  {}", s.name, s.material));
                    ui.label(format!("{} mm", fmt_num(s.thickness_mm)));
                    if ui.button(Msg::Remove.tr(lang)).clicked() {
                        remove = Some(s.id);
                    }
                    ui.end_row();
                }
            });
        if let Some(id) = remove {
            self.win.remove_sheet(id);
        }
        ui.add_space(12.0);
        let draft = &mut self.win.pages.sheet;
        egui::Grid::new("sheet_form").num_columns(2).show(ui, |ui| {
            for (label, value) in [
                (Msg::ColName, &mut draft.name),
                (Msg::FMaterial, &mut draft.material),
                (Msg::SheetThickness, &mut draft.thickness_mm),
                (Msg::SheetReduction, &mut draft.reduction_mm),
                (Msg::SheetKerf, &mut draft.kerf_mm),
                (Msg::SheetAspect, &mut draft.min_aspect_ratio),
                (Msg::SheetArea, &mut draft.min_area_ratio),
            ] {
                text_field(ui, label.tr(lang), value);
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            if ui.button(Msg::SheetAdd.tr(lang)).clicked() {
                self.win.add_sheet();
            }
            if ui.button(Msg::Save.tr(lang)).clicked() {
                self.win.request_save();
            }
        });
    }

    fn check_page(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.label(Msg::CheckNeeds.tr(lang));
        ui.add(egui::TextEdit::singleline(&mut self.win.pages.needs_file).desired_width(420.0));
        if ui.button(Msg::CheckRun.tr(lang)).clicked() {
            self.win.run_check();
        }
        if let Some((verdict, report)) = &self.win.pages.report {
            let colour = if *verdict == Verdict::Passed {
                OK
            } else {
                DANGER
            };
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(verdict.text(lang))
                    .strong()
                    .color(colour),
            );
            for line in &report.problems {
                ui.colored_label(DANGER, line);
            }
            for line in &report.warnings {
                ui.colored_label(ACCENT, line);
            }
        }
    }

    /// The question about something that would lose data, above everything until it is answered.
    fn question(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.win.pending.clone() else {
            return;
        };
        let lang = self.win.lang;
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("question")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(pending.text(lang));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if pending.offers_save() && ui.button(Msg::Save.tr(lang)).clicked() {
                    answer = Some(Answer::Save);
                }
                if ui.button(pending.go().tr(lang)).clicked() {
                    answer = Some(Answer::Go);
                }
                if ui.button(Msg::Cancel.tr(lang)).clicked() {
                    answer = Some(Answer::Cancel);
                }
            });
        });
        if answer.is_none() && modal.should_close() {
            answer = Some(Answer::Cancel);
        }
        if let Some(a) = answer {
            self.win.answer(a);
        }
    }

    fn centre(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.win.tab {
                Tab::Tools => self.tools_page(ui, lang),
                Tab::Calc => self.calc_page(ui, lang),
                Tab::Profile => self.profile_page(ui, lang),
                Tab::Sheets => self.sheets_page(ui, lang),
                Tab::Check => self.check_page(ui, lang),
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.win.pending.is_none()
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S))
        {
            self.win.request_save();
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.win.request_close() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        self.top_bar(ui);
        self.status_bar(ui);
        self.centre(ui);
        self.dialog_window(&ctx);
        self.question(&ctx);
        if self.win.close_now {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.shot_tick(&ctx);
    }
}

/// The icon of the program for the window, from the file of the brand.
fn window_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../images/brand/png/icon-256.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// The fonts of the system that draw Japanese and Chinese are added to the ones of egui, which have no such letters.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

/// The colours of the theme Forge for the controls of egui.
fn apply_theme(ctx: &egui::Context, theme: ShotTheme) {
    match theme {
        ShotTheme::Forge => {}
        ShotTheme::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
            return;
        }
        ShotTheme::Light => {
            ctx.set_visuals(egui::Visuals::light());
            return;
        }
    }
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = RAISED;
    v.extreme_bg_color = Color32::from_rgb(0x14, 0x11, 0x0e);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.widgets.inactive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110));
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x28, 0x1c);
    v.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    ctx.set_visuals(v);
}

/// Opens the window for the program whose files are in `data_dir`. The size of the window, the language and the numbers of the calculator come from `tools.cfg` there.
pub fn run(data_dir: PathBuf, tab: Tab) -> eframe::Result {
    let mut win = Window::new(data_dir);
    win.tab = tab;
    let size = [
        win.settings.window_width as f32,
        win.settings.window_height as f32,
    ];
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(size)
        .with_min_inner_size([MIN_WINDOW.0 as f32, MIN_WINDOW.1 as f32])
        .with_title(PROGRAM_NAME);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        PROGRAM_NAME,
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, ShotTheme::Forge);
            Ok(Box::new(App::new(win)))
        }),
    )
}

/// How the picture mode ended: nothing yet, the file was written, or the reason it was not.
type ShotOutcome = Arc<Mutex<Option<Result<(), String>>>>;

/// The picture being taken.
struct ShotState {
    request: ShotRequest,
    frame: u32,
    outcome: ShotOutcome,
}

impl App {
    /// Counts the frames, asks for the picture after the frames waited, writes it and closes the window when it is written or when it does not come.
    fn shot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frame += 1;
        ctx.request_repaint();
        let due = 3 + shot.request.wait;
        let finished = match shot.outcome.lock() {
            Ok(slot) => slot.is_some(),
            Err(_) => true,
        };
        if finished {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if shot.frame == due {
            let (output, replace) = (shot.request.output.clone(), shot.request.replace);
            let (outcome, repaint) = (shot.outcome.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    let result = save_shot_png(&image, &output, replace);
                    if let Ok(mut slot) = outcome.lock() {
                        *slot = Some(result);
                    }
                    repaint.request_repaint();
                }),
            ));
        } else if shot.frame > due + PATIENCE_FRAMES {
            if let Ok(mut slot) = shot.outcome.lock() {
                *slot = Some(Err(
                    "the picture did not come back from the window".to_owned()
                ));
            }
        }
    }
}

/// Writes the picture the window gave back as a PNG file, a new file unless `replace` is true.
fn save_shot_png(image: &egui::ColorImage, path: &Path, replace: bool) -> Result<(), String> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let file = open
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.size[0] as u32,
        image.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    // the end of the file is written here, so that a failure is reported and not lost in a drop
    writer.finish().map_err(|e| e.to_string())
}

/// Opens the window at the size asked, shows the crib file, saves the picture as the request says and closes by itself. The window keeps no settings. The answer is the reason when the
/// picture could not be written.
pub fn run_shot(
    crib: Option<PathBuf>,
    lang: Lang,
    tab: Tab,
    request: ShotRequest,
) -> Result<(), String> {
    if !request.replace && request.output.exists() {
        return Err(format!(
            "{} exists; give --replace to write over it",
            request.output.display()
        ));
    }
    let folder = request
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    if folder.is_some_and(|dir| !dir.is_dir()) {
        return Err(format!(
            "the folder of {} does not exist",
            request.output.display()
        ));
    }
    if let Some(missing) = crib.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not a file", missing.display()));
    }
    let mut win = Window::for_shot(crib, lang);
    win.tab = tab;
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([request.size.0 as f32, request.size.1 as f32])
        .with_title(PROGRAM_NAME);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let outcome: ShotOutcome = Arc::new(Mutex::new(None));
    let outcome_for_app = outcome.clone();
    let theme = request.theme;
    eframe::run_native(
        PROGRAM_NAME,
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, theme);
            let mut app = App::new(win);
            app.shot = Some(ShotState {
                request,
                frame: 0,
                outcome: outcome_for_app,
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())?;
    let taken = outcome.lock().map_err(|e| e.to_string())?.take();
    match taken {
        Some(result) => result,
        None => Err("the window closed before the picture was taken".to_owned()),
    }
}
