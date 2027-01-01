use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_printkoll")
}

#[test]
fn invalid_file_exits_nonzero() {
    let path = std::env::temp_dir().join("printkoll_ogiltig_test.stl");
    std::fs::write(&path, b"detta ar inte en stl").unwrap();
    let out = Command::new(bin()).arg(&path).output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(!out.status.success(), "ogiltig fil ska ge exit != 0");
    assert!(!out.stderr.is_empty(), "fel ska skrivas på stderr");
}

#[test]
fn unknown_flag_exits_nonzero() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--bogus"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

#[test]
fn binary_run_reports_expected_values() {
    let out = Command::new(bin())
        .arg("provbok-60x40x25.stl")
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Trianglar:    28"));
    assert!(stdout.contains("16.09 cm³"));
    assert!(stdout.contains("138.86 cm²"));
}

#[test]
fn json_output_is_valid_shape() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let t = stdout.trim();
    assert!(t.starts_with('{') && t.ends_with('}'));
    for key in [
        "\"type\":",
        "\"triangles\":",
        "\"bbox_mm\":",
        "\"volume_cm3\":",
        "\"area_cm2\":",
        "\"nozzle\":",
        "\"fits\":",
        "\"weight_est_g\":",
        "\"weight_solid_g\":",
        "\"price_sek\":",
    ] {
        assert!(t.contains(key), "JSON saknar {key}: {t}");
    }
}

#[test]
fn invalid_flow_zero_exits_nonzero() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--flow", "0"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "--flow 0 ska ge exit != 0");
    assert!(!out.stderr.is_empty());
}

#[test]
fn invalid_markup_101_exits_nonzero() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--markup", "101"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "--markup 101 ska ge exit != 0");
    assert!(!out.stderr.is_empty());
}

#[test]
fn json_has_new_cost_keys() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let t = stdout.trim();
    let mut last = 0;
    for key in [
        "\"price_sek\":",
        "\"layers\":",
        "\"print_seconds\":",
        "\"energy_kwh\":",
        "\"el_cost_sek\":",
        "\"material_cost_sek\":",
        "\"markup_pct\":",
        "\"total_sek\":",
    ] {
        let pos = t.find(key).unwrap_or_else(|| panic!("JSON saknar {key}: {t}"));
        assert!(pos >= last, "nyckel {key} i fel ordning: {t}");
        last = pos;
    }
}

// ---- svepläge (MMA-146) ----

use std::path::{Path, PathBuf};

fn tmp_dir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "printkoll_cli_{}_{}",
        std::process::id(),
        tag
    ));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn write_box(path: &Path, dx: f64, dy: f64, dz: f64) {
    let v = [
        (0.0, 0.0, 0.0),
        (dx, 0.0, 0.0),
        (dx, dy, 0.0),
        (0.0, dy, 0.0),
        (0.0, 0.0, dz),
        (dx, 0.0, dz),
        (dx, dy, dz),
        (0.0, dy, dz),
    ];
    // Utåtriktad, konsekvent winding.
    let faces = [
        (0, 2, 1),
        (0, 3, 2),
        (4, 5, 6),
        (4, 6, 7),
        (0, 1, 5),
        (0, 5, 4),
        (3, 6, 2),
        (3, 7, 6),
        (1, 2, 6),
        (1, 6, 5),
        (0, 7, 3),
        (0, 4, 7),
    ];
    let mut s = String::from("solid cube\n");
    for (a, b, c) in faces {
        s.push_str("  facet normal 0 0 0\n    outer loop\n");
        for i in [a, b, c] {
            let (x, y, z) = v[i];
            s.push_str(&format!("      vertex {x} {y} {z}\n"));
        }
        s.push_str("    endloop\n  endfacet\n");
    }
    s.push_str("endsolid cube\n");
    std::fs::write(path, s).unwrap();
}

