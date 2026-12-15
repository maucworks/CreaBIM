//! A file in feet comes back out in feet (CreaBIM #169, found by
//! round-trip test R01). Inside, CreaBIM keeps what the file carried
//! through in metres, as it keeps its own model; the export writes the
//! file's units again and every number in them.

use creabim_ifc::step_read::{parse, StepFile, Value};
use creabim_ifc::{export_ifc4, import_ifc, ExportOptions};

/// Two blocks in a project in feet and square feet. The first has a
/// 500 × 600 mm profile written in feet, and a property set with a length
/// of 10 ft and an area of 100 sq ft. The second uses a layer set one foot
/// thick, set half a foot down. (The type's own layer set is not kept
/// yet at all, in any unit: that is CreaBIM #171.)
const FEET: &str = "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [DesignTransferView]'),'2;1');
FILE_NAME('feet.ifc','2026-12-11T00:00:00',(''),(''),'test','test','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('0YvctVUKr0kugbFTf53O9L',$,'Feet',$,$,$,$,(#11),#10);
#2=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#3=IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);
#4=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.3048),#2);
#5=IFCCONVERSIONBASEDUNIT(#3,.LENGTHUNIT.,'FOOT',#4);
#6=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);
#7=IFCDIMENSIONALEXPONENTS(2,0,0,0,0,0,0);
#8=IFCMEASUREWITHUNIT(IFCAREAMEASURE(0.09290304),#6);
#9=IFCCONVERSIONBASEDUNIT(#7,.AREAUNIT.,'SQUARE FOOT',#8);
#10=IFCUNITASSIGNMENT((#5,#9));
#11=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#14,$);
#12=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#11,$,.MODEL_VIEW.,$);
#13=IFCCARTESIANPOINT((0.,0.,0.));
#14=IFCAXIS2PLACEMENT3D(#13,$,$);
#20=IFCSITE('2Lk4yZ1d58AwhZMGh9ZXDp',$,'Site',$,$,#21,$,$,.ELEMENT.,$,$,$,$,$);
#21=IFCLOCALPLACEMENT($,#14);
#22=IFCBUILDING('1Jd7nrbAz1sQvN3ofJ7yF8',$,'Building',$,$,#23,$,$,.ELEMENT.,$,$,$);
#23=IFCLOCALPLACEMENT(#21,#14);
#24=IFCBUILDINGSTOREY('3Vq6kNhUL0pP3iRkWnZK0x',$,'Ground',$,$,#25,$,$,.ELEMENT.,0.);
#25=IFCLOCALPLACEMENT(#23,#14);
#26=IFCRELAGGREGATES('0m5h9p6Bf4MAmIr6rXqFAj',$,$,$,#1,(#20));
#27=IFCRELAGGREGATES('2c8uXJ1u15Ix8wDZWbxIym',$,$,$,#20,(#22));
#28=IFCRELAGGREGATES('1fVbQ3zXr0Ae3u0pGvKgxQ',$,$,$,#22,(#24));
#30=IFCMATERIAL('Timber',$,$);
#31=IFCMATERIALLAYER(#30,1.,$,'Core',$,$,$);
#32=IFCMATERIALLAYERSET((#31),'BLK12',$);
#33=IFCBUILDINGELEMENTPROXYTYPE('1Akbal7tP5DAPW0ti$Qp30',$,'BLK',$,$,$,$,$,$,.NOTDEFINED.);
#34=IFCRELASSOCIATESMATERIAL('3mQx9oV4L6oOgqXk4m1Uu2',$,$,$,(#33),#32);
#35=IFCRECTANGLEPROFILEDEF(.AREA.,'500x600',$,1.6404199475,1.968503937);
#36=IFCMATERIALPROFILE('P',$,#30,#35,$,$);
#37=IFCMATERIALPROFILESET('PS',$,(#36),$);
#38=IFCMATERIALPROFILESETUSAGE(#37,$,$);
#40=IFCBUILDINGELEMENTPROXY('1CQ$T6FiLE9xsaQ2Dx2ReR',$,'Block',$,$,#41,#50,$,$);
#41=IFCLOCALPLACEMENT(#25,#14);
#42=IFCRELASSOCIATESMATERIAL('0EgfpBVZz7UecHCk08oEb3',$,$,$,(#40),#38);
#43=IFCRELDEFINESBYTYPE('2Yz0J4bZr9XQ0wq5eHcV3k',$,$,$,(#40),#33);
#44=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Hk3mQ7d9AxB2mV5Gf1d0e',$,$,$,(#40),#24);
#45=IFCPROPERTYSINGLEVALUE('Reach',$,IFCLENGTHMEASURE(10.),$);
#46=IFCPROPERTYSINGLEVALUE('Cover',$,IFCAREAMEASURE(100.),$);
#47=IFCPROPERTYSET('3K4yPj_vPFTBk6UiWESL3c',$,'Pset_Test',$,(#45,#46));
#48=IFCRELDEFINESBYPROPERTIES('1x2y3z4A5B6C7D8E9F0G1H',$,$,$,(#40),#47);
#50=IFCPRODUCTDEFINITIONSHAPE($,$,(#51));
#51=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#55));
#54=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,10.,10.);
#55=IFCEXTRUDEDAREASOLID(#54,#14,#56,1.);
#56=IFCDIRECTION((0.,0.,1.));
#60=IFCBUILDINGELEMENTPROXY('2tz_qGoTnE39xRyZ4ZqKhJ',$,'Panel',$,$,#61,#62,$,$);
#61=IFCLOCALPLACEMENT(#25,#14);
#62=IFCPRODUCTDEFINITIONSHAPE($,$,(#63));
#63=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#64));
#64=IFCEXTRUDEDAREASOLID(#54,#14,#56,1.);
#65=IFCMATERIALLAYERSETUSAGE(#32,.AXIS3.,.POSITIVE.,-0.5,$);
#66=IFCRELASSOCIATESMATERIAL('1x2y3z4A5B6C7D8E9F0G2H',$,$,$,(#60),#65);
#67=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Hk3mQ7d9AxB2mV5Gf1d0f',$,$,$,(#60),#24);
ENDSEC;
END-ISO-10303-21;
";

fn imported() -> creabim_ifc::ImportResult {
    import_ifc(FEET).unwrap()
}

fn out() -> StepFile {
    parse(&export_ifc4(&imported().model, &ExportOptions::default())).unwrap()
}

fn real(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v:?}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// The one record of `class` named `name` at argument `at`.
fn named<'a>(
    f: &'a StepFile,
    class: &str,
    at: usize,
    name: &str,
) -> &'a creabim_ifc::step_read::Entity {
    f.entities
        .values()
        .find(|e| e.is(class) && e.arg(at).as_str() == Some(name))
        .unwrap_or_else(|| panic!("no {class} {name}"))
}

