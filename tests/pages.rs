// =============================================================================
// EH3D-TOOL-MANAGER - tests/pages.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The pages of the profile, the sheets and the check, without any screen, and the command `outline` that does what the page of the profile does.

use eh3d_tool_manager::lang::Lang;
use eh3d_tool_manager::model::{Kind, Tool};
use eh3d_tool_manager::outline;
use eh3d_tool_manager::pages::{parse_points, points_text, Verdict};
use eh3d_tool_manager::window::{Status, Tab, Window};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-tools");

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "eh3d-tool-manager-pages-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A window with a crib in memory that holds one end mill of 2 mm, selected.
fn window() -> Window {
    let mut w = Window::for_shot(None, Lang::En);
    let id = w.crib.add(Tool::new("mill", Kind::EndMill, 2.0)).unwrap();
    w.selected = Some(id);
    w
}

#[test]
fn points_are_read_from_text_and_written_back() {
    let o = parse_points("0 0; 1:0\n1 5\n").unwrap();
    assert_eq!(points_text(&o), "0 0\n1 0\n1 5");
    assert_eq!(parse_points(&points_text(&o)).unwrap(), o);
    for bad in ["", "1 0", "1 0; 2", "1 0; x 3", "1 0 3; 1 4", "1 5; 1 1"] {
        assert!(parse_points(bad).is_err(), "{bad:?}");
    }
    assert!(parse_points(&"1 1;".repeat(5000)).is_err());
}

#[test]
fn the_profile_page_suggests_keeps_and_takes_out_a_profile() {
    let mut w = window();
    w.sync_profile();
    assert!(w.pages.profile_text.is_empty());
    assert!(w.suggest_profile());
    assert!(!w.dirty);
    assert!(w.keep_profile());
    assert!(w.dirty);
    let tool = w.crib.tools[0].clone();
    assert!(outline::get(&tool).unwrap().is_some());
    // another selection and back: the box shows what is kept
    let kept = w.pages.profile_text.clone();
    w.selected = None;
    w.sync_profile();
    assert!(w.pages.profile_text.is_empty());
    w.selected = Some(tool.id);
    w.sync_profile();
    assert_eq!(w.pages.profile_text, kept);
    assert!(w.clear_profile());
    assert!(!w.clear_profile());
    assert_eq!(outline::get(&w.crib.tools[0]), Ok(None));
}

#[test]
fn a_profile_that_does_not_fit_leaves_the_tool_as_it_was() {
    let mut w = window();
    w.pages.profile_text = "0 0; 9 0; 9 5".into();
    assert!(!w.keep_profile());
    assert!(matches!(w.status, Status::Failed(_)));
    assert!(!w.dirty);
    w.selected = None;
    assert!(!w.keep_profile());
    assert!(!w.suggest_profile());
    assert_eq!(w.status, Status::NoSelection);
}

#[test]
fn the_sheet_page_adds_and_removes_a_sheet() {
    let mut w = window();
    assert!(!w.add_sheet());
    w.pages.sheet.name = "steel 120".into();
    w.pages.sheet.material = "steel".into();
    w.pages.sheet.thickness_mm = "0.12".into();
    assert!(w.add_sheet());
    assert_eq!(w.crib.sheets.len(), 1);
    assert_eq!(w.crib.sheets[0].kerf_mm, 0.0);
    assert!(w.pages.sheet.name.is_empty());
    let id = w.crib.sheets[0].id;
    assert!(w.status.text(Lang::Es).contains("steel 120"));
    assert!(w.remove_sheet(id));
    assert!(!w.remove_sheet(id));
}

#[test]
fn the_check_page_says_passed_failed_or_inconclusive() {
    let dir = scratch("check");
    let mut w = window();
    assert!(w.run_check());
    assert_eq!(w.pages.report.as_ref().unwrap().0, Verdict::Passed);
    let empty = dir.join("empty.csv");
    fs::write(&empty, "name,kind,size_mm\n").unwrap();
    w.pages.needs_file = empty.display().to_string();
    assert!(w.run_check());
    assert_eq!(w.pages.report.as_ref().unwrap().0, Verdict::Inconclusive);
    w.pages.needs_file = dir.join("not-there.csv").display().to_string();
    assert!(!w.run_check());
    assert!(w.pages.report.is_none());
    for tab in Tab::ALL {
        assert_eq!(Tab::parse(tab.name()), Some(tab));
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_command_outline_shows_writes_and_takes_out_a_profile() {
    let dir = scratch("cli");
    let run = |args: &[&str]| {
        let out = Command::new(BIN)
            .args(args)
            .current_dir(&dir)
            .output()
            .expect("the program runs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        )
    };
    assert_eq!(run(&["init", "crib.json"]).0, Some(0));
    assert_eq!(
        run(&["add", "crib.json", "mill", "end-mill", "2"]).0,
        Some(0)
    );
    assert!(run(&["outline", "crib.json", "1"]).1.contains("no profile"));
    let (code, text) = run(&["outline", "crib.json", "1", "--points", "0 0;1 0;1 5"]);
    assert_eq!((code, text.as_str()), (Some(0), "0 0\n1 0\n1 5\n"));
    assert_eq!(run(&["outline", "crib.json", "1"]).1, "0 0\n1 0\n1 5\n");
    assert_eq!(run(&["outline", "crib.json", "1", "--clear"]).0, Some(0));
    assert_eq!(run(&["outline", "crib.json", "1", "--default"]).0, Some(0));
    assert_eq!(
        run(&["outline", "crib.json", "1", "--default", "--clear"]).0,
        Some(2)
    );
    assert_ne!(
        run(&["outline", "crib.json", "1", "--points", "1 0"]).0,
        Some(0)
    );
    assert_ne!(run(&["outline", "crib.json", "9"]).0, Some(0));
    let _ = fs::remove_dir_all(&dir);
}
