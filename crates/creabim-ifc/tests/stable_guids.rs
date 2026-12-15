//! CreaBIM's own records (its property sets, its relationships) get the
//! same GlobalId on every save of the same model, so two saves are the
//! same file and a merge tool sees only real changes (CreaBIM #173, found
//! by round-trip test R01).

use creabim_core::{sample::sample_house, ElementKind, Model};
use creabim_ifc::step_read::parse;
use creabim_ifc::{export_ifc4, ExportOptions};
use std::collections::BTreeSet;

/// Every GlobalId in an IFC text, by class.
fn guids(ifc: &str) -> BTreeSet<(String, String)> {
    let f = parse(ifc).unwrap();
    f.entities
        .values()
        .filter_map(|e| {
            let g = e.arg(0).as_str()?;
            (g.len() == 22).then(|| (e.class.clone(), g.to_string()))
        })
        .collect()
}

#[test]
fn two_saves_of_the_same_model_are_the_same_file() {
    let m = sample_house();
    let a = export_ifc4(&m, &ExportOptions::default());
    let b = export_ifc4(&m, &ExportOptions::default());
    assert!(a == b, "two saves differ");
    let ids: Vec<_> = guids(&a).into_iter().map(|(_, g)| g).collect();
    let unique: BTreeSet<_> = ids.iter().collect();
    assert_eq!(ids.len(), unique.len(), "every GlobalId is used once");
}

#[test]
fn a_changed_wall_keeps_the_ids_of_its_property_sets_and_relationships() {
    let m = sample_house();
    let before = guids(&export_ifc4(&m, &ExportOptions::default()));
    let elements: Vec<_> = m
        .iter()
        .cloned()
        .map(|mut e| {
            if let ElementKind::Wall(w) = &mut e.kind {
                w.height += 0.3;
            }
            e
        })
        .collect();
    let taller = Model::from_elements(elements).unwrap();
    let after = guids(&export_ifc4(&taller, &ExportOptions::default()));
    let gone: Vec<_> = before.difference(&after).collect();
    let new: Vec<_> = after.difference(&before).collect();
    assert!(
        gone.is_empty() && new.is_empty(),
        "ids changed: gone {gone:?}, new {new:?}"
    );
    assert!(
        before.iter().any(|(c, _)| c == "IFCPROPERTYSET")
            && before.iter().any(|(c, _)| c.starts_with("IFCREL")),
        "the sample writes property sets and relationships of its own"
    );
}
