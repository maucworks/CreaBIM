//! The numbers of a record carried through as text, from the file's units
//! into the metres CreaBIM writes (CreaBIM #169): a layer one foot thick
//! goes out as 0.3048 m, not as 1 m in a file that says metres.
//!
//! A length is known by where it stands: the thickness of a layer, the
//! sizes of a profile, the coordinates of a point. A measure that says
//! what it is (`IFCLENGTHMEASURE(10.)`, `IFCAREAMEASURE(100.)`) is
//! converted wherever it stands.

use crate::step_read::Value;

/// The size of the file's units in metres, square metres, cubic metres
/// and radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scales {
    pub length: f64,
    pub area: f64,
    pub volume: f64,
    pub angle: f64,
}

impl Scales {
    /// A file in metres and radians: nothing to convert.
    pub const ONE: Scales = Scales {
        length: 1.0,
        area: 1.0,
        volume: 1.0,
        angle: 1.0,
    };

    pub fn is_one(&self) -> bool {
        *self == Scales::ONE
    }

    /// The other way: from metres and radians into the file's units.
    pub fn inverse(&self) -> Scales {
        Scales {
            length: 1.0 / self.length,
            area: 1.0 / self.area,
            volume: 1.0 / self.volume,
            angle: 1.0 / self.angle,
        }
    }
}

#[derive(Clone, Copy)]
enum Dim {
    Length,
    Area,
    Volume,
    Angle,
}

impl Scales {
    fn of(&self, d: Dim) -> f64 {
        match d {
            Dim::Length => self.length,
            Dim::Area => self.area,
            Dim::Volume => self.volume,
            Dim::Angle => self.angle,
        }
    }
}

/// The arguments of `class` that are lengths, areas or volumes (IFC4
/// order; IFC2X3 agrees on these).
fn dims(class: &str) -> &'static [(usize, Dim)] {
    use Dim::*;
    match class {
        "IFCCARTESIANPOINT" | "IFCCARTESIANPOINTLIST2D" | "IFCCARTESIANPOINTLIST3D" => {
            &[(0, Length)]
        }
        "IFCVECTOR" | "IFCCIRCLE" => &[(1, Length)],
        "IFCELLIPSE" => &[(1, Length), (2, Length)],
        "IFCMATERIALLAYER" => &[(1, Length)],
        "IFCMATERIALLAYERSETUSAGE" => &[(3, Length), (4, Length)],
        "IFCMATERIALPROFILESETUSAGE" | "IFCMATERIALPROFILESETUSAGETAPERING" => &[(2, Length)],
        "IFCRECTANGLEPROFILEDEF" | "IFCELLIPSEPROFILEDEF" => &[(3, Length), (4, Length)],
        "IFCROUNDEDRECTANGLEPROFILEDEF" => &[(3, Length), (4, Length), (5, Length)],
        "IFCRECTANGLEHOLLOWPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
        ],
        "IFCCIRCLEPROFILEDEF" => &[(3, Length)],
        "IFCCIRCLEHOLLOWPROFILEDEF" => &[(3, Length), (4, Length)],
        // depth, widths, thicknesses and radii, then the slopes, angles
        "IFCISHAPEPROFILEDEF" | "IFCUSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
            (9, Angle),
        ],
        "IFCZSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
        ],
        "IFCLSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Angle),
        ],
        "IFCCSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
        ],
        "IFCTSHAPEPROFILEDEF" => &[
            (3, Length),
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
            (9, Length),
            (10, Angle),
            (11, Angle),
        ],
        "IFCREVOLVEDAREASOLID" => &[(3, Angle)],
        "IFCEXTRUDEDAREASOLID" | "IFCEXTRUDEDAREASOLIDTAPERED" => &[(3, Length)],
        "IFCBLOCK" | "IFCRECTANGULARPYRAMID" => &[(1, Length), (2, Length), (3, Length)],
        "IFCRIGHTCIRCULARCYLINDER" | "IFCRIGHTCIRCULARCONE" => &[(1, Length), (2, Length)],
        "IFCSPHERE" => &[(1, Length)],
        "IFCSWEPTDISKSOLID" => &[(1, Length), (2, Length)],
        "IFCPLANARBOX" | "IFCPLANAREXTENT" => &[(0, Length), (1, Length)],
        // lining depths, thicknesses and offsets; the transom and mullion
        // offsets of a window are ratios
        "IFCDOORLININGPROPERTIES" => &[
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (8, Length),
            (9, Length),
            (10, Length),
            (11, Length),
            (12, Length),
            (13, Length),
            (15, Length),
            (16, Length),
        ],
        "IFCDOORPANELPROPERTIES" => &[(4, Length)],
        "IFCWINDOWLININGPROPERTIES" => &[
            (4, Length),
            (5, Length),
            (6, Length),
            (7, Length),
            (13, Length),
            (14, Length),
            (15, Length),
        ],
        "IFCWINDOWPANELPROPERTIES" => &[(6, Length), (7, Length)],
        // a storey's or site's elevation (a site's latitude and longitude
        // are degrees, minutes, seconds whatever the file's angle unit)
        "IFCBUILDINGSTOREY" => &[(9, Length)],
        "IFCSITE" => &[(11, Length)],
        // ElevationOfRefHeight, ElevationOfTerrain
        "IFCBUILDING" => &[(9, Length), (10, Length)],
        // IfcSpace ElevationWithFlooring
        "IFCSPACE" => &[(10, Length)],
        // OverallHeight, OverallWidth
        "IFCDOOR" | "IFCWINDOW" => &[(8, Length), (9, Length)],
        // RiserHeight, TreadLength (the counts before them are counts)
        "IFCSTAIRFLIGHT" => &[(10, Length), (11, Length)],
        "IFCOFFSETCURVE2D" => &[(1, Length)],
        "IFCMATERIALLAYERWITHOFFSETS" => &[(1, Length), (8, Length)],
        "IFCQUANTITYLENGTH" => &[(3, Length)],
        "IFCQUANTITYAREA" => &[(3, Area)],
        "IFCQUANTITYVOLUME" => &[(3, Volume)],
        _ => &[],
    }
}

