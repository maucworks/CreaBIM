//! A file written back in the units it came in (CreaBIM #169): a project
//! opened from a file in feet goes out in feet, a millimetre one in
//! millimetres. CreaBIM works in metres and radians throughout; the
//! export writes those, then [`crate::import::measure::rescale_text`]
//! converts every length, area, volume and angle into the file's units.
//! A model that didn't come from such a file goes out in metres as ever.

use crate::import::measure::Scales;
use crate::step::{string, Ref, StepWriter};
use crate::step_read::Value;
use creabim_core::ifcdata::{FileUnit, IfcData, FILE_UNIT_KINDS};

/// The project's units, in the file's own where it had them: the records
/// to list in its IfcUnitAssignment.
pub fn write_units(w: &mut StepWriter, data: &IfcData) -> Vec<Ref> {
    FILE_UNIT_KINDS
        .iter()
        .map(|kind| match data.file_unit(kind) {
            Some(u) => write_unit(w, kind, &u),
            None => w.add("IFCSIUNIT", format!("*,.{kind}.,$,.{}.", si_name(kind))),
        })
        .collect()
}

/// The SI unit CreaBIM works in for `kind`.
fn si_name(kind: &str) -> &'static str {
    match kind {
        "AREAUNIT" => "SQUARE_METRE",
        "VOLUMEUNIT" => "CUBIC_METRE",
        "PLANEANGLEUNIT" => "RADIAN",
        _ => "METRE",
    }
}

fn write_unit(w: &mut StepWriter, kind: &str, u: &FileUnit) -> Ref {
    if !u.conversion {
        let prefix = u
            .prefix
            .as_deref()
            .map_or_else(|| "$".to_string(), |p| format!(".{p}."));
        return w.add("IFCSIUNIT", format!("*,.{kind}.,{prefix},.{}.", u.name));
    }
    // a unit defined from the SI one: its dimensions, the SI unit, and how
    // many of those it is
    let (exponents, measure) = match kind {
        "AREAUNIT" => ("2,0,0,0,0,0,0", "IFCAREAMEASURE"),
        "VOLUMEUNIT" => ("3,0,0,0,0,0,0", "IFCVOLUMEMEASURE"),
        "PLANEANGLEUNIT" => ("0,0,0,0,0,0,0", "IFCPLANEANGLEMEASURE"),
        _ => ("1,0,0,0,0,0,0", "IFCLENGTHMEASURE"),
    };
    let dims = w.add("IFCDIMENSIONALEXPONENTS", exponents);
    let si = w.add("IFCSIUNIT", format!("*,.{kind}.,$,.{}.", si_name(kind)));
    let amount = w.add(
        "IFCMEASUREWITHUNIT",
        format!(
            "{measure}({}),{si}",
            crate::import::ifcdata::step_text(&Value::Real(u.factor))
        ),
    );
    w.add(
        "IFCCONVERSIONBASEDUNIT",
        format!("{dims},.{kind}.,{},{amount}", string(&u.name)),
    )
}

/// How the model's metres and radians convert into the file's units: one
/// for each when the model keeps none of its own.
pub fn file_scales(data: &IfcData) -> Scales {
    let of = |kind: &str| data.file_unit(kind).map(|u| u.factor);
    let length = of("LENGTHUNIT").unwrap_or(1.0);
    Scales {
        length,
        area: of("AREAUNIT").unwrap_or(length * length),
        volume: of("VOLUMEUNIT").unwrap_or(length * length * length),
        angle: of("PLANEANGLEUNIT").unwrap_or(1.0),
    }
}

/// The finished file, put into the model's file units.
pub fn in_file_units(text: String, data: &IfcData) -> String {
    let s = file_scales(data);
    if s.is_one() {
        return text;
    }
    crate::import::measure::rescale_text(&text, &s.inverse())
}

#[cfg(test)]
mod tests {
    use crate::import::measure::{is_measure_type, is_measured};
    use crate::step_read::{parse, Value};
    use crate::{export_ifc4, ExportOptions};
    use std::collections::BTreeSet;

    /// Numbers that are not lengths, areas, volumes or angles: directions,
    /// colours, a context's precision, a transform's scale.
    const NOT_MEASURES: &[(&str, usize)] = &[
        ("IFCDIRECTION", 0),
        ("IFCCOLOURRGB", 1),
        ("IFCCOLOURRGB", 2),
        ("IFCCOLOURRGB", 3),
        ("IFCGEOMETRICREPRESENTATIONCONTEXT", 3),
        // a surface's transparency, 0 to 1
        ("IFCSURFACESTYLERENDERING", 1),
    ];

    fn has_bare_number(v: &Value) -> bool {
        match v {
            Value::Real(_) => true,
            Value::List(l) => l.iter().any(has_bare_number),
            _ => false,
        }
    }

    fn typed_names(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Typed(t, inner) => {
                out.insert(t.clone());
                typed_names(inner, out);
            }
            Value::List(l) => l.iter().for_each(|x| typed_names(x, out)),
            _ => {}
        }
    }

    /// Every number CreaBIM writes in a place the conversion into a file's
    /// own units knows: a length, area, volume or angle is converted, and
    /// anything else is named here as not one. A new kind of record with a
    /// length in it fails this until the conversion learns it (#169).
    #[test]
    fn every_number_written_is_known_to_be_a_measure_or_not() {
        let models = [
            creabim_core::sample::sample_house(),
            creabim_core::sample::layered_house(),
            creabim_core::sample::typed_house(),
            creabim_core::sample::furnished_house(),
        ];
        let mut unknown = BTreeSet::new();
        let mut typed = BTreeSet::new();
        for m in &models {
            let f = parse(&export_ifc4(m, &ExportOptions::default())).unwrap();
            for e in f.entities.values() {
                for (i, a) in e.args.iter().enumerate() {
                    typed_names(a, &mut typed);
                    if has_bare_number(a)
                        && !is_measured(&e.class, i)
                        && !NOT_MEASURES.contains(&(e.class.as_str(), i))
                    {
                        unknown.insert(format!("{} {i}", e.class));
                    }
                }
            }
        }
        assert!(unknown.is_empty(), "numbers in unknown places: {unknown:?}");
        let lengthy: Vec<_> = typed
            .iter()
            .filter(|t| {
                (t.contains("LENGTH")
                    || t.contains("AREA")
                    || t.contains("VOLUME")
                    || t.contains("ANGLE"))
                    && !is_measure_type(t)
            })
            .collect();
        assert!(lengthy.is_empty(), "measures not converted: {lengthy:?}");
    }
}
