// =============================================================================
// EH3D-TOOL-MANAGER - src/outline.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The 2D profile of a tool: the half outline of the cutting end, from the tip upward, that is turned round the axis of the tool to get its shape. The crib holds it under the key
//! `profile_2d` of the tool (as a list of `[radius_mm, z_mm]` pairs), in the part of the tool that the program keeps without reading (`Tool::extra`), so a crib that carries a profile
//! can still be opened by a version that does not know it, and it comes back unchanged. Nothing here is measured on a real tool: a profile made by `default_for` is the shape that the kind
//! of tool is said to have (a drill with the point of 118 degrees, a flat end mill, a V-bit with its angle), and a profile that somebody wrote is only checked for sense.

use crate::model::{Kind, Tool};
use serde_json::Value;

/// The key of the tool that holds the profile.
pub const KEY: &str = "profile_2d";
/// The most points a profile may have; a file with more is refused (a hostile file cannot make the program build a huge list).
pub const MAX_POINTS: usize = 64;
/// The most a profile may rise from the tip, in millimetres.
pub const MAX_Z_MM: f64 = 500.0;
/// The widest radius a profile may have, in millimetres (the widest tool of the crib has a diameter of `MAX_DIAMETER_MM`).
pub const MAX_RADIUS_MM: f64 = 100.0;
/// The point of a drill, in degrees, when the tool is a drill.
pub const DRILL_POINT_DEG: f64 = 118.0;
/// How far the widest point of a profile may be from the radius of the tool, as a fraction of that radius (and never less than a hundredth of a millimetre).
pub const RADIUS_TOLERANCE: f64 = 0.02;
/// The length of the shank above the cone that `default_for` draws when the tool has no length, as a number of diameters.
pub const DEFAULT_LENGTH_DIAMETERS: f64 = 3.0;

const EPS: f64 = 1e-9;

/// One point of the outline: the distance from the axis and the height above the tip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub radius_mm: f64,
    pub z_mm: f64,
}

/// The half outline of a tool, from the tip upward.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    points: Vec<Point>,
}

impl Outline {
    /// A profile of at least two points. The radius of every point is not negative and finite, the height is finite, not negative and at most `MAX_Z_MM`, and the heights never
    /// go down (two points at one height make a flat step). A profile that does not fit these rules is an error that says which point.
    pub fn new(points: Vec<Point>) -> Result<Outline, String> {
        if points.len() < 2 {
            return Err("a profile needs at least two points".into());
        }
        if points.len() > MAX_POINTS {
            return Err(format!(
                "a profile has {} points: at most {MAX_POINTS} are kept",
                points.len()
            ));
        }
        let mut last_z = 0.0_f64;
        for (i, p) in points.iter().enumerate() {
            let n = i + 1;
            if !p.radius_mm.is_finite() || p.radius_mm < 0.0 || p.radius_mm > MAX_RADIUS_MM {
                return Err(format!(
                    "point {n}: the radius is {}: it must be from 0 to {MAX_RADIUS_MM}",
                    p.radius_mm
                ));
            }
            if !p.z_mm.is_finite() || p.z_mm < 0.0 || p.z_mm > MAX_Z_MM {
                return Err(format!(
                    "point {n}: the height is {}: it must be from 0 to {MAX_Z_MM}",
                    p.z_mm
                ));
            }
            if p.z_mm + EPS < last_z {
                return Err(format!(
                    "point {n}: the height {} is below the one before ({last_z}); a profile only goes up",
                    p.z_mm
                ));
            }
            last_z = p.z_mm;
        }
        Ok(Outline { points })
    }

    /// The points, from the tip upward.
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// The widest radius of the profile.
    pub fn max_radius_mm(&self) -> f64 {
        self.points.iter().fold(0.0_f64, |m, p| m.max(p.radius_mm))
    }

    /// The height of the last point.
    pub fn height_mm(&self) -> f64 {
        self.points.last().map_or(0.0, |p| p.z_mm)
    }

