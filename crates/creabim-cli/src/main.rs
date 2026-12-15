//! `creabim` command-line tool: build the sample model and export it.
//!
//! Every command that reads a project takes either a `.creabim` database or
//! a legacy `.creabim.json` file, chosen by extension.

use creabim_core::{sample::sample_house, starter::starter_house, Document, Model};
use creabim_geom::sheet::{sheet_svg, sheets, sheets_pdf, SheetInfo};
use creabim_ifc::{export_ifc4, export_ifcx, import_ifc, import_ifcx, ExportOptions, ImportResult};
use std::process::ExitCode;

const USAGE: &str = "\
usage: (<model> is a .creabim project or a legacy .creabim.json file)
  creabim sample <out.creabim|out.creabim.json>
                                       write the starter house, with its sheets
  creabim sample-simple <out.creabim.json>
                                       the simple box house the tests use
  creabim sample-layered <out.creabim.json>
                                       the sample house built of layered assemblies
  creabim sample-typed <out.creabim.json>
                                       the sample house built of element types,
                                       with a curtain wall, openings and a shaft
  creabim sample-furnished <out.creabim.json>
                                       the sample house furnished from the
                                       starter catalogue
  creabim sample-garden <out.creabim.json>
                                       the sample house in its garden: a
                                       chimney, a screen wall, terrain,
                                       paving, planting and a car
  creabim catalogue [out-dir]          list the starter catalogue, or write
                                       each object as a catalogue file
  creabim catalogue-import <file> <dir>
                                       read a .blend, .FCStd, .gltf or .glb
                                       file as one catalogue object into dir
  creabim build <spec.json> <out>      build a model from a JSON description
                                       (docs/json-format.md)
  creabim build --check <spec.json>    check a JSON description, reporting each
                                       problem at its path, without saving
  creabim export-json <model> <out.json>
                                       describe a model in that JSON format
  creabim json-schema [out.json]       print or save the format's JSON Schema
  creabim save-db <in.creabim.json> <out.creabim>
                                       convert a JSON model to a project file
  creabim xlsx <model> <out.xlsx>      export the schedules to Excel
  creabim ifc <model> <out.ifc>        export a model to IFC4
  creabim import-ifc <in.ifc> <out>    import an IFC2X3, IFC4 or IFC4X3 file
  creabim ifc-check <in.ifc>... [--table out.md]
                                       the IFC bench: import, save and open as
                                       .creabim, export, and report what was
                                       kept and lost, per file
  creabim ifcx <model> <out.ifcx>      export to IFC5 IFCX JSON (experimental)
  creabim import-ifcx <in.ifcx> <out>  import an IFC5 IFCX file (experimental)
  creabim plan <model> <level-name> <out.svg>
                                       draw a level's plan at 1:100
  creabim view <model> <view-name> <out.svg>
                                       draw any view (plan, section, elevation)
  creabim styled <model> <view-name> <out.svg>
                                       draw a view as the app and its sheets
                                       draw it: its pens, styles and phase
  creabim views <model>                list the model's views
  creabim label-clashes <model>        list labels, tags and notes that still
                                       overlap in each plan
  creabim sheets <model>               list the model's sheets
  creabim sheet <model> <number> <out.svg>
                                       draw one sheet
  creabim pdf <model> <out.pdf>        export every sheet to one PDF
  creabim apply-style <model> <pack> [--out <model>] [--pdf <out.pdf>]
                                       load a style pack (a .json file, or a
                                       shipped one by name: Standard, Light
                                       linework) into the project and make it
                                       the default; saved in place unless
                                       --out names another file
  creabim style-packs [out-dir]        list the shipped style packs, or write
                                       each as a .json file to start one from
  creabim schedule <model> <doors|windows|walls|slabs|rooms> [out.csv]
                                       print or save a schedule as CSV
  creabim site layers <file.gpkg>     list the GeoPackage's vector layers
                                       with row counts and geometry kinds
  creabim site load <model> <file.gpkg> [--out <model>]
                                       link the GeoPackage's 2D vector
                                       layers into the model as one
                                       homogenous SiteFeature element per
                                       file (layers inside, features
                                       keyed by source row), projected to
                                       local metres; re-runs sync by key
  creabim script list <model>          list the model's script blocks
  creabim script run <model> <name|id> [--out <model>] [--param k=v ...]
                                       run a script block, committing its
                                       outputs as one undoable step; a
                                       linked block's file is read first
                                       (the disc is the source of truth)
  creabim script add <model> <name> <file.py> [--out <model>] [--engine e]
                                       [--require pkg ...] [--embed]
                                       add a script block from a file;
                                       by default it is copied into the
                                       project's scripts/ directory and
                                       linked (the file outranks the
                                       model); --embed keeps it in the
                                       model only
  creabim script link <model> <name|id> [--out <model>] [--file <path>]
                                       [--as <entry>]
                                       register the block's scripts/<slug>.py
                                       entrance point (its source moves
                                       there); --file adopts that file
                                       instead; --as names the registry
                                       entry — with no --file it attaches
                                       to an existing entry, sharing it
  creabim script export <model> <name|id> <file.py>
                                       write a block's source to a file
  creabim script embed <model> <name|id> [--out <model>]
                                       drop the block's link (pruning the
                                       registry entry when unused),
                                       keeping the source in the model
  creabim script registry list <model>
                                       show the registered disc modules
                                       and which blocks use them
  creabim script registry remove <model> <entry> [--out <model>]
                                       drop a registry entry; linked
                                       blocks fall back to embedded
  creabim project show <model>       show the project information and,
                                       when placed, the georeference
  creabim project place <model> --srid <srid> --easting <x> --northing <y>
                                       [--rotation <deg>] [--elevation <m>]
                                       [--lat <deg>] [--lon <deg>]
                                       [--out <model>]
                                       place the model origin on the map
                                       (model metres to CRS metres);
                                       rotation turns model-up to grid
                                       north, anticlockwise
  creabim stats <model>                count elements by IFC class
  creabim check <model>                list objects standing in doorways or in
                                       a door's swing, and wall layers moved
                                       by hand into a gap or an overlap at a
                                       join; fails if there are any
  creabim rooms-from-notes <model> <out>
                                       turn room labels written as notes
                                       (a name over an area) into rooms
  creabim glb <model> <out.glb>        export glTF for Blender, with element ids
  creabim fcstd <model> <out.FCStd>    export a FreeCAD document
  creabim link <model> <file.blend|file.FCStd> <out-model>
                                       bring in (or reload) a linked file's objects";

