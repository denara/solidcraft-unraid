//! Client file parameters are relative to the persistent files directory.
//! Geometry paths (arrays or scalar curve names) are passed through unchanged.
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

pub(crate) const DRAWING_TEMPLATE_EXT: &str = "scdwgt";
pub(crate) const VARIANT_EXPORT_PATHS: &str = "/export/paths";

pub fn resolve(root: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name.len() > 1024 || name.contains(['\\', ':', '\0']) {
        return Err("file path must be a relative path inside the files directory".into());
    }
    // Engine replies expose their resolved path; accept that same path on reopen,
    // but never accept an absolute path outside the workspace.
    let path = Path::new(name);
    let relative = if path.is_absolute() { path.strip_prefix(root).map_err(|_| "file path is outside the files directory")? } else { path };
    if relative.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err("absolute paths and parent traversal are not allowed".into());
    }
    if relative.to_str().is_none_or(|name| !crate::workspace_files::visible_name(name)) {
        return Err("hidden, temporary and reserved file names are not allowed".into());
    }
    let mut out = root.to_path_buf();
    for component in relative.components() {
        out.push(component.as_os_str());
        match std::fs::symlink_metadata(&out) {
            Ok(meta) if meta.file_type().is_symlink() => return Err("symlinks are not allowed in file paths".into()),
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(out)
}

fn file_fields(root: &Path, value: &mut Value) -> Result<(), String> {
    if let Value::Object(object) = value {
        for key in ["path", "dir", "font_path"] {
            if let Some(item) = object.get_mut(key)
                && let Some(name) = item.as_str()
            {
                *item = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
            }
        }
    }
    Ok(())
}

/// Resolve file operands that are specific to one command.
fn file_operand(root: &Path, value: &mut Value, key: &str) -> Result<(), String> {
    if let Some(reference) = value.get_mut(key)
        && let Some(name) = reference.as_str()
    {
        *reference = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
    }
    Ok(())
}

/// A file-backed frame profile can also be supplied when redefining a member.
pub(crate) fn frame_profile_operand(command: &str, params: &Value) -> Option<&'static str> {
    match command {
        "frame.member" => Some("/profile_file"),
        "timeline.redefine" if params.get("command").and_then(Value::as_str).is_some_and(|id| id.trim().eq_ignore_ascii_case("frame.member")) => {
            Some("/params/profile_file")
        }
        _ => None,
    }
}

