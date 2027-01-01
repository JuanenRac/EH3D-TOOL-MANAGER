// =============================================================================
// EH3D-TOOL-MANAGER - tests/exchange.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The tables of tools of other programs and the common catalog of the suite. The samples are written for these tests.

use eh3d_tool_manager::exchange::{
    add_to, empty_catalog, from_catalog, parse_catalog, read, to_catalog, write, Format, Options,
    Reason, Units, MAX_TABLE_BYTES,
};
use eh3d_tool_manager::lang::Lang;
use eh3d_tool_manager::model::{Crib, Kind, Tool};
use std::process::Command;

fn options(kind: Kind) -> Options {
    Options {
        kind: Some(kind),
        units: Some(Units::Mm),
        ..Options::default()
    }
}

#[test]
fn a_unit_is_never_guessed_and_a_contradiction_with_the_header_is_refused() {
    let no_units = Options {
        kind: Some(Kind::EndMill),
        ..Options::default()
    };
    assert_eq!(
        read("T1 P1 D0.125", Format::LinuxCnc, &no_units).unwrap_err(),
        Reason::NoUnits
    );
    let inch = Options {
        units: Some(Units::Inch),
        ..Options::default()
    };
    assert_eq!(
        read("M48\nMETRIC\nT1C0.800\n%\n", Format::Excellon, &inch).unwrap_err(),
        Reason::UnitsConflict
    );
}

#[test]
fn a_material_nobody_wrote_is_not_given_to_the_catalog() {
    let mut mine = Crib::default();
    let mut tool = Tool::new("typed", Kind::EndMill, 2.0);
    tool.extra.insert(
        "assumed".into(),
        serde_json::json!(["shank_mm", "material", "flutes"]),
    );
    mine.add(tool).unwrap();
    let mut catalog = empty_catalog();
    to_catalog(&mine, &mut catalog).unwrap();
    assert_eq!(catalog.tools[0].material, None);
    assert_eq!(catalog.tools[0].flutes, None);
}

