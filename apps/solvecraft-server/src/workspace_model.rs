//! Authoritative per-process model metadata and shared-file revision checks.
use std::path::Path;
use std::time::Instant;

use serde_json::{Value, json};

#[derive(Default, Clone)]
pub struct ModelStatus {
    pub project: Option<String>,
    pub current_file: Option<String>,
    pub dirty: Option<bool>,
    pub has_model: bool,
    pub revision: Option<u64>,
    pub loaded_revision: Option<String>,
    pub last_change: Option<Instant>,
}

pub fn relative(root: &Path, value: &str) -> Option<String> {
    let path = crate::paths::resolve(root, value).ok()?;
    let name = path.strip_prefix(root).ok()?.to_str()?.replace('\\', "/");
    crate::workspace_files::visible_name(&name).then_some(name)
}

impl ModelStatus {
    pub fn snapshot(&self) -> Value {
        json!({"project":self.project,"current_file":self.current_file,"dirty":self.dirty,"has_model":self.has_model,"model_revision":self.revision,
            "loaded_revision":self.loaded_revision,"last_model_change_seconds":self.last_change.map(|t|t.elapsed().as_secs())})
    }

    pub fn update(&mut self, root: &Path, status: &Value, refreshed: bool) {
        let next = status.get("current_file").and_then(Value::as_str).and_then(|s| relative(root, s));
        let revision = status.get("revision").and_then(Value::as_u64);
        if self.revision.is_some() && self.revision != revision {
            self.last_change = Some(Instant::now());
        }
        if refreshed {
            self.loaded_revision = next.as_deref().and_then(|name| crate::workspace_files::revision(root, name).ok().flatten());
        } else if self.current_file != next {
            // A failed batch may have replaced the current design before it stopped.
            // Never bless the current disk bytes as its base without a proven open/save.
            self.loaded_revision = None;
        }
        self.current_file = next;
        self.revision = revision;
        self.dirty = status.get("dirty").and_then(Value::as_bool);
        self.has_model = status.get("has_model").and_then(Value::as_bool).unwrap_or(false);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOperation {
    /// Linked-source reads share the file gate but never bless a save revision.
    ReadSources,
    Open(String),
    Save(String),
    Write(String),
}

/// Call only after a wholly successful worker request. Failed batches can leave
/// file writes and Session.path behind despite their document checkpoint rollback.
pub fn refreshes_current(ops: &[FileOperation], status: &Value, root: &Path) -> bool {
    let Some(current) = status.get("current_file").and_then(Value::as_str).and_then(|name| relative(root, name)) else { return false };
    ops.iter()
        .rev()
        .find_map(|op| match op {
            FileOperation::Open(name) | FileOperation::Save(name) if name == &current => Some(true),
            FileOperation::Write(name) if name == &current => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

/// Inspect executable tool steps in their actual order. This is a conservative
/// preflight: a failed step stops the worker batch, so later planned writes never run.
/// Paths have already passed the gateway's confinement before this function runs.
pub fn operations(root: &Path, message: &Value, current: Option<&str>) -> Result<Vec<FileOperation>, String> {
    fn named_operand(root: &Path, args: &Value, key: &str) -> Result<Option<String>, String> {
        args.get(key)
            .and_then(Value::as_str)
            .filter(|path| !path.trim().is_empty())
            .map(|path| relative(root, path).ok_or_else(|| "workspace file name is not permitted".to_string()))
            .transpose()
    }
    fn name(root: &Path, args: &Value) -> Result<Option<String>, String> {
        named_operand(root, args, "path")
    }
    fn imports_as_new(path: &str) -> bool {
        Path::new(path).extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
            [
                "step", "stp", "igs", "iges", "fcstd", "3dm", "3mf", "stl", "obj", "glb", "gltf", "usd", "usda", "usdc", "usdz", "dxf", "svg", "ply",
                "xyz", "pts", "pcd", "asc", "e57", "osd",
            ]
            .iter()
            .any(|import| ext.eq_ignore_ascii_case(import))
        })
    }
    fn command(root: &Path, id: &str, args: &Value, current: &mut Option<String>, out: &mut Vec<FileOperation>) -> Result<(), String> {
        if matches!(id, "file.send_to_slicer" | "file.open_in_easyprint")
            || (id == "file.save_mesh" && args.get("slicer").is_some_and(|v| !v.is_null()))
        {
            return Err("desktop/cloud slicer delivery is not supported through the network gateway; export a project-relative mesh instead".into());
        }
        let frame_source = if id == "frame.profile_file.inspect" {
            Some(args)
        } else {
            crate::paths::frame_profile_operand(id, args).and_then(|pointer| args.pointer(pointer))
        };
        if frame_source.and_then(|source| source.get("path")).is_some_and(Value::is_string) {
            out.push(FileOperation::ReadSources);
        }
        match id {
            "file.new" => *current = None,
            "component.insert_design" | "component.relink" | "component.update_links" | "component.replace_with_link" | "component.links" => {
                out.push(FileOperation::ReadSources)
            }
            "file.verify"
            | "file.verify_export"
            | "file.insert_step"
            | "file.insert_mesh"
            | "pointcloud.insert"
            | "canvas.insert"
            | "canvas.decal"
            | "render.hdr.inspect"
            | "render.settings.capture_hdr"
            | "render.surface.import"
            | "render.preflight"
            | "render.start"
            | "render.batch"
            | "render.status" => out.push(FileOperation::ReadSources),
            "inspect.compare_picture" => {
                out.push(FileOperation::ReadSources);
                if let Some(overlay) = args.get("overlay").and_then(Value::as_str) {
                    let overlay = relative(root, overlay).ok_or("workspace overlay file name is not permitted")?;
                    out.push(FileOperation::Write(overlay));
                }
            }
            "sketch.replace" if args.get("file").and_then(Value::as_str).is_some() => out.push(FileOperation::ReadSources),
            "weld.import_points" if name(root, args)?.is_some() => out.push(FileOperation::ReadSources),
            "weld.export" => {
                if let Some(path) = name(root, args)? {
                    out.push(FileOperation::Write(path));
                }
            }
            "doc.open" => {
                if let Some(path) = name(root, args)? {
                    *current = (!imports_as_new(&path)).then(|| path.clone());
                    out.push(FileOperation::Open(path));
                }
            }
            "file.revert_saved" => {
                if let Some(path) = current.clone() {
                    out.push(FileOperation::Open(path));
                }
            }
            "file.stl_to_step" => {
                out.push(FileOperation::ReadSources);
                if let Some(path) = named_operand(root, args, "output")? {
                    out.push(FileOperation::Write(path));
                }
            }
            "file.save" | "file.save_as" => {
                let explicit = name(root, args)?;
                let target = if id == "file.save" { explicit.or_else(|| current.clone()) } else { explicit };
                if let Some(path) = target {
                    *current = Some(path.clone());
                    out.push(FileOperation::Save(path));
                }
            }
            "file.package" => {
                out.push(FileOperation::ReadSources);
                if let Some(path) = name(root, args)? {
                    out.push(FileOperation::Write(path));
                }
            }
            "file.export"
            | "file.export_step"
            | "file.export_stl"
            | "file.export_3mf"
            | "file.export_obj"
            | "file.save_mesh"
            | "file.export_urdf"
            | "file.export_urdf_options"
            | "file.export_mjcf"
            | "file.export_sdf" => {
                // URDF has a data-dependent set of sibling mesh destinations. Until the
                // worker can preflight that exact set, it cannot be protected by one ETag.
                let format = match id {
                    "file.export_step" => Some("step"),
                    "file.export_stl" => Some("stl"),
                    "file.export_3mf" => Some("3mf"),
                    "file.export_obj" => Some("obj"),
                    "file.export_urdf" | "file.export_urdf_options" => Some("urdf"),
                    "file.export_mjcf" => Some("mjcf"),
                    "file.export_sdf" => Some("sdf"),
                    "file.save_mesh" => {
                        let requested = args.get("format").and_then(Value::as_str);
                        let obj = requested.map_or_else(
                            || {
                                args.get("path")
                                    .and_then(Value::as_str)
                                    .and_then(|path| Path::new(path).extension())
                                    .is_some_and(|ext| ext.eq_ignore_ascii_case("obj"))
                            },
                            |format| format.eq_ignore_ascii_case("obj"),
                        );
                        obj.then_some("obj")
                    }
                    _ => args.get("format").and_then(Value::as_str).or_else(|| args.get("path").and_then(Value::as_str)),
                };
                if format.is_some_and(|format| format.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case("urdf"))) {
                    return Err("URDF multi-file export is not supported through the network gateway; export STEP or 3MF instead".into());
                }
                if format.is_some_and(|format| format.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case("sdf"))) {
                    return Err("SDF model-folder export is not supported through the network gateway; export STEP or 3MF instead".into());
                }
                if format.is_some_and(|format| format.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case("mjcf"))) {
                    return Err("MJCF multi-file export is not supported through the network gateway; export STEP or 3MF instead".into());
                }
                if let Some(path) = name(root, args)? {
                    if format.is_some_and(|f| f.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case("obj"))) {
                        // The material library is a fixed sibling, written before the OBJ.
                        // Protect it even when this particular model has no material bytes.
                        // Match the worker's actual destination. Only an OBJ suffix is replaced;
                        // custom dotted names retain their suffix before `.mtl` is appended.
                        let mesh = Path::new(&path);
                        let sibling = if mesh.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("obj")) {
                            mesh.with_extension("mtl")
                        } else {
                            std::path::PathBuf::from(format!("{path}.mtl"))
                        };
                        let sibling = sibling.to_str().ok_or("OBJ material file name is not valid UTF-8")?;
                        if sibling == path {
                            return Err("OBJ output must differ from its .mtl material file; use an .obj name".into());
                        }
                        let sibling = relative(root, sibling).ok_or("OBJ material file name is not permitted")?;
                        out.push(FileOperation::Write(sibling));
                    }
                    out.push(FileOperation::Write(path));
                }
            }
            "sheet.export_dxf" => {
                if args.get("profile").and_then(Value::as_str).is_some() {
                    out.push(FileOperation::ReadSources);
                }
                if args.get("per_body").and_then(Value::as_bool) == Some(true) && name(root, args)?.is_some() {
                    return Err(
                        "per-body DXF file export is not supported through the network gateway; omit per_body or omit path to return DXF text".into(),
                    );
                }
                if let Some(path) = name(root, args)? {
                    out.push(FileOperation::Write(path));
                }
            }
            "drawing.template.save" => {
                out.push(FileOperation::ReadSources);
                if let Some(path) = name(root, args)? {
                    // The worker keeps explicit .scdwgt destinations and converts
                    // legacy .json or .scdwg names to a sibling .scdwgt.
                    let path = Path::new(&path);
                    let ext = path.extension().and_then(|ext| ext.to_str()).ok_or("drawing template extension is required")?;
                    let output = if ext.eq_ignore_ascii_case(crate::paths::DRAWING_TEMPLATE_EXT) {
                        path.to_path_buf()
                    } else if ["json", "scdwg"].iter().any(|kind| ext.eq_ignore_ascii_case(kind)) {
                        path.with_extension(crate::paths::DRAWING_TEMPLATE_EXT)
                    } else {
                        return Err("unsupported drawing template output extension".into());
                    };
                    let output = output.to_str().ok_or("drawing template output is not valid UTF-8")?;
                    let target = relative(root, output).ok_or("drawing template output is not permitted")?;
                    out.push(FileOperation::Write(target));
                }
            }
            "drawing.export" | "drawing.print" => {
                out.push(FileOperation::ReadSources);
                if let Some(path) = name(root, args)? {
                    out.push(FileOperation::Write(path));
                }
            }
            "diagnostics.profile" | "motion.simulate" | "motion.load_case" | "motion.motor_check" => {
                let field = if id == "diagnostics.profile" { "trace" } else { "output_path" };
                if let Some(output) = args.get(field).and_then(Value::as_str).filter(|path| !path.trim().is_empty()) {
                    let path = relative(root, output).ok_or("workspace output file name is not permitted")?;
                    out.push(FileOperation::Write(path));
                }
            }
            "inspect.parameter_variants" => {
                out.push(FileOperation::ReadSources);
                for path in args.pointer(crate::paths::VARIANT_EXPORT_PATHS).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
                {
                    let path = relative(root, path).ok_or("variant mesh output path is not permitted")?;
                    out.push(FileOperation::Write(path));
                }
            }
            "motion.export_animation" => {
                if let Some(path) = name(root, args)? {
                    let lower = path.to_ascii_lowercase();
                    if !lower.ends_with(".gif") && !lower.ends_with(".apng") {
                        return Err("PNG frame-directory export is not supported through the network gateway; use a .gif or .apng path".into());
                    }
                    out.push(FileOperation::Write(path));
                }
            }
            "assembly.bom" => {
                let welds = args.get("welds").and_then(Value::as_bool) == Some(true);
                if welds {
                    out.push(FileOperation::ReadSources);
                }
                if let Some(path) = name(root, args)? {
                    let csv = args.get("format").and_then(Value::as_str).map_or_else(
                        || Path::new(&path).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("csv")),
                        |format| format.eq_ignore_ascii_case("csv"),
                    );
                    if welds && csv {
                        let stem = Path::new(&path).with_extension("");
                        let sibling = format!("{}-welds.csv", stem.display());
                        let sibling = relative(root, &sibling).ok_or("weld bill of materials output file name is not permitted")?;
                        out.push(FileOperation::Write(sibling));
                    }
                    out.push(FileOperation::Write(path));
                }
            }
            "component.extract"
            | "render.export"
            | "motion.export"
            | "form.blend.export"
            | "parameters.export"
            | "timeline.export_script"
            | "sketch.export_dxf"
            | "file.export_face_dxf"
            | "sketch.export_svg"
            | "frame.export_cope_dxf"
            | "sheet.export_bend_table"
            | "file.export_view_dxf"
            | "library.export" => {
                if let Some(path) = name(root, args)? {
                    out.push(FileOperation::Write(path));
                }
            }
            id if id.starts_with("drawing.") => out.push(FileOperation::ReadSources),
            _ => {}
        }
        Ok(())
    }
    let mut out = Vec::new();
    let mut current = current.map(str::to_owned);
    let args = message.pointer("/params/arguments").unwrap_or(&Value::Null);
    match message.pointer("/params/name").and_then(Value::as_str) {
        Some("open") => command(root, "doc.open", args, &mut current, &mut out)?,
        Some("save") => command(root, "file.save", args, &mut current, &mut out)?,
        Some("new_design") => command(root, "file.new", args, &mut current, &mut out)?,
        Some("export") => command(root, "file.export", args, &mut current, &mut out)?,
        Some("compare_picture") => out.push(FileOperation::ReadSources),
        Some("screenshot") => {
            if let Some(path) = name(root, args)? {
                out.push(FileOperation::Write(path));
            }
        }
        Some(tool @ ("execute" | "call_command")) => {
            let field = if tool == "execute" { "command" } else { "id" };
            if let Some(id) = args.get(field).and_then(Value::as_str) {
                command(root, id, args.get("params").filter(|p| p.is_object()).unwrap_or(&Value::Null), &mut current, &mut out)?;
            }
        }
        Some("batch") => {
            if let Some(steps) = args.get("commands").and_then(Value::as_array) {
                if steps.len() > 1000 {
                    return Err("too many file operations".into());
                }
                for step in steps {
                    // Match the worker exactly: a present invalid command does not fall back to id.
                    if let Some(id) = step.get("command").or_else(|| step.get("id")).and_then(Value::as_str) {
                        command(root, id, step.get("params").unwrap_or(&Value::Null), &mut current, &mut out)?;
                    }
                }
            }
        }
        _ => {}
    }
    Ok(out)
}

