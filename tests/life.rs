// =============================================================================
// EH3D-TOOL-MANAGER - tests/life.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The life of a tool: the limit of metres, the warning, the replacements that are kept and what survives a table or an edit.

use eh3d_tool_manager::csv;
use eh3d_tool_manager::model::{Crib, Kind, Tool, Wear, MAX_REPLACEMENTS};
use eh3d_tool_manager::store;
use std::process::Command;

fn crib_with_one() -> Crib {
    let mut crib = Crib::default();
    crib.add(Tool::new("End 2", Kind::EndMill, 2.0)).unwrap();
    crib
}

#[test]
fn the_limit_of_metres_wears_a_tool_and_says_what_is_left() {
    let mut crib = crib_with_one();
    crib.tools[0].max_meters = 100.0;
    assert_eq!(crib.record_use(1, 0.0, 50.0, 0).unwrap(), Wear::Good(0.5));
    assert_eq!(crib.tools[0].remaining().meters, Some(50.0));
    assert!(matches!(
        crib.record_use(1, 0.0, 40.0, 0).unwrap(),
        Wear::Soon(_)
    ));
    assert_eq!(crib.record_use(1, 0.0, 30.0, 0).unwrap(), Wear::Replace);
    assert_eq!(crib.tools[0].remaining().meters, Some(0.0));
}

#[test]
fn the_warning_is_the_one_of_the_tool_and_ninety_when_it_says_none() {
    let mut crib = crib_with_one();
    crib.tools[0].max_hours = 10.0;
    crib.record_use(1, 7.0, 0.0, 0).unwrap();
    assert!(matches!(crib.tools[0].wear(), Wear::Good(_)));
    crib.tools[0].warn_percent = 70;
    assert!(matches!(crib.tools[0].wear(), Wear::Soon(_)));
    for bad in [1, 49, 100, u32::MAX] {
        crib.tools[0].warn_percent = bad;
        assert!(crib.tools[0]
            .validate()
            .unwrap_err()
            .contains("wear_warn_percent"));
    }
}

#[test]
fn a_replacement_is_kept_with_its_note_and_the_list_has_an_end() {
    let mut crib = crib_with_one();
    crib.replace_tool(1).unwrap();
    assert_eq!(
        crib.tools[0].replaced_count, 0,
        "an unused tool left nothing"
    );
    for i in 0..(MAX_REPLACEMENTS + 3) {
        crib.record_use(1, 1.0, 2.0, i as u64).unwrap();
        crib.replace_tool_noted(1, " blunt ").unwrap();
    }
    let t = &crib.tools[0];
    assert_eq!(t.replacements.len(), MAX_REPLACEMENTS);
    assert_eq!(t.replaced_count, MAX_REPLACEMENTS as u64 + 3);
    assert_eq!(t.replacements[0].holes, 3, "the oldest left");
    assert_eq!(t.replacements[0].note, "blunt");
    assert_eq!((t.hours, t.meters, t.holes), (0.0, 0.0, 0));
    assert!(crib.replace_tool_noted(1, "a\nb").is_err());
}

#[test]
fn a_crib_that_uses_none_of_this_is_written_as_before_and_one_that_does_reads_back() {
    let mut crib = crib_with_one();
    let plain = store::to_json(&crib);
    for key in ["max_meters", "wear_warn_percent", "replace"] {
        assert!(!plain.contains(key), "{key}");
    }
    crib.tools[0].max_meters = 12.5;
    crib.tools[0].warn_percent = 80;
    crib.record_use(1, 1.0, 2.0, 3).unwrap();
    crib.replace_tool_noted(1, "broken").unwrap();
    let again = store::from_json(&store::to_json(&crib)).unwrap();
    assert_eq!(again, crib);
}

#[test]
fn damaged_life_records_are_refused() {
    let with = |extra: &str| {
        format!(
            r#"{{"schema_version":1,"tools":[{{"id":1,"name":"a","kind":"drill","diameter_mm":1.0,{extra}}}]}}"#
        )
    };
    for bad in [
        r#""max_meters":-1"#,
        r#""wear_warn_percent":10"#,
        r#""replacements":5"#,
        r#""replacements":[5]"#,
        r#""replacements":[{"hours":-1}]"#,
        r#""replacements":[{"holes":1.5}]"#,
    ] {
        assert!(store::from_json(&with(bad)).is_err(), "{bad}");
    }
}

#[test]
fn a_table_does_not_drop_what_it_has_no_column_for() {
    let mut before = crib_with_one();
    before.tools[0].max_meters = 40.0;
    before.tools[0].extra.insert("mine".into(), 7.into());
    let mut after = csv::from_csv(&csv::to_csv(&before)).unwrap();
    assert_eq!(after.tools[0].max_meters, 0.0);
    after.keep_what_a_table_does_not_hold(&before);
    assert_eq!(after.tools[0], before.tools[0]);
    after.tools[0].name = "another".into();
    let mut other = csv::from_csv(&csv::to_csv(&after)).unwrap();
    other.keep_what_a_table_does_not_hold(&before);
    assert_eq!(other.tools[0].max_meters, 0.0, "another tool takes nothing");
}

#[test]
fn a_renamed_tool_with_limits_is_named_as_lost_and_root_keys_are_kept() {
    let mut before = crib_with_one();
    before.tools[0].max_meters = 40.0;
    before.extra.insert("x_other".into(), 1.into());
    let mut after = csv::from_csv(&csv::to_csv(&before)).unwrap();
    assert!(after.lost_by_a_table(&before).is_empty());
    after.tools[0].name = "another".into();
    assert_eq!(
        after.lost_by_a_table(&before),
        vec!["1 'End 2'".to_string()]
    );
    let back = store::from_json(&store::to_json(&before)).unwrap();
    assert_eq!(back.extra, before.extra);
}

#[test]
fn the_command_line_sets_the_limits_and_keeps_the_replacements() {
    let dir = std::env::temp_dir().join(format!("eh3d-tools-life-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("crib.json");
    let file = file.to_str().unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(args)
            .env("EH3D_TOOLS_DIR", &dir)
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    };
    assert_eq!(run(&["init", file]).0, Some(0));
    assert_eq!(
        run(&["add", file, "D1", "drill", "1", "--max-meters", "10"]).0,
        Some(0)
    );
    assert_eq!(run(&["limits", file, "1"]).0, Some(2));
    assert_eq!(run(&["limits", file, "1", "--warn", "20"]).0, Some(2));
    assert_eq!(run(&["limits", file, "1", "--warn", "60"]).0, Some(0));
    assert_eq!(
        run(&["use", file, "1", "--meters", "7"]).1,
        "tool 1: replace soon (70 %)\n"
    );
    assert_eq!(run(&["replace", file, "1", "--note", "snapped"]).0, Some(0));
    let shown = run(&["show", file, "1"]).1;
    for part in [
        "metre limit 10 m",
        "warns at    60 %",
        "replaced    1 times",
        "snapped",
    ] {
        assert!(shown.contains(part), "{part} in {shown}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