#[test]
fn a_number_that_was_taken_out_is_not_given_again_after_an_import_of_the_console() {
    let dir = std::env::temp_dir().join(format!("eh3d-tools-numbers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(args)
            .current_dir(&dir)
            .env("EH3D_TOOLS_DIR", &dir)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    assert_eq!(run(&["init", "crib.json"]).0, Some(0));
    for name in ["a", "b", "c"] {
        assert_eq!(run(&["add", "crib.json", name, "drill", "1"]).0, Some(0));
    }
    assert_eq!(run(&["remove", "crib.json", "3"]).0, Some(0));
    let table = run(&["export-csv", "crib.json"]).1;
    std::fs::write(dir.join("t.csv"), table).unwrap();
    assert_eq!(run(&["import-csv", "crib.json", "t.csv"]).0, Some(0));
    let (code, out) = run(&["add", "crib.json", "d", "drill", "1"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("tool 4 added"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn high_speed_steel_gets_no_figure_of_carbide() {
    use eh3d_tool_manager::calc::{feeds_speeds_with, CalcParams, Material};
    let mut tool = Tool::new("h", Kind::EndMill, 3.0);
    tool.material = "HSS".into();
    let refused = feeds_speeds_with(&tool, Material::Fr4, 24_000.0, &CalcParams::default());
    assert!(refused.unwrap_err().contains("carbide"));
}

#[cfg(unix)]
#[test]
fn writing_through_a_link_keeps_the_link() {
    let dir = std::env::temp_dir().join(format!("eh3d-tools-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (real, link) = (dir.join("real.json"), dir.join("link.json"));
    std::fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    eh3d_tool_manager::files::write_atomic(&link, b"new").unwrap();
    assert!(std::fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "new");
    let _ = std::fs::remove_dir_all(&dir);
}

fn crib() -> Crib {
    let mut crib = Crib::default();
    crib.add(Tool::new("Drill 0.8", Kind::Drill, 0.8)).unwrap();
    let mut mill = Tool::new("Mill | 2; #", Kind::EndMill, 2.0);
    mill.max_hours = 2.0;
    mill.hours = 0.5;
    crib.add(mill).unwrap();
    crib.add(Tool::new("Beam", Kind::Laser, 0.1)).unwrap();
    crib
}

#[test]
fn a_linuxcnc_table_is_read_and_its_bad_lines_are_named() {
    let text = "; my table\nT1 P1 Z0.5 D3.175 ;Mill\nT2 P2 D0.8\n\nP3 D1\nT4 P4\nT5 P5 D-1\nT6 K1 D1\nhello\n";
    let got = read(text, Format::LinuxCnc, &options(Kind::EndMill)).unwrap();
    assert_eq!(got.tools.len(), 2);
    assert_eq!(got.tools[0].tool.name, "Mill");
    assert_eq!(got.tools[1].tool.name, "T2 0.8 mm");
    let t = &got.tools[0].tool;
    assert_eq!(t.length_mm, 0.0, "the offset is not the length of the tool");
    assert_eq!(t.material, "");
    assert_eq!(t.extra["verified"], false);
    assert_eq!(
        got.skipped,
        vec![
            (5, Reason::NoNumber),
            (6, Reason::NoDiameter),
            (7, Reason::NoDiameter),
            (8, Reason::BadLine),
            (9, Reason::BadLine),
        ]
    );
    assert_eq!(
        read(text, Format::LinuxCnc, &Options::default()).unwrap_err(),
        Reason::NeedsKind
    );
}

#[test]
fn inches_become_millimetres_and_a_v_bit_needs_its_angle() {
    let inch = Options {
        units: Some(Units::Inch),
        ..options(Kind::VBit)
    };
    let got = read("T1 P1 D0.125", Format::LinuxCnc, &inch).unwrap();
    assert_eq!(got.skipped, vec![(1, Reason::NeedsAngle)]);
    let angle = Options {
        angle_deg: Some(30.0),
        ..inch
    };
    let got = read("T1 P1 D0.125", Format::LinuxCnc, &angle).unwrap();
    assert_eq!(got.tools[0].tool.diameter_mm, 3.175);
    assert_eq!(got.tools[0].tool.tip_angle_deg, Some(30.0));
}

#[test]
fn an_excellon_header_gives_its_drills_and_stops_at_its_end() {
    let text =
        "M48\n;a comment\nMETRIC,TZ\nT1C0.800\nT02F200S500C1.0\nT3\nT4C0\n%\nT1\nT9C5.0\nM30\n";
    let got = read(text, Format::Excellon, &Options::default()).unwrap();
    assert_eq!(got.tools.len(), 2);
    assert_eq!(got.tools[1].number, 2);
    assert_eq!(got.tools[1].tool.diameter_mm, 1.0);
    assert_eq!(got.tools[0].tool.kind, Kind::Drill);
    assert_eq!(got.skipped, vec![(7, Reason::NoDiameter)]);
    assert_eq!(
        read("T1C0.8\n", Format::Excellon, &Options::default()).unwrap_err(),
        Reason::NoUnits
    );
    let inch = read("INCH\nT1C0.0315\n%", Format::Excellon, &Options::default()).unwrap();
    assert_eq!(inch.tools[0].tool.diameter_mm, 0.8001);
}

#[test]
fn what_is_written_reads_back_and_says_what_it_left_out() {
    let crib = crib();
    for (format, held) in [
        (Format::LinuxCnc, 2),
        (Format::Excellon, 1),
        (Format::Phoenix, 2),
    ] {
        for units in [Units::Mm, Units::Inch] {
            if format == Format::Phoenix && units == Units::Inch {
                continue;
            }
            let written = write(&crib, format, units);
            assert_eq!(
                (written.tools, written.left_out),
                (held, crib.tools.len() - held),
                "{format:?}"
            );
            let opts = Options {
                kind: Some(Kind::Drill),
                units: (format == Format::LinuxCnc).then_some(units),
                angle_deg: None,
            };
            let back = read(&written.text, format, &opts).unwrap();
            assert!(back.skipped.is_empty(), "{format:?} {:?}", back.skipped);
            assert_eq!(back.tools.len(), held);
            assert!((back.tools[0].tool.diameter_mm - 0.8).abs() < 0.003);
        }
    }
    let phoenix = write(&crib, Format::Phoenix, Units::Mm).text;
    assert!(
        phoenix.contains("name=Mill   2 ") && phoenix.contains("life=120 | used=30"),
        "{phoenix}"
    );
    let back = read(&phoenix, Format::Phoenix, &options(Kind::EndMill)).unwrap();
    assert_eq!(back.tools[1].tool.max_hours, 2.0);
    assert_eq!(back.tools[1].tool.hours, 0.5);
}

#[test]
fn an_import_adds_and_never_replaces_and_keeps_the_numbers_that_are_free() {
    let mut crib = Crib::default();
    let text = "T7 D2 ;b\nT3 D1 ;a\nT8 D1 ;a\nT9 D5 ;a\n";
    let parsed = read(text, Format::LinuxCnc, &options(Kind::EndMill)).unwrap();
    let done = add_to(&mut crib, parsed.clone());
    assert_eq!(done.ids, vec![3, 7]);
    assert!(done.renumbered.is_empty());
    assert_eq!(
        done.skipped,
        vec![(3, Reason::SameTool), (4, Reason::NameTaken("a".into()))]
    );
    let again = add_to(&mut crib, parsed);
    assert!(again.ids.is_empty());
    let later = read("T3 D4 ;c\n", Format::LinuxCnc, &options(Kind::EndMill)).unwrap();
    let done = add_to(&mut crib, later);
    assert_eq!((done.ids, done.renumbered), (vec![8], vec![(3, 8)]));
}

#[test]
fn the_common_catalog_starts_empty_and_takes_no_figure_that_was_only_a_default() {
    let mut catalog = empty_catalog();
    assert!(catalog.tools.is_empty());
    let mut mine = crib();
    let parsed = read("T20 D8 ;big\n", Format::LinuxCnc, &options(Kind::EndMill)).unwrap();
    add_to(&mut mine, parsed);
    let (report, skipped) = to_catalog(&mine, &mut catalog).unwrap();
    assert_eq!((report.added, skipped.len()), (4, 0));
    let big = catalog.tools.iter().find(|t| t.name == "big").unwrap();
    assert_eq!(
        (big.flutes, big.shank_mm, big.material.clone()),
        (None, None, None)
    );
    assert!(catalog.tools.iter().all(|t| !t.verified));
    let again = parse_catalog(&catalog.to_json()).unwrap();
    let mut other = Crib::default();
    let done = add_to(&mut other, from_catalog(&again));
    assert_eq!(done.ids.len(), 4, "{:?}", done.skipped);
    let big = other.tools.iter().find(|t| t.name == "big").unwrap();
    assert_eq!(big.extra["verified"], false);
    assert_eq!(
        big.extra["assumed"],
        serde_json::json!(["flutes", "shank_mm"])
    );
    let (report, _) = to_catalog(&other, &mut catalog).unwrap();
    assert_eq!(report.duplicates, 4);
    assert!(parse_catalog("{}").unwrap_err().starts_with("EH3D-TOOLS-"));
}

#[test]
fn damaged_tables_never_panic_and_a_big_one_is_refused() {
    let samples = [
        "T1 P1 D3.175 ;Mill\nT2 D0.8\n",
        "M48\nMETRIC\nT1C0.800\n%\nM30\n",
        "tool = 1 | name=a | diameter=2 | life=60 | used=3\n",
    ];
    let pieces = [
        "",
        "é",
        "\u{0}",
        "|",
        "=",
        "T",
        "C",
        ";",
        "\n",
        "9999999999999999999",
        "-",
        "nan",
    ];
    let mut seed: u64 = 12345;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % n
    };
    for _ in 0..3000 {
        let mut chars: Vec<char> = samples[next(samples.len())].chars().collect();
        for _ in 0..=next(6) {
            let at = next(chars.len() + 1);
            if next(3) == 0 && at < chars.len() {
                chars.remove(at);
            } else {
                for (i, c) in pieces[next(pieces.len())].chars().enumerate() {
                    chars.insert(at + i, c);
                }
            }
        }
        let text: String = chars.into_iter().collect();
        for format in Format::ALL {
            if let Ok(parsed) = read(&text, format, &options(Kind::Drill)) {
                let mut crib = Crib::default();
                add_to(&mut crib, parsed);
                assert!(crib.tools.iter().all(|t| t.validate().is_ok()));
            }
        }
    }
    let big = "x".repeat(MAX_TABLE_BYTES + 1);
    assert_eq!(
        read(&big, Format::Excellon, &Options::default()).unwrap_err(),
        Reason::FileTooBig
    );
}

#[test]
fn every_reason_is_said_in_the_eight_languages() {
    let reasons = [
        Reason::BadLine,
        Reason::NoNumber,
        Reason::NoDiameter,
        Reason::Invalid("x".into()),
        Reason::SameTool,
        Reason::NameTaken("x".into()),
        Reason::TooMany,
        Reason::NoUnits,
        Reason::NeedsKind,
        Reason::NeedsAngle,
        Reason::FileTooBig,
        Reason::UnitsConflict,
    ];
    for reason in reasons {
        let english = reason.text(Lang::En);
        for lang in Lang::ALL {
            let text = reason.text(lang);
            assert!(!text.is_empty() && !text.contains("{0}"), "{reason:?}");
            assert!(
                lang == Lang::En || text != english,
                "{reason:?} {}",
                lang.code()
            );
        }
    }
}

#[test]
fn the_command_line_imports_exports_and_explains_itself() {
    let dir = std::env::temp_dir().join(format!("eh3d-tools-exchange-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("tools.cfg"), "language = es\n").unwrap();
    std::fs::write(
        dir.join("board.drl"),
        "M48\nMETRIC\nT1C0.8\nT2C1.0\n%\nM30\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(args)
            .current_dir(&dir)
            .env("EH3D_TOOLS_DIR", &dir)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    assert_eq!(run(&["init", "crib.json"]).0, Some(0));
    let (code, out, _) = run(&["import-tools", "crib.json", "excellon", "board.drl"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("2 herramientas añadidas, 0 fuera"), "{out}");
    // the same file again adds nothing and is not a failure
    assert_eq!(
        run(&["import-tools", "crib.json", "excellon", "board.drl"]).0,
        Some(0)
    );
    assert_eq!(
        run(&["import-tools", "crib.json", "linuxcnc", "board.drl"]).0,
        Some(2)
    );
    assert_eq!(
        run(&["import-tools", "crib.json", "dxf", "board.drl"]).0,
        Some(2)
    );
    assert_eq!(
        run(&["export-tools", "crib.json", "linuxcnc", "--out", "t.tbl"]).0,
        Some(0)
    );
    assert_eq!(
        run(&["export-tools", "crib.json", "linuxcnc", "--out", "t.tbl"]).0,
        Some(1)
    );
    assert_eq!(run(&["catalog-export", "crib.json", "cat.json"]).0, Some(0));
    assert_eq!(run(&["init", "other.json"]).0, Some(0));
    assert_eq!(
        run(&["catalog-import", "other.json", "cat.json"]).0,
        Some(0)
    );
    assert!(run(&["list", "other.json"]).1.contains("T2 1 mm"));
    assert!(run(&["help", "exchange"]).1.contains("Intercambio"));
    assert!(run(&["help", "life"])
        .1
        .contains("Vida de las herramientas"));
    assert_eq!(run(&["help", "nothing"]).0, Some(2));
    let _ = std::fs::remove_dir_all(&dir);
}
