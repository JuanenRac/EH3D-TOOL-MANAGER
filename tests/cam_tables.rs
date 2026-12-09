// =============================================================================
// EH3D-TOOL-MANAGER - tests/cam_tables.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The two tables that other programs of the suite read: the milling program reads the tools by the names of their columns and the stencil program reads the width of a laser tool
//! and the sheets. A column that is renamed or a kind that is written another way would stop them, so the names are held here.

use eh3d_tool_manager::csv::{parse_records, to_csv, to_sheets_csv};
use eh3d_tool_manager::model::{Crib, Kind, Tool};
use eh3d_tool_manager::sheet::Sheet;

/// The value of the column called `name` in the first row under the header.
fn cell(rows: &[Vec<String>], name: &str) -> String {
    let at = rows[0]
        .iter()
        .position(|h| h == name)
        .unwrap_or_else(|| panic!("no column {name} in {:?}", rows[0]));
    rows[1][at].clone()
}

#[test]
fn the_table_of_tools_keeps_the_columns_and_kinds_the_cam_programs_read() {
    for (kind, word) in [
        (Kind::Drill, "drill"),
        (Kind::EndMill, "end-mill"),
        (Kind::VBit, "v-bit"),
        (Kind::Engraver, "engraver"),
        (Kind::Laser, "laser"),
        (Kind::Nozzle, "nozzle"),
    ] {
        let mut crib = Crib::default();
        let mut tool = Tool::new("the tool", kind, 0.2);
        if matches!(kind, Kind::VBit | Kind::Engraver) {
            tool.tip_angle_deg = Some(30.0);
        }
        crib.add(tool).unwrap();
        let rows = parse_records(&to_csv(&crib)).unwrap();
        assert_eq!(cell(&rows, "id"), "1");
        assert_eq!(cell(&rows, "name"), "the tool");
        assert_eq!(cell(&rows, "kind"), word);
        assert_eq!(cell(&rows, "diameter_mm"), "0.2");
        let angle = cell(&rows, "tip_angle_deg");
        assert_eq!(
            angle,
            if matches!(kind, Kind::VBit | Kind::Engraver) {
                "30"
            } else {
                ""
            }
        );
    }
}

#[test]
fn the_table_of_sheets_keeps_the_columns_the_stencil_program_reads() {
    let mut crib = Crib::default();
    let mut sheet = Sheet::new("foil", "stainless", 0.12);
    sheet.reduction_mm = 0.02;
    sheet.kerf_mm = 0.05;
    sheet.min_aspect_ratio = 1.5;
    sheet.min_area_ratio = 0.66;
    crib.add_sheet(sheet).unwrap();
    let rows = parse_records(&to_sheets_csv(&crib)).unwrap();
    for (name, value) in [
        ("name", "foil"),
        ("kind", "sheet"),
        ("material", "stainless"),
        ("thickness_mm", "0.12"),
        ("reduction_mm", "0.02"),
        ("kerf_mm", "0.05"),
        ("min_aspect_ratio", "1.5"),
        ("min_area_ratio", "0.66"),
    ] {
        assert_eq!(cell(&rows, name), value, "{name}");
    }
}