pub fn check_revisions(root: &Path, status: &ModelStatus, ops: &[FileOperation], expected: &Value) -> Result<(), String> {
    if !expected.is_null() && (!expected.is_object() || expected.as_object().is_some_and(|o| o.len() > 1000)) {
        return Err("expected_revisions must be an object of relative paths and revisions".into());
    }
    let mut opened = std::collections::HashSet::new();
    for op in ops {
        match op {
            FileOperation::ReadSources => {}
            FileOperation::Open(name) => {
                opened.insert(name);
            }
            FileOperation::Save(name) | FileOperation::Write(name) => {
                let actual = crate::workspace_files::revision(root, name)?;
                let supplied = expected
                    .get(name)
                    .and_then(Value::as_str)
                    .or_else(|| (status.current_file.as_ref() == Some(name)).then_some(status.loaded_revision.as_deref()).flatten());
                if !opened.contains(name) && actual.as_deref() != supplied && (actual.is_some() || supplied.is_some()) {
                    return Err(format!(
                        "file revision conflict for {name}: reopen the current file or save under a new name; the session model is retained"
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn new_reports_and_mesh_variants_preflight_all_outputs() {
        let root = std::env::temp_dir();
        let steps = json!([
            {"id":"motion.motor_check","params":{"output_path":"motion/report.csv"}},
            {"id":"inspect.parameter_variants","params":{"export":{"variant":"Wide","paths":["mesh/wide.stl","mesh/wide.3mf"]}}}
        ]);
        assert_eq!(
            operations(&root, &batch(steps), Some("project.sc")).unwrap(),
            vec![
                FileOperation::Write("motion/report.csv".into()),
                FileOperation::ReadSources,
                FileOperation::Write("mesh/wide.stl".into()),
                FileOperation::Write("mesh/wide.3mf".into())
            ]
        );
    }

    #[test]
    fn frame_profile_sources_take_a_read_lease_only_for_files() {
        let root = std::env::temp_dir();
        let inspect = json!({"command":"frame.profile_file.inspect","params":{"path":"profile.dxf"}});
        let member = json!({"command":"frame.member","params":{"profile_file":{"path":"profile.dxf"}}});
        let redefine = json!({"command":"timeline.redefine","params":{
            "command":" Frame.Member ", "params":{"profile_file":{"path":"profile.dxf"}}
        }});
        for step in [inspect, member, redefine] {
            let request = batch(json!([step]));
            assert_eq!(operations(&root, &request, Some("assembly.sc")).unwrap(), vec![FileOperation::ReadSources]);
        }
        let inline = batch(json!([
            {"command":"frame.profile_file.inspect","params":{"text":"DXF contents"}},
            {"command":"frame.member","params":{"profile_file":{"text":"DXF contents"}}}
        ]));
        assert!(operations(&root, &inline, None).unwrap().is_empty());
    }

    #[test]
    fn package_preflights_output_and_keeps_the_open_design() {
        let root = std::env::temp_dir();
        let package_then_save = batch(json!([
            {"command":"file.package","params":{"path":"pack.sc"}},
            {"command":"file.save"}
        ]));
        assert_eq!(
            operations(&root, &package_then_save, Some("source.sc")).unwrap(),
            vec![FileOperation::ReadSources, FileOperation::Write("pack.sc".into()), FileOperation::Save("source.sc".into())]
        );
        let invalid = batch(json!([{"command":"file.package","params":{"path":"../pack.sc"}}]));
        assert!(operations(&root, &invalid, Some("source.sc")).is_err());
    }

    #[test]
    fn replacing_a_sketch_from_file_uses_the_read_gate_without_opening_the_source() {
        let root = std::env::temp_dir();
        let params = json!({"from":"Template","file":"source.sc"});
        let direct = json!({"params":{"name":"execute","arguments":{"command":"sketch.replace","params":params}}});
        let batch = json!({"params":{"name":"batch","arguments":{"commands":[{"id":"sketch.replace","params":params}]}}});
        for call in [&direct, &batch] {
            let ops = operations(&root, call, Some("target.sc")).unwrap();
            assert_eq!(ops, vec![FileOperation::ReadSources]);
            assert!(!refreshes_current(&ops, &json!({"current_file":"target.sc"}), &root));
        }
        let local = json!({"params":{"name":"execute","arguments":{"command":"sketch.replace","params":{"from":"Template"}}}});
        assert!(operations(&root, &local, None).unwrap().is_empty());
    }

    #[test]
    fn typed_exports_and_obj_materials_keep_their_actual_output_revision_gates() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(root.join("Public")).unwrap();
        let call = |id, args| json!({"params":{"name":"execute","arguments":{"command":id,"params":args}}});
        for id in ["file.export_step", "file.export_stl", "file.export_3mf"] {
            assert_eq!(
                operations(&root, &call(id, json!({"path":"Public/part.obj"})), None).unwrap(),
                vec![FileOperation::Write("Public/part.obj".into())]
            );
        }
        for id in ["file.export", "file.export_obj", "file.save_mesh"] {
            let message = call(id, json!({"path":"Public/part.obj"}));
            let ops = operations(&root, &message, None).unwrap();
            assert_eq!(ops, vec![FileOperation::Write("Public/part.mtl".into()), FileOperation::Write("Public/part.obj".into())]);
            std::fs::write(root.join("Public/part.mtl"), b"public material").unwrap();
            assert!(check_revisions(&root, &ModelStatus::default(), &ops, &Value::Null).is_err());
            let revision = crate::workspace_files::revision(&root, "Public/part.mtl").unwrap().unwrap();
            check_revisions(&root, &ModelStatus::default(), &ops, &json!({"Public/part.mtl":revision})).unwrap();
            for (name, material) in [("part.OBJ", "part.mtl"), ("part.2", "part.2.mtl"), ("part.mtl", "part.mtl.mtl")] {
                let mesh = format!("Public/{name}");
                let mtl = format!("Public/{material}");
                let message = call(id, json!({"path":mesh,"format":"obj"}));
                assert_eq!(operations(&root, &message, None).unwrap(), vec![FileOperation::Write(mtl), FileOperation::Write(mesh)]);
            }
        }
        assert!(operations(&root, &call("file.export_urdf", json!({"path":"Public/part.step"})), None).unwrap_err().contains("URDF"));
        assert!(operations(&root, &call("file.export_sdf", json!({"path":"Public/part.step"})), None).unwrap_err().contains("SDF"));
        let direct = json!({"params":{"name":"compare_picture","arguments":{"reference":"Public/ref.png"}}});
        assert_eq!(operations(&root, &direct, None).unwrap(), vec![FileOperation::ReadSources]);
        #[cfg(unix)]
        {
            std::fs::remove_file(root.join("Public/part.mtl")).unwrap();
            std::os::unix::fs::symlink("/etc/passwd", root.join("Public/part.mtl")).unwrap();
            assert!(operations(&root, &call("file.export_obj", json!({"path":"Public/part.obj"})), None).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn desktop_slicer_routes_are_rejected_before_derived_writes_or_launches() {
        let root = std::path::Path::new("/data/files");
        for (id, params) in [
            ("file.send_to_slicer", json!({"slicer":"custom","bodies":["Box"]})),
            ("file.open_in_easyprint", json!({"consent":true,"bodies":["Box"]})),
            ("file.save_mesh", json!({"path":"Public/mesh.3mf","slicer":"custom"})),
        ] {
            let execute = json!({"params":{"name":"execute","arguments":{"command":id,"params":params}}});
            let batch = batch(json!([{"command":id,"params":params}]));
            assert!(operations(root, &execute, None).unwrap_err().contains("slicer delivery"));
            assert!(operations(root, &batch, None).unwrap_err().contains("slicer delivery"));
        }
        let normal = batch(json!([{"command":"file.save_mesh","params":{"path":"Public/mesh.3mf"}}]));
        assert_eq!(operations(root, &normal, None).unwrap(), vec![FileOperation::Write("Public/mesh.3mf".into())]);
    }

    #[test]
    fn upstream_drawing_open_does_not_plan_an_implicit_native_save_over_the_source() {
        let root = std::env::temp_dir();
        for path in [
            "Project/template.svg",
            "Project/template.dxf",
            "Project/scan.ply",
            "Project/scan.xyz",
            "Project/scan.pts",
            "Project/scan.PCD",
            "Project/scan.asc",
            "Project/scan.e57",
            "Project/scene.usd",
            "Project/scene.USDA",
            "Project/scene.usdc",
            "Project/scene.usdz",
        ] {
            let message = batch(json!([{"command":"doc.open","params":{"path":path}},{"command":"file.save","params":{}}]));
            assert_eq!(operations(&root, &message, None).unwrap(), vec![FileOperation::Open(path.into())]);
        }
    }

    #[test]
    fn same_size_replacement_conflicts_and_new_names_remain_available() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("part.solidcraft"), b"old").unwrap();
        let mut status = ModelStatus::default();
        status.update(&root, &json!({"current_file":root.join("part.solidcraft"),"revision":1,"dirty":false,"has_model":true}), true);
        std::fs::write(root.join("part.solidcraft"), b"new").unwrap();
        let ops = vec![FileOperation::Write("part.solidcraft".into())];
        assert!(check_revisions(&root, &status, &ops, &Value::Null).is_err());
        assert!(check_revisions(&root, &status, &[FileOperation::Write("copy.solidcraft".into())], &Value::Null).is_ok());
        let revision = crate::workspace_files::revision(&root, "part.solidcraft").unwrap();
        assert!(check_revisions(&root, &status, &ops, &json!({ "part.solidcraft": revision })).is_ok());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn drawing_create_only_export_still_plans_the_same_revision_guarded_path() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(root.join("Public")).unwrap();
        let args = json!({"sheet":"Sheet 1","path":"Public/sheet.svg","new_file":true});
        let direct = json!({"params":{"name":"execute","arguments":{"command":"drawing.export","params":args}}});
        let batch = batch(json!([{"command":"drawing.export","params":args}]));
        std::fs::write(root.join("Public/sheet.svg"), b"existing drawing").unwrap();
        for message in [direct, batch] {
            let ops = operations(&root, &message, None).unwrap();
            assert_eq!(ops, vec![FileOperation::ReadSources, FileOperation::Write("Public/sheet.svg".into())]);
            assert!(check_revisions(&root, &ModelStatus::default(), &ops, &Value::Null).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn weld_file_operands_use_the_project_gate_and_inline_forms_do_not() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(root.join("Public")).unwrap();
        let message = json!({"params":{"name":"batch","arguments":{"commands":[
            {"command":"weld.import_points","params":{"path":root.join("Public/points.csv")}},
            {"command":"weld.export","params":{"path":root.join("Public/joints.csv")}},
            {"command":"weld.import_points","params":{"text":"x,y,z"}},
            {"command":"weld.export","params":{}}
        ]}}});
        let ops = operations(&root, &message, None).unwrap();
        assert_eq!(ops, vec![FileOperation::ReadSources, FileOperation::Write("Public/joints.csv".into())]);
        std::fs::write(root.join("Public/joints.csv"), b"existing welds").unwrap();
        let model = ModelStatus::default();
        assert!(check_revisions(&root, &model, &ops, &Value::Null).is_err());
        let revision = crate::workspace_files::revision(&root, "Public/joints.csv").unwrap().unwrap();
        check_revisions(&root, &model, &ops, &json!({"Public/joints.csv":revision})).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nested_commands_and_implicit_save_are_guarded() {
        let root = std::env::temp_dir();
        let message = json!({"params":{"name":"batch","arguments":{"commands":[{"command":"doc.open","params":{"path":root.join("a.solidcraft")}}, {"command":"file.save_as","params":{"path":root.join("b.solidcraft")}}, {"command":"file.save"}]}}});
        let ops = operations(&root, &message, Some("current.solidcraft")).unwrap();
        assert_eq!(
            ops,
            vec![FileOperation::Open("a.solidcraft".into()), FileOperation::Save("b.solidcraft".into()), FileOperation::Save("b.solidcraft".into())]
        );
    }

    fn batch(steps: Value) -> Value {
        json!({"params":{"name":"batch","arguments":{"commands":steps}}})
    }

    #[test]
    fn aliases_and_ordered_implicit_save_follow_worker_semantics() {
        let root = std::env::temp_dir();
        let message = batch(json!([
            {"id":"doc.open","params":{"path":"opened.solidcraft"}},
            {"id":"file.save"},
            {"command":"file.save","params":{"path":"saved.solidcraft"}},
            {"command":"file.save"},
            {"command":"file.new"},
            {"command":"file.save"}
        ]));
        assert_eq!(
            operations(&root, &message, Some("old.solidcraft")).unwrap(),
            vec![
                FileOperation::Open("opened.solidcraft".into()),
                FileOperation::Save("opened.solidcraft".into()),
                FileOperation::Save("saved.solidcraft".into()),
                FileOperation::Save("saved.solidcraft".into()),
            ]
        );
        // Imported formats open as a new, unsaved design, even if a file was open.
        for extension in ["STEP", "3mf", "obj", "fcstd", "3dm", "gltf"] {
            let message = batch(json!([{"command":"doc.open","params":{"path":format!("import.{extension}")}}, {"command":"file.save"}]));
            assert_eq!(operations(&root, &message, Some("old.solidcraft")).unwrap(), vec![FileOperation::Open(format!("import.{extension}"))]);
        }
        // A present invalid command is not replaced by an id, matching the worker.
        assert!(operations(&root, &batch(json!([{"command":null,"id":"file.save"}])), Some("old.solidcraft")).unwrap().is_empty());
    }

    #[test]
    fn every_scalar_writer_is_guarded_and_derived_output_is_rejected() {
        let root = std::env::temp_dir();
        for command in [
            "file.export",
            "file.save_mesh",
            "render.export",
            "motion.export",
            "parameters.export",
            "timeline.export_script",
            "sketch.export_dxf",
            "file.export_face_dxf",
            "sheet.export_dxf",
            "sheet.export_bend_table",
            "file.export_view_dxf",
            "library.export",
        ] {
            let message = json!({"params":{"name":"execute","arguments":{"command":command,"params":{"path":"output.png"}}}});
            assert_eq!(operations(&root, &message, None).unwrap(), vec![FileOperation::Write("output.png".into())], "{command}");
        }
        for (command, params) in [
            ("file.export", json!({"path":"robot.URDF"})),
            ("file.export", json!({"path":"robot.data","format":"urdf"})),
            ("file.export", json!({"path":"robot.SDF"})),
            ("file.export", json!({"path":"robot.data","format":"sdf"})),
            ("file.export_sdf", json!({"path":"robot"})),
            ("file.export_urdf_options", json!({"path":"robot.urdf"})),
            ("file.export_mjcf", json!({"path":"robot.xml"})),
            ("file.export", json!({"path":"robot.xml","format":"mjcf"})),
            ("sheet.export_dxf", json!({"path":"flat.dxf","per_body":true})),
            ("motion.export_animation", json!({"path":"frames"})),
        ] {
            let message = json!({"params":{"name":"execute","arguments":{"command":command,"params":params}}});
            assert!(operations(&root, &message, None).is_err(), "{command}");
            assert!(operations(&root, &batch(json!([{"command":command,"params":params}])), None).is_err(), "{command}");
        }
        for (command, path, output) in [
            ("drawing.export", "sheet.svg", "sheet.svg"),
            ("drawing.export", "sheet.png", "sheet.png"),
            ("drawing.export", "sheet.pdf", "sheet.pdf"),
            ("drawing.export", "sheet.dxf", "sheet.dxf"),
            ("drawing.print", "print.pdf", "print.pdf"),
            ("drawing.template.save", "template.JSON", "template.scdwgt"),
            ("drawing.template.save", "logo.scdwg", "logo.scdwgt"),
            ("drawing.template.save", "layout.SCDWGT", "layout.SCDWGT"),
        ] {
            let args = json!({"command":command,"params":{"path":path}});
            let direct = json!({"params":{"name":"execute","arguments":args}});
            let batched = batch(json!([args]));
            let expected = vec![FileOperation::ReadSources, FileOperation::Write(output.into())];
            assert_eq!(operations(&root, &direct, None).unwrap(), expected, "{command}");
            assert_eq!(operations(&root, &batched, None).unwrap(), expected, "{command}");
        }
        let compare = json!({"command":"inspect.compare_picture","params":{"reference":"ref.png","overlay":"result.png"}});
        let direct = json!({"params":{"name":"execute","arguments":compare}});
        let expected = vec![FileOperation::ReadSources, FileOperation::Write("result.png".into())];
        assert_eq!(operations(&root, &direct, None).unwrap(), expected);
        assert_eq!(operations(&root, &batch(json!([compare])), None).unwrap(), expected);
        let gif = json!({"params":{"name":"execute","arguments":{"command":"motion.export_animation","params":{"path":"motion.gif"}}}});
        assert_eq!(operations(&root, &gif, None).unwrap(), vec![FileOperation::Write("motion.gif".into())]);
        let text = json!({"params":{"name":"execute","arguments":{"command":"sheet.export_dxf","params":{"per_body":true}}}});
        assert!(operations(&root, &text, None).unwrap().is_empty());
        let dxf = json!({"command":"sheet.export_dxf","params":{"profile":"cutter.json","path":"flat.dxf"}});
        let convert = json!({"command":"file.stl_to_step","params":{"input":"part.stl","output":"converted.step"}});
        for (args, path) in [(dxf, "flat.dxf"), (convert, "converted.step")] {
            let direct = json!({"params":{"name":"execute","arguments":args}});
            let expected = vec![FileOperation::ReadSources, FileOperation::Write(path.into())];
            assert_eq!(operations(&root, &direct, None).unwrap(), expected);
            assert_eq!(operations(&root, &batch(json!([args])), None).unwrap(), expected);
        }
        for (command, path) in [("file.insert_step", "part.step"), ("file.insert_mesh", "part.stl")] {
            let args = json!({"command":command,"params":{"path":path}});
            let direct = json!({"params":{"name":"execute","arguments":args}});
            assert_eq!(operations(&root, &direct, None).unwrap(), vec![FileOperation::ReadSources]);
            assert_eq!(operations(&root, &batch(json!([args])), None).unwrap(), vec![FileOperation::ReadSources]);
        }
        for (id, path) in [("sketch.export_svg", "profile.svg"), ("frame.export_cope_dxf", "cope.dxf")] {
            let args = json!({"command":id,"params":{"path":path}});
            assert_eq!(operations(&root, &batch(json!([args])), None).unwrap(), vec![FileOperation::Write(path.into())]);
        }
        // Feature data is not another executable step.
        let feature = batch(json!([{"command":"timeline.add","params":{"feature":{"command":"file.save","params":{"path":"fake.solidcraft"}}}}]));
        assert!(operations(&root, &feature, None).unwrap().is_empty());
    }

    #[test]
    fn only_proven_open_or_save_refreshes_the_current_model_base() {
        let root = std::env::temp_dir();
        let status = json!({"current_file":root.join("part.solidcraft")});
        assert!(refreshes_current(&[FileOperation::Open("part.solidcraft".into())], &status, &root));
        assert!(refreshes_current(&[FileOperation::Save("part.solidcraft".into()), FileOperation::Write("picture.png".into())], &status, &root));
        assert!(!refreshes_current(&[FileOperation::Write("picture.png".into())], &status, &root));
        assert!(!refreshes_current(&[FileOperation::Open("part.solidcraft".into()), FileOperation::Write("part.solidcraft".into())], &status, &root));
        let mut model =
            ModelStatus { current_file: Some("old.solidcraft".into()), loaded_revision: Some("old-revision".into()), ..Default::default() };
        model.update(&root, &status, false);
        assert_eq!(model.current_file.as_deref(), Some("part.solidcraft"));
        assert_eq!(model.loaded_revision, None);
    }
    #[test]
    fn bom_outputs_have_individual_revisions_and_weld_sources_share_the_read_gate() {
        let root = std::env::temp_dir();
        let call = |params| json!({"params":{"name":"execute","arguments":{"command":"assembly.bom","params":params}}});
        assert!(operations(&root, &call(json!({})), None).unwrap().is_empty());
        let expected = vec![FileOperation::Write("Public/bom.csv".into())];
        assert_eq!(operations(&root, &call(json!({"path":root.join("Public/bom.csv")})), None).unwrap(), expected);
        assert!(crate::projects::check_writes("Other", &expected).is_err());
        crate::projects::check_writes("Public", &expected).unwrap();
        let expected =
            vec![FileOperation::ReadSources, FileOperation::Write("Public/bom-welds.csv".into()), FileOperation::Write("Public/bom.output".into())];
        let csv = call(json!({"path":"Public/bom.output","welds":true,"format":"CSV"}));
        assert_eq!(operations(&root, &csv, None).unwrap(), expected);
        let json = call(json!({"path":"Public/bom.csv","welds":true,"format":"JSON"}));
        assert_eq!(operations(&root, &json, None).unwrap(), vec![FileOperation::ReadSources, FileOperation::Write("Public/bom.csv".into())]);
    }
    #[test]
    fn linked_source_reads_take_the_gate_without_blessing_existing_output_revisions() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("source.solidcraft"), b"public fixture").unwrap();
        for command in [
            "component.insert_design",
            "component.links",
            "component.relink",
            "component.update_links",
            "component.replace_with_link",
            "pointcloud.insert",
            "render.hdr.inspect",
            "render.settings.capture_hdr",
            "render.surface.import",
            "render.preflight",
            "render.start",
            "render.batch",
            "render.status",
            "inspect.compare_picture",
        ] {
            let call = json!({"params":{"name":"execute","arguments":{"command":command,"params":{"path":root.join("source.solidcraft")}}}});
            assert_eq!(operations(&root, &call, None).unwrap(), vec![FileOperation::ReadSources]);
        }
        assert!(
            check_revisions(
                &root,
                &ModelStatus::default(),
                &[FileOperation::ReadSources, FileOperation::Write("source.solidcraft".into())],
                &Value::Null
            )
            .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
