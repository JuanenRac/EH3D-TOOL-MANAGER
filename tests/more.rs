// =============================================================================
// EH3D-TOOL-MANAGER - tests/more.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! More tests: the kinds, the wear thresholds, the use that is recorded, the order of the tools to replace, and the JSON and CSV files that are damaged or odd.

use eh3d_tool_manager::csv::{from_csv, parse_records, to_csv, HEADER};
use eh3d_tool_manager::model::{Crib, Kind, Tool, Wear, KINDS, MAX_DIAMETER_MM, MAX_NAME};
use eh3d_tool_manager::store::{
    from_json, to_json, MAX_TOOLS, SCHEMA_VERSION, SHEETS_SCHEMA_VERSION,
};

fn drill(name: &str) -> Tool {
    Tool::new(name, Kind::Drill, 0.8)
}

#[test]
fn every_kind_has_its_own_key_that_reads_back_in_any_case_and_with_blanks() {
    // a value of --sort that is none of the three is a wrong use, like a wrong --kind
    let file = std::env::temp_dir().join(format!("eh3d-sort-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let tools = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(args)
            .output()
            .expect("the program runs")
            .status
            .code()
    };
    let path = file.to_str().expect("a path that is text");
    assert_eq!(tools(&["init", path]), Some(0));
    assert_eq!(tools(&["list", path, "--sort", "size"]), Some(2));
    let _ = std::fs::remove_file(&file);
    // the help of a command is asked for with --help or -h after it, and that is not a wrong use
    for flag in ["--help", "-h"] {
        let help = std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(["list", flag])
            .output()
            .expect("the program runs");
        assert_eq!(help.status.code(), Some(0), "list {flag}");
        assert!(!help.stdout.is_empty(), "list {flag}");
    }
    for k in KINDS {
        assert_eq!(Kind::parse(k.key()), Ok(k));
        assert_eq!(
            Kind::parse(&format!("  {}  ", k.key().to_ascii_uppercase())),
            Ok(k)
        );
    }
    let mut keys: Vec<&str> = KINDS.iter().map(|k| k.key()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), KINDS.len());
    let e = Kind::parse("saw").unwrap_err();
    assert!(e.contains("saw") && e.contains("drill"), "{e}");
    assert!(Kind::parse("").is_err());
}

#[test]
fn the_wear_is_good_below_ninety_percent_soon_from_there_and_replace_at_the_limit() {
    let mut t = drill("a");
    t.max_hours = 10.0;
    t.hours = 8.9;
    assert!(matches!(t.wear(), Wear::Good(f) if (f - 0.89).abs() < 1e-9));
    t.hours = 9.0;
    assert!(matches!(t.wear(), Wear::Soon(_)));
    t.hours = 9.99;
    assert!(matches!(t.wear(), Wear::Soon(_)));
    t.hours = 10.0;
    assert_eq!(t.wear(), Wear::Replace);
    t.hours = 500.0;
    assert_eq!(t.wear(), Wear::Replace);
}

#[test]
fn a_tool_with_no_limits_never_wears_out_and_the_worst_of_hours_and_holes_decides() {
    let mut t = drill("a");
    t.hours = 1.0e6;
    t.holes = 1_000_000;
    assert_eq!(t.wear(), Wear::Good(0.0));
    t.max_hours = 100.0;
    t.max_holes = 1000;
    t.hours = 10.0;
    t.holes = 950;
    assert!(matches!(t.wear(), Wear::Soon(f) if (f - 0.95).abs() < 1e-9));
    t.holes = 1000;
    assert_eq!(t.wear(), Wear::Replace);
}

#[test]
fn a_tool_that_is_not_valid_says_which_field_and_the_limits_are_inclusive() {
    let mut t = Tool::new("ok", Kind::EndMill, MAX_DIAMETER_MM);
    assert!(t.validate().is_ok());
    t.diameter_mm = MAX_DIAMETER_MM + 0.001;
    assert!(t.validate().unwrap_err().contains("diameter_mm"));
    t.diameter_mm = f64::NAN;
    assert!(t.validate().is_err());
    t.diameter_mm = 1.0;
    for flutes in [0, 9] {
        t.flutes = flutes;
        assert!(t.validate().unwrap_err().contains("flutes"));
    }
    t.flutes = 8;
    assert!(t.validate().is_ok());
    t.shank_mm = 25.0;
    assert!(t.validate().is_ok());
    t.shank_mm = 25.5;
    assert!(t.validate().unwrap_err().contains("shank_mm"));
    t.shank_mm = 3.0;
    t.length_mm = -1.0;
    assert!(t.validate().unwrap_err().contains("length_mm"));
    t.length_mm = 0.0;
    t.max_hours = f64::INFINITY;
    assert!(t.validate().unwrap_err().contains("max_hours"));
}