/// Whether argument `i` of a `class` record is a length, area, volume or
/// angle the conversion knows.
#[cfg(test)]
pub fn is_measured(class: &str, i: usize) -> bool {
    dims(class).iter().any(|(at, _)| *at == i)
}

/// Whether a measure named by its type (`IFCLENGTHMEASURE`) is converted.
#[cfg(test)]
pub fn is_measure_type(name: &str) -> bool {
    typed(name).is_some()
}

/// What a measure named by its type is, if a length, area or volume.
fn typed(name: &str) -> Option<Dim> {
    match name {
        "IFCLENGTHMEASURE" | "IFCPOSITIVELENGTHMEASURE" | "IFCNONNEGATIVELENGTHMEASURE" => {
            Some(Dim::Length)
        }
        "IFCAREAMEASURE" => Some(Dim::Area),
        "IFCVOLUMEMEASURE" => Some(Dim::Volume),
        "IFCPLANEANGLEMEASURE" | "IFCPOSITIVEPLANEANGLEMEASURE" => Some(Dim::Angle),
        _ => None,
    }
}

/// The records that define the units themselves: their numbers say what a
/// unit is, so they are never converted.
fn defines_units(class: &str) -> bool {
    matches!(
        class,
        "IFCSIUNIT" | "IFCCONVERSIONBASEDUNIT" | "IFCMEASUREWITHUNIT" | "IFCDIMENSIONALEXPONENTS"
    )
}

/// A whole STEP file with every length, area, volume and angle converted
/// by `s` (the header and the unit records as they are). The export
/// writes in metres and radians, then this puts a file that came in feet
/// back in feet (CreaBIM #169).
pub fn rescale_text(text: &str, s: &Scales) -> String {
    if s.is_one() {
        return text.to_string();
    }
    let Some(start) = text.find("\nDATA;") else {
        return text.to_string();
    };
    let (head, data) = text.split_at(start + "\nDATA;".len());
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    out.push_str(head);
    for line in data.split_inclusive('\n') {
        out.push_str(&rescale_line(line, s));
    }
    out
}