#[test]
fn sweep_multiple_files_makes_table() {
    let dir = tmp_dir("multi");
    let a = dir.join("cube12.stl");
    let b = dir.join("cube240.stl");
    write_box(&a, 12.0, 12.0, 12.0);
    write_box(&b, 240.0, 10.0, 10.0);

    let out = Command::new(bin()).arg(&a).arg(&b).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success(), "svep utan fel ska ge exit 0");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Fil"), "tabellheader saknas: {stdout}");
    assert!(stdout.contains("Volym cm³"));
    assert!(stdout.contains("Passar"));
    assert!(stdout.contains("cube12.stl") && stdout.contains("1.73"));
    assert!(stdout.contains("0.43") && stdout.contains("7 min 35 s"));
    assert!(stdout.contains("cube240.stl") && stdout.contains("24.00"));
    assert!(stdout.contains("6.00") && stdout.contains("14 min 40 s"));
    let p12 = stdout.find("cube12.stl").unwrap();
    let p240 = stdout.find("cube240.stl").unwrap();
    assert!(p12 < p240, "filerna ska följa angiven ordning");
}

#[test]
fn directory_expands_sorted_and_not_recursive() {
    let dir = tmp_dir("dir");
    write_box(&dir.join("zeta.stl"), 300.0, 10.0, 10.0);
    write_box(&dir.join("alpha.stl"), 12.0, 12.0, 12.0);
    write_box(&dir.join("mid.stl"), 240.0, 10.0, 10.0);
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    write_box(&sub.join("hidden.stl"), 12.0, 12.0, 12.0);

    let out = Command::new(bin()).arg(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let pa = stdout.find("alpha.stl").expect("alpha.stl saknas");
    let pm = stdout.find("mid.stl").expect("mid.stl saknas");
    let pz = stdout.find("zeta.stl").expect("zeta.stl saknas");
    assert!(pa < pm && pm < pz, "katalogen ska sorteras alfabetiskt");
    assert!(
        !stdout.contains("hidden.stl"),
        "katalogen ska inte läsas rekursivt"
    );
    assert!(stdout.contains("nej"), "big300 ska inte passa något munstycke");
}

#[test]
fn directory_extension_is_case_insensitive() {
    let dir = tmp_dir("upper");
    write_box(&dir.join("UPPER.STL"), 12.0, 12.0, 12.0);
    let out = Command::new(bin()).arg(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("UPPER.STL"), "versalt .STL ska hittas: {stdout}");
}

#[test]
fn json_sweep_is_array_with_file_first() {
    let dir = tmp_dir("json");
    let a = dir.join("cube12.stl");
    let b = dir.join("cube240.stl");
    write_box(&a, 12.0, 12.0, 12.0);
    write_box(&b, 240.0, 10.0, 10.0);

    let out = Command::new(bin())
        .arg(&a)
        .arg(&b)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let t = stdout.trim();
    assert!(t.starts_with('[') && t.ends_with(']'), "ska vara en array: {t}");
    assert!(
        t.starts_with("[{\"file\":\"cube12.stl\","),
        "\"file\" ska vara först: {t}"
    );
    assert!(t.contains("\"file\":\"cube240.stl\""));
    let file_pos = t.find("\"file\":").unwrap();
    let type_pos = t.find("\"type\":").unwrap();
    assert!(file_pos < type_pos, "\"file\" ska komma före \"type\"");
    assert_eq!(t.matches("\"file\":").count(), 2);
}

#[test]
fn broken_file_in_sweep_continues_with_exit_1() {
    let dir = tmp_dir("broken");
    let good = dir.join("good.stl");
    let bad = dir.join("broken.stl");
    write_box(&good, 12.0, 12.0, 12.0);
    std::fs::write(&bad, b"detta ar ingen stl").unwrap();

    let out = Command::new(bin()).arg(&good).arg(&bad).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(!out.status.success(), "minst en trasig fil ska ge exit 1");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("broken.stl"), "fel ska namna filen: {stderr}");
    assert!(stdout.contains("good.stl"), "giltig rad ska finnas: {stdout}");
    assert!(stdout.contains("1.73"));
    assert!(
        !stdout.contains("broken.stl"),
        "trasig fil ska inte ge tabellrad"
    );
}