#[test]
fn the_name_has_one_to_eighty_characters_counted_as_characters_and_no_control_character() {
    let mut t = drill(&"x".repeat(MAX_NAME));
    assert!(t.validate().is_ok());
    t.name = "x".repeat(MAX_NAME + 1);
    assert!(t.validate().is_err());
    // eighty letters that take more than one byte are still eighty
    t.name = "ñ".repeat(MAX_NAME);
    assert!(t.validate().is_ok());
    t.name = "a\nb".to_string();
    assert!(t.validate().is_err());
    t.name = String::new();
    assert!(t.validate().is_err());
}

#[test]
fn a_v_bit_and_an_engraver_need_their_angle_and_a_drill_does_not() {
    for kind in [Kind::VBit, Kind::Engraver] {
        let mut t = Tool::new("tip", kind, 3.0);
        assert!(t.validate().unwrap_err().contains("tip_angle_deg"));
        t.tip_angle_deg = Some(60.0);
        assert!(t.validate().is_ok());
        t.tip_angle_deg = Some(181.0);
        assert!(t.validate().is_err());
        t.tip_angle_deg = Some(0.0);
        assert!(t.validate().is_err());
    }
    assert!(drill("d").validate().is_ok());
}

#[test]
fn recording_a_use_adds_to_the_counters_and_says_the_wear_and_refuses_what_makes_no_sense() {
    let mut c = Crib::default();
    let mut t = drill("a");
    t.max_holes = 100;
    let id = c.add(t).unwrap();
    assert!(matches!(
        c.record_use(id, 0.5, 2.0, 50).unwrap(),
        Wear::Good(_)
    ));
    assert!(matches!(
        c.record_use(id, 0.0, 0.0, 45).unwrap(),
        Wear::Soon(_)
    ));
    assert_eq!(c.record_use(id, 0.0, 0.0, 5).unwrap(), Wear::Replace);
    let t = c.get(id).unwrap();
    assert_eq!((t.hours, t.meters, t.holes), (0.5, 2.0, 100));
    for (h, m) in [
        (-1.0, 0.0),
        (0.0, -1.0),
        (f64::NAN, 0.0),
        (0.0, f64::INFINITY),
    ] {
        assert!(c.record_use(id, h, m, 0).is_err(), "{h} {m}");
    }
    assert!(c.record_use(99, 1.0, 1.0, 1).unwrap_err().contains("99"));
    // nothing changed by the refused ones
    assert_eq!(c.get(id).unwrap().holes, 100);
}

#[test]
fn the_holes_counter_does_not_wrap_around_and_the_hours_cannot_grow_past_a_number() {
    let mut c = Crib::default();
    let id = c.add(drill("a")).unwrap();
    c.record_use(id, 0.0, 0.0, u64::MAX).unwrap();
    c.record_use(id, 0.0, 0.0, 10).unwrap();
    assert_eq!(c.get(id).unwrap().holes, u64::MAX);
    c.record_use(id, f64::MAX, 0.0, 0).unwrap();
    assert!(c
        .record_use(id, f64::MAX, 0.0, 0)
        .unwrap_err()
        .contains("past"));
}

#[test]
fn the_tools_to_replace_come_worst_first_and_the_good_ones_are_left_out() {
    let mut c = Crib::default();
    for (name, hours) in [
        ("good", 1.0),
        ("soon", 9.2),
        ("worn", 12.0),
        ("sooner", 9.8),
    ] {
        let mut t = drill(name);
        t.max_hours = 10.0;
        t.hours = hours;
        c.add(t).unwrap();
    }
    let names: Vec<&str> = c
        .to_replace()
        .iter()
        .map(|(t, _)| t.name.as_str())
        .collect();
    assert_eq!(names, ["worn", "sooner", "soon"]);
    assert!(Crib::default().to_replace().is_empty());
}

#[test]
fn a_number_that_was_removed_is_never_given_again_not_even_the_highest_one() {
    let mut c = Crib::default();
    for n in ["a", "b", "c"] {
        c.add(drill(n)).unwrap();
    }
    c.remove(3).unwrap();
    assert_eq!(c.add(drill("d")).unwrap(), 4);
    c.remove(1).unwrap();
    assert_eq!(c.add(drill("e")).unwrap(), 5);
}