fn typed(v: &Value, want: &str) -> f64 {
    match v {
        Value::Typed(t, inner) if t == want => real(inner),
        v => panic!("not a {want}: {v:?}"),
    }
}

#[test]
fn inside_what_the_file_carried_through_is_in_metres() {
    let r = imported();
    let data = r.model.ifc_data();
    let layer = data
        .kept
        .iter()
        .find(|e| e.class == "IFCMATERIALLAYER")
        .expect("the layer is kept");
    let thickness: f64 = layer.args.split(',').nth(1).unwrap().parse().unwrap();
    assert!(near(thickness, 0.3048), "{}", layer.args);
    let reach = data
        .by_guid
        .values()
        .flat_map(|r| r.psets.iter())
        .flat_map(|s| s.props.iter())
        .find(|p| p.name == "Reach")
        .expect("the set is kept");
    let v: f64 = reach
        .value
        .trim_start_matches("IFCLENGTHMEASURE(")
        .trim_end_matches(')')
        .parse()
        .unwrap_or_else(|_| panic!("{}", reach.value));
    assert!(near(v, 3.048), "{}", reach.value);
    let unit = data
        .file_unit("LENGTHUNIT")
        .expect("the file's unit is kept");
    assert_eq!((unit.name.as_str(), unit.conversion), ("FOOT", true));
    assert!(near(unit.factor, 0.3048));
}

#[test]
fn the_file_goes_back_out_in_feet_and_square_feet() {
    let f = out();
    let unit = |kind: &str| {
        f.entities
            .values()
            .find(|e| e.arg(1).as_enum() == Some(kind) && e.is("IFCCONVERSIONBASEDUNIT"))
            .and_then(|e| e.arg(2).as_str().map(str::to_string))
    };
    assert_eq!(unit("LENGTHUNIT").as_deref(), Some("FOOT"));
    assert_eq!(unit("AREAUNIT").as_deref(), Some("SQUARE FOOT"));
    let assigned: Vec<_> = f
        .entities
        .values()
        .filter(|e| e.is("IFCUNITASSIGNMENT"))
        .collect();
    assert_eq!(assigned.len(), 1);
}