    /// The radius of the profile at a height above the tip, on the straight line between the two points that hold it; `None` above the last point or below the first.
    /// At a flat step (two points at one height) the wider radius is the answer.
    pub fn radius_at(&self, z_mm: f64) -> Option<f64> {
        if !z_mm.is_finite() {
            return None;
        }
        let first = self.points.first()?;
        let last = self.points.last()?;
        if z_mm < first.z_mm - EPS || z_mm > last.z_mm + EPS {
            return None;
        }
        let mut best: Option<f64> = None;
        for w in self.points.windows(2) {
            let (a, b) = (w[0], w[1]);
            if z_mm + EPS < a.z_mm || z_mm > b.z_mm + EPS {
                continue;
            }
            let r = if (b.z_mm - a.z_mm).abs() <= EPS {
                a.radius_mm.max(b.radius_mm)
            } else {
                let t = ((z_mm - a.z_mm) / (b.z_mm - a.z_mm)).clamp(0.0, 1.0);
                a.radius_mm + (b.radius_mm - a.radius_mm) * t
            };
            best = Some(best.map_or(r, |m| m.max(r)));
        }
        best
    }

    /// The width of the cut that the tool makes with its tip `depth_mm` into the material: twice the radius at that depth. `None` when the depth is outside the profile.
    pub fn cut_width_at_depth_mm(&self, depth_mm: f64) -> Option<f64> {
        self.radius_at(depth_mm).map(|r| 2.0 * r)
    }

    /// The volume of the solid that the profile makes when it is turned round the axis, in cubic millimetres (cones cut short, one for each pair of points).
    pub fn volume_mm3(&self) -> f64 {
        self.points
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let h = b.z_mm - a.z_mm;
                std::f64::consts::PI
                    * h
                    * (a.radius_mm * a.radius_mm
                        + a.radius_mm * b.radius_mm
                        + b.radius_mm * b.radius_mm)
                    / 3.0
            })
            .sum()
    }

    /// The profile as the value kept in the crib: a list of `[radius_mm, z_mm]` pairs.
    pub fn to_json(&self) -> Value {
        Value::Array(
            self.points
                .iter()
                .map(|p| Value::Array(vec![Value::from(p.radius_mm), Value::from(p.z_mm)]))
                .collect(),
        )
    }

    /// The profile from the value of the crib. Anything that is not a list of pairs of numbers, a list that is too long and a profile that does not make sense are errors.
    pub fn from_json(value: &Value) -> Result<Outline, String> {
        let list = value
            .as_array()
            .ok_or("the profile is not a list of [radius, height] pairs")?;
        if list.len() > MAX_POINTS {
            return Err(format!(
                "the profile has {} points: at most {MAX_POINTS} are read",
                list.len()
            ));
        }
        let mut points = Vec::with_capacity(list.len());
        for (i, item) in list.iter().enumerate() {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| format!("point {}: it is not a [radius, height] pair", i + 1))?;
            let radius_mm = pair[0]
                .as_f64()
                .ok_or_else(|| format!("point {}: the radius is not a number", i + 1))?;
            let z_mm = pair[1]
                .as_f64()
                .ok_or_else(|| format!("point {}: the height is not a number", i + 1))?;
            points.push(Point { radius_mm, z_mm });
        }
        Outline::new(points)
    }

    /// Whether the profile fits the tool: the widest radius is the radius of the tool (within `RADIUS_TOLERANCE`) and, when the tool has a length, the profile does not rise above it.
    pub fn fits(&self, tool: &Tool) -> Result<(), String> {
        let want = tool.diameter_mm / 2.0;
        let slack = (want * RADIUS_TOLERANCE).max(0.01);
        let widest = self.max_radius_mm();
        if (widest - want).abs() > slack {
            return Err(format!(
                "the widest radius of the profile is {widest} mm but the tool has a radius of {want} mm"
            ));
        }
        if tool.length_mm > 0.0 && self.height_mm() > tool.length_mm + 1e-6 {
            return Err(format!(
                "the profile rises {} mm above the tip but the tool is {} mm long",
                self.height_mm(),
                tool.length_mm
            ));
        }
        Ok(())
    }
}

