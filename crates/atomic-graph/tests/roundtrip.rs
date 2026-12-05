use atomic_graph::{
    example_graph, example_project, load_vpl, load_vplproj, save_vpl, save_vplproj,
    validate_project, validate_vpl, validate_vplproj, ValidateOptions,
};
use std::path::PathBuf;

#[test]
fn example_bundle_validates_in_memory() {
    validate_vplproj(&example_project()).unwrap();
    validate_vpl(&example_graph()).unwrap();
}

#[test]
fn roundtrip_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let proj_path = dir.path().join("test.3vplproj");
    let graph_path = dir.path().join("graph.3vpl");

    let mut proj = example_project();
    proj.vpl_graph_file = "graph.3vpl".to_string();
    let graph = example_graph();

    save_vplproj(&proj_path, &proj).unwrap();
    save_vpl(&graph_path, &graph).unwrap();

    let p2 = load_vplproj(&proj_path).unwrap();
    let g2 = load_vpl(&graph_path).unwrap();
    assert_eq!(proj, p2);
    assert_eq!(graph, g2);
    validate_vpl(&g2).unwrap();
}

#[test]
fn devlog_sample_on_disk_matches_rust_fixture() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../devlog/samples");
    let proj_path = root.join("example.3vplproj");
    let graph_path = root.join("example.3vpl");
    if !proj_path.is_file() || !graph_path.is_file() {
        return;
    }
    let on_disk_graph = load_vpl(&graph_path).unwrap();
    assert_eq!(on_disk_graph, example_graph());
    let mut opts = ValidateOptions::default();
    opts.check_glyph_paths = false;
    validate_project(&proj_path, &opts).unwrap();
}