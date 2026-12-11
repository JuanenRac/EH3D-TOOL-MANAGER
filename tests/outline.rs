// =============================================================================
// EH3D-TOOL-MANAGER - tests/outline.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The 2D profile of a tool kept in the crib: it is written, read back, survives a save and a load of the whole crib, is kept by a program that does not know it, is refused when it
//! does not fit the tool, and hostile or seeded random profiles never make the reader panic.

use eh3d_tool_manager::model::{Kind, Tool};
use eh3d_tool_manager::outline::{self, Outline, Point, KEY, MAX_POINTS};
use eh3d_tool_manager::sim::SimRng;
use std::path::PathBuf;

fn temp(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("eh3d-tools-outline-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_tool_keeps_its_2d_profile() {
    let mut tool = Tool::new("vee", Kind::VBit, 4.0);
    tool.tip_angle_deg = Some(30.0);
    tool.length_mm = 25.0;
    let shape = outline::default_for(&tool).unwrap();
    outline::set(&mut tool, &shape).unwrap();
    // the profile is a list of pairs under its own key and comes back equal
    assert!(tool.extra.get(KEY).is_some_and(|v| v.is_array()));
    assert_eq!(outline::get(&tool).unwrap(), Some(shape.clone()));
    // a copy of the tool carries it
    let copy = tool.clone();
    assert_eq!(outline::get(&copy).unwrap(), Some(shape));
}

#[test]
fn the_json_of_a_profile_goes_through_text_and_back_the_same() {
    let o = Outline::new(vec![
        Point {
            radius_mm: 0.0,
            z_mm: 0.0,
        },
        Point {
            radius_mm: 0.7,
            z_mm: 0.35,
        },
        Point {
            radius_mm: 1.0,
            z_mm: 8.0,
        },
    ])
    .unwrap();
    let text = serde_json::to_string(&o.to_json()).unwrap();
    let back = Outline::from_json(&serde_json::from_str(&text).unwrap()).unwrap();
    assert_eq!(back, o);
}

#[test]
fn seeded_random_profiles_survive_the_round_trip_and_keep_their_properties() {
    let mut rng = SimRng::new(20_261_212);
    for _ in 0..300 {
        let n = 2 + rng.below(10) as usize;
        let mut z = 0.0_f64;
        let mut pts = Vec::new();
        for _ in 0..n {
            z += rng.below(300) as f64 / 100.0;
            pts.push(Point {
                radius_mm: rng.below(400) as f64 / 100.0,
                z_mm: z,
            });
        }
        let o = Outline::new(pts).unwrap();
        let back = Outline::from_json(&o.to_json()).unwrap();
        assert_eq!(back, o);
        assert!(o.volume_mm3() >= 0.0);
        let top = o.height_mm();
        let bottom = o.points()[0].z_mm;
        for k in 0..=10 {
            let at = bottom + (top - bottom) * f64::from(k) / 10.0;
            let r = o.radius_at(at).expect("inside the profile");
            assert!(r >= 0.0 && r <= o.max_radius_mm() + 1e-9, "{r} at {at}");
        }
        assert_eq!(o.radius_at(top + 1.0), None);
    }
}

#[test]
fn hostile_values_are_refused_without_a_panic() {
    use serde_json::json;
    let huge: Vec<serde_json::Value> = (0..100_000).map(|i| json!([1.0, f64::from(i)])).collect();
    let cases = vec![
        json!(null),
        json!(7),
        json!({"a": 1}),
        json!([]),
        json!([[1.0, 1.0]]),
        json!([[1e308, 0.0], [1e308, 1.0]]),
        json!([[1.0, 0.0], [1.0, 1e308]]),
        json!([[-1.0, 0.0], [1.0, 1.0]]),
        json!([[1.0, -1.0], [1.0, 1.0]]),
        json!([["1", 0.0], [1.0, 1.0]]),
        json!([[1.0, null], [1.0, 1.0]]),
        json!([[1.0, 0.0], [1.0, 1.0], []]),
        serde_json::Value::Array(huge),
    ];
    for c in cases {
        assert!(Outline::from_json(&c).is_err(), "{c}");
    }
    let at_the_edge: Vec<Point> = (0..MAX_POINTS)
        .map(|i| Point {
            radius_mm: 1.0,
            z_mm: i as f64,
        })
        .collect();
    assert!(Outline::new(at_the_edge).is_ok());
}

#[test]
fn a_crib_file_keeps_the_profile_of_its_tools_and_a_cut_file_does_not_panic() {
    use eh3d_tool_manager::model::Crib;
    use eh3d_tool_manager::store;
    let dir = temp("crib");
    let file = dir.join("crib.json");
    let mut crib = Crib::default();
    let mut tool = Tool::new("mill", Kind::EndMill, 3.0);
    tool.length_mm = 20.0;
    let shape = outline::default_for(&tool).unwrap();
    outline::set(&mut tool, &shape).unwrap();
    crib.add(tool).unwrap();
    store::save(&crib, &file).unwrap();
    let back = store::load(&file).unwrap();
    let id = back.tools[0].id;
    let t = back.get(id).unwrap();
    assert_eq!(outline::get(t).unwrap(), Some(shape));
    // the file cut at every tenth byte: it reads or it fails, and never panics
    let bytes = std::fs::read(&file).unwrap();
    for cut in (0..bytes.len()).step_by(10) {
        let part = dir.join("cut.json");
        std::fs::write(&part, &bytes[..cut]).unwrap();
        let _ = store::load(&part);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
