use directr::scene::Project;

#[test]
fn project_survives_save_and_load() {
    let src = std::fs::read_to_string("examples/demo.toml").unwrap();
    let p: Project = toml::from_str(&src).unwrap();
    let out = toml::to_string_pretty(&p).expect("serialize");
    let q: Project = toml::from_str(&out).expect("reload");
    assert!(p == q);
}