mod ifccheck;
mod templateset;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["sample", out] if is_json(out) => {
            std::fs::write(out, starter_house().to_json()).map_err(|e| e.to_string())
        }
        ["sample-simple", out] if is_json(out) => {
            std::fs::write(out, sample_house().to_json()).map_err(|e| e.to_string())
        }
        ["sample-layered", out] if is_json(out) => {
            std::fs::write(out, creabim_core::sample::layered_house().to_json())
                .map_err(|e| e.to_string())
        }
        ["sample-typed", out] if is_json(out) => {
            std::fs::write(out, creabim_core::sample::typed_house().to_json())
                .map_err(|e| e.to_string())
        }
        ["sample-furnished", out] if is_json(out) => {
            std::fs::write(out, creabim_core::sample::furnished_house().to_json())
                .map_err(|e| e.to_string())
        }
        ["sample-garden", out] if is_json(out) => {
            std::fs::write(out, creabim_core::garden::garden_house().to_json())
                .map_err(|e| e.to_string())
        }
        ["catalogue"] => {
            for c in creabim_core::catalogue::starters() {
                let s = c.object.size();
                println!(
                    "{:10} {:28} {:.2} × {:.2} × {:.2} m  {} {}",
                    c.object.category.label(),
                    c.name,
                    s.x,
                    s.y,
                    s.z,
                    c.object.ifc.class,
                    c.object.ifc.predefined
                );
            }
            Ok(())
        }
        ["catalogue-import", file, dir] => {
            let path = std::path::Path::new(file);
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("object")
                .to_lowercase()
                .replace(|c: char| !c.is_ascii_alphanumeric(), "-");
            creabim_exchange::catalogue::read_file(path, &format!("user/{stem}"))
                .map_err(|e| e.to_string())
                .and_then(|c| {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                    let out = std::path::Path::new(dir).join(format!("{stem}.json"));
                    std::fs::write(&out, c.to_json()).map_err(|e| e.to_string())?;
                    let s = c.object.size();
                    println!(
                        "{}: {} parts, {:.2} × {:.2} × {:.2} m, {} {} → {}",
                        c.name,
                        c.object.parts.len(),
                        s.x,
                        s.y,
                        s.z,
                        c.object.ifc.class,
                        c.object.ifc.predefined,
                        out.display()
                    );
                    Ok(())
                })
        }
        ["catalogue", dir] => std::fs::create_dir_all(dir)
            .map_err(|e| e.to_string())
            .and_then(|_| {
                for c in creabim_core::catalogue::starters() {
                    let name = c.key.rsplit('/').next().unwrap_or("object");
                    let path = std::path::Path::new(dir).join(format!("{name}.json"));
                    std::fs::write(&path, c.to_json()).map_err(|e| e.to_string())?;
                }
                Ok(())
            }),
        ["sample", out] => creabim_store::save(out, &Document::from_model(starter_house()))
            .map_err(|e| format!("{out}: {e}")),
        ["build", "--check", spec] | ["build", spec, "--check"] => build_spec(spec, None),
        ["build", spec, out] => build_spec(spec, Some(out)),
        ["export-json", input, out] => load(input).and_then(|m| {
            let x = creabim_spec::export(&m);
            for s in &x.skipped {
                eprintln!("left out: {s}");
            }
            std::fs::write(out, creabim_spec::to_text(&x.spec)).map_err(|e| format!("{out}: {e}"))
        }),
        ["json-schema", rest @ ..] if rest.len() <= 1 => {
            let text = creabim_spec::schema().pretty();
            match rest {
                [out] => std::fs::write(out, text).map_err(|e| format!("{out}: {e}")),
                _ => {
                    print!("{text}");
                    Ok(())
                }
            }
        }
        ["save-db", input, out] => creabim_store::import_json(input)
            .map_err(|e| format!("{input}: {e}"))
            .and_then(|doc| creabim_store::save(out, &doc).map_err(|e| format!("{out}: {e}"))),
        ["xlsx", input, out] => load(input).and_then(|m| {
            let project = std::path::Path::new(input)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.trim_end_matches(".creabim").to_string())
                .unwrap_or_default();
            creabim_geom::xlsx::schedules_xlsx(&m, &project)
                .and_then(|b| std::fs::write(out, b).map_err(|e| format!("{out}: {e}")))
        }),
        ["glb", input, out] => load(input).and_then(|m| {
            std::fs::write(out, creabim_exchange::gltf::export_glb(&m)).map_err(|e| e.to_string())
        }),
        ["fcstd", input, out] => load(input).and_then(|m| {
            let label = std::path::Path::new(out)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            creabim_exchange::freecad::export_fcstd(&m, &label)
                .map_err(|e| e.to_string())
                .and_then(|b| std::fs::write(out, b).map_err(|e| e.to_string()))
        }),
        ["link", input, linked, out] => load(input).and_then(|m| {
            let file = std::fs::canonicalize(linked)
                .map_err(|e| format!("{linked}: {e}"))?
                .display()
                .to_string();
            let path = std::path::Path::new(&file);
            let lower = file.to_ascii_lowercase();
            let incoming = if lower.ends_with(".fcstd") {
                creabim_exchange::freecad::read_file(path)
            } else {
                creabim_exchange::blend::read_file(path)
            }
            .map_err(|e| e.to_string())?;
            let (tx, report) = creabim_exchange::sync(&m, &file, &incoming);
            let mut doc = Document::from_model(m);
            doc.commit(tx).map_err(|e| e.to_string())?;
            println!("{}", report.summary());
            for n in &report.notes {
                println!("  {n}");
            }
            if is_json(out) {
                std::fs::write(out, doc.model().to_json()).map_err(|e| e.to_string())
            } else {
                creabim_store::save(out, &doc).map_err(|e| format!("{out}: {e}"))
            }
        }),
        ["ifc", input, out] => load(input).and_then(|m| {
            let name = std::path::Path::new(out)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "CreaBIM Project".into());
            let mut opts = ExportOptions::for_model(&m, &name);
            opts.timestamp = creabim_core::project::now_iso();
            std::fs::write(out, export_ifc4(&m, &opts)).map_err(|e| e.to_string())
        }),
        ["plan", input, level, out] => load(input).and_then(|m| {
            let (le, _) = m
                .levels()
                .find(|(e, _)| e.name == *level)
                .ok_or_else(|| format!("no level named {level:?}"))?;
            let svg = creabim_geom::plan_view(&m, le.id, 1.2).to_svg(100.0);
            std::fs::write(out, svg).map_err(|e| e.to_string())
        }),
        // a view as the app and its sheets draw it: with its pens, styles
        // and the looks of the phase it stands at
        ["styled", input, name, out] => load(input).and_then(|m| {
            let e = m
                .iter()
                .find(|e| e.name == *name && matches!(e.kind, creabim_core::ElementKind::View(_)))
                .ok_or_else(|| format!("no view named {name:?}"))?;
            let creabim_core::ElementKind::View(v) = &e.kind else {
                unreachable!()
            };
            let v = creabim_core::styles::resolved(&m, v);
            let looks = creabim_geom::looks::Looks::for_view(&m, e.id, &v);
            let d = creabim_geom::section::view_drawing(&m, e.id).expect("is a view");
            let (lo, hi) = d.bounds().unwrap_or((glam::DVec2::ZERO, glam::DVec2::ONE));
            let (lo, hi) = (lo - glam::DVec2::ONE, hi + glam::DVec2::ONE);
            let map = creabim_geom::paper::PaperMap {
                model: lo,
                paper: glam::DVec2::ZERO,
                scale: v.paper_scale(),
            };
            let mut svg = creabim_geom::paper::SvgCanvas::new((hi - lo) * map.k());
            creabim_geom::paper::draw_looks(&mut svg, &d, &map, &looks);
            std::fs::write(out, svg.finish()).map_err(|e| e.to_string())
        }),
        ["view", input, name, out] => load(input).and_then(|m| {
            let e = m
                .iter()
                .find(|e| e.name == *name && matches!(e.kind, creabim_core::ElementKind::View(_)))
                .ok_or_else(|| format!("no view named {name:?}"))?;
            let scale = match &e.kind {
                creabim_core::ElementKind::View(v) => v.paper_scale(),
                _ => 100.0,
            };
            let d = creabim_geom::section::view_drawing(&m, e.id).expect("is a view");
            std::fs::write(out, d.to_svg(scale)).map_err(|e| e.to_string())
        }),
        ["views", input] => load(input).map(|m| {
            for e in m.iter() {
                if let creabim_core::ElementKind::View(v) = &e.kind {
                    let kind = match v.kind {
                        creabim_core::ViewKind::Plan { .. } => "plan",
                        creabim_core::ViewKind::Section { cut: true, .. } => "section",
                        creabim_core::ViewKind::Section { cut: false, .. } => "elevation",
                        creabim_core::ViewKind::Axonometric { .. } => "3d",
                        creabim_core::ViewKind::Schedule { .. } => "schedule",
                        creabim_core::ViewKind::LongSection { .. } | creabim_core::ViewKind::BoreholeLog { .. } | creabim_core::ViewKind::WalkSection { .. } => "long section",
                    };
                    println!("{kind:10} 1:{:<5} {}", v.scale, e.name);
                }
            }
        }),
        ["label-clashes", input] => load(input).map(|m| {
            for e in m.iter() {
                let creabim_core::ElementKind::View(v) = &e.kind else {
                    continue;
                };
                if !matches!(v.kind, creabim_core::ViewKind::Plan { .. }) {
                    continue;
                }
                let Some(d) = creabim_geom::section::view_drawing(&m, e.id) else {
                    continue;
                };
                let mm = v.scale / 1000.0;
                let clashes = creabim_geom::declutter::overlapping_labels(&d.items, mm);
                println!("{}: {} overlapping", e.name, clashes.len());
                for (a, b) in clashes {
                    let text = |k: usize| creabim_geom::declutter::label_text(&d.items[k]);
                    println!("  {:?} and {:?}", text(a), text(b));
                }
            }
        }),
        ["sheets", input] => load(input).map(|m| {
            for (id, s) in sheets(&m) {
                let name = m.get(id).map(|e| e.name.as_str()).unwrap_or("");
                let size = s.size_name().unwrap_or("custom");
                println!("{:8} {size:6} {name}", s.number);
            }
        }),
        ["sheet", input, number, out] => load(input).and_then(|m| {
            let (id, _) = sheets(&m)
                .into_iter()
                .find(|(_, s)| s.number == *number)
                .ok_or_else(|| format!("no sheet numbered {number:?}"))?;
            let svg = sheet_svg(&m, id, &info(input)).expect("is a sheet");
            std::fs::write(out, svg).map_err(|e| e.to_string())
        }),
        ["pdf", input, out] => load(input).and_then(|m| {
            if sheets(&m).is_empty() {
                return Err("the model has no sheets".into());
            }
            std::fs::write(out, sheets_pdf(&m, &info(input))).map_err(|e| e.to_string())
        }),
        ["template-set", set, out, rest @ ..] => templateset::run(set, out, rest),
        ["apply-style", input, pack, rest @ ..] => apply_style(input, pack, rest),
        ["style-packs"] => {
            for p in creabim_core::styles::StylePack::shipped() {
                println!("{:16} {}", p.name, p.description);
            }
            Ok(())
        }
        ["style-packs", dir] => std::fs::create_dir_all(dir)
            .map_err(|e| e.to_string())
            .and_then(|_| {
                for p in creabim_core::styles::StylePack::shipped() {
                    let name = p.name.to_lowercase().replace(' ', "-");
                    let path = std::path::Path::new(dir).join(format!("{name}.json"));
                    std::fs::write(&path, p.to_json()).map_err(|e| e.to_string())?;
                }
                Ok(())
            }),
        ["schedule", input, category, rest @ ..] if rest.len() <= 1 => load(input).and_then(|m| {
            let cat = creabim_core::ScheduleCategory::ALL
                .into_iter()
                .find(|c| c.label().eq_ignore_ascii_case(category))
                .ok_or_else(|| {
                    format!("no schedule of {category:?}; try doors, windows, walls, slabs, rooms, furniture or fixtures")
                })?;
            let csv = creabim_geom::schedule::to_csv(&creabim_geom::schedule::schedule(&m, cat));
            match rest {
                [out] => std::fs::write(out, csv).map_err(|e| e.to_string()),
                _ => {
                    print!("{csv}");
                    Ok(())
                }
            }
        }),
        ["ifc-check", rest @ ..] => ifccheck::run(rest),
        ["import-ifc", input, out] => read_text(input)
            .and_then(|text| import_ifc(&text).map_err(|e| format!("{input}: {e}")))
            .and_then(|r| save_import(r, out)),
        ["script", "list", input] => load(input)
            .map(|m| {
                let dir = creabim_script::link::project_dir_of(std::path::Path::new(input));
                let reg = creabim_core::registry_of(&m).map(|(_, r)| r);
                let mut n = 0;
                for e in m.iter() {
                    if let creabim_core::ElementKind::ScriptObject(s) = &e.kind {
                        n += 1;
                        let status = match s.declared() {
                            Ok(d) => format!("{} inputs", d.len()),
                            Err(e) => format!("bad header: {e}"),
                        };
                        let linked = match &s.link {
                            Some(name) => match reg
                                .as_ref()
                                .and_then(|r| r.path_of(name))
                            {
                                Some(p) => {
                                    let fresh = dir
                                        .as_deref()
                                        .and_then(|d| {
                                            creabim_script::link::refresh(s, reg.as_ref(), d)
                                                .ok()
                                                .flatten()
                                        })
                                        .is_some();
                                    if fresh {
                                        format!(" (changed on disc: {p})")
                                    } else {
                                        format!(" (linked: {p})")
                                    }
                                }
                                None => format!(" (entry {name:?} not in the registry)"),
                            },
                            None => " (embedded)".to_string(),
                        };
                        println!(
                            "{} {} engine={} {} outputs={}{}",
                            e.name,
                            e.id.0,
                            s.engine,
                            status,
                            s.outputs.len(),
                            linked
                        );
                    }
                }
                if n == 0 {
                    println!("no script blocks");
                }
            }),
        ["script", "run", input, name, rest @ ..] => script_run(input, name, rest),
        ["script", "add", input, name, source, rest @ ..] => script_add(input, name, source, rest),
        ["script", "link", input, name, rest @ ..] => script_link(input, name, rest),
        ["script", "export", input, name, file] => script_export(input, name, file),
        ["script", "embed", input, name, rest @ ..] => script_embed(input, name, rest),
        ["script", "registry", "list", input] => script_registry_list(input),
        ["script", "registry", "remove", input, name, rest @ ..] => {
            script_registry_remove(input, name, rest)
        }
        ["site", "layers", file] => site_layers(file),
        ["site", "load", input, file, rest @ ..] => site_load(input, file, rest),
        ["project", "show", input] => project_show(input),
        ["project", "place", input, rest @ ..] => project_place(input, rest),
        ["ifcx", input, out] => load(input)
            .and_then(|m| std::fs::write(out, export_ifcx(&m)).map_err(|e| e.to_string())),
        ["import-ifcx", input, out] => read_text(input)
            .and_then(|text| import_ifcx(&text).map_err(|e| format!("{input}: {e}")))
            .and_then(|r| save_import(r, out)),
        ["stats", input] => load(input).map(|m| {
            let mut counts = std::collections::BTreeMap::new();
            for e in m.iter() {
                *counts.entry(e.ifc_class().to_string()).or_insert(0) += 1;
            }
            for (class, n) in counts {
                println!("{class:28} {n}");
            }
        }),
        ["check", input] => load(input).and_then(|m| {
            let clashes = creabim_core::checks::objects_in_openings(&m);
            for line in creabim_core::checks::report(&m, &clashes) {
                println!("{line}");
            }
            let layers = creabim_core::checks::layer_issues(&m);
            for line in creabim_core::checks::layer_report(&m, &layers) {
                println!("{line}");
            }
            match (clashes.len(), layers.len()) {
                (0, 0) => {
                    println!("no objects in doorways or door swings, no layer gaps or overlaps at joins");
                    Ok(())
                }
                (n, 0) => Err(format!("{n} objects in the way of doors or windows")),
                (0, 1) => Err("1 layer end leaves a gap or overlap at a join".into()),
                (0, k) => Err(format!("{k} layer ends leave a gap or overlap at a join")),
                (n, k) => Err(format!(
                    "{n} objects in the way of doors or windows, {k} layer ends leave a gap or overlap at a join"
                )),
            }
        }),
        ["rooms-from-notes", input, out] => creabim_store::load(input)
            .map_err(|e| format!("{input}: {e}"))
            .and_then(|mut doc| rooms_from_notes(&mut doc, out)),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn info(path: &str) -> SheetInfo {
    let name = std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    SheetInfo {
        // the name without its ending: one with dots of its own keeps
        // them (`House-1.1.1.creabim` was `House-1` on its sheets)
        project: project_name(&name),
        date: creabim_geom::sheet::today(),
        ..Default::default()
    }
}