#[test]
fn the_json_of_a_crib_reads_back_the_same_and_ends_with_a_new_line() {
    let mut c = Crib::default();
    let mut v = Tool::new("V 30, \"fine\"", Kind::VBit, 3.175);
    v.tip_angle_deg = Some(30.0);
    v.hours = 1.25;
    v.holes = 7;
    c.add(v).unwrap();
    c.add(drill("d 0.8")).unwrap();
    let json = to_json(&c);
    assert!(json.ends_with('\n'));
    assert!(json.contains(&format!("\"schema_version\": {SCHEMA_VERSION}")));
    assert_eq!(from_json(&json).unwrap(), c);
}

#[test]
fn a_json_that_is_damaged_names_what_is_wrong() {
    assert!(from_json("").unwrap_err().contains("not JSON"));
    assert!(from_json("{").unwrap_err().contains("not JSON"));
    assert!(from_json("[]").unwrap_err().contains("no list"));
    assert!(from_json("{\"tools\": 3}").unwrap_err().contains("no list"));
    let newer = format!(
        "{{\"schema_version\": {}, \"tools\": []}}",
        SHEETS_SCHEMA_VERSION + 1
    );
    assert!(from_json(&newer).unwrap_err().contains("format"));
    assert_eq!(from_json("{\"tools\": []}").unwrap(), Crib::default());
    let no_name = "{\"tools\": [{\"id\": 1, \"kind\": \"drill\", \"diameter_mm\": 1}]}";
    assert!(from_json(no_name).unwrap_err().contains("no name"));
    let bad_kind =
        "{\"tools\": [{\"id\": 1, \"name\": \"a\", \"kind\": \"saw\", \"diameter_mm\": 1}]}";
    assert!(from_json(bad_kind).unwrap_err().contains("tool 1"));
    let text_number =
        "{\"tools\": [{\"id\": 1, \"name\": \"a\", \"kind\": \"drill\", \"diameter_mm\": \"1\"}]}";
    assert!(from_json(text_number).unwrap_err().contains("diameter_mm"));
    let negative_holes = "{\"tools\": [{\"id\": 1, \"name\": \"a\", \"kind\": \"drill\", \"diameter_mm\": 1, \"holes\": -3}]}";
    assert!(from_json(negative_holes).unwrap_err().contains("holes"));
    let fractional = "{\"tools\": [{\"id\": 1, \"name\": \"a\", \"kind\": \"drill\", \"diameter_mm\": 1, \"holes\": 2.5}]}";
    assert!(from_json(fractional).unwrap_err().contains("holes"));
}

#[test]
fn the_numbers_of_the_tools_must_be_there_and_not_repeated_and_neither_may_the_names() {
    let item = |id: u32, name: &str| {
        format!("{{\"id\": {id}, \"name\": \"{name}\", \"kind\": \"drill\", \"diameter_mm\": 1}}")
    };
    let two = |a: String, b: String| format!("{{\"tools\": [{a}, {b}]}}");
    assert!(from_json(&two(item(1, "a"), item(1, "b")))
        .unwrap_err()
        .contains("twice"));
    assert!(from_json(&two(item(1, "a"), item(2, "A")))
        .unwrap_err()
        .contains("twice"));
    assert!(from_json(&two(item(0, "a"), item(2, "b")))
        .unwrap_err()
        .contains("missing"));
    assert_eq!(
        from_json(&two(item(5, "a"), item(2, "b")))
            .unwrap()
            .tools
            .len(),
        2
    );
}

#[test]
fn a_crib_with_more_tools_than_the_limit_is_refused_before_it_is_read() {
    let one = "{\"id\": 1, \"name\": \"a\", \"kind\": \"drill\", \"diameter_mm\": 1}";
    let many = vec![one; MAX_TOOLS + 1].join(",");
    let e = from_json(&format!("{{\"tools\": [{many}]}}")).unwrap_err();
    assert!(e.contains("more than"), "{e}");
}

#[test]
fn the_csv_quotes_a_name_with_a_comma_a_quote_or_a_line_break_and_reads_it_back() {
    let mut c = Crib::default();
    for name in ["plain", "with, comma", "with \"quote\""] {
        c.add(drill(name)).unwrap();
    }
    let text = to_csv(&c);
    assert!(text.starts_with(HEADER));
    assert!(text.contains("\"with, comma\""));
    assert!(text.contains("\"with \"\"quote\"\"\""));
    assert_eq!(from_csv(&text).unwrap(), c);
}