/// The shape that the kind of tool is said to have: a drill with the point of `DRILL_POINT_DEG`, an end mill with a flat end, a V-bit or an engraver with the angle of its tip (a
/// tip that is not a point is not drawn: the cone starts at the axis). The profile rises to the length of the tool, or `DEFAULT_LENGTH_DIAMETERS` diameters when the tool has no length.
/// A laser and a nozzle are not turned about an axis and give an error. This is the shape of the kind and not a measure of the tool in the crib.
pub fn default_for(tool: &Tool) -> Result<Outline, String> {
    let r = tool.diameter_mm / 2.0;
    if !r.is_finite() || r <= 0.0 {
        return Err("the tool has no diameter".into());
    }
    let top = |cone: f64| -> f64 {
        let wanted = if tool.length_mm > 0.0 {
            tool.length_mm
        } else {
            cone + DEFAULT_LENGTH_DIAMETERS * tool.diameter_mm
        };
        wanted.max(cone).min(MAX_Z_MM)
    };
    let cone_points = |angle_deg: f64| -> Result<Vec<Point>, String> {
        if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 180.0 {
            return Err(format!(
                "the angle of the tip is {angle_deg}: it must be above 0 and below 180"
            ));
        }
        let cone = r / (angle_deg.to_radians() / 2.0).tan();
        if cone > MAX_Z_MM {
            return Err("the cone of the tip is too long".into());
        }
        let z = top(cone);
        let mut v = vec![
            Point {
                radius_mm: 0.0,
                z_mm: 0.0,
            },
            Point {
                radius_mm: r,
                z_mm: cone,
            },
        ];
        if z > cone + EPS {
            v.push(Point {
                radius_mm: r,
                z_mm: z,
            });
        }
        Ok(v)
    };
    let points = match tool.kind {
        Kind::Drill => cone_points(DRILL_POINT_DEG)?,
        Kind::VBit | Kind::Engraver => {
            let angle = tool
                .tip_angle_deg
                .ok_or("a V-bit or an engraver needs its tip_angle_deg")?;
            cone_points(angle)?
        }
        Kind::EndMill => vec![
            Point {
                radius_mm: 0.0,
                z_mm: 0.0,
            },
            Point {
                radius_mm: r,
                z_mm: 0.0,
            },
            Point {
                radius_mm: r,
                z_mm: top(0.0),
            },
        ],
        Kind::Laser | Kind::Nozzle => {
            return Err(format!(
                "the tool '{}' is a {}: it has no profile turned about an axis",
                tool.name,
                tool.kind.key()
            ))
        }
    };
    Outline::new(points)
}

/// Keeps the profile in the tool, after checking that it fits the tool. An error leaves the tool as it was.
pub fn set(tool: &mut Tool, outline: &Outline) -> Result<(), String> {
    outline.fits(tool)?;
    tool.extra.insert(KEY.to_string(), outline.to_json());
    Ok(())
}

/// The profile kept in the tool: `Ok(None)` when it has none, an error when what is kept does not read or does not fit the tool (it is never silently dropped or repaired).
pub fn get(tool: &Tool) -> Result<Option<Outline>, String> {
    match tool.extra.get(KEY) {
        None => Ok(None),
        Some(v) => {
            let o = Outline::from_json(v)?;
            o.fits(tool)?;
            Ok(Some(o))
        }
    }
}