/// Read a text file; IFC files are ASCII by the standard, but some tools
/// write Latin-1 or UTF-8 into strings, so invalid bytes are replaced, not fatal.
fn read_text(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Save an imported model in the format `out` names, reporting what was skipped.
fn save_import(r: ImportResult, out: &str) -> Result<(), String> {
    // each note, then the elements it names under it
    for (i, w) in r.warnings.iter().enumerate() {
        eprintln!("warning: {w}");
        for (d, _) in r
            .details
            .iter()
            .zip(&r.detail_notes)
            .filter(|(_, n)| **n == i)
        {
            eprintln!("    {d}");
        }
    }
    for d in r.details.iter().skip(r.detail_notes.len()) {
        eprintln!("    {d}");
    }
    // native elements and meshes apart: "13 IfcWall (6 meshes)"
    let mut counts = std::collections::BTreeMap::new();
    for e in r.model.iter() {
        let c: &mut (usize, usize) = counts.entry(e.ifc_class().to_string()).or_default();
        c.0 += 1;
        c.1 += usize::from(matches!(e.kind, creabim_core::ElementKind::FreeMesh(_)));
    }
    let summary: Vec<String> = counts
        .iter()
        .map(|(c, (n, meshes))| match meshes {
            0 => format!("{n} {c}"),
            m if m == n => format!("{n} {c} (meshes)"),
            1 => format!("{n} {c} (1 mesh)"),
            m => format!("{n} {c} ({m} meshes)"),
        })
        .collect();
    eprintln!("imported {} ({})", r.schema, summary.join(", "));
    for f in &r.fidelity {
        eprintln!("fidelity: {f}");
    }
    if is_json(out) {
        std::fs::write(out, r.model.to_json()).map_err(|e| e.to_string())
    } else {
        creabim_store::save(out, &Document::from_model(r.model)).map_err(|e| format!("{out}: {e}"))
    }
}

/// Run a script block, committing its outputs as one undoable step.
fn script_run(input: &str, name: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut params: Vec<(String, String)> = vec![];
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            "--param" => {
                let kv = it
                    .next()
                    .ok_or_else(|| "--param needs key=value".to_string())?;
                let (k, v) = kv
                    .split_once('=')
                    .ok_or_else(|| format!("--param {kv:?} is not key=value"))?;
                params.push((k.to_string(), v.to_string()));
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let model = load(input)?;
    let project_dir = creabim_script::link::project_dir_of(std::path::Path::new(input));
    let found = model
        .iter()
        .find(|e| e.name == *name || e.id.0.to_string() == *name)
        .ok_or_else(|| format!("no script block named {name:?}"))?;
    let script_id = found.id;
    let script_name = found.name.clone();
    let script = match &found.kind {
        creabim_core::ElementKind::ScriptObject(s) => s.clone(),
        _ => return Err(format!("{name:?} is not a script block")),
    };
    // Disc priority (M-S6): the linked file outranks the embedded copy;
    // a changed file is adopted first, as its own undoable step. The
    // block names a registry entry; the registry maps it onto a path.
    let mut doc = Document::from_model(model);
    let reg = creabim_core::registry_of(doc.model()).map(|(_, r)| r);
    let fresh_source = project_dir
        .as_deref()
        .map(|dir| creabim_script::link::refresh(&script, reg.as_ref(), dir))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    if let Some(fresh) = fresh_source {
        let before = doc
            .model()
            .get(script_id)
            .cloned()
            .ok_or("script vanished")?;
        let mut after = before.clone();
        if let creabim_core::ElementKind::ScriptObject(s) = &mut after.kind {
            s.source = fresh;
        }
        doc.commit(
            creabim_core::Transaction::new(format!("script {name}: source from disc"))
                .replace(before, after),
        )
        .map_err(|e| e.to_string())?;
        println!("script {script_name}: source updated from disc");
    }
    let model = doc.model();
    let script = match &model.get(script_id).ok_or("script vanished")?.kind {
        creabim_core::ElementKind::ScriptObject(s) => s.clone(),
        _ => unreachable!("was a script block a moment ago"),
    };
    let imports = project_dir.map(|d| creabim_script::link::scripts_dir(&d));
    let decls = script
        .declared()
        .map_err(|e| format!("{script_name}: {e}"))?;
    let home = creabim_script::ensure_provisioned().map_err(|e| e.to_string())?;
    let reqs: Vec<&str> = script.requirements.iter().map(String::as_str).collect();
    if !reqs.is_empty() {
        creabim_script::ensure_packages(&reqs).map_err(|e| e.to_string())?;
    }
    let engine = creabim_script::CPythonEngine::new(home);
    let inputs = creabim_script::resolve(model, &decls, &script.inputs, &params)
        .map_err(|e| e.to_string())?;
    let label = format!("script {script_name}");
    let (tx, _) = creabim_script::run_to_transaction(
        &engine,
        model,
        script_id,
        &script,
        &inputs,
        &label,
        imports.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    let (mut added, mut replaced, mut removed) = (0, 0, 0);
    for op in &tx.ops {
        match op {
            creabim_core::Op::Insert(_) => added += 1,
            creabim_core::Op::Replace { .. } => replaced += 1,
            creabim_core::Op::Remove(_) => removed += 1,
        }
    }
    doc.commit(tx).map_err(|e| e.to_string())?;
    if is_json(&out) {
        std::fs::write(&out, doc.model().to_json()).map_err(|e| format!("{out}: {e}"))
    } else {
        creabim_store::save(&out, &doc).map_err(|e| format!("{out}: {e}"))
    }?;
    println!("{label}: {added} added, {replaced} replaced, {removed} removed");
    Ok(())
}

/// Add a script block from a Python file, validating its header.
fn script_add(input: &str, name: &str, source: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut engine = "cpython".to_string();
    let mut requirements = vec![];
    let mut embed = false;
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            "--engine" => {
                engine = it
                    .next()
                    .ok_or_else(|| "--engine needs a value".to_string())?
                    .to_string()
            }
            "--require" => {
                requirements.push(
                    it.next()
                        .ok_or_else(|| "--require needs a package".to_string())?
                        .to_string(),
                );
            }
            "--embed" => embed = true,
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let text = read_text(source)?;
    let mut script = creabim_core::ScriptObject::new(text, engine);
    script.requirements = requirements;
    script.validate().map_err(|e| format!("{source}: {e}"))?;
    // Disc source of truth (M-S6): the file is adopted into `scripts/`
    // under the model's directory and registered, unless --embed keeps
    // it inside the model only. The block names its registry entry; the
    // registry maps the name onto the path.
    let mut registered: Option<(String, String)> = None;
    if !embed {
        let project_file = std::path::Path::new(&out);
        match creabim_script::link::project_dir_of(project_file) {
            Some(dir) => {
                let rel = creabim_script::link::adopt(&dir, name, std::path::Path::new(source))
                    .map_err(|e| format!("{source}: {e}"))?;
                // The embedded copy follows the adopted file so the two
                // agree until the next disc edit.
                script.source =
                    std::fs::read_to_string(dir.join(&rel)).map_err(|e| e.to_string())?;
                registered = Some((name.to_string(), rel));
            }
            None => {
                return Err(
                    "--out must name a file in a real directory to link a script".to_string(),
                )
            }
        }
    }
    let mut doc = Document::from_model(load(input)?);
    let element = creabim_core::Element::new(name, creabim_core::ElementKind::ScriptObject(script));
    let id = element.id;
    doc.commit(creabim_core::Transaction::new(format!("add script {name}")).insert(element))
        .map_err(|e| e.to_string())?;
    if let Some((entry, rel)) = registered {
        let tx =
            creabim_core::set_link_tx(doc.model(), id, &entry, &rel).map_err(|e| e.to_string())?;
        doc.commit(tx).map_err(|e| e.to_string())?;
    }
    if is_json(&out) {
        std::fs::write(&out, doc.model().to_json()).map_err(|e| format!("{out}: {e}"))
    } else {
        creabim_store::save(&out, &doc).map_err(|e| format!("{out}: {e}"))
    }?;
    let how = if embed { "embedded" } else { "linked" };
    println!("added script block {name:?} ({how})");
    Ok(())
}

/// Find one script block by name or element id.
fn find_script(
    model: &creabim_core::Model,
    name: &str,
) -> Result<(creabim_core::ElementId, String, creabim_core::ScriptObject), String> {
    let found = model
        .iter()
        .find(|e| e.name == *name || e.id.0.to_string() == *name)
        .ok_or_else(|| format!("no script block named {name:?}"))?;
    let script = match &found.kind {
        creabim_core::ElementKind::ScriptObject(s) => s.clone(),
        _ => return Err(format!("{name:?} is not a script block")),
    };
    Ok((found.id, found.name.clone(), script))
}

/// Save a document back to `out`, JSON or packed, as the script verbs do.
fn save_script_doc(doc: &Document, out: &str) -> Result<(), String> {
    if is_json(out) {
        std::fs::write(out, doc.model().to_json()).map_err(|e| format!("{out}: {e}"))
    } else {
        creabim_store::save(out, doc).map_err(|e| format!("{out}: {e}"))
    }
}

/// `script link`: register a block's `scripts/<slug>.py` entrance point
/// and point the block at it. Without --file the current embedded
/// source moves to the file; with --file the named file is adopted
/// (copied in) and registered. --as names the registry entry
/// (defaults to the block name): with no --file and an entry that
/// already exists, the block simply attaches to it, sharing its module.
fn script_link(input: &str, name: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut file: Option<String> = None;
    let mut entry: Option<String> = None;
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            "--file" => {
                file = Some(
                    it.next()
                        .ok_or_else(|| "--file needs a value".to_string())?
                        .to_string(),
                )
            }
            "--as" => {
                entry = Some(
                    it.next()
                        .ok_or_else(|| "--as needs a value".to_string())?
                        .to_string(),
                )
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let model = load(input)?;
    let (id, script_name, script) = find_script(&model, name)?;
    let project_file = std::path::Path::new(&out);
    let project_dir = creabim_script::link::project_dir_of(project_file)
        .ok_or_else(|| "--out must name a file in a real directory to link a script".to_string())?;
    let entry = entry.unwrap_or(script_name.clone());
    let mut doc = Document::from_model(model);
    let rel = match file {
        Some(f) => {
            let rel = creabim_script::link::adopt(&project_dir, &entry, std::path::Path::new(&f))
                .map_err(|e| e.to_string())?;
            // adopt copies the file in; the embedded copy follows it so
            // the two agree until the next disc edit
            let before = doc.model().get(id).cloned().ok_or("script vanished")?;
            let mut after = before.clone();
            if let creabim_core::ElementKind::ScriptObject(s) = &mut after.kind {
                s.source =
                    std::fs::read_to_string(project_dir.join(&rel)).map_err(|e| e.to_string())?;
            }
            doc.commit(
                creabim_core::Transaction::new(format!("link script {entry}"))
                    .replace(before, after),
            )
            .map_err(|e| e.to_string())?;
            rel
        }
        None => {
            // --as an existing entry with no --file attaches the block
            // to that entry (sharing its module); otherwise the block's
            // embedded source moves out to the entry's entrance point.
            match creabim_core::registry_of(doc.model())
                .and_then(|(_, r)| r.path_of(&entry).map(str::to_string))
            {
                Some(registered) => registered,
                None => creabim_script::link::link_from_embedded(&project_dir, &entry, &script)
                    .map(|(_, rel)| rel)
                    .map_err(|e| e.to_string())?,
            }
        }
    };
    let tx = creabim_core::set_link_tx(doc.model(), id, &entry, &rel).map_err(|e| e.to_string())?;
    doc.commit(tx).map_err(|e| e.to_string())?;
    save_script_doc(&doc, &out)?;
    println!("script {script_name:?} linked to {rel} as {entry:?}");
    Ok(())
}

/// `script export`: write a block's source to a file (the embedded copy,
/// which for a linked block is the same as the linked file kept in step).
fn script_export(input: &str, name: &str, file: &str) -> Result<(), String> {
    let model = load(input)?;
    let (_, script_name, script) = find_script(&model, name)?;
    std::fs::write(file, &script.source).map_err(|e| format!("{file}: {e}"))?;
    println!("exported {script_name:?} to {file}");
    Ok(())
}

/// `script embed`: drop the block's link (pruning the registry entry
/// when no other block uses it); the current embedded source stays in
/// the model and the file is left on disc untouched.
fn script_embed(input: &str, name: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let model = load(input)?;
    let (id, script_name, _) = find_script(&model, name)?;
    let mut doc = Document::from_model(model);
    let tx = creabim_core::drop_link_tx(doc.model(), id).map_err(|e| e.to_string())?;
    doc.commit(tx).map_err(|e| e.to_string())?;
    save_script_doc(&doc, &out)?;
    println!("script {script_name:?} embedded (link dropped)");
    Ok(())
}

/// `script registry list`: show every registered disc module.
fn script_registry_list(input: &str) -> Result<(), String> {
    let model = load(input)?;
    match creabim_core::registry_of(&model) {
        Some((_, r)) if !r.links.is_empty() => {
            for l in &r.links {
                let users = model
                    .iter()
                    .filter(|e| {
                        matches!(&e.kind, creabim_core::ElementKind::ScriptObject(s) if s.link.as_deref() == Some(&l.name))
                    })
                    .map(|e| e.name.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                println!(
                    "{} -> {}{}",
                    l.name,
                    l.path,
                    if users.is_empty() {
                        " (unused)".to_string()
                    } else {
                        format!(" (used by {users})")
                    }
                );
            }
        }
        _ => println!("no registered script modules"),
    }
    Ok(())
}

/// `site layers`: list a GeoPackage's vector layers with row counts
/// and geometry kinds, marking what `site load` would ingest.
fn site_layers(file: &str) -> Result<(), String> {
    let layers = creabim_exchange::gpkg::layers(file)?;
    if layers.is_empty() {
        println!("no vector layers in {file}");
        return Ok(());
    }
    for l in layers {
        println!(
            "{} [{}] srs={} rows={}{}",
            l.name,
            l.geom_type,
            l.srs,
            l.count,
            if l.loadable {
                ""
            } else {
                " (skipped: not a 2D polygon or polyline)"
            }
        );
    }
    Ok(())
}

/// `site load`: link a GeoPackage's 2D vector layers into the model as
/// one homogenous SiteFeature element per file, projected to local metres. Needs
/// a placed project (`project place`); re-runs sync by source row-id.
fn site_load(input: &str, file: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let model = load(input)?;
    let placement = model
        .project_info()
        .and_then(|(_, p)| p.placement())
        .ok_or_else(|| "the project is not placed (project place first)".to_string())?;
    let mut doc = Document::from_model(model);
    let (tx, report) = creabim_exchange::site::sync_site(doc.model(), file, &placement)
        .map_err(|e| e.to_string())?;
    let (added, updated, removed, unchanged) = (
        report.added,
        report.updated,
        report.removed,
        report.unchanged,
    );
    doc.commit(tx).map_err(|e| e.to_string())?;
    save_script_doc(&doc, &out)?;
    println!(
        "site {file}: {added} added, {updated} updated, {removed} removed, {unchanged} unchanged"
    );
    for skipped in &report.skipped_layers {
        println!("  skipped layer: {skipped}");
    }
    if report.skipped_features > 0 {
        println!("  skipped {} point/empty rows", report.skipped_features);
    }
    for note in report.notes.iter().take(5) {
        println!("  note: {note}");
    }
    Ok(())
}

/// `script registry remove`: drop a registry entry outright. Blocks
/// linked against it fall back to their embedded source.
fn script_registry_remove(input: &str, name: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        match *flag {
            "--out" => {
                out = it
                    .next()
                    .ok_or_else(|| "--out needs a value".to_string())?
                    .to_string()
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let model = load(input)?;
    let mut doc = Document::from_model(model);
    let (id, mut registry) = creabim_core::registry_of(doc.model())
        .ok_or_else(|| format!("no registry entry named {name:?}"))?;
    if !registry.remove(name) {
        return Err(format!("no registry entry named {name:?}"));
    }
    // Unpoint every block that named the removed entry; their embedded
    // copies carry on. An emptied registry element goes too, so remove
    // converges to no registry at all.
    let mut tx = creabim_core::Transaction::new(format!("registry remove {name}"));
    let before = doc.model().get(id).cloned().ok_or("registry vanished")?;
    if registry.links.is_empty() {
        tx = tx.remove_cascade(doc.model(), id);
    } else {
        let mut after = before.clone();
        after.kind = creabim_core::ElementKind::ScriptRegistry(registry);
        tx = tx.replace(before, after);
    }
    let linked: Vec<creabim_core::Element> = doc
        .model()
        .iter()
        .filter(|e| {
            matches!(&e.kind, creabim_core::ElementKind::ScriptObject(s) if s.link.as_deref() == Some(name))
        })
        .cloned()
        .collect();
    for before in linked {
        let mut after = before.clone();
        if let creabim_core::ElementKind::ScriptObject(s) = &mut after.kind {
            s.link = None;
        }
        tx = tx.replace(before, after);
    }
    doc.commit(tx).map_err(|e| e.to_string())?;
    save_script_doc(&doc, &out)?;
    println!("registry entry {name:?} removed");
    Ok(())
}

/// `project show`: project information and, when placed, the map
/// origin in world metres plus the model↔world convention.
fn project_show(input: &str) -> Result<(), String> {
    let model = load(input)?;
    let Some((_, p)) = model.project_info() else {
        println!("no project information (project place to add it)");
        return Ok(());
    };
    for (k, v) in p.fields() {
        println!("{k}: {v}");
    }
    if let Some(g) = p.placement() {
        println!("srid: {}", g.srid);
        println!("easting: {}", g.easting);
        println!("northing: {}", g.northing);
        println!(
            "rotation: {} deg anticlockwise (model-up to grid north)",
            g.rotation_deg
        );
        println!("height: {} m above sea level", g.height);
        if let (Some(lat), Some(lon)) = (p.latitude, p.longitude) {
            println!("lat/long: {lat}, {lon}");
        }
        let o = g.world_of(glam::DVec2::ZERO);
        println!("model (0,0) is world ({}, {})", o.x, o.y);
    } else {
        println!("not placed on the map (project place to place it)");
    }
    Ok(())
}

/// `project place`: set the georeference — the CRS and the model
/// origin in it. Rotation turns model-up to grid north,
/// anticlockwise in degrees.
fn project_place(input: &str, rest: &[&str]) -> Result<(), String> {
    let mut out = input.to_string();
    let (mut srid, mut easting, mut northing) = (None, None, None);
    let (mut rotation, mut elevation, mut lat, mut lon) = (None, None, None, None);
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match *flag {
            "--out" => out = value.to_string(),
            "--srid" => srid = Some(value.to_string()),
            "--easting" => {
                easting = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            "--northing" => {
                northing = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            "--rotation" => {
                rotation = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            "--elevation" => {
                elevation = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            "--lat" => {
                lat = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            "--lon" => {
                lon = Some(
                    value
                        .parse::<f64>()
                        .map_err(|_| format!("{value:?} is not a number"))?,
                )
            }
            other => return Err(format!("unknown flag {other:?}")),
        }
    }
    let (srid, easting, northing) = match (srid, easting, northing) {
        (Some(s), Some(e), Some(n)) => (s, e, n),
        _ => return Err("--srid, --easting and --northing are all required".to_string()),
    };
    let model = load(input)?;
    let mut doc = Document::from_model(model);
    let mut info = doc
        .model()
        .project_info()
        .map(|(_, p)| p.clone())
        .unwrap_or_default();
    info.srid = Some(srid);
    info.easting = Some(easting);
    info.northing = Some(northing);
    if let Some(r) = rotation {
        info.true_north = r;
    }
    if let Some(h) = elevation {
        info.elevation = h;
    }
    if let Some(v) = lat {
        info.latitude = Some(v);
    }
    if let Some(v) = lon {
        info.longitude = Some(v);
    }
    let tx = creabim_core::set_project(doc.model(), info);
    doc.commit(tx).map_err(|e| e.to_string())?;
    save_script_doc(&doc, &out)?;
    println!("project placed (model origin in {})", out);
    Ok(())
}

/// Turn the room labels written as notes into rooms, and save the result.
fn rooms_from_notes(doc: &mut Document, out: &str) -> Result<(), String> {
    let (tx, skipped) = creabim_core::room::from_notes(doc.model());
    let made = tx
        .ops
        .iter()
        .filter(|o| {
            matches!(o, creabim_core::Op::Insert(e)
                if matches!(e.kind, creabim_core::ElementKind::Room(_)))
        })
        .count();
    if made > 0 {
        doc.commit(tx).map_err(|e| e.to_string())?;
    }
    println!("{made} rooms made from notes");
    for name in skipped {
        println!("  left as a note (no walls close it off, or a room is there): {name}");
    }
    if is_json(out) {
        std::fs::write(out, doc.model().to_json()).map_err(|e| e.to_string())
    } else {
        creabim_store::save(out, doc).map_err(|e| format!("{out}: {e}"))
    }
}

/// `apply-style`: the pack into the project, one undo step, then saved and
/// the sheets exported with it.
fn apply_style(input: &str, pack: &str, rest: &[&str]) -> Result<(), String> {
    use creabim_core::styles::{apply_pack, StylePack};
    let (mut out, mut pdf) = (input.to_string(), None);
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match *flag {
            "--out" => out = value.to_string(),
            "--pdf" => pdf = Some(value.to_string()),
            _ => return Err(format!("unknown option {flag}\n{USAGE}")),
        }
    }
    let pack = match StylePack::shipped()
        .into_iter()
        .find(|p| p.name.eq_ignore_ascii_case(pack))
    {
        Some(p) => p,
        None => std::fs::read_to_string(pack)
            .map_err(|e| format!("{pack}: {e}"))
            .and_then(|t| StylePack::from_json(&t).map_err(|e| format!("{pack}: {e}")))?,
    };
    let mut doc = if is_json(input) {
        creabim_store::import_json(input).map_err(|e| format!("{input}: {e}"))?
    } else {
        creabim_store::load(input).map_err(|e| format!("{input}: {e}"))?
    };
    doc.commit(apply_pack(doc.model(), &pack))
        .map_err(|e| e.to_string())?;
    if is_json(&out) {
        std::fs::write(&out, doc.model().to_json()).map_err(|e| e.to_string())?;
    } else {
        creabim_store::save(&out, &doc).map_err(|e| format!("{out}: {e}"))?;
    }
    println!("{}: style pack {} applied", out, pack.name);
    if let Some(pdf) = pdf {
        if sheets(doc.model()).is_empty() {
            return Err("the model has no sheets".into());
        }
        std::fs::write(&pdf, sheets_pdf(doc.model(), &info(&out))).map_err(|e| e.to_string())?;
        println!("{pdf}: sheets exported");
    }
    Ok(())
}

/// Build a model from a JSON description (or only check it, with no
/// `out`), reporting each problem at its path in the file.
fn build_spec(spec: &str, out: Option<&str>) -> Result<(), String> {
    let text = std::fs::read_to_string(spec).map_err(|e| format!("{spec}: {e}"))?;
    let report = |problems: Vec<creabim_spec::Problem>| {
        for p in &problems {
            eprintln!("{spec}: {p}");
        }
        match problems.len() {
            1 => "1 problem; nothing was built".to_string(),
            n => format!("{n} problems; nothing was built"),
        }
    };
    let parsed = creabim_spec::parse(&text).map_err(report)?;
    let built = creabim_spec::build(&parsed).map_err(report)?;
    for w in &built.warnings {
        eprintln!("{spec}: warning: {w}");
    }
    let m = &built.model;
    let mut counts = std::collections::BTreeMap::new();
    for e in m.iter() {
        *counts.entry(e.kind.name()).or_insert(0) += 1;
    }
    let summary: Vec<String> = counts.iter().map(|(k, n)| format!("{n} {k}")).collect();
    println!("{} elements: {}", m.len(), summary.join(", "));
    match out {
        None => {
            println!("{spec} is valid");
            Ok(())
        }
        Some(out) if is_json(out) => {
            std::fs::write(out, m.to_json()).map_err(|e| format!("{out}: {e}"))
        }
        Some(out) => creabim_store::save(out, &Document::from_model(built.model))
            .map_err(|e| format!("{out}: {e}")),
    }
}

fn is_json(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".json")
}

/// Read a project in either format; the history is not needed here.
fn load(path: &str) -> Result<Model, String> {
    creabim_store::load(path)
        .map(|doc| doc.into_parts().0)
        .map_err(|e| format!("{path}: {e}"))
}

/// A project file's name without its ending (`.creabim`, `.creabim.json`
/// or any other one ending).
fn project_name(file: &str) -> String {
    let lower = file.to_ascii_lowercase();
    let cut = [".creabim.json", ".creabim"]
        .iter()
        .find(|e| lower.ends_with(**e))
        .map(|e| file.len() - e.len())
        .or_else(|| file.rfind('.'))
        .filter(|at| *at > 0)
        .unwrap_or(file.len());
    match &file[..cut] {
        "" => "CreaBIM project".to_string(),
        name => name.to_string(),
    }
}

#[cfg(test)]
mod project_name_tests {
    #[test]
    fn a_projects_name_keeps_its_own_dots() {
        assert_eq!(super::project_name("House-1.1.1.creabim"), "House-1.1.1");
        assert_eq!(super::project_name("house.creabim.json"), "house");
        assert_eq!(super::project_name("house.ifc"), "house");
        assert_eq!(super::project_name("house"), "house");
        assert_eq!(super::project_name(""), "CreaBIM project");
    }
}

#[cfg(test)]
mod usage_tests {
    /// Every command a user can type is in the help (GitHub #129: `styled`
    /// worked but `--help` didn't list it).
    #[test]
    fn the_help_lists_the_styled_command() {
        assert!(
            super::USAGE.contains("creabim styled <model> <view-name> <out.svg>"),
            "creabim-cli --help lists styled"
        );
    }
}