/// Renderer inputs may nest file sources in environments, textures and typed jobs.
fn render_file_fields(root: &Path, value: &mut Value, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("render arguments are nested too deeply".into());
    }
    if let Value::Object(object) = value {
        for key in ["path", "dir", "font_path"] {
            if let Some(item) = object.get_mut(key)
                && let Some(name) = item.as_str()
            {
                if key == "path"
                    && let Some(builtin) = name.strip_prefix("builtin://")
                {
                    // A closed registry lookup never opens a filesystem path.
                    if builtin.is_empty() || builtin.len() > 256 || builtin.chars().any(|c| !c.is_ascii_alphanumeric() && !"/_-".contains(c)) {
                        return Err("invalid built-in render resource identifier".into());
                    }
                } else {
                    *item = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
                }
            }
        }
    }
    match value {
        Value::Object(object) => {
            for child in object.values_mut() {
                render_file_fields(root, child, depth + 1)?;
            }
        }
        Value::Array(array) => {
            for child in array {
                render_file_fields(root, child, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn check_open(args: &Value) -> Result<(), String> {
    if let Some(ext) = args.get("path").and_then(Value::as_str).and_then(|name| Path::new(name).extension()).and_then(|ext| ext.to_str()) {
        if ["kicad_pcb", "kicad_pro"].iter().any(|kind| ext.eq_ignore_ascii_case(kind)) {
            return Err("KiCad opens can load external component files; import a STEP export through the network gateway".into());
        }
        if ext.eq_ignore_ascii_case("scdwg") {
            return Err(
                "standalone drawing opens can load a linked design and write a secondary file; use an embedded drawing through the network gateway"
                    .into(),
            );
        }
    }
    Ok(())
}

fn check_save(args: &Value) -> Result<(), String> {
    if args.get("sign").and_then(Value::as_bool) == Some(true) || args.get("signing_key").is_some_and(|key| !key.is_null()) {
        return Err("signing with local keys is unavailable through the network gateway".into());
    }
    if args.get("create_folders").and_then(Value::as_bool) == Some(true) {
        return Err("create the project folder in Workspace before saving through the network gateway".into());
    }
    Ok(())
}

/// A network save can only write the design and its existing owned backup. In
/// particular, omitting the field would use the saved design's export preference.
fn disable_save_side_exports(args: &mut Value) -> Result<(), String> {
    if args.is_null() {
        *args = Value::Object(Default::default());
    }
    let args = args.as_object_mut().ok_or("save parameters must be an object")?;
    if let Some(value) = args.get("also_export")
        && !value.is_null()
        && !value.as_array().is_some_and(Vec::is_empty)
    {
        return Err("automatic side exports are unavailable through the network gateway; export to explicit project paths".into());
    }
    args.insert("also_export".into(), Value::Array(Vec::new()));
    Ok(())
}

fn prepare_save_command(args: &mut Value) -> Result<(), String> {
    if matches!(args.get("command").and_then(Value::as_str), Some("file.save" | "file.save_as")) {
        let params = args.as_object_mut().ok_or("a save needs command arguments")?.entry("params").or_insert(Value::Null);
        disable_save_side_exports(params)?;
    }
    Ok(())
}

pub(crate) fn is_desktop_assistant_tool(name: &str) -> bool {
    name.starts_with("assistant_")
}

pub(crate) fn is_unavailable_conjure_tool(name: &str) -> bool {
    matches!(name, "conjure_mode" | "finalize_part" | "restore_checkpoint")
}

pub fn prepare_tool(root: &Path, tool: &str, value: &mut Value) -> Result<(), String> {
    if value.get("document").is_some_and(|id| !id.is_null()) {
        return Err("desktop document targeting is unavailable through the network gateway".into());
    }
    match tool {
        "crash_reports" => Err("shared desktop crash reports are unavailable through the network gateway".into()),
        "run_script" => Err("script outputs cannot be preflighted through the network gateway; use an inline batch".into()),
        name if is_unavailable_conjure_tool(name) => {
            Err("this Conjure tool is unavailable through the network gateway; use explicit CAD commands".into())
        }
        name if is_desktop_assistant_tool(name) => Err("desktop assistant tools are unavailable through the network gateway".into()),
        name if name.contains('.') => Err("dynamic plugin tools are unavailable through the network gateway; use execute for engine commands".into()),
        "open" => {
            check_open(value)?;
            file_fields(root, value)
        }
        "save" => {
            check_save(value)?;
            disable_save_side_exports(value)?;
            file_fields(root, value)
        }
        "export" | "screenshot" => file_fields(root, value),
        "compare_picture" => file_operand(root, value, "reference"),
        "call_command" => {
            let id = value.get("id").and_then(Value::as_str).filter(|id| id.contains('.')).ok_or("call_command needs an engine command id")?;
            let mut command = serde_json::json!({"command": id.trim().to_ascii_lowercase()});
            if let Some(params) = value.get_mut("params") {
                command["params"] = params.take();
            }
            prepare_save_command(&mut command)?;
            commands(root, &mut command, 0)?;
            value["id"] = command["command"].take();
            if let Some(params) = command.get_mut("params") {
                value["params"] = params.take();
            }
            Ok(())
        }
        "execute" => {
            if let Some(command) = value.get_mut("command")
                && let Some(id) = command.as_str().filter(|id| id.contains('.'))
            {
                *command = Value::String(id.trim().to_ascii_lowercase());
            }
            prepare_save_command(value)?;
            commands(root, value, 0)
        }
        "batch" => {
            // The stdio worker can read steps from disk, where the gateway cannot
            // preflight the exact paths, revisions and leases of each operation.
            if value.get("path").is_some() {
                return Err("batch scripts on disk are unavailable through the network gateway; send the commands inline".into());
            }
            // The MCP worker accepts `id` as a batch-step alias for `command`.
            // Normalize only actual steps, never arbitrary geometry/feature IDs.
            if let Some(steps) = value.get_mut("commands").and_then(Value::as_array_mut) {
                if steps.len() > 1000 {
                    return Err("too many batch commands".into());
                }
                for step in steps {
                    normalize_batch_step(step)?;
                    prepare_save_command(step)?;
                }
            }
            commands(root, value, 0)
        }
        _ => Ok(()),
    }
}

/// Normalize the worker's tool aliases before confinement and revision preflight.
/// Only actual batch steps are changed; geometry/feature IDs remain data.
fn normalize_batch_step(step: &mut Value) -> Result<(), String> {
    let Some(object) = step.as_object_mut() else { return Ok(()) };
    let Some(command) = object.get("command").or_else(|| object.get("id")).and_then(Value::as_str).map(str::to_owned) else { return Ok(()) };
    let args = object.get("params").cloned().unwrap_or(Value::Null);
    let (mapped, params) = match command.trim() {
        "crash_reports" => return Err("shared desktop crash reports are unavailable through the network gateway".into()),
        "run_script" => return Err("script outputs cannot be preflighted through the network gateway; use an inline batch".into()),
        name if is_unavailable_conjure_tool(name) => {
            return Err("this Conjure tool is unavailable through the network gateway; use explicit CAD commands".into());
        }
        "execute" | "call_command" => {
            let field = if command == "execute" { "command" } else { "id" };
            let inner = args.get(field).and_then(Value::as_str).ok_or("a batch command step needs an engine command id")?;
            if !inner.contains('.') {
                return Err("a batch command step needs an engine command, not a tool alias".into());
            }
            (inner, args.get("params").filter(|p| p.is_object()).cloned().unwrap_or_else(|| serde_json::json!({})))
        }
        "compare_picture" => {
            let keys = ["reference", "view", "camera", "bodies", "crop_px", "crop_fraction", "fit", "rows"];
            let mut params: serde_json::Map<String, Value> =
                keys.iter().filter_map(|key| args.get(*key).cloned().map(|value| ((*key).to_owned(), value))).collect();
            params.insert("overlay".into(), Value::Bool(false));
            ("inspect.compare_picture", Value::Object(params))
        }
        "save" | "open" | "export" | "new_design" => {
            let (mapped, keys): (&str, &[&str]) = match command.as_str() {
                "save" => {
                    check_save(&args)?;
                    ("file.save", &["path", "format", "cache", "overwrite", "also_export"])
                }
                "open" => ("doc.open", &["path", "new_tab", "up", "names", "geometry"]),
                "export" => (
                    "file.export",
                    &[
                        "path",
                        "format",
                        "bodies",
                        "instance_suffix",
                        "mesh_prefix",
                        "effort",
                        "velocity",
                        "images",
                        "name",
                        "static",
                        "model_uris",
                        "lay_on_print_faces",
                    ],
                ),
                _ => ("file.new", &["name", "new_tab"]),
            };
            let params = keys.iter().filter_map(|key| args.get(*key).cloned().map(|value| ((*key).to_owned(), value))).collect();
            (mapped, Value::Object(params))
        }
        _ => (command.as_str(), args),
    };
    object.insert("command".into(), Value::String(if mapped.contains('.') { mapped.trim().to_ascii_lowercase() } else { mapped.to_owned() }));
    object.insert("params".into(), params);
    Ok(())
}

fn commands(root: &Path, value: &mut Value, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("tool arguments are nested too deeply".into());
    }
    match value {
        Value::Object(object) => {
            // Recovery metadata can refer to arbitrary original file paths. Network clients
            // use explicit open/save instead; desktop recovery remains unchanged.
            if object.get("command").and_then(Value::as_str).is_some_and(|c| c.starts_with("doc.recover") || c.starts_with("diagnostics.crash")) {
                return Err("desktop recovery commands are unavailable through the network gateway; use open/save".into());
            }
            // Plugins can inspect private packages, install files or dispatch commands outside this gate.
            // The import cache is also internal to the worker, not a user project.
            if object.get("command").and_then(Value::as_str).is_some_and(|command| {
                command.get(..7).is_some_and(|prefix| prefix.eq_ignore_ascii_case("plugin."))
                    || command.starts_with("storage.")
                    || command.eq_ignore_ascii_case("file.import_cache_clear")
            }) {
                return Err("plugins and import-cache administration are unavailable through the network gateway".into());
            }
            match object.get("command").and_then(Value::as_str) {
                Some(id) if id == "file.gpg_keys" || id.starts_with("settings.profile.") => {
                    return Err("desktop signing keys and settings profiles are unavailable through the network gateway".into());
                }
                Some(id) if id.eq_ignore_ascii_case("diagnostics.report_issue") || id.eq_ignore_ascii_case("diagnostics.report_issue_status") => {
                    return Err("desktop issue reporting is unavailable through the network gateway".into());
                }
                Some(id) if id.starts_with("library.") || id.starts_with("weld.library.") => {
                    // Local library places, copies and inventory operate outside the project gate.
                    return Err("desktop library commands are unavailable through the network gateway".into());
                }
                Some("file.list" | "file.copy" | "file.move" | "file.trash" | "file.import" | "file.insert_gerber" | "file.gerber_files") => {
                    // Library changes carry their own file effects; Gerber scans sibling files and plugin imports dispatch outside this gate.
                    return Err("desktop file-library and import commands are unavailable through the network gateway".into());
                }
                Some("file.locks") => {
                    return Err("desktop file lock administration is unavailable through the network gateway".into());
                }
                Some(id) if id.starts_with("generator.") || id == "file.save_all" => {
                    return Err(
                        "desktop generators and automatic saves are unavailable through the network gateway; use an explicit project file".into()
                    );
                }
                Some("drawing.open_file" | "drawing.save_file") => {
                    // Standalone drawings attach a second file to ordinary later design saves.
                    return Err("standalone drawing commands are unavailable through the network gateway; use an embedded drawing".into());
                }
                Some("drawing.template.import") => {
                    // This command writes a standalone .scdwg, including from a legacy .json path.
                    // Workspace templates use .scdwgt, never an externally linked standalone drawing.
                    return Err("standalone drawing-template import is unavailable through the network gateway".into());
                }
                Some("component.save_part" | "component.split_all") => {
                    // These commands can derive file names from the open design/components.
                    return Err(
                        "implicit part-file output is unavailable through the network gateway; use component.extract with an explicit project path"
                            .into(),
                    );
                }
                Some(id) if id.starts_with("markup.") => {
                    // A set can create or change a sidecar, lock and attached pictures beyond its design.
                    return Err("review markup sidecars are unavailable through the network gateway".into());
                }
                Some("file.split_step") => {
                    // The split creates a generated set of output files which cannot be revision-checked in advance.
                    return Err("multi-file STEP splitting is unavailable through the network gateway".into());
                }
                Some("file.export_parts") => {
                    // Parts supply the names, so the gateway cannot preflight each destination and revision.
                    return Err("multi-file STEP part export is unavailable through the network gateway; export to an explicit project path".into());
                }
                Some("doc.open") => check_open(object.get("params").unwrap_or(&Value::Null))?,
                Some("file.save" | "file.save_as" | "file.package") => check_save(object.get("params").unwrap_or(&Value::Null))?,
                _ => {}
            }
            // Reload resolves a persisted locator from the design, not an explicit
            // project-relative path that the gateway can preflight.
            if object.get("command").and_then(Value::as_str) == Some("pointcloud.reload") {
                return Err(
                    "reloading a stored point-cloud path is unavailable through the network gateway; insert the project-relative source explicitly"
                        .into(),
                );
            }
            if object.get("command").and_then(Value::as_str) == Some("sketch.text")
                && let Some(font) = object.get_mut("params").and_then(|p| p.get_mut("font"))
                && let Some(name) = font.as_str()
            {
                let name = name.trim();
                let lower = name.to_ascii_lowercase();
                if name.contains(['/', '\\']) || [".ttf", ".otf", ".ttc", ".otc"].iter().any(|ext| lower.ends_with(ext)) {
                    if name.contains(['%', '~']) {
                        return Err("font path expansion is unavailable through the network gateway".into());
                    }
                    *font = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
                }
            }
            // Sweep/pattern paths, construction references and occurrence paths refer
            // to geometry and may be scalar strings. Decal reads a file instead.
            let geometry = object.get("command").and_then(Value::as_str).is_some_and(|c| {
                (c.starts_with("solid.") && c != "solid.decal")
                    || c.starts_with("construct.")
                    || (c.starts_with("component.")
                        && !matches!(c, "component.insert_design" | "component.relink" | "component.extract" | "component.replace_with_link"))
                    || c.starts_with("occurrence.")
            });
            let file_key = match object.get("command").and_then(Value::as_str) {
                Some("inspect.compare_picture") => Some("reference"),
                Some("file.verify_export") => Some("design"),
                Some("sketch.replace" | "drawing.image.add" | "drawing.title_block.logo") => Some("file"),
                Some("drawing.create") => Some("source"),
                Some("sheet.export_dxf") => Some("profile"),
                Some("motion.simulate" | "motion.load_case" | "motion.motor_check") => Some("output_path"),
                _ => None,
            };
            let command = object.get("command").and_then(Value::as_str);
            let picture = command == Some("inspect.compare_picture");
            let convert_stl = command == Some("file.stl_to_step");
            let variants = command == Some("inspect.parameter_variants");
            let template = matches!(object.get("command").and_then(Value::as_str), Some("drawing.create" | "drawing.template.apply"));
            let render = object.get("command").and_then(Value::as_str).is_some_and(|id| id.starts_with("render."));
            let profile = object.get("command").and_then(Value::as_str) == Some("diagnostics.profile");
            let frame_profile = command.zip(object.get("params")).and_then(|(id, params)| frame_profile_operand(id, params));
            if !geometry
                && object.get("command").is_some()
                && let Some(params) = object.get_mut("params")
            {
                if render {
                    render_file_fields(root, params, 0)?;
                } else {
                    file_fields(root, params)?;
                    if let Some(key) = file_key {
                        file_operand(root, params, key)?;
                    }
                    if let Some(source) = frame_profile.and_then(|pointer| params.pointer_mut(pointer)) {
                        file_operand(root, source, "path")?;
                    }
                    if picture {
                        file_operand(root, params, "overlay")?;
                    }
                    if convert_stl {
                        file_operand(root, params, "input")?;
                        file_operand(root, params, "output")?;
                    }
                    if variants && let Some(paths) = params.pointer_mut(VARIANT_EXPORT_PATHS).and_then(Value::as_array_mut) {
                        if paths.len() > 2 {
                            return Err("parameter variants can export at most two mesh files".into());
                        }
                        for item in paths {
                            if let Some(name) = item.as_str() {
                                *item = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
                            }
                        }
                    }
                    if template
                        && params.get("template").and_then(Value::as_str).is_some_and(|value| {
                            Path::new(value)
                                .extension()
                                .is_some_and(|ext| ["json", "scdwg", DRAWING_TEMPLATE_EXT].iter().any(|kind| ext.eq_ignore_ascii_case(kind)))
                        })
                    {
                        file_operand(root, params, "template")?;
                    }
                    if profile
                        && let Some(trace) = params.get_mut("trace")
                        && let Some(name) = trace.as_str()
                    {
                        *trace = Value::String(resolve(root, name)?.to_string_lossy().into_owned());
                    }
                }
            }
            for item in object.values_mut() {
                commands(root, item, depth + 1)?;
            }
        }
        Value::Array(array) => {
            for item in array {
                commands(root, item, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn new_motion_and_variant_outputs_use_project_paths() {
        let root = std::env::temp_dir();
        let mut motor = json!({"id":"motion.motor_check","params":{"output_path":"results/motor.csv"}});
        prepare_tool(&root, "call_command", &mut motor).unwrap();
        assert_eq!(motor["params"]["output_path"], json!(root.join("results/motor.csv")));
        let params = json!({"export":{"variant":"Wide","paths":["out/shape.stl","out/shape.3mf"]}});
        let mut batch = json!({"commands":[{"id":"inspect.parameter_variants","params":params}]});
        prepare_tool(&root, "batch", &mut batch).unwrap();
        assert_eq!(batch["commands"][0]["params"]["export"]["paths"], json!([root.join("out/shape.stl"), root.join("out/shape.3mf")]));
        batch["commands"][0]["params"]["export"]["paths"][1] = json!("../shape.3mf");
        assert!(prepare_tool(&root, "batch", &mut batch).is_err());
    }

    #[test]
    fn frame_profile_sources_use_project_relative_paths() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let expected = root.join("profiles/section.dxf");
        let mut inspect = json!({"command":"frame.profile_file.inspect","params":{"path":"profiles/section.dxf"}});
        prepare_tool(&root, "execute", &mut inspect).unwrap();
        assert_eq!(inspect["params"]["path"], expected.to_string_lossy().as_ref());

        let mut member = json!({"id":"frame.member","params":{"profile_file":{"path":"profiles/section.dxf","format":"dxf"}}});
        prepare_tool(&root, "call_command", &mut member).unwrap();
        assert_eq!(member["params"]["profile_file"]["path"], expected.to_string_lossy().as_ref());
        assert_eq!(member["params"]["profile_file"]["format"], "dxf");

        let mut redefine = json!({"commands":[{"id":"timeline.redefine","params":{
            "command":" Frame.Member ", "params":{"profile_file":{"path":"profiles/section.dxf"}}
        }}]});
        prepare_tool(&root, "batch", &mut redefine).unwrap();
        let source = &mut redefine["commands"][0]["params"]["params"]["profile_file"];
        assert_eq!(source["path"], expected.to_string_lossy().as_ref());
        source["path"] = json!("../section.dxf");
        assert!(prepare_tool(&root, "batch", &mut redefine).is_err());
    }

    #[test]
    fn picture_references_are_confined_for_direct_execute_and_batch_calls() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        for reference in ["refs/Schablone-ä.png", "../secret.png", "/etc/passwd", ".hidden.png", "image.png.bak", "C:\\secret.png"] {
            let valid = reference.starts_with("refs/");
            let mut direct = json!({"reference":reference});
            assert_eq!(prepare_tool(&root, "compare_picture", &mut direct).is_ok(), valid);
            let mut execute = json!({"command":"inspect.compare_picture","params":{"reference":reference}});
            assert_eq!(prepare_tool(&root, "execute", &mut execute).is_ok(), valid);
            for alias in ["compare_picture", "inspect.compare_picture"] {
                let mut batch = json!({"commands":[{"id":alias,"params":{"reference":reference}}]});
                assert_eq!(prepare_tool(&root, "batch", &mut batch).is_ok(), valid);
                if valid {
                    assert_eq!(batch["commands"][0]["params"]["reference"], json!(root.join(reference)));
                    assert_eq!(batch["commands"][0]["command"], "inspect.compare_picture");
                    if alias == "compare_picture" {
                        assert_eq!(batch["commands"][0]["params"]["overlay"], false);
                    }
                }
            }
        }
        for path in ["refs/overlay.png", "../overlay.png", ".hidden.png"] {
            let args = json!({"command":"inspect.compare_picture","params":{"reference":"refs/input.png","overlay":path}});
            let mut direct = args.clone();
            let mut batch = json!({"commands":[{"id":"execute","params":args}]});
            let valid = path.starts_with("refs/");
            assert_eq!(prepare_tool(&root, "execute", &mut direct).is_ok(), valid);
            assert_eq!(prepare_tool(&root, "batch", &mut batch).is_ok(), valid);
            if valid {
                assert_eq!(direct["params"]["overlay"], json!(root.join(path)));
                assert_eq!(batch["commands"][0]["params"]["overlay"], json!(root.join(path)));
            }
        }
        let mut geometry = json!({"command":"construct.plane.tangent","params":{"reference":"XY"}});
        prepare_tool(&root, "execute", &mut geometry).unwrap();
        assert_eq!(geometry["params"]["reference"], "XY");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/passwd", root.join("linked.png")).unwrap();
            assert!(prepare_tool(&root, "compare_picture", &mut json!({"reference":"linked.png"})).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn replacement_sketch_sources_are_confined_in_direct_and_batch_calls() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/passwd", root.join("linked.sc")).unwrap();
        for (file, valid) in [
            ("Sketches/Source.sc", true),
            ("../source.sc", false),
            ("/etc/passwd", false),
            (".hidden.sc", false),
            #[cfg(unix)]
            ("linked.sc", false),
        ] {
            let params = json!({"from":"Template","file":file});
            let mut direct = json!({"command":"sketch.replace","params":params});
            assert_eq!(prepare_tool(&root, "execute", &mut direct).is_ok(), valid);
            let mut batch = json!({"commands":[{"id":"execute","params":{"command":"sketch.replace","params":params}}]});
            assert_eq!(prepare_tool(&root, "batch", &mut batch).is_ok(), valid);
            if valid {
                assert_eq!(direct["params"]["file"], json!(root.join(file)));
                assert_eq!(batch["commands"][0]["params"]["file"], direct["params"]["file"]);
            }
        }
        let mut local = json!({"command":"sketch.replace","params":{"from":"Template"}});
        prepare_tool(&root, "execute", &mut local).unwrap();
        assert!(local["params"].get("file").is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_traversal_and_rewrites_nested_file_calls() {
        let root = std::env::temp_dir();
        for path in ["../secret", "/etc/passwd", "C:\\secret", "foo/../../secret", "", "a\\b", "x\0y"] {
            assert!(resolve(&root, path).is_err(), "{path:?}");
        }
        let mut batch = json!({"commands":[{"command":"file.save","params":{"path":"part.solvecraft"}},
            {"command":"component.activate","params":{"path":[1,2]}}]});
        prepare_tool(&root, "batch", &mut batch).unwrap();
        assert_eq!(batch["commands"][0]["params"]["path"], root.join("part.solvecraft").to_string_lossy().as_ref());
        assert_eq!(batch["commands"][1]["params"]["path"], json!([1, 2]));
        assert!(prepare_tool(&root, "execute", &mut json!({"command":"doc.recover"})).is_err());
        let mut geometry = json!({"command":"solid.pattern.path","params":{"path":"l1"}});
        prepare_tool(&root, "execute", &mut geometry).unwrap();
        assert_eq!(geometry["params"]["path"], "l1");
        assert!(prepare_tool(&root, "screenshot", &mut json!({"path":"../escape","command":"solid.sweep"})).is_err());
        assert!(prepare_tool(&root, "execute", &mut json!({"command":"file.save","params":{"path":"../escape","command":"solid.sweep"}})).is_err());
    }

    #[test]
    fn drawing_file_operands_stay_in_the_project_in_direct_and_batched_calls() {
        let root = std::env::temp_dir();
        for (command, key, file) in [
            ("drawing.create", "source", "part.sc"),
            ("drawing.create", "template", "layout.JSON"),
            ("drawing.template.apply", "template", "layout.json"),
            ("drawing.image.add", "file", "picture.png"),
            ("drawing.title_block.logo", "file", "logo.jpg"),
            ("drawing.template.save", "path", "layout.json"),
            ("drawing.export", "path", "sheet.svg"),
        ] {
            let mut confined = json!({"command":command,"params":{(key):file}});
            prepare_tool(&root, "execute", &mut confined).unwrap();
            assert_eq!(confined["params"][key], root.join(file).to_string_lossy().as_ref());
            let escaped = json!({"command":command,"params":{(key):format!("../{file}")}});
            assert!(prepare_tool(&root, "execute", &mut escaped.clone()).is_err(), "{command}");
            assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"command":"execute","params":escaped}]})).is_err(), "{command}");
        }
        for command in ["drawing.create", "drawing.template.apply"] {
            let mut direct = json!({"command":command,"params":{"template":"project/Logo.SCDWG"}});
            prepare_tool(&root, "execute", &mut direct).unwrap();
            assert_eq!(direct["params"]["template"], json!(root.join("project/Logo.SCDWG")));
            let mut batch = json!({"commands":[{"command":command,"params":{"template":"../outside.scdwg"}}]});
            assert!(prepare_tool(&root, "batch", &mut batch).is_err());
        }
        let mut builtin = json!({"command":"drawing.create","params":{"template":"iso-a3-part"}});
        prepare_tool(&root, "execute", &mut builtin).unwrap();
        assert_eq!(builtin["params"]["template"], "iso-a3-part");
        assert!(prepare_tool(&root, "local-plugin.example", &mut json!({})).is_err());
    }

    #[test]
    fn native_template_files_stay_inside_the_project() {
        let root = std::env::temp_dir();
        for command in ["drawing.create", "drawing.template.apply"] {
            let mut direct = json!({"command":command,"params":{"template":"Public/template.SCDWGT"}});
            prepare_tool(&root, "execute", &mut direct).unwrap();
            assert_eq!(direct["params"]["template"], json!(root.join("Public/template.SCDWGT")));
            let mut batch = json!({"commands":[{"id":command,"params":{"template":"Public/template.scdwgt"}}]});
            prepare_tool(&root, "batch", &mut batch).unwrap();
            assert_eq!(batch["commands"][0]["params"]["template"], json!(root.join("Public/template.scdwgt")));
        }
    }

    #[test]
    fn confines_new_font_paths_and_disallows_shared_crash_reports() {
        let root = std::env::temp_dir();
        for name in ["../secret.ttf", "/etc/passwd", "%HOME%/font.ttf", "~/font.otf", "C:\\font.ttf"] {
            assert!(prepare_tool(&root, "execute", &mut json!({"command":"sketch.text","params":{"font":name}})).is_err());
        }
        let mut text = json!({"command":"sketch.text","params":{"font":"fonts/part.ttf"}});
        prepare_tool(&root, "execute", &mut text).unwrap();
        assert_eq!(text["params"]["font"], root.join("fonts/part.ttf").to_string_lossy().as_ref());
        let mut family = json!({"command":"sketch.text","params":{"font":"Liberation Sans"}});
        prepare_tool(&root, "execute", &mut family).unwrap();
        assert_eq!(family["params"]["font"], "Liberation Sans");
        assert!(prepare_tool(&root, "crash_reports", &mut json!({})).is_err());
        assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"command":"diagnostics.crash_reports.clear"}]})).is_err());
        assert!(prepare_tool(&root, "execute", &mut json!({"command":"component.insert_design","params":{"path":"/etc/passwd"}})).is_err());
        let mut link = json!({"command":"component.insert_design","params":{"path":"part.solidcraft"}});
        prepare_tool(&root, "execute", &mut link).unwrap();
        assert_eq!(link["params"]["path"], root.join("part.solidcraft").to_string_lossy().as_ref());
    }

    #[test]
    fn confines_both_export_provenance_inputs_in_direct_and_batched_calls() {
        let root = std::env::temp_dir();
        let mut direct = json!({"command":"file.verify_export","params":{"path":"Public/part.step","design":"Public/part.sc"}});
        prepare_tool(&root, "execute", &mut direct).unwrap();
        assert_eq!(direct["params"]["path"], json!(root.join("Public/part.step")));
        assert_eq!(direct["params"]["design"], json!(root.join("Public/part.sc")));

        let mut batch = json!({"commands":[{"id":"file.verify_export","params":{"path":"Public/part.step","design":"Public/part.sc"}}]});
        prepare_tool(&root, "batch", &mut batch).unwrap();
        assert_eq!(batch["commands"][0]["params"]["design"], json!(root.join("Public/part.sc")));
    }

    #[test]
    fn batch_aliases_get_the_same_path_and_recovery_checks() {
        let root = std::env::temp_dir();
        let mut save = json!({"commands":[{"id":"file.save","params":{"path":"part.solidcraft"}}]});
        prepare_tool(&root, "batch", &mut save).unwrap();
        assert_eq!(save["commands"][0]["command"], "file.save");
        assert_eq!(save["commands"][0]["params"]["path"], root.join("part.solidcraft").to_string_lossy().as_ref());
        for alias in ["save", "file.save"] {
            let mut overwrite = json!({"commands":[{"id":alias,"params":{"path":"part.sc","overwrite":true}}]});
            prepare_tool(&root, "batch", &mut overwrite).unwrap();
            assert_eq!(overwrite["commands"][0]["params"]["overwrite"], true);
            assert_eq!(overwrite["commands"][0]["params"]["path"], json!(root.join("part.sc")));
        }
        for (command, params) in [("doc.recover", json!({})), ("file.save", json!({"path":"../escape.solidcraft"}))] {
            assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"id":command,"params":params}]})).is_err());
        }
        // A string feature ID nested in data must not turn into a command.
        let mut data = json!({"commands":[{"command":"timeline.add","params":{"feature":{"id":"file.save"}}}]});
        prepare_tool(&root, "batch", &mut data).unwrap();
        assert!(data["commands"][0]["params"]["feature"].get("command").is_none());
    }

    #[test]
    fn every_network_save_route_overrides_inherited_side_exports() {
        let root = std::env::temp_dir();
        for (tool, mut args, field) in [
            ("save", json!({"overwrite":true}), "/also_export"),
            ("execute", json!({"command":"FILE.SAVE"}), "/params/also_export"),
            ("call_command", json!({"id":"file.save"}), "/params/also_export"),
            ("execute", json!({"command":"file.save_as","params":{"path":"part.sc"}}), "/params/also_export"),
            ("batch", json!({"commands":[{"id":"save"}]}), "/commands/0/params/also_export"),
            ("batch", json!({"commands":[{"id":"execute","params":{"command":"file.save_as"}}]}), "/commands/0/params/also_export"),
            ("batch", json!({"commands":[{"id":"call_command","params":{"id":"file.save"}}]}), "/commands/0/params/also_export"),
        ] {
            prepare_tool(&root, tool, &mut args).unwrap();
            assert_eq!(args.pointer(field), Some(&json!([])), "{tool}");
        }
        for (tool, mut args) in [
            ("save", json!({"also_export":["step"]})),
            ("execute", json!({"command":"file.save","params":{"also_export":["stl"]}})),
            ("call_command", json!({"id":"file.save_as","params":{"also_export":["step"]}})),
            ("batch", json!({"commands":[{"id":"save","params":{"also_export":["3mf"]}}]})),
            ("batch", json!({"commands":[{"id":"execute","params":{"command":"file.save_as","params":{"also_export":["step"]}}}]})),
            ("batch", json!({"commands":[{"id":"call_command","params":{"id":"file.save","params":{"also_export":["step"]}}}]})),
        ] {
            assert!(prepare_tool(&root, tool, &mut args).unwrap_err().contains("automatic side exports"), "{tool}");
        }
    }

    #[test]
    fn hidden_temporary_and_backup_names_are_reserved() {
        let root = std::env::temp_dir();
        for name in [".private", "folder/.private", "part.tmp", "part.part", "part.upload", "part.solidcraft~", "part.solidcraft.bak", "part.BAK"] {
            assert!(resolve(&root, name).is_err(), "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_files_and_directories() {
        let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink("/tmp", root.join("escape")).unwrap();
        assert!(resolve(&root, "escape/file").is_err());
        std::fs::remove_file(root.join("escape")).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    fn upstream_relink_uses_a_confined_file_path_instead_of_a_geometry_path() {
        let root = std::env::temp_dir();
        let mut call = json!({"command":"component.relink","params":{"component":"Part","path":"parts/source.solidcraft"}});
        commands(&root, &mut call, 0).unwrap();
        assert_eq!(call["params"]["path"], json!(root.join("parts/source.solidcraft")));
        let mut escape = json!({"command":"component.relink","params":{"component":"Part","path":"../secret.solidcraft"}});
        assert!(commands(&root, &mut escape, 0).is_err());
    }
    #[test]
    fn sheet_profile_and_stl_conversion_resolve_project_file_operands() {
        let root = std::env::temp_dir();
        let mut dxf = json!({"command":"sheet.export_dxf","params":{"profile":"profiles/cutter.json"}});
        prepare_tool(&root, "execute", &mut dxf).unwrap();
        assert_eq!(dxf["params"]["profile"], json!(root.join("profiles/cutter.json")));
        let mut inline = json!({"command":"sheet.export_dxf","params":{"profile":{"format":"solidcraft-dxf-profile"}}});
        prepare_tool(&root, "execute", &mut inline).unwrap();
        assert_eq!(inline["params"]["profile"]["format"], "solidcraft-dxf-profile");
        let mut batch = json!({"commands":[{"id":"file.stl_to_step","params":{"input":"part.stl","output":"converted.step"}}]});
        prepare_tool(&root, "batch", &mut batch).unwrap();
        assert_eq!(batch["commands"][0]["params"]["input"], json!(root.join("part.stl")));
        assert_eq!(batch["commands"][0]["params"]["output"], json!(root.join("converted.step")));
    }

    #[test]
    fn standalone_drawing_files_and_derived_outputs_require_a_desktop_host() {
        let root = std::env::temp_dir();
        assert!(prepare_tool(&root, "open", &mut json!({"path":"Public/sheet.SCDWG","from_workspace":true})).is_err());
        assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"id":"open","params":{"path":"Public/sheet.scdwg"}}]})).is_err());
        for command in ["drawing.open_file", "drawing.save_file", "component.save_part", "component.split_all"] {
            let params = json!({"path":"Public/output.scdwg"});
            assert!(prepare_tool(&root, "execute", &mut json!({"command":format!(" {command} "),"params":params})).is_err());
            assert!(prepare_tool(&root, "call_command", &mut json!({"id":command,"params":params})).is_err());
            assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"id":command,"params":params}]})).is_err());
        }
        let mut template = json!({"command":"drawing.template.save","params":{"path":"Public/template.scdwg"}});
        assert!(prepare_tool(&root, "execute", &mut template).is_ok());
    }

    #[test]
    fn only_the_current_headless_document_can_be_targeted() {
        let root = std::env::temp_dir();
        assert!(prepare_tool(&root, "save", &mut json!({"path":"part.sc","document":"tab-2"})).is_err());
        assert!(prepare_tool(&root, "batch", &mut json!({"commands":[],"document":2})).is_err());
        assert!(prepare_tool(&root, "open", &mut json!({"path":"part.scprt"})).is_ok());
        assert!(prepare_tool(&root, "save", &mut json!({"path":"assembly.scasm"})).is_ok());
    }

    #[test]
    fn desktop_only_commands_are_rejected_before_dispatch() {
        let root = std::env::temp_dir();
        let script = json!({"source":"1 + 1"});
        let mut direct = script.clone();
        let mut batch = json!({"commands":[{"id":"run_script","params":script}]});
        for (tool, call) in [("run_script", &mut direct), ("batch", &mut batch)] {
            assert!(prepare_tool(&root, tool, call).unwrap_err().contains("script outputs cannot be preflighted"));
        }
        for tool in ["conjure_mode", "finalize_part", "restore_checkpoint"] {
            let mut args = json!({});
            assert!(is_unavailable_conjure_tool(tool));
            assert!(prepare_tool(&root, tool, &mut args).is_err());
            let mut batch = json!({"commands":[{"id":tool,"params":args}]});
            assert!(prepare_tool(&root, "batch", &mut batch).is_err());
        }
        for id in [
            "plugin.inspect",
            "plugin.install",
            "plugin.list",
            "PLUGIN.RUN",
            "file.import_cache_clear",
            "diagnostics.report_issue",
            "DIAGNOSTICS.REPORT_ISSUE_STATUS",
            "FILE.COPY",
            "file.list",
            "file.move",
            "file.trash",
            "file.import",
            "file.insert_gerber",
            "file.gerber_files",
            "library.places.list",
            "library.entry.copy",
            "LIBRARY.CREATE",
            "weld.library.import",
            "weld.library.export",
            "markup.list",
            "markup.add",
            "MARKUP.IMAGE",
            "markup.delete",
            "drawing.template.import",
            "FILE.EXPORT_PARTS",
            "FILE.LOCKS",
        ] {
            let params = json!({"path":"example.zip","title":"Test report","report":"test-report"});
            let mut direct = json!({"command":id,"params":params});
            let mut batch = json!({"commands":[{"id":id,"params":params}]});
            let mut wrapped = json!({"commands":[{"command":"execute","params":{"command":id,"params":params}}]});
            for (tool, call) in [("execute", &mut direct), ("batch", &mut batch), ("batch", &mut wrapped)] {
                assert!(prepare_tool(&root, tool, call).unwrap_err().contains("unavailable through the network gateway"));
            }
        }
    }

    #[test]
    fn worker_tool_aliases_receive_confinement_and_recovery_checks_before_execution() {
        let root = std::env::temp_dir();
        for (command, params) in [
            ("save", json!({"path":"../outside.solidcraft"})),
            ("open", json!({"path":"/etc/passwd"})),
            ("execute", json!({"command":"component.extract","params":{"path":"../part.solidcraft"}})),
            ("execute", json!({"command":"diagnostics.crash_reports.clear"})),
            ("crash_reports", json!({})),
            ("component.replace_with_link", json!({"path":"../part.solidcraft"})),
        ] {
            assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"command":command,"params":params}]})).is_err(), "{command}");
        }
        let mut batch = json!({"commands":[{"id":"save","params":{"path":"part.solidcraft"}},
            {"command":"execute","params":{"command":"component.extract","params":{"component":"Part","path":"extract.solidcraft"}}}]});
        prepare_tool(&root, "batch", &mut batch).unwrap();
        assert_eq!(batch["commands"][0]["command"], "file.save");
        assert_eq!(batch["commands"][0]["params"]["path"], json!(root.join("part.solidcraft")));
        assert_eq!(batch["commands"][1]["command"], "component.extract");
        assert_eq!(batch["commands"][1]["params"]["path"], json!(root.join("extract.solidcraft")));
        let mut usd = json!({"commands":[{"id":"open","params":{"path":"part.usda","geometry":"exact"}}]});
        prepare_tool(&root, "batch", &mut usd).unwrap();
        assert_eq!(usd["commands"][0]["params"]["geometry"], "exact");
    }
    #[test]
    fn only_inline_mcp_batches_are_allowed_through_the_gateway() {
        let root = std::env::temp_dir();
        for mut args in [json!({"path":"script.json"}), json!({"path":null,"commands":[]})] {
            assert!(prepare_tool(&root, "batch", &mut args).unwrap_err().contains("send the commands inline"));
        }
        let mut inline = json!({"commands":[{"id":"save","params":{"path":"safe.sc"}}]});
        prepare_tool(&root, "batch", &mut inline).unwrap();
        assert_eq!(inline["commands"][0]["params"]["path"], json!(root.join("safe.sc")));
    }

    #[test]
    fn stored_point_cloud_sources_cannot_bypass_project_paths() {
        let root = std::env::temp_dir();
        let mut direct = json!({"command":"pointcloud.reload","params":{"cloud":"scan"}});
        assert!(prepare_tool(&root, "execute", &mut direct).unwrap_err().contains("stored point-cloud path"));
        let mut batch = json!({"commands":[{"id":"execute","params":{"command":"pointcloud.reload","params":{"cloud":"scan"}}}]});
        assert!(prepare_tool(&root, "batch", &mut batch).unwrap_err().contains("stored point-cloud path"));
        let mut explicit = json!({"command":"pointcloud.insert","params":{"path":"scan.ply"}});
        prepare_tool(&root, "execute", &mut explicit).unwrap();
        assert_eq!(explicit["params"]["path"], json!(root.join("scan.ply")));
    }

    #[test]
    fn desktop_file_actions_are_refused_before_worker_dispatch() {
        let root = std::env::temp_dir();
        assert!(prepare_tool(&root, "open", &mut json!({"path":"board.KICAD_PCB"})).is_err());
        assert!(prepare_tool(&root, "save", &mut json!({"path":"part.sc","sign":true})).is_err());
        assert!(prepare_tool(&root, "save", &mut json!({"path":"part.sc","sign":false,"overwrite":true})).is_ok());

        let mut direct = json!({"command":"FILE.VERIFY","params":{"path":"part.sc"}});
        prepare_tool(&root, "execute", &mut direct).unwrap();
        assert_eq!(direct["command"], "file.verify");
        assert_eq!(direct["params"]["path"], root.join("part.sc").to_str().unwrap());
        for command in [
            json!({"command":"DOC.OPEN","params":{"path":"board.kicad_pro"}}),
            json!({"command":"FILE.GPG_KEYS"}),
            json!({"command":"SETTINGS.PROFILE.EXPORT","params":{"path":"profile.json"}}),
            json!({"command":"FILE.SAVE_AS","params":{"path":"part.sc","signing_key":"test"}}),
        ] {
            assert!(prepare_tool(&root, "execute", &mut command.clone()).is_err());
            assert!(prepare_tool(&root, "batch", &mut json!({"commands":[command]})).is_err());
        }
        assert!(prepare_tool(&root, "batch", &mut json!({"commands":[{"id":"save","params":{"path":"part.sc","sign":true}}]})).is_err());
    }

    #[test]
    fn nested_render_sources_follow_the_project_scope_in_direct_and_alias_batches() {
        let root = std::env::temp_dir();
        let mut direct = json!({"command":"render.start","params":{"environment":{"kind":"hdr","path":"sky.hdr"},
            "raytrace":{"textures":[{"path":"colour.png"}]}}});
        prepare_tool(&root, "execute", &mut direct).unwrap();
        assert_eq!(direct["params"]["environment"]["path"], json!(root.join("sky.hdr")));
        assert_eq!(direct["params"]["raytrace"]["textures"][0]["path"], json!(root.join("colour.png")));
        let mut capture = json!({"command":"render.surface.import","params":{"maps":{"base_color_srgb":{"path":"colour.png"}}}});
        prepare_tool(&root, "execute", &mut capture).unwrap();
        assert_eq!(capture["params"]["maps"]["base_color_srgb"]["path"], json!(root.join("colour.png")));
        let mut outside = json!({"commands":[{"id":"execute","params":{"command":"render.surface.import","params":{"maps":{"normal_opengl":{"path":"../private.png"}}}}}]});
        assert!(prepare_tool(&root, "batch", &mut outside).is_err());
        let mut builtin = json!({"command":"render.preflight","params":{"raytrace":{"textures":[{"path":"builtin://SURF-001/base_color"}]}}});
        prepare_tool(&root, "execute", &mut builtin).unwrap();
        assert_eq!(builtin["params"]["raytrace"]["textures"][0]["path"], "builtin://SURF-001/base_color");
        for path in ["../secret.hdr", "/etc/passwd", "folder/.private", "colour.png.bak"] {
            let mut batch = json!({"commands":[{"command":"execute","params":{"command":"render.preflight","params":{"settings":{"job":{"options":{"environment":{"path":path}}}}}}}]});
            assert!(prepare_tool(&root, "batch", &mut batch).is_err(), "{path}");
        }
    }
}
