//! The names a file gives its project, site and building come in and go
//! back out as they were, not as the file's name, "Site" and "Building"
//! (CreaBIM #170, found by round-trip test R01).

use creabim_ifc::step_read::parse;
use creabim_ifc::{export_ifc4, import_ifc, ExportOptions};

fn file(buildings: &str) -> String {
    format!(
        "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [DesignTransferView]'),'2;1');
FILE_NAME('house.ifc','2026-12-08T00:00:00',(''),(''),'test','test','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('0YvctVUKr0kugbFTf53O9L',$,'Maple Lane House',$,$,$,$,(#11),#5);
#2=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#5=IFCUNITASSIGNMENT((#2));
#6=IFCCARTESIANPOINT((0.,0.,0.));
#7=IFCDIRECTION((0.,0.,1.));
#8=IFCDIRECTION((1.,0.,0.));
#9=IFCAXIS2PLACEMENT3D(#6,#7,#8);
#11=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#9,$);
#20=IFCSITE('2Lk4yZ1d58AwhZMGh9ZXDp',$,'Plot 4',$,$,#21,$,$,.ELEMENT.,$,$,$,$,$);
#21=IFCLOCALPLACEMENT($,#9);
#23=IFCLOCALPLACEMENT(#21,#9);
#26=IFCRELAGGREGATES('0m5h9p6Bf4MAmIr6rXqFAj',$,$,$,#1,(#20));
{buildings}
ENDSEC;
END-ISO-10303-21;
"
    )
}

const ONE: &str =
    "#22=IFCBUILDING('1Jd7nrbAz1sQvN3ofJ7yF8',$,'Garden House',$,$,#23,$,$,.ELEMENT.,$,$,$);
#27=IFCRELAGGREGATES('2c8uXJ1u15Ix8wDZWbxIym',$,$,$,#20,(#22));
#24=IFCBUILDINGSTOREY('3Vq6kNhUL0pP3iRkWnZK0x',$,'Ground',$,$,#25,$,$,.ELEMENT.,0.);
#25=IFCLOCALPLACEMENT(#23,#9);
#28=IFCRELAGGREGATES('1fVbQ3zXr0Ae3u0pGvKgxQ',$,$,$,#22,(#24));";

/// The Name of the first `class` record in an IFC text.
fn name(ifc: &str, class: &str) -> String {
    let f = parse(ifc).unwrap();
    let mut ids: Vec<_> = f
        .entities
        .iter()
        .filter(|(_, e)| e.is(class))
        .map(|(k, _)| *k)
        .collect();
    ids.sort();
    f.entities[&ids[0]]
        .arg(2)
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn the_project_site_and_building_keep_their_names() {
    let r = import_ifc(&file(ONE)).unwrap();
    let (_, p) = r.model.project_info().expect("the names came in");
    assert_eq!(p.name, "Maple Lane House");
    assert_eq!(p.site_name, "Plot 4");
    assert_eq!(p.building_name, "Garden House");
    let out = export_ifc4(&r.model, &ExportOptions::for_model(&r.model, "house"));
    assert_eq!(name(&out, "IFCPROJECT"), "Maple Lane House");
    assert_eq!(name(&out, "IFCSITE"), "Plot 4");
    assert_eq!(name(&out, "IFCBUILDING"), "Garden House");
}

#[test]
fn a_file_of_several_buildings_leaves_the_building_name_to_each() {
    let two = format!(
        "{ONE}
#30=IFCBUILDING('0Qk2yZ1d58AwhZMGh9ZXDq',$,'Studio',$,$,#23,$,$,.ELEMENT.,$,$,$);
#31=IFCRELAGGREGATES('3c8uXJ1u15Ix8wDZWbxIyn',$,$,$,#20,(#30));
#32=IFCBUILDINGSTOREY('0Vq6kNhUL0pP3iRkWnZK0y',$,'Studio ground',$,$,#25,$,$,.ELEMENT.,0.);
#33=IFCRELAGGREGATES('2fVbQ3zXr0Ae3u0pGvKgxR',$,$,$,#30,(#32));"
    );
    let r = import_ifc(&file(&two)).unwrap();
    let (_, p) = r.model.project_info().unwrap();
    assert_eq!(p.name, "Maple Lane House");
    assert_eq!(p.building_name, "");
}

#[test]
fn a_saved_file_says_when_it_was_saved_and_tests_keep_a_fixed_time() {
    assert_eq!(ExportOptions::default().timestamp, "2026-01-01T00:00:00");
    let now = creabim_core::project::now_iso();
    assert_eq!(now.len(), "2026-12-08T14:03:11Z".len());
    assert!(now.ends_with('Z') && &now[10..11] == "T");
}