#[test]
fn empty_directory_exits_1() {
    let dir = tmp_dir("empty");
    let out = Command::new(bin()).arg(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!out.status.success(), "katalog utan .stl ska ge exit 1");
    assert!(!out.stderr.is_empty(), "fel ska skrivas på stderr");
}

#[test]
fn single_file_output_is_still_single_report() {
    let text = Command::new(bin())
        .arg("provbok-60x40x25.stl")
        .output()
        .unwrap();
    assert!(text.status.success());
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert!(stdout.contains("printkoll – provbok-60x40x25.stl"));
    assert!(!stdout.contains("Passar"), "singel ska inte vara tabell");

    let json = Command::new(bin())
        .arg("provbok-60x40x25.stl")
        .arg("--json")
        .output()
        .unwrap();
    assert!(json.status.success());
    let t = String::from_utf8_lossy(&json.stdout);
    let t = t.trim();
    assert!(t.starts_with('{') && t.ends_with('}'));
    assert!(!t.starts_with('['), "singel-JSON ska vara objekt, inte array");
    assert!(!t.contains("\"file\":"), "singel-JSON ska sakna \"file\"");
}

const USAGE: &str = "användning: printkoll <fil.stl|katalog> [<fil.stl|katalog> ...] [--nozzle main|aux] [--infill N] [--density G] [--price K] [--flow F] [--layer H] [--power W] [--elpris P] [--warmup S] [--layer-overhead S] [--markup M] [--json]";