#[test]
fn a_layer_one_foot_thick_goes_out_one_foot_thick() {
    let f = out();
    let layer = named(&f, "IFCMATERIALLAYER", 3, "Core");
    let t = real(layer.arg(1));
    assert!(near(t, 1.0), "layer thickness {t}");
    let usage = f
        .entities
        .values()
        .find(|e| e.is("IFCMATERIALLAYERSETUSAGE"))
        .expect("the layer set usage goes out");
    let o = real(usage.arg(3));
    assert!(near(o, -0.5), "offset {o}");
}

#[test]
fn a_profile_in_feet_and_the_property_values_go_out_as_they_came() {
    let f = out();
    let p = named(&f, "IFCRECTANGLEPROFILEDEF", 1, "500x600");
    let (x, y) = (real(p.arg(3)), real(p.arg(4)));
    assert!(near(x, 1.6404199475) && near(y, 1.968503937), "{x} x {y}");
    let value = |name: &str| named(&f, "IFCPROPERTYSINGLEVALUE", 0, name).arg(2).clone();
    assert!(near(typed(&value("Reach"), "IFCLENGTHMEASURE"), 10.0));
    assert!(near(typed(&value("Cover"), "IFCAREAMEASURE"), 100.0));
}

#[test]
fn the_blocks_corners_are_five_feet_out_in_the_file_written() {
    let f = out();
    // the blocks go out as meshes: their 10 ft profile is centred, so
    // their corners are 5 ft out (1.524 m, if they were not converted)
    let most = f
        .entities
        .values()
        .filter(|e| e.is("IFCCARTESIANPOINTLIST3D") || e.is("IFCCARTESIANPOINT"))
        .flat_map(|e| flat(e.arg(0)))
        .fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!(near(most, 5.0), "furthest corner {most}");
}

fn flat(v: &Value) -> Vec<f64> {
    match v {
        Value::List(l) => l.iter().flat_map(flat).collect(),
        other => other.as_f64().into_iter().collect(),
    }
}

#[test]
fn what_goes_out_in_feet_reads_back_the_same() {
    let first = imported();
    let text = export_ifc4(&first.model, &ExportOptions::default());
    let again = import_ifc(&text).unwrap();
    let extents = |m: &creabim_core::Model| {
        let mut v: Vec<f64> = m
            .iter()
            .filter_map(|e| match &e.kind {
                creabim_core::ElementKind::FreeMesh(f) => {
                    let (lo, hi) = f.mesh.vertices.iter().fold(
                        (glam::DVec3::splat(f64::MAX), glam::DVec3::splat(f64::MIN)),
                        |(a, b), p| (a.min(*p), b.max(*p)),
                    );
                    Some(((hi - lo).length() * 1e6).round() / 1e6)
                }
                _ => None,
            })
            .collect();
        v.sort_by(f64::total_cmp);
        v
    };
    assert_eq!(extents(&again.model), extents(&first.model));
    assert!(!extents(&first.model).is_empty());
    // and what it carried through is the same, in metres
    let numbers = |m: &creabim_core::Model| {
        let mut n: Vec<i64> = m
            .ifc_data()
            .kept
            .iter()
            .filter(|e| e.class.starts_with("IFCMATERIAL") || e.class.ends_with("PROFILEDEF"))
            .flat_map(|e| {
                e.args
                    .split(',')
                    .filter_map(|a| a.parse::<f64>().ok())
                    .collect::<Vec<_>>()
            })
            .map(|x| (x * 1e6).round() as i64)
            .collect();
        n.sort();
        n
    };
    assert_eq!(numbers(&again.model), numbers(&first.model));
    assert!(
        numbers(&first.model).contains(&304800),
        "the layer, 0.3048 m"
    );
}

#[test]
fn a_model_of_creabims_own_goes_out_in_metres() {
    let m = creabim_core::sample::sample_house();
    let f = parse(&export_ifc4(&m, &ExportOptions::default())).unwrap();
    assert!(f.entities.values().all(|e| !e.is("IFCCONVERSIONBASEDUNIT")));
    assert!(f.entities.values().any(|e| e.is("IFCSIUNIT")
        && e.arg(1).as_enum() == Some("LENGTHUNIT")
        && e.arg(3).as_enum() == Some("METRE")));
}