#[test]
fn a_name_that_looks_like_a_formula_or_already_has_a_quote_in_front_reads_back_exactly() {
    let names = [
        "=1+1", "+a", "-b", "@c", "'=1+1", "''=1+1", "'+x", "'plain", "''plain", "it's", "'", "'-",
    ];
    for (i, name) in names.iter().enumerate() {
        let mut c = Crib::default();
        c.add(drill(name)).unwrap();
        let text = to_csv(&c);
        assert_eq!(
            from_csv(&text).unwrap(),
            c,
            "{name} (case {i}) lost its shape in the table"
        );
        // nothing that a spreadsheet would run starts a cell
        for line in text.lines().skip(1) {
            let cell = line.split(',').nth(1).unwrap_or("");
            assert!(!cell.starts_with(['=', '+', '-', '@']), "{cell}");
        }
    }
}

#[test]
fn a_csv_with_crlf_lines_a_byte_order_mark_and_blank_lines_is_read() {
    let mut c = Crib::default();
    c.add(drill("a")).unwrap();
    c.add(drill("b")).unwrap();
    let text = format!("\u{feff}{}", to_csv(&c).replace('\n', "\r\n\r\n"));
    assert_eq!(from_csv(&text).unwrap(), c);
}

#[test]
fn a_csv_that_is_damaged_names_its_row() {
    assert!(from_csv("").unwrap_err().contains("empty"));
    assert!(from_csv("id,name\n1,a\n").unwrap_err().contains("exactly"));
    let row = |r: &str| format!("{HEADER}\n{r}\n");
    assert!(from_csv(&row("1,a,drill,1,2,0,,3.175,carbide,0,0,0,0"))
        .unwrap_err()
        .contains("row 2"));
    assert!(from_csv(&row("1,a,drill,x,2,0,,3.175,carbide,0,0,0,0,0"))
        .unwrap_err()
        .contains("diameter_mm"));
    assert!(from_csv(&row("1,a,saw,1,2,0,,3.175,carbide,0,0,0,0,0")).is_err());
    assert!(from_csv(&row("x,a,drill,1,2,0,,3.175,carbide,0,0,0,0,0"))
        .unwrap_err()
        .contains("id"));
    assert!(from_csv(&row("0,a,drill,1,2,0,,3.175,carbide,0,0,0,0,0"))
        .unwrap_err()
        .contains("missing"));
    assert!(from_csv(&row("1,a,drill,1,2,0,,3.175,carbide,0,0,-1,0,0"))
        .unwrap_err()
        .contains("holes"));
    assert!(from_csv(&format!("{HEADER}\n1,\"a,drill\n"))
        .unwrap_err()
        .contains("quote"));
}

#[test]
fn the_records_of_a_csv_keep_a_quoted_comma_a_doubled_quote_and_a_line_break_inside_quotes() {
    let r = parse_records("a,\"b,c\",\"d \"\"e\"\"\",\"f\ng\"\n").unwrap();
    assert_eq!(r, vec![vec!["a", "b,c", "d \"e\"", "f\ng"]]);
    // a last line without a line break, and empty lines in between
    let r = parse_records("a,b\n\n\nc,d").unwrap();
    assert_eq!(r.len(), 2);
    assert_eq!(parse_records("").unwrap(), Vec::<Vec<String>>::new());
}

#[test]
fn a_number_that_was_given_is_not_given_again_after_its_tool_was_removed() {
    let mut c = Crib::default();
    assert_eq!(c.add(drill("a")).unwrap(), 1);
    assert_eq!(c.add(drill("b")).unwrap(), 2);
    c.remove(2).unwrap();
    assert_eq!(
        c.add(drill("c")).unwrap(),
        3,
        "the number 2 must not come back"
    );
    // it survives the file: a crib written and read again goes on from there
    c.remove(3).unwrap();
    let mut back = from_json(&to_json(&c)).unwrap();
    assert_eq!(back.add(drill("d")).unwrap(), 4);
    // a crib without the field (an older file) still goes above every number in use
    let old = from_json(
        r#"{"schema_version":1,"tools":[{"id":7,"name":"x","kind":"drill","diameter_mm":1}]}"#,
    )
    .unwrap();
    assert_eq!(old.next_id, 8);
}