/// One `#n=CLASS(...);` line converted; any other line as it is.
fn rescale_line(line: &str, s: &Scales) -> String {
    let body = line.trim_end();
    let ending = &line[body.len()..];
    let Some(eq) = body.find('=').filter(|_| body.starts_with('#')) else {
        return line.to_string();
    };
    let Some(open) = body[eq..].find('(').map(|i| eq + i) else {
        return line.to_string();
    };
    let class = body[eq + 1..open].trim();
    if defines_units(class) || !body.ends_with(");") {
        return line.to_string();
    }
    let inner = &body[open + 1..body.len() - 2];
    let Some(args) = crate::step_read::parse_args(inner) else {
        return line.to_string();
    };
    let mut changed = false;
    let parts: Vec<String> = args
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let b = arg(class, i, a, s);
            if b != *a {
                changed = true;
            }
            step(&b)
        })
        .collect();
    if !changed {
        return line.to_string();
    }
    format!("{}{}({});{ending}", &body[..eq + 1], class, parts.join(","))
}

/// A value as STEP text, references and all.
fn step(v: &Value) -> String {
    match v {
        Value::Ref(r) => format!("#{r}"),
        Value::List(l) => format!("({})", l.iter().map(step).collect::<Vec<_>>().join(",")),
        Value::Typed(t, inner) => match inner.as_ref() {
            Value::List(l) => format!("{t}({})", l.iter().map(step).collect::<Vec<_>>().join(",")),
            one => format!("{t}({})", step(one)),
        },
        other => super::ifcdata::step_text(other),
    }
}

/// Argument `i` of a `class` record, in metres.
pub fn arg(class: &str, i: usize, v: &Value, s: &Scales) -> Value {
    if s.is_one() {
        return v.clone();
    }
    match dims(class).iter().find(|(at, _)| *at == i) {
        Some((_, d)) => times(v, s.of(*d), s),
        None => value(v, s),
    }
}

/// A value in metres where it says it is a length, area or volume.
pub fn value(v: &Value, s: &Scales) -> Value {
    if s.is_one() {
        return v.clone();
    }
    match v {
        Value::Typed(t, inner) => match typed(t) {
            Some(d) => Value::Typed(t.clone(), Box::new(times(inner, s.of(d), s))),
            None => Value::Typed(t.clone(), Box::new(value(inner, s))),
        },
        Value::List(l) => Value::List(l.iter().map(|x| value(x, s)).collect()),
        other => other.clone(),
    }
}

/// Every number in `v` times `k`, at any depth of lists.
fn times(v: &Value, k: f64, s: &Scales) -> Value {
    match v {
        Value::Real(r) => Value::Real(r * k),
        Value::Int(i) => Value::Real(*i as f64 * k),
        Value::List(l) => Value::List(l.iter().map(|x| times(x, k, s)).collect()),
        other => value(other, s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEET: Scales = Scales {
        length: 0.3048,
        area: 0.09290304,
        volume: 0.028316846592,
        angle: std::f64::consts::PI / 180.0,
    };

    #[test]
    fn a_point_and_a_layer_are_lengths_a_layer_set_name_is_not() {
        let p = Value::List(vec![Value::Real(10.0), Value::Int(0), Value::Real(-1.0)]);
        assert_eq!(
            arg("IFCCARTESIANPOINT", 0, &p, &FEET),
            Value::List(vec![
                Value::Real(3.048),
                Value::Real(0.0),
                Value::Real(-0.3048)
            ])
        );
        assert_eq!(
            arg("IFCMATERIALLAYER", 1, &Value::Real(1.0), &FEET),
            Value::Real(0.3048)
        );
        let name = Value::Str("BLK12".into());
        assert_eq!(arg("IFCMATERIALLAYERSET", 1, &name, &FEET), name);
    }

    #[test]
    fn a_measure_says_what_it_is_and_a_count_is_left_alone() {
        let area = Value::Typed("IFCAREAMEASURE".into(), Box::new(Value::Real(100.0)));
        match value(&area, &FEET) {
            Value::Typed(_, v) => assert!((v.as_f64().unwrap() - 9.290304).abs() < 1e-9),
            v => panic!("{v:?}"),
        }
        let count = Value::Typed("IFCCOUNTMEASURE".into(), Box::new(Value::Real(3.0)));
        assert_eq!(value(&count, &FEET), count);
    }

    #[test]
    fn a_window_mullion_offset_is_a_ratio() {
        assert_eq!(
            arg("IFCWINDOWLININGPROPERTIES", 10, &Value::Real(0.5), &FEET),
            Value::Real(0.5)
        );
    }
}