/// Takes the profile out of the tool; says whether there was one.
pub fn clear(tool: &mut Tool) -> bool {
    tool.extra.remove(KEY).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(radius_mm: f64, z_mm: f64) -> Point {
        Point { radius_mm, z_mm }
    }

    #[test]
    fn a_profile_must_have_two_points_that_go_up() {
        assert!(Outline::new(vec![]).is_err());
        assert!(Outline::new(vec![p(1.0, 0.0)]).is_err());
        assert!(Outline::new(vec![p(1.0, 2.0), p(1.0, 1.0)]).is_err());
        assert!(Outline::new(vec![p(1.0, 0.0), p(1.0, 0.0)]).is_ok());
    }

    #[test]
    fn nothing_that_is_not_a_finite_number_in_range_gets_in() {
        for bad in [f64::NAN, f64::INFINITY, -0.1] {
            assert!(Outline::new(vec![p(bad, 0.0), p(1.0, 1.0)]).is_err());
            assert!(Outline::new(vec![p(1.0, bad), p(1.0, 1.0)]).is_err());
        }
        assert!(Outline::new(vec![p(1.0, 0.0), p(1.0, MAX_Z_MM + 1.0)]).is_err());
        let many: Vec<Point> = (0..=MAX_POINTS).map(|i| p(1.0, i as f64)).collect();
        assert!(Outline::new(many).is_err());
    }

    #[test]
    fn the_radius_is_found_on_the_line_between_two_points() {
        let o = Outline::new(vec![p(0.0, 0.0), p(1.0, 2.0), p(1.0, 5.0)]).unwrap();
        assert_eq!(o.radius_at(0.0), Some(0.0));
        assert!((o.radius_at(1.0).unwrap() - 0.5).abs() < 1e-12);
        assert_eq!(o.radius_at(3.0), Some(1.0));
        assert_eq!(o.radius_at(5.0), Some(1.0));
        assert_eq!(o.radius_at(5.1), None);
        assert_eq!(o.radius_at(-0.1), None);
        assert_eq!(o.radius_at(f64::NAN), None);
    }

    #[test]
    fn at_a_flat_step_the_wider_radius_answers() {
        let o = Outline::new(vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 4.0)]).unwrap();
        assert_eq!(o.radius_at(0.0), Some(2.0));
        assert_eq!(o.cut_width_at_depth_mm(0.0), Some(4.0));
    }

    #[test]
    fn a_vbit_cut_width_is_the_one_of_the_vbit_command() {
        let mut t = Tool::new("v60", Kind::VBit, 6.0);
        t.tip_angle_deg = Some(60.0);
        t.length_mm = 20.0;
        let o = default_for(&t).unwrap();
        let w = o.cut_width_at_depth_mm(0.5).unwrap();
        assert!(
            (w - 2.0 * 0.5 * 30.0_f64.to_radians().tan()).abs() < 1e-9,
            "{w}"
        );
    }

    #[test]
    fn the_drill_point_is_118_degrees() {
        let mut t = Tool::new("d1", Kind::Drill, 1.0);
        t.length_mm = 10.0;
        let o = default_for(&t).unwrap();
        let cone = 0.5 / 59.0_f64.to_radians().tan();
        assert!((o.points()[1].z_mm - cone).abs() < 1e-9);
        assert_eq!(o.height_mm(), 10.0);
    }

    #[test]
    fn an_end_mill_is_flat_and_a_tool_without_length_gets_a_default_one() {
        let t = Tool::new("e", Kind::EndMill, 2.0);
        let o = default_for(&t).unwrap();
        assert_eq!(o.points()[0], p(0.0, 0.0));
        assert_eq!(o.points()[1], p(1.0, 0.0));
        assert!((o.height_mm() - DEFAULT_LENGTH_DIAMETERS * 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_laser_and_a_nozzle_have_no_profile_and_a_vbit_needs_its_angle() {
        assert!(default_for(&Tool::new("l", Kind::Laser, 1.0)).is_err());
        assert!(default_for(&Tool::new("n", Kind::Nozzle, 0.4)).is_err());
        assert!(default_for(&Tool::new("v", Kind::VBit, 3.0)).is_err());
        let mut t = Tool::new("v", Kind::VBit, 3.0);
        t.tip_angle_deg = Some(180.0);
        assert!(default_for(&t).is_err());
    }

    #[test]
    fn a_profile_that_does_not_fit_the_tool_is_refused_and_the_tool_is_unchanged() {
        let mut t = Tool::new("e", Kind::EndMill, 2.0);
        let wide = Outline::new(vec![p(0.0, 0.0), p(3.0, 0.0), p(3.0, 5.0)]).unwrap();
        assert!(set(&mut t, &wide).is_err());
        assert!(t.extra.get(KEY).is_none());
        t.length_mm = 4.0;
        let tall = Outline::new(vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 5.0)]).unwrap();
        assert!(set(&mut t, &tall).is_err());
    }

    #[test]
    fn a_profile_is_kept_read_back_and_cleared() {
        let mut t = Tool::new("e", Kind::EndMill, 2.0);
        assert_eq!(get(&t), Ok(None));
        let o = default_for(&t).unwrap();
        set(&mut t, &o).unwrap();
        assert_eq!(get(&t).unwrap(), Some(o));
        assert!(clear(&mut t));
        assert!(!clear(&mut t));
    }

    #[test]
    fn a_damaged_profile_in_the_crib_is_an_error_and_is_not_dropped() {
        let mut t = Tool::new("e", Kind::EndMill, 2.0);
        for bad in [
            serde_json::json!("x"),
            serde_json::json!([[1.0]]),
            serde_json::json!([[1.0, "a"], [1.0, 2.0]]),
            serde_json::json!([[1.0, 2.0], [1.0, 1.0]]),
            serde_json::json!([[1.0, 0.0, 9.0], [1.0, 1.0]]),
        ] {
            t.extra.insert(KEY.into(), bad);
            assert!(get(&t).is_err());
            assert!(t.extra.contains_key(KEY));
        }
    }

    #[test]
    fn the_volume_of_a_cylinder_and_of_a_cone_are_the_known_ones() {
        let cyl = Outline::new(vec![p(1.0, 0.0), p(1.0, 2.0)]).unwrap();
        assert!((cyl.volume_mm3() - std::f64::consts::PI * 2.0).abs() < 1e-9);
        let cone = Outline::new(vec![p(0.0, 0.0), p(3.0, 6.0)]).unwrap();
        assert!((cone.volume_mm3() - std::f64::consts::PI * 9.0 * 6.0 / 3.0).abs() < 1e-9);
    }
}
