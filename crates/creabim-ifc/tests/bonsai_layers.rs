//! A Bonsai slab built from a one-layer material layer set keeps that layer
//! set, and never goes out with Bonsai's tag for it when it doesn't
//! (CreaBIM #176, found by round-trip test E04).

use creabim_core::{ElementKind, Model};
use creabim_ifc::step_read::{parse, StepFile, Value};
use creabim_ifc::{export_ifc4, import_ifc, ExportOptions};

/// A slab of one 0.2 m layer, typed FLR200, tagged as Bonsai's DumbLayer3.
const SLAB: &str = "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [DesignTransferView]'),'2;1');
FILE_NAME('slab.ifc','2026-12-08T00:00:00',(''),(''),'test','test','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCPROJECT('0YvctVUKr0kugbFTf53O9L',$,'My Project',$,$,$,$,(#11),#5);
#2=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#3=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);
#4=IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.);
#5=IFCUNITASSIGNMENT((#2,#3,#4));
#6=IFCCARTESIANPOINT((0.,0.,0.));
#7=IFCDIRECTION((0.,0.,1.));
#8=IFCDIRECTION((1.,0.,0.));
#9=IFCAXIS2PLACEMENT3D(#6,#7,#8);
#11=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#9,$);
#12=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#11,$,.MODEL_VIEW.,$);
#20=IFCSITE('2Lk4yZ1d58AwhZMGh9ZXDp',$,'Site',$,$,#21,$,$,.ELEMENT.,$,$,$,$,$);
#21=IFCLOCALPLACEMENT($,#9);
#22=IFCBUILDING('1Jd7nrbAz1sQvN3ofJ7yF8',$,'Building',$,$,#23,$,$,.ELEMENT.,$,$,$);
#23=IFCLOCALPLACEMENT(#21,#9);
#24=IFCBUILDINGSTOREY('3Vq6kNhUL0pP3iRkWnZK0x',$,'Ground',$,$,#25,$,$,.ELEMENT.,0.);
#25=IFCLOCALPLACEMENT(#23,#9);
#26=IFCRELAGGREGATES('0m5h9p6Bf4MAmIr6rXqFAj',$,$,$,#1,(#20));
#27=IFCRELAGGREGATES('2c8uXJ1u15Ix8wDZWbxIym',$,$,$,#20,(#22));
#28=IFCRELAGGREGATES('1fVbQ3zXr0Ae3u0pGvKgxQ',$,$,$,#22,(#24));
#30=IFCMATERIAL('Concrete',$,$);
#31=IFCMATERIALLAYER(#30,0.2,$,$,$,$,$);
#32=IFCMATERIALLAYERSET((#31),'FLR200',$);
#33=IFCSLABTYPE('1Akbal7tP5DAPW0ti$Qp30',$,'FLR200',$,$,$,$,$,$,.FLOOR.);
#34=IFCRELASSOCIATESMATERIAL('3mQx9oV4L6oOgqXk4m1Uu2',$,$,$,(#33),#32);
#40=IFCSLAB('1CQ$T6FiLE9xsaQ2Dx2ReR',$,'Slab',$,$,#41,#50,$,.FLOOR.);
#41=IFCLOCALPLACEMENT(#25,#9);
#42=IFCMATERIALLAYERSETUSAGE(#32,.AXIS3.,.POSITIVE.,-0.2,$);
#43=IFCRELASSOCIATESMATERIAL('0EgfpBVZz7UecHCk08oEb3',$,$,$,(#40),#42);
#44=IFCRELDEFINESBYTYPE('2Yz0J4bZr9XQ0wq5eHcV3k',$,$,$,(#40),#33);
#45=IFCRELCONTAINEDINSPATIALSTRUCTURE('0Hk3mQ7d9AxB2mV5Gf1d0e',$,$,$,(#40),#24);
#46=IFCPROPERTYSINGLEVALUE('Engine',$,IFCLABEL('Bonsai.DumbLayer3'),$);
#47=IFCPROPERTYSET('3K4yPj_vPFTBk6UiWESL3c',$,'EPset_Parametric',$,(#46));
#48=IFCRELDEFINESBYPROPERTIES('1x2y3z4A5B6C7D8E9F0G1H',$,$,$,(#40),#47);
#50=IFCPRODUCTDEFINITIONSHAPE($,$,(#51));
#51=IFCSHAPEREPRESENTATION(#12,'Body','SweptSolid',(#55));
#52=IFCCARTESIANPOINT((0.,0.,-0.2));
#53=IFCAXIS2PLACEMENT3D(#52,$,$);
#54=IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#56);
#55=IFCEXTRUDEDAREASOLID(#54,#53,#7,0.2);
#56=IFCPOLYLINE((#57,#58,#59,#60,#57));
#57=IFCCARTESIANPOINT((0.,0.));
#58=IFCCARTESIANPOINT((4.,0.));
#59=IFCCARTESIANPOINT((4.,3.));
#60=IFCCARTESIANPOINT((0.,3.));
ENDSEC;
END-ISO-10303-21;
";

const SLAB_GUID: &str = "1CQ$T6FiLE9xsaQ2Dx2ReR";

fn id_of(f: &StepFile, class: &str, guid: &str) -> u64 {
    *f.entities
        .iter()
        .find(|(_, e)| e.is(class) && e.arg(0).as_str() == Some(guid))
        .unwrap_or_else(|| panic!("no {class} {guid}"))
        .0
}

/// The classes of the materials associated with entity `id`.
fn materials_of(f: &StepFile, id: u64) -> Vec<String> {
    f.entities
        .values()
        .filter(|e| e.is("IFCRELASSOCIATESMATERIAL") && e.arg(4).refs().any(|r| r == id))
        .filter_map(|e| f.get(e.arg(5).as_ref()?))
        .map(|m| m.class.clone())
        .collect()
}

/// Every reference in a value: a bare one, or one inside a list at any depth.
fn all_refs(v: &Value, out: &mut std::collections::HashSet<u64>) {
    if let Some(r) = v.as_ref() {
        out.insert(r);
    }
    for x in v.as_list() {
        all_refs(x, out);
    }
}

/// Material layer set usages and layer sets nothing refers to.
fn orphan_layer_records(f: &StepFile) -> Vec<String> {
    let mut used = std::collections::HashSet::new();
    for e in f.entities.values() {
        for a in &e.args {
            all_refs(a, &mut used);
        }
    }
    f.entities
        .iter()
        .filter(|(id, e)| {
            (e.is("IFCMATERIALLAYERSETUSAGE") || e.is("IFCMATERIALLAYERSET")) && !used.contains(id)
        })
        .map(|(id, e)| format!("#{id}={}", e.class))
        .collect()
}

/// Whether entity `id` is given an `EPset_Parametric` with a DumbLayer engine.
fn has_layer_tag(f: &StepFile, id: u64) -> bool {
    f.entities
        .values()
        .filter(|e| e.is("IFCRELDEFINESBYPROPERTIES") && e.arg(4).refs().any(|r| r == id))
        .filter_map(|e| f.get(e.arg(5).as_ref()?))
        .filter(|s| s.arg(2).as_str() == Some("EPset_Parametric"))
        .flat_map(|s| s.arg(4).refs().filter_map(|p| f.get(p)).collect::<Vec<_>>())
        .any(|p| {
            p.arg(0).as_str() == Some("Engine") && format!("{:?}", p.arg(2)).contains("DumbLayer")
        })
}

#[test]
fn a_one_layer_slab_keeps_its_layer_set_and_bonsai_tag() {
    let r = import_ifc(SLAB).unwrap();
    let out = export_ifc4(&r.model, &ExportOptions::default());
    let f = parse(&out).unwrap();
    let slab = id_of(&f, "IFCSLAB", SLAB_GUID);
    assert_eq!(
        materials_of(&f, slab),
        vec!["IFCMATERIALLAYERSETUSAGE".to_string()],
        "the slab goes out with a layer set usage, not a plain material"
    );
    assert!(
        has_layer_tag(&f, slab),
        "its DumbLayer3 tag stays true, so it stays"
    );
    assert_eq!(orphan_layer_records(&f), Vec::<String>::new());
}

#[test]
fn a_kept_property_set_goes_out_with_the_globalid_it_came_in_with() {
    let r = import_ifc(SLAB).unwrap();
    let out = export_ifc4(&r.model, &ExportOptions::default());
    let f = parse(&out).unwrap();
    let ids: Vec<_> = f
        .entities
        .values()
        .filter(|e| e.is("IFCPROPERTYSET") && e.arg(2).as_str() == Some("EPset_Parametric"))
        .map(|e| e.arg(0).as_str().unwrap_or_default().to_string())
        .collect();
    assert_eq!(
        ids,
        vec!["3K4yPj_vPFTBk6UiWESL3c".to_string()],
        "CreaBIM #173"
    );
}

#[test]
fn a_slab_without_its_layer_set_loses_the_bonsai_tag_and_the_old_layers() {
    let r = import_ifc(SLAB).unwrap();
    // the slab given a plain material in CreaBIM, with no type or assembly
    let material = r
        .model
        .iter()
        .find(|e| matches!(e.kind, ElementKind::Material(_)))
        .map(|e| e.id)
        .expect("a material came in");
    let elements: Vec<_> = r
        .model
        .iter()
        .cloned()
        .map(|mut e| {
            if let ElementKind::Slab(s) = &mut e.kind {
                s.assembly = None;
                s.material = Some(material);
                e.of_type = None;
            }
            e
        })
        .collect();
    let mut model = Model::from_elements(elements).unwrap();
    model.set_ifc_data(r.model.ifc_data().clone());
    let out = export_ifc4(&model, &ExportOptions::default());
    let f = parse(&out).unwrap();
    let slab = id_of(&f, "IFCSLAB", SLAB_GUID);
    assert_eq!(materials_of(&f, slab), vec!["IFCMATERIAL".to_string()]);
    assert!(
        !has_layer_tag(&f, slab),
        "a slab without a layer set doesn't claim Bonsai's layered engine"
    );
    assert_eq!(
        orphan_layer_records(&f),
        Vec::<String>::new(),
        "the file's old layer set usage isn't left behind"
    );
}
