use printkoll::{analyze, parse_stl, Mesh, Nozzle, PrintParams, StlType, Vec3};

#[test]
fn binary_stl_provbook() {
    let data = include_bytes!("../provbok-60x40x25.stl");
    let mesh = parse_stl(data).expect("binär STL ska parsas");
    assert_eq!(mesh.kind, StlType::Binary);
    assert_eq!(mesh.triangles.len(), 28);

    let a = analyze(&mesh, PrintParams::default());
    assert!((a.bbox_mm[0] - 60.0).abs() < 1e-6);
    assert!((a.bbox_mm[1] - 40.0).abs() < 1e-6);
    assert!((a.bbox_mm[2] - 25.0).abs() < 1e-6);
    assert!((a.volume_cm3 - 16.09).abs() < 0.01);
    assert!((a.area_cm2 - 138.86).abs() < 0.01);
    assert!(a.fits);
}

#[test]
fn ascii_stl_tetrahedron() {
    let ascii = "\
solid tetra
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 10 0 0
      vertex 0 10 0
    endloop
  endfacet
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 0 10 0
      vertex 0 0 10
    endloop
  endfacet
  facet normal 0 0 1
    outer loop
      vertex 0 0 0
      vertex 0 0 10
      vertex 10 0 0
    endloop
  endfacet
  facet normal 0 0 1
    outer loop
      vertex 10 0 0
      vertex 0 0 10
      vertex 0 10 0
    endloop
  endfacet
endsolid tetra
";
    let mesh = parse_stl(ascii.as_bytes()).expect("ASCII-STL ska parsas");
    assert_eq!(mesh.kind, StlType::Ascii);
    assert_eq!(mesh.triangles.len(), 4);

    let a = analyze(&mesh, PrintParams::default());
    assert!((a.bbox_mm[0] - 10.0).abs() < 1e-6);
    assert!((a.bbox_mm[1] - 10.0).abs() < 1e-6);
    assert!((a.bbox_mm[2] - 10.0).abs() < 1e-6);
}

#[test]
fn invalid_file_is_rejected() {
    let err = parse_stl(b"detta ar ingen stl-fil alls").unwrap_err();
    assert!(!err.is_empty());
    assert!(parse_stl(b"").is_err());
}

#[test]
fn fit_against_main_and_aux_nozzle() {
    let mesh = Mesh {
        kind: StlType::Ascii,
        triangles: vec![[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(240.0, 0.0, 0.0),
            Vec3::new(0.0, 10.0, 0.0),
        ]],
    };
    let main = analyze(&mesh, PrintParams::default());
    let aux = analyze(&mesh, PrintParams { nozzle: Nozzle::Aux, ..PrintParams::default() });
    assert!(main.fits, "240 mm ska passa main (256 mm)");
    assert!(!aux.fits, "240 mm ska inte passa aux (235.5 mm)");
    assert_eq!(aux.exceeded.len(), 1);
    assert_eq!(aux.exceeded[0].0, 0);
}

fn provbook() -> Mesh {
    parse_stl(include_bytes!("../provbok-60x40x25.stl")).unwrap()
}

#[test]
fn layers_round_up() {
    let mesh = provbook();
    let p = PrintParams { layer: 0.2, ..PrintParams::default() };
    assert_eq!(analyze(&mesh, p).layers, 125);
    let p = PrintParams { layer: 0.12, ..PrintParams::default() };
    assert_eq!(analyze(&mesh, p).layers, 209);
}

#[test]
fn time_and_energy_formulas() {
    let mesh = provbook();
    let a = analyze(&mesh, PrintParams::default());
    assert_eq!(a.print_seconds, 872);
    let expected_seconds =
        a.volume_cm3 * 1000.0 * 0.2 / 10.0 + 125.0 * 2.0 + 300.0;
    assert!((a.print_seconds as f64 - expected_seconds).abs() < 1.0);
    let expected_kwh = 100.0 / 1000.0 * expected_seconds / 3600.0;
    assert!((a.energy_kwh - expected_kwh).abs() < 1e-9);
    assert!((a.el_cost_sek - a.energy_kwh * 2.83).abs() < 1e-9);
}

#[test]
fn markup_scales_total() {
    let mesh = provbook();
    let base = analyze(&mesh, PrintParams::default());
    let marked = analyze(&mesh, PrintParams { markup: 20.0, ..PrintParams::default() });
    let expected = (base.material_cost_sek + base.el_cost_sek) * 1.2;
    assert!((marked.total_sek - expected).abs() < 1e-9);
    assert!((marked.total_sek - base.total_sek * 1.2).abs() < 1e-9);
}

#[test]
fn infill_zero_has_no_material_cost() {
    let mesh = provbook();
    let a = analyze(&mesh, PrintParams { infill: 0.0, ..PrintParams::default() });
    assert_eq!(a.material_cost_sek, 0.0);
    assert!((a.total_sek - a.el_cost_sek).abs() < 1e-9);
    assert_eq!(a.print_seconds, 550);
}