#[test]
fn an_id_that_is_not_a_whole_positive_number_is_told_as_such() {
    for id in ["1.5", "-1", "\"2\"", "4294967296"] {
        let json =
            format!(r#"{{"tools":[{{"id":{id},"name":"a","kind":"drill","diameter_mm":1}}]}}"#);
        let e = from_json(&json).unwrap_err();
        assert!(e.contains("whole number") && e.contains("id"), "{id}: {e}");
    }
}

#[test]
fn the_material_has_a_limit_and_no_control_characters() {
    let mut t = drill("a");
    t.material = "x".repeat(MAX_NAME + 1);
    assert!(t.validate().is_err());
    t.material = "carbide\nsteel".into();
    assert!(t.validate().is_err());
    t.material = "carbide".into();
    assert!(t.validate().is_ok());
}

#[test]
fn text_after_the_closing_quote_of_a_field_is_an_error_and_a_big_flute_count_has_its_own_message() {
    let e = parse_records("a,\"b\"c,d\n").unwrap_err();
    assert!(e.contains("closing quote"), "{e}");
    assert!(parse_records("a,\"b\",d\n\"e\"\n").is_ok());
    let row =
        |flutes: &str| format!("{HEADER}\n1,a,drill,0.8,{flutes},0,,3.175,carbide,0,0,0,0,0\n");
    let e = from_csv(&row("99999999999")).unwrap_err();
    assert!(
        e.contains("row 2") && e.contains("flutes") && e.contains("too large"),
        "{e}"
    );
    let e = from_csv(&row("12")).unwrap_err();
    assert!(e.contains("flutes") && e.contains("1 to 8"), "{e}");
}

#[test]
fn a_text_that_a_spreadsheet_would_run_as_a_formula_is_written_as_text_and_read_back_whole() {
    let mut c = Crib::default();
    let mut t = drill("=HYPERLINK(\"http://x\")");
    t.material = "@sum".into();
    c.add(t).unwrap();
    c.add(drill("+1")).unwrap();
    c.add(drill("plain")).unwrap();
    let text = to_csv(&c);
    for line in text.lines().skip(1) {
        assert!(
            !line
                .split(',')
                .nth(1)
                .unwrap_or("")
                .starts_with(['=', '+', '-', '@']),
            "{line}"
        );
    }
    assert_eq!(from_csv(&text).unwrap(), c);
}

#[test]
fn a_tool_is_replaced_by_its_number_with_the_checks_of_add() {
    let mut c = Crib::default();
    let a = c.add(drill("a")).unwrap();
    let b = c.add(drill("b")).unwrap();
    let mut t = c.get(b).unwrap().clone();
    t.name = "A".into();
    assert!(c.update(t.clone()).unwrap_err().contains("already"));
    t.name = "renamed".into();
    t.diameter_mm = 1.5;
    c.update(t).unwrap();
    assert_eq!(c.get(b).unwrap().name, "renamed");
    assert_eq!(c.tools.len(), 2);
    assert_eq!(c.next_id, 3);
    // the same name in other letters is allowed for the tool that has it
    let mut own = c.get(a).unwrap().clone();
    own.name = "A".into();
    c.update(own).unwrap();
    assert_eq!(c.get(a).unwrap().name, "A");
    let mut ghost = drill("ghost");
    ghost.id = 99;
    assert!(c.update(ghost).unwrap_err().contains("no tool 99"));
    let mut bad = c.get(a).unwrap().clone();
    bad.diameter_mm = -1.0;
    assert!(c.update(bad).unwrap_err().contains("diameter_mm"));
    assert_eq!(c.get(a).unwrap().diameter_mm, 0.8);
}

#[test]
fn the_fraction_of_the_wear_puts_the_tools_in_order() {
    assert_eq!(Wear::Good(0.25).fraction(), 0.25);
    assert_eq!(Wear::Soon(0.95).fraction(), 0.95);
    assert!(Wear::Replace.fraction() > 1.0e300);
}

#[test]
fn the_calc_command_uses_the_numbers_of_tools_cfg_and_refuses_a_bad_file() {
    use std::process::Command;
    let dir = std::env::temp_dir().join(format!("eh3d-tools-cfg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
            .args(["calc", "end-mill", "3", "fr4", "60000"])
            .env("EH3D_TOOLS_DIR", &dir)
            .output()
            .unwrap()
    };
    let before = run();
    assert!(before.status.success());
    assert!(String::from_utf8_lossy(&before.stdout).starts_with("10610 rpm"));
    std::fs::write(dir.join("tools.cfg"), "surface_speed_fr4 = 50\n").unwrap();
    let after = run();
    assert!(after.status.success());
    assert!(String::from_utf8_lossy(&after.stdout).starts_with("5305 rpm"));
    std::fs::write(dir.join("tools.cfg"), "\nsurface_speed_fr4 = 0\n").unwrap();
    let bad = run();
    assert!(!bad.status.success());
    let message = String::from_utf8_lossy(&bad.stderr);
    assert!(
        message.contains("surface_speed_fr4") && message.contains("line 2"),
        "{message}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_key_the_program_does_not_know_survives_a_load_and_a_save() {
    let text = r#"{"schema_version":1,"next_id":3,"tools":[
        {"id":1,"name":"Drill 0.8","kind":"drill","diameter_mm":0.8,"vendor":"acme","notes":{"batch":[1,2]}},
        {"id":2,"name":"Plain","kind":"drill","diameter_mm":1.0}]}"#;
    let crib = from_json(text).unwrap();
    assert_eq!(crib.tools[0].extra.get("vendor").unwrap(), "acme");
    assert!(crib.tools[1].extra.is_empty());
    let again = from_json(&to_json(&crib)).unwrap();
    assert_eq!(again, crib);
    let out: serde_json::Value = serde_json::from_str(&to_json(&crib)).unwrap();
    assert_eq!(out["tools"][0]["vendor"], "acme");
    assert_eq!(out["tools"][0]["notes"]["batch"][1], 2);
    assert!(out["tools"][1].get("vendor").is_none());
}

// ---- the crib on the EH3D server ----

/// A server of the computer that answers the requests it gets with `replies`, one each in order, and gives back the requests.
fn sequence_server(replies: Vec<(&str, String)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let replies: Vec<(String, String)> = replies
        .into_iter()
        .map(|(status, body)| (status.to_string(), body))
        .collect();
    let handle = std::thread::spawn(move || {
        let mut heads = Vec::new();
        for (status, body) in replies {
            let Ok((mut s, _)) = listener.accept() else {
                break;
            };
            let mut buf = vec![0u8; 262_144];
            let mut got = 0;
            loop {
                let k = s.read(&mut buf[got..]).unwrap_or(0);
                if k == 0 {
                    break;
                }
                got += k;
                let text = String::from_utf8_lossy(&buf[..got]).to_string();
                if let Some(split) = text.find("\r\n\r\n") {
                    let want = text[..split]
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|v| v.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if got >= split + 4 + want {
                        break;
                    }
                }
            }
            heads.push(String::from_utf8_lossy(&buf[..got]).to_string());
            let reply = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(reply.as_bytes());
        }
        heads
    });
    (address, handle)
}

fn linked_dir(tag: &str, address: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d_tools_server_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("tools.cfg"),
        format!("server_address = {address}\nserver_token = program-token\nserver_retries = 0\nserver_timeout_s = 5\n"),
    )
    .unwrap();
    dir
}

