use super::*;
use crate::backend::Backend as _;
use solidcraft_kernel_api::Vec3;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

fn renderer() -> Arc<capture::Renderer> {
    Arc::new(|scene, _, width, height| {
        let color = if scene.meshes.is_empty() { 0 } else { 200 };
        Ok(capture::Picture { rgba: vec![color; (width * height * 4) as usize], renderer: "cpu" })
    })
}

fn completed(backend: &mut Headless) -> Result<Value, String> {
    let limit = Instant::now() + Duration::from_secs(5);
    loop {
        let result = backend.observer_snapshot(&json!({"action":"poll"}))?;
        if result["status"] != "rendering" {
            return Ok(result);
        }
        assert!(Instant::now() < limit, "observer did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn unsaved_preview_preserves_document_camera_history_and_dirty_state() {
    let mut backend = Headless::default();
    backend.call("engine.execute", json!({"command":"solid.box","params":{"length":10,"width":20,"height":30}})).unwrap();
    backend.session.section = vec![solidcraft_engine::SectionPlane { id: 1, origin: Vec3::ZERO, normal: Vec3::Z }];
    backend.session.analysis = Some(solidcraft_engine::SurfaceAnalysis::Zebra { stripes: 8.0 });
    backend.session.path = Some("not-written-by-observation.solidcraft".into());
    let before = backend.workspace_status();
    let doc = Arc::clone(&backend.session.doc);
    let camera = serde_json::to_value(backend.session.camera).unwrap();
    let undo = backend.session.undo.len();
    let redo = backend.session.redo.len();
    let (send, receive) = std::sync::mpsc::channel();
    let capture: Arc<capture::Renderer> = Arc::new(move |scene, _, width, height| {
        send.send((scene.meshes.len(), !scene.clip.is_empty(), scene.analysis.is_some())).unwrap();
        Ok(capture::Picture { rgba: vec![200; (width * height * 4) as usize], renderer: "cpu" })
    });
    assert_eq!(backend.observer_start(&json!({}), Some(capture)).unwrap()["status"], "rendering");
    let ready = completed(&mut backend).unwrap();
    assert_eq!(ready["status"], "ready");
    assert_eq!(ready["width"], WIDTH);
    assert!(ready["png"].as_str().unwrap().starts_with("iVBOR"));
    assert_eq!(receive.recv().unwrap(), (1, true, true));
    assert_eq!(backend.workspace_status(), before);
    assert!(Arc::ptr_eq(&doc, &backend.session.doc));
    assert_eq!(serde_json::to_value(backend.session.camera).unwrap(), camera);
    assert_eq!((backend.session.undo.len(), backend.session.redo.len()), (undo, redo));
}

#[test]
fn background_render_does_not_hold_the_stdio_worker_or_queue_extra_jobs() {
    let mut backend = Headless::default();
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let render_gate = Arc::clone(&gate);
    let capture: Arc<capture::Renderer> = Arc::new(move |_, _, width, height| {
        let (lock, signal) = &*render_gate;
        let done = lock.lock().unwrap();
        let (done, _) = signal.wait_timeout_while(done, Duration::from_secs(5), |done| !*done).unwrap();
        assert!(*done, "test failed to release renderer");
        Ok(capture::Picture { rgba: vec![0; (width * height * 4) as usize], renderer: "cpu" })
    });
    backend.observer_start(&json!({}), Some(capture)).unwrap();
    assert_eq!(backend.observer_start(&json!({}), Some(renderer())).unwrap()["status"], "rendering");
    assert_eq!(backend.observer_snapshot(&json!({"action":"poll"})).unwrap()["status"], "rendering");
    // A new unsaved body can be created while the renderer retains its old scene.
    backend.call("engine.execute", json!({"command":"solid.box","params":{"length":1,"width":2,"height":3}})).unwrap();
    let (lock, signal) = &*gate;
    *lock.lock().unwrap() = true;
    signal.notify_all();
    assert_eq!(completed(&mut backend).unwrap()["status"], "ready");
    assert!(backend.session.is_dirty());
    assert_eq!(backend.session.doc.features.len(), 1);
}

#[test]
fn visual_revision_includes_camera_and_metadata_without_repeating_unchanged_frames() {
    let mut backend = Headless::default();
    backend.observer_start(&json!({}), Some(renderer())).unwrap();
    let first = completed(&mut backend).unwrap()["revision"].as_u64().unwrap();
    assert_eq!(backend.observer_start(&json!({"revision":first}), Some(renderer())).unwrap()["status"], "unchanged");
    backend.call("ui.view", json!({"view":"top"})).unwrap();
    backend.observer_start(&json!({"revision":first}), Some(renderer())).unwrap();
    let second = completed(&mut backend).unwrap()["revision"].as_u64().unwrap();
    assert!(second > first);
    backend.session.isocurves.push(solidcraft_engine::IsoPick { body: "Missing public body".into(), at: Vec3::ZERO, count: 1 });
    backend.observer_start(&json!({"revision": second}), Some(renderer())).unwrap();
    let third = completed(&mut backend).unwrap()["revision"].as_u64().unwrap();
    assert!(third > second, "view-only analysis changes must invalidate the observer frame");
    backend.session.isocurves.clear();
    backend.session.execute("inspect.curvature_comb", &json!({"add":true})).unwrap();
    let observer = backend.session.observation_snapshot();
    assert!(!Arc::ptr_eq(backend.session.comb.as_ref().unwrap(), observer.comb.as_ref().unwrap()));
    backend.observer_start(&json!({"revision": third}), Some(renderer())).unwrap();
    assert!(completed(&mut backend).unwrap()["revision"].as_u64().unwrap() > third);
}

#[test]
fn renderer_failure_is_confined_to_preview_and_cad_still_runs() {
    let mut backend = Headless::default();
    let capture: Arc<capture::Renderer> = Arc::new(|_, _, _, _| panic!("test observer failure"));
    backend.observer_start(&json!({}), Some(capture)).unwrap();
    assert!(completed(&mut backend).unwrap_err().contains("observer renderer failed"));
    backend.call("engine.execute", json!({"command":"solid.box","params":{"length":1,"width":2,"height":3}})).unwrap();
    backend.observer_start(&json!({}), Some(renderer())).unwrap();
    assert_eq!(completed(&mut backend).unwrap()["status"], "ready");
}

#[test]
fn hostile_view_metadata_and_assembly_expansion_are_bounded_before_rendering() {
    let mut backend = Headless::default();
    backend.session.pending_moves = (0..1025).map(|id| (id, solidcraft_engine::doc::IDENTITY)).collect();
    assert!(backend.observer_start(&json!({}), Some(renderer())).is_err());
    assert!(backend.observer.job.is_none());
    backend.session.pending_moves.clear();
    backend.session.selection.push(solidcraft_engine::Sel::Body { name: "x".repeat(128 * 1024) });
    assert!(backend.observer_start(&json!({}), Some(renderer())).is_err());
    assert!(backend.observer.job.is_none());
    backend.session.selection.clear();
    backend.session.isocurves.push(solidcraft_engine::IsoPick { body: "Public body".into(), at: Vec3::ZERO, count: usize::MAX });
    assert!(backend.observer_start(&json!({}), Some(renderer())).is_err());
    assert!(backend.observer.job.is_none());
    backend.session.isocurves.clear();
    backend.session.execute("inspect.curvature_comb", &json!({"add":true})).unwrap();
    let comb = Arc::get_mut(backend.session.comb.as_mut().unwrap()).unwrap();
    comb.density = 2000;
    comb.picks = (0..51).map(|id| CombPick::Curve { sketch: id, curve: "Public curve".into() }).collect();
    assert!(backend.observer_start(&json!({}), Some(renderer())).is_err());
    assert!(backend.observer.job.is_none());
    backend.session.comb = None;
    let doc = Arc::make_mut(&mut backend.session.doc);
    // One cycle is enough to prove expansion cannot allocate unbounded copies.
    doc.occurrences.push(solidcraft_engine::doc::Occurrence {
        id: 1,
        component: 1,
        parent: 0,
        name: "root".into(),
        transform: solidcraft_engine::doc::IDENTITY,
        base_transform: None,
        grounded: false,
        bom_type: None,
        expressed_moves: Vec::new(),
    });
    doc.occurrences.push(solidcraft_engine::doc::Occurrence {
        id: 2,
        component: 1,
        parent: 1,
        name: "cycle".into(),
        transform: solidcraft_engine::doc::IDENTITY,
        base_transform: None,
        grounded: false,
        bom_type: None,
        expressed_moves: Vec::new(),
    });
    assert!(placement_budget(&backend.session).is_err());
}

#[test]
fn point_cloud_preview_is_explicitly_unavailable_before_rendering_and_hidden_scans_do_not_block_cad() {
    use solidcraft_engine::doc::point_cloud::{ColorBy, Colors, PointCloud, Points};
    let mut backend = Headless::default();
    Arc::make_mut(&mut backend.session.doc).point_clouds.push(PointCloud {
        id: solidcraft_engine::doc::ids::ObjectId::numbered(1),
        name: "Public scan".into(),
        file: "scan.xyz".into(),
        source: String::new(),
        max_points: None,
        origin: Vec3::ZERO,
        points: Points::new(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0].into()),
        colors: Colors::default(),
        source_points: 2,
        units: "mm".into(),
        up: Default::default(),
        transform: solidcraft_engine::doc::IDENTITY,
        point_size: 2.0,
        color_by: ColorBy::File,
        color: None,
        height_range: None,
        visible: true,
        complex: Default::default(),
        color_property: None,
        filters: Vec::new(),
    });
    let before = backend.workspace_status();
    let error = backend.observer_start(&json!({}), Some(renderer())).unwrap_err();
    assert!(error.contains("point-cloud preview is not supported"));
    assert!(backend.observer.job.is_none());
    assert_eq!(backend.workspace_status(), before);
    Arc::make_mut(&mut backend.session.doc).point_clouds[0].visible = false;
    backend.call("engine.execute", json!({"command":"solid.box","params":{"length":1,"width":2,"height":3}})).unwrap();
    backend.observer_start(&json!({}), Some(renderer())).unwrap();
    assert_eq!(completed(&mut backend).unwrap()["status"], "ready");
}

#[test]
fn failed_world_placement_reports_an_error_without_rendering_or_changing_the_editor() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let mut backend = Headless::default();
    backend.call("engine.execute", json!({"command":"component.create","params":{"name":"Public part"}})).unwrap();
    backend.call("engine.execute", json!({"command":"solid.box","params":{"length":2,"width":3,"height":4}})).unwrap();
    Arc::make_mut(&mut backend.session.doc).occurrences[0].transform = [[0.0; 4]; 4];
    let expected = backend.session.world_state().expect_err("the synthetic placement is singular").to_string();
    let before = backend.workspace_status();
    let doc = Arc::clone(&backend.session.doc);
    let called = Arc::new(AtomicBool::new(false));
    let renderer_called = called.clone();
    let capture: Arc<capture::Renderer> = Arc::new(move |_, _, width, height| {
        renderer_called.store(true, Ordering::SeqCst);
        Ok(capture::Picture { rgba: vec![0; (width * height * 4) as usize], renderer: "cpu" })
    });
    let result = match backend.observer_start(&json!({}), Some(capture)) {
        Ok(_) => completed(&mut backend),
        Err(error) => Err(error),
    };
    assert!(result.unwrap_err().contains(&expected));
    assert!(!called.load(Ordering::SeqCst));
    assert!(Arc::ptr_eq(&doc, &backend.session.doc));
    assert_eq!(backend.workspace_status(), before);
    Arc::make_mut(&mut backend.session.doc).occurrences[0].transform = solidcraft_engine::doc::IDENTITY;
    backend.observer_start(&json!({}), Some(renderer())).unwrap();
    assert_eq!(completed(&mut backend).unwrap()["status"], "ready");
}