#[test]
fn help_flags_print_usage_to_stdout_without_stl() {
    for flag in ["--help", "-h"] {
        let out = Command::new(bin()).arg(flag).output().unwrap();
        assert!(out.status.success(), "{flag} ska ge exit 0");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            USAGE,
            "{flag} ska skriva hela användningen på stdout"
        );
        assert!(
            out.stderr.is_empty(),
            "{flag} ska inte skriva på stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn help_does_not_override_invalid_arguments() {
    for args in [
        vec!["--bogus", "--help"],
        vec!["--help", "--bogus"],
        vec!["--flow", "0", "--help"],
        vec!["--help", "--flow", "0"],
    ] {
        let out = Command::new(bin()).args(&args).output().unwrap();
        assert!(
            !out.status.success(),
            "{args:?} ska ge exit != 0, inte exit 0 + usage"
        );
        assert!(
            out.stdout.is_empty(),
            "{args:?} ska inte skriva usage på stdout: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(
            !out.stderr.is_empty(),
            "{args:?} ska skriva fel på stderr"
        );
    }
}

// ---- JSON-schema: exceeded + placement (MMA-196) ----

const EXISTING_JSON_KEYS: [&str; 17] = [
    "\"type\":",
    "\"triangles\":",
    "\"bbox_mm\":",
    "\"volume_cm3\":",
    "\"area_cm2\":",
    "\"nozzle\":",
    "\"fits\":",
    "\"weight_est_g\":",
    "\"weight_solid_g\":",
    "\"price_sek\":",
    "\"layers\":",
    "\"print_seconds\":",
    "\"energy_kwh\":",
    "\"el_cost_sek\":",
    "\"material_cost_sek\":",
    "\"markup_pct\":",
    "\"total_sek\":",
];

fn assert_full_json_schema(t: &str) {
    for key in EXISTING_JSON_KEYS.iter().chain([&"\"exceeded\":", &"\"placement\":"]) {
        assert!(t.contains(key), "JSON saknar {key}: {t}");
    }
    assert!(
        t.contains("\"exceeded\":[]") || t.contains("\"exceeded\":[{"),
        "exceeded ska vara en array: {t}"
    );
}

#[test]
fn json_schema_fits_true_has_empty_exceeded_and_placement_main() {
    let out = Command::new(bin())
        .args(["provbok-60x40x25.stl", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    let t = stdout.trim();
    assert_full_json_schema(t);
    assert!(t.contains("\"fits\":true"), "provbok ska passa: {t}");
    assert!(
        t.contains("\"exceeded\":[]"),
        "fits=true ska ge tom exceeded: {t}"
    );
    assert!(
        t.contains("\"placement\":\"main\""),
        "60x40x25 ska placeras i main: {t}"
    );
}

#[test]
fn json_schema_fits_false_reports_exceeded_axis_dim_and_limit() {
    let dir = tmp_dir("json_exceeded");
    let big = dir.join("for_stor.stl");
    write_box(&big, 10.0, 10.0, 300.0);

    let out = Command::new(bin())
        .arg(&big)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success());
    let t = String::from_utf8_lossy(&out.stdout);
    let t = t.trim();
    assert_full_json_schema(t);
    assert!(t.contains("\"fits\":false"), "300 mm z ska inte passa: {t}");
    assert!(
        t.contains("{\"axis\":\"z\",\"dim_mm\":300.00,\"limit_mm\":260.00}"),
        "exceeded ska ha z 300 mot 260: {t}"
    );
    assert_eq!(
        t.matches("\"axis\":").count(),
        1,
        "endast z ska överskridas: {t}"
    );
    assert!(
        t.contains("\"placement\":\"nej\""),
        "300 mm z passar varken main eller aux: {t}"
    );
}

#[test]
fn json_schema_placement_is_independent_of_nozzle() {
    let dir = tmp_dir("json_placement");
    let a = dir.join("240.stl");
    write_box(&a, 240.0, 10.0, 10.0);

    let out = Command::new(bin())
        .arg(&a)
        .args(["--nozzle", "aux", "--json"])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success());
    let t = String::from_utf8_lossy(&out.stdout);
    let t = t.trim();
    assert_full_json_schema(t);
    assert!(
        t.contains("\"fits\":false"),
        "240 mm passar inte aux: {t}"
    );
    assert!(
        t.contains("{\"axis\":\"x\",\"dim_mm\":240.00,\"limit_mm\":235.50}"),
        "exceeded ska ha x 240 mot 235.5: {t}"
    );
    assert_eq!(t.matches("\"axis\":").count(), 1, "endast x: {t}");
    assert!(
        t.contains("\"placement\":\"main\""),
        "placement ska vara main oavsett --nozzle: {t}"
    );
}

#[test]
fn json_sweep_with_file_keeps_new_keys_and_file_first() {
    let dir = tmp_dir("json_sweep_new");
    let a = dir.join("liten.stl");
    let b = dir.join("stor.stl");
    write_box(&a, 12.0, 12.0, 12.0);
    write_box(&b, 10.0, 10.0, 300.0);

    let out = Command::new(bin())
        .arg(&a)
        .arg(&b)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(out.status.success());
    let t = String::from_utf8_lossy(&out.stdout);
    let t = t.trim();
    assert!(t.starts_with("[{\"file\":\"liten.stl\","), "file först: {t}");
    for key in EXISTING_JSON_KEYS
        .iter()
        .chain([&"\"exceeded\":", &"\"placement\":", &"\"file\":"])
    {
        assert!(t.contains(key), "svep-JSON saknar {key}: {t}");
    }
    assert_eq!(t.matches("\"file\":").count(), 2, "{t}");
    assert_eq!(t.matches("\"exceeded\":").count(), 2, "{t}");
    assert_eq!(t.matches("\"placement\":").count(), 2, "{t}");
}

#[test]
fn version_flags_print_package_version_without_stl() {
    for flag in ["--version", "-V"] {
        let out = Command::new(bin()).arg(flag).output().unwrap();
        assert!(out.status.success(), "{flag} ska ge exit 0");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            format!("printkoll {}", env!("CARGO_PKG_VERSION"))
        );
        assert!(out.stderr.is_empty(), "{flag} ska inte skriva på stderr");
    }
}