fn tools_in(dir: &std::path::Path, args: &[&str]) -> (bool, String, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
        .args(args)
        .env("EH3D_TOOLS_DIR", dir)
        .output()
        .expect("the program runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn crib_file(dir: &std::path::Path, tools: &[&str]) -> String {
    let mut crib = Crib::default();
    for name in tools {
        crib.add(drill(name)).unwrap();
    }
    let file = dir.join("crib.json");
    eh3d_tool_manager::store::save(&crib, &file).unwrap();
    file.to_str().unwrap().to_string()
}

#[test]
fn the_crib_is_pushed_as_a_new_revision_of_a_project_of_the_server() {
    let (address, handle) = sequence_server(vec![
        ("200 OK", "[]".into()),
        (
            "201 Created",
            "{\"artifact_id\":\"a-1\",\"blob_sha256\":\"ff\",\"size\":9}".into(),
        ),
        (
            "201 Created",
            "{\"id\":\"p-1\",\"name\":\"tool-crib\",\"owner\":\"u\"}".into(),
        ),
        (
            "201 Created",
            "{\"number\":1,\"artifact_id\":\"a-1\"}".into(),
        ),
    ]);
    let dir = linked_dir("push", &address);
    let file = crib_file(&dir, &["d1", "d2"]);
    let (ok, out, err) = tools_in(&dir, &["push", &file]);
    assert!(ok, "{err}");
    assert!(
        out.contains("pushed 2 tools to the project 'tool-crib'")
            && out.contains("revision 1, new project"),
        "{out}"
    );
    let heads = handle.join().unwrap();
    assert!(
        heads[0].starts_with("GET /api/v1/projects HTTP/1.1"),
        "{}",
        heads[0]
    );
    assert!(
        heads[1].starts_with("POST /api/v1/artifacts HTTP/1.1"),
        "{}",
        heads[1]
    );
    assert!(
        heads[1].contains("\"name\":\"tool-crib.json\"")
            && heads[1].contains("\"format\":\"application/json\""),
        "{}",
        heads[1]
    );
    assert!(heads[1].contains("Bearer program-token"));
    assert!(heads[2].contains("\"name\":\"tool-crib\""), "{}", heads[2]);
    assert!(
        heads[3].starts_with("POST /api/v1/projects/p-1/revisions"),
        "{}",
        heads[3]
    );
    assert!(
        heads[3].contains("\"artifact_id\":\"a-1\"") && heads[3].contains("\"parent\":0"),
        "{}",
        heads[3]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_last_revision_is_pulled_into_a_file_and_an_older_file_is_not_replaced_without_force() {
    let mut remote = Crib::default();
    remote.add(drill("from-the-server")).unwrap();
    let text = eh3d_tool_manager::store::to_json(&remote);
    let replies = |text: &str| {
        vec![
            ("200 OK", "[{\"id\":\"p-1\",\"name\":\"shop\",\"owner\":\"u\",\"head\":1}]".to_string()),
            ("200 OK", "{\"id\":\"p-1\",\"name\":\"shop\",\"owner\":\"u\",\"head\":1,\"revisions\":[{\"number\":1,\"artifact_id\":\"a-1\",\"by\":\"u\"}]}".to_string()),
            ("200 OK", text.to_string()),
        ]
    };
    let (address, handle) = sequence_server(replies(&text));
    let dir = linked_dir("pull", &address);
    let target = dir.join("pulled.json");
    let t = target.to_str().unwrap();
    let (ok, out, err) = tools_in(&dir, &["pull", t, "--name", "shop"]);
    assert!(ok, "{err}");
    assert!(
        out.contains("pulled revision 1 of 'shop' (1 tools)"),
        "{out}"
    );
    let heads = handle.join().unwrap();
    assert!(
        heads[2].starts_with("GET /api/v1/artifacts/a-1 HTTP/1.1"),
        "{}",
        heads[2]
    );
    let got = eh3d_tool_manager::store::load(&target).unwrap();
    assert_eq!(got.tools[0].name, "from-the-server");
    // a file that differs is kept unless --force says otherwise
    let other = crib_file(&dir, &["local-only"]);
    let (address, handle) = sequence_server(replies(&text));
    std::fs::write(
        dir.join("tools.cfg"),
        format!("server_address = {address}\nserver_token = program-token\nserver_retries = 0\n"),
    )
    .unwrap();
    let (ok, _, err) = tools_in(&dir, &["pull", &other, "--name", "shop"]);
    assert!(
        !ok && err.contains("--force") && err.contains("revision 1"),
        "{err}"
    );
    assert_eq!(
        eh3d_tool_manager::store::load(std::path::Path::new(&other))
            .unwrap()
            .tools[0]
            .name,
        "local-only"
    );
    drop(handle);
    let (address, handle) = sequence_server(replies(&text));
    std::fs::write(
        dir.join("tools.cfg"),
        format!("server_address = {address}\nserver_token = program-token\nserver_retries = 0\n"),
    )
    .unwrap();
    let (ok, _, err) = tools_in(&dir, &["pull", &other, "--name", "shop", "--force"]);
    handle.join().unwrap();
    assert!(ok, "{err}");
    assert_eq!(
        eh3d_tool_manager::store::load(std::path::Path::new(&other))
            .unwrap()
            .tools[0]
            .name,
        "from-the-server"
    );
    assert!(dir.join("crib.json.bak").exists(), "the old copy is kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_history_lists_the_revisions_and_a_missing_project_is_told() {
    let (address, handle) = sequence_server(vec![
        ("200 OK", "[{\"id\":\"p-1\",\"name\":\"tool-crib\",\"owner\":\"u\",\"head\":2}]".into()),
        ("200 OK", "{\"id\":\"p-1\",\"name\":\"tool-crib\",\"owner\":\"u\",\"head\":2,\"revisions\":[{\"number\":2,\"artifact_id\":\"a-9\",\"by\":\"ana\"},{\"number\":1,\"artifact_id\":\"a-3\",\"by\":\"ana\"}]}".into()),
    ]);
    let dir = linked_dir("history", &address);
    let (ok, out, err) = tools_in(&dir, &["history"]);
    handle.join().unwrap();
    assert!(ok, "{err}");
    let first = out.find("revision 1").expect("revision 1");
    let second = out.find("revision 2").expect("revision 2");
    assert!(
        first < second && out.contains("a-3") && out.contains("by ana"),
        "{out}"
    );
    let (address, handle) = sequence_server(vec![("200 OK", "[]".into())]);
    std::fs::write(
        dir.join("tools.cfg"),
        format!("server_address = {address}\nserver_token = program-token\nserver_retries = 0\n"),
    )
    .unwrap();
    let (ok, _, err) = tools_in(&dir, &["history", "--name", "nothing"]);
    handle.join().unwrap();
    assert!(!ok && err.contains("no project named 'nothing'"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_a_server_the_new_commands_say_so_and_the_local_ones_do_not_care() {
    let dir = std::env::temp_dir().join(format!("eh3d_tools_server_off_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = crib_file(&dir, &["d1"]);
    for args in [
        vec!["push", file.as_str()],
        vec!["pull", file.as_str()],
        vec!["history"],
    ] {
        let (ok, _, err) = tools_in(&dir, &args);
        assert!(!ok && err.contains("server mode is off"), "{args:?}: {err}");
    }
    let (ok, out, _) = tools_in(&dir, &["list", &file]);
    assert!(ok && out.contains("d1"));
    let (ok, out, _) = tools_in(&dir, &["server", "status"]);
    assert!(ok && out.contains("server mode is off"), "{out}");
    let (ok, _, err) = tools_in(&dir, &["server", "restart"]);
    assert!(!ok && err.contains("unknown"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_keys_of_the_link_in_tools_cfg_have_their_ranges_and_the_status_hides_the_token() {
    let (address, handle) = sequence_server(vec![(
        "200 OK",
        "{\"name\":\"eh3d-server\",\"version\":\"0.1.8\",\"api_revision\":1,\"status\":\"ok\"}"
            .into(),
    )]);
    let dir = linked_dir("status", &address);
    let (ok, out, err) = tools_in(&dir, &["server", "status"]);
    handle.join().unwrap();
    assert!(ok, "{err}");
    assert!(
        out.contains("server_token = ***") && !out.contains("program-token"),
        "{out}"
    );
    assert!(out.contains("eh3d-server 0.1.8 (ok, api 1)"), "{out}");
    let file = crib_file(&dir, &["d1"]);
    for (text, word) in [
        ("server_timeout_s = 0\n", "server_timeout_s"),
        ("server_retries = 6\n", "server_retries"),
        ("server_mdns = maybe\n", "server_mdns"),
        ("server_address = a b\n", "server_address"),
    ] {
        std::fs::write(dir.join("tools.cfg"), format!("language = en\n{text}")).unwrap();
        let (ok, _, err) = tools_in(&dir, &["list", &file]);
        assert!(
            !ok && err.contains(word) && err.contains("line 2"),
            "{text}: {err}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_projects_with_the_same_name_are_not_chosen_between() {
    let (address, handle) = sequence_server(vec![(
        "200 OK",
        "[{\"id\":\"p-1\",\"name\":\"tool-crib\",\"head\":1},{\"id\":\"p-2\",\"name\":\"tool-crib\",\"head\":4}]"
            .into(),
    )]);
    let dir = linked_dir("twins", &address);
    let (ok, _, err) = tools_in(&dir, &["history"]);
    handle.join().unwrap();
    assert!(
        !ok && err.contains("2 projects called 'tool-crib'"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_damaged_crib_is_a_failure_of_the_work_and_a_list_names_what_nobody_typed() {
    let dir = std::env::temp_dir().join(format!("eh3d_tools_damaged_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // the reason holds words that mark a wrong use of the command line
    let bad = dir.join("bad.json");
    std::fs::write(
        &bad,
        r#"{"tools":[{"id":1,"name":"a","kind":"saw","diameter_mm":1}]}"#,
    )
    .unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-tools"))
        .args(["list", bad.to_str().unwrap()])
        .env("EH3D_TOOLS_DIR", &dir)
        .output()
        .expect("the program runs");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(err.contains("crib_invalid: "), "{err}");

    let file = crib_file(&dir, &[]);
    let (ok, _, err) = tools_in(&dir, &["add", &file, "typed", "drill", "0.8"]);
    assert!(ok, "{err}");
    let (ok, out, _) = tools_in(&dir, &["list", &file]);
    assert!(
        ok && out.contains("assumed: shank_mm, material, flutes"),
        "{out}"
    );
    let (ok, _, err) = tools_in(&dir, &["export-tools", &file, "linuxcnc"]);
    assert!(
        ok && err.contains("kind") && err.contains("flutes") && !err.contains("max_holes"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_change_of_diameter_does_not_leave_a_profile_that_no_longer_fits() {
    let mut crib = Crib::default();
    let id = crib.add(drill("with a profile")).unwrap();
    let mut t = crib.get(id).unwrap().clone();
    let shape = eh3d_tool_manager::outline::default_for(&t).unwrap();
    eh3d_tool_manager::outline::set(&mut t, &shape).unwrap();
    crib.update(t).unwrap();
    let mut wider = crib.get(id).unwrap().clone();
    wider.diameter_mm *= 2.0;
    let why = crib.update(wider.clone()).unwrap_err();
    assert!(why.contains("profile"), "{why}");
    eh3d_tool_manager::outline::clear(&mut wider);
    crib.update(wider).unwrap();
}
