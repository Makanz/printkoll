use printkoll::{analyze, parse_stl, table, Nozzle, PrintParams, SweepRow};
use std::path::Path;
use std::process::ExitCode;

struct Args {
    paths: Vec<String>,
    params: PrintParams,
    json: bool,
    help: bool,
}

fn usage() -> &'static str {
    "användning: printkoll <fil.stl|katalog> [<fil.stl|katalog> ...] [--nozzle main|aux] [--infill N] [--density G] [--price K] [--flow F] [--layer H] [--power W] [--elpris P] [--warmup S] [--layer-overhead S] [--markup M] [--json]"
}

fn parse_args() -> Result<Args, String> {
    let mut paths: Vec<String> = Vec::new();
    let mut params = PrintParams::default();
    let mut json = false;
    let mut help = false;

    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        let mut take_value = |name: &str| -> Result<String, String> {
            i += 1;
            if i >= argv.len() {
                Err(format!("flaggan {name} saknar värde"))
            } else {
                Ok(argv[i].clone())
            }
        };
        match arg.as_str() {
            "--json" => json = true,
            "--help" | "-h" => help = true,
            "--nozzle" => {
                let v = take_value("--nozzle")?;
                params.nozzle = Nozzle::parse(&v)?;
            }
            "--infill" => {
                let v = take_value("--infill")?;
                params.infill = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --infill: '{v}'"))?;
                if !(0.0..=100.0).contains(&params.infill) {
                    return Err("--infill måste vara 0–100".to_string());
                }
            }
            "--density" => {
                let v = take_value("--density")?;
                params.density = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --density: '{v}'"))?;
                if params.density <= 0.0 {
                    return Err("--density måste vara > 0".to_string());
                }
            }
            "--price" => {
                let v = take_value("--price")?;
                params.price = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --price: '{v}'"))?;
                if params.price < 0.0 {
                    return Err("--price måste vara >= 0".to_string());
                }
            }
            "--flow" => {
                let v = take_value("--flow")?;
                params.flow = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --flow: '{v}'"))?;
                if params.flow <= 0.0 {
                    return Err("--flow måste vara > 0".to_string());
                }
            }
            "--layer" => {
                let v = take_value("--layer")?;
                params.layer = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --layer: '{v}'"))?;
                if params.layer <= 0.0 {
                    return Err("--layer måste vara > 0".to_string());
                }
            }
            "--power" => {
                let v = take_value("--power")?;
                params.power = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --power: '{v}'"))?;
                if params.power < 0.0 {
                    return Err("--power måste vara >= 0".to_string());
                }
            }
            "--elpris" => {
                let v = take_value("--elpris")?;
                params.elpris = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --elpris: '{v}'"))?;
                if params.elpris < 0.0 {
                    return Err("--elpris måste vara >= 0".to_string());
                }
            }
            "--warmup" => {
                let v = take_value("--warmup")?;
                params.warmup = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --warmup: '{v}'"))?;
                if params.warmup < 0.0 {
                    return Err("--warmup måste vara >= 0".to_string());
                }
            }
            "--layer-overhead" => {
                let v = take_value("--layer-overhead")?;
                params.layer_overhead = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --layer-overhead: '{v}'"))?;
                if params.layer_overhead < 0.0 {
                    return Err("--layer-overhead måste vara >= 0".to_string());
                }
            }
            "--markup" => {
                let v = take_value("--markup")?;
                params.markup = v
                    .parse::<f64>()
                    .map_err(|_| format!("ogiltigt värde för --markup: '{v}'"))?;
                if !(0.0..=100.0).contains(&params.markup) {
                    return Err("--markup måste vara 0–100".to_string());
                }
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("okänd flagga: {other}"));
            }
            _ => paths.push(arg.clone()),
        }
        i += 1;
    }

    if help {
        return Ok(Args {
            paths,
            params,
            json,
            help,
        });
    }

    if paths.is_empty() {
        return Err("ingen STL-fil angiven".to_string());
    }
    Ok(Args {
        paths,
        params,
        json,
        help,
    })
}

fn basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
}

fn has_stl_extension(path: &Path) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("stl"))
        .unwrap_or(false)
}

/// Expanderar en katalog till alla `.stl` direkt i katalogen (ej rekursivt),
/// sorterade alfabetiskt på filnamn.
fn stl_in_dir(dir: &str) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{dir}: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{dir}: {e}"))?;
        let path = entry.path();
        if path.is_file() && has_stl_extension(&path) {
            files.push(path.to_string_lossy().into_owned());
        }
    }
    if files.is_empty() {
        return Err(format!("{dir}: innehåller inga .stl-filer"));
    }
    files.sort_by_key(|p| {
        Path::new(p)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    Ok(files)
}

fn run_single(args: &Args) -> Result<ExitCode, String> {
    let file = &args.paths[0];
    let data =
        std::fs::read(file).map_err(|e| format!("kunde inte läsa '{file}': {e}"))?;
    let mesh = parse_stl(&data)?;
    let analysis = analyze(&mesh, args.params);

    if args.json {
        println!("{}", analysis.json());
    } else {
        print!("{}", analysis.text(basename(file)));
    }
    Ok(ExitCode::SUCCESS)
}

fn run_sweep(args: &Args) -> Result<ExitCode, String> {
    let mut files: Vec<String> = Vec::new();
    let mut had_error = false;

    // Filer i angiven ordning; kataloger expanderas där de står.
    for p in &args.paths {
        if Path::new(p).is_dir() {
            match stl_in_dir(p) {
                Ok(list) => files.extend(list),
                Err(e) => {
                    eprintln!("printkoll: {e}");
                    had_error = true;
                }
            }
        } else {
            files.push(p.clone());
        }
    }

    let mut json_parts: Vec<String> = Vec::new();
    let mut rows: Vec<(String, printkoll::Analysis)> = Vec::new();

    for file in &files {
        match std::fs::read(file) {
            Ok(data) => match parse_stl(&data) {
                Ok(mesh) => {
                    let analysis = analyze(&mesh, args.params);
                    let name = basename(file).to_string();
                    if args.json {
                        json_parts.push(analysis.json_with_file(&name));
                    }
                    rows.push((name, analysis));
                }
                Err(e) => {
                    eprintln!("printkoll: {file}: {e}");
                    had_error = true;
                }
            },
            Err(e) => {
                eprintln!("printkoll: {file}: {e}");
                had_error = true;
            }
        }
    }

    if args.json {
        println!("[{}]", json_parts.join(","));
    } else if !rows.is_empty() {
        let refs: Vec<SweepRow> = rows
            .iter()
            .map(|(name, analysis)| SweepRow { name, analysis })
            .collect();
        print!("{}", table(&refs));
    }

    Ok(if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn run() -> Result<ExitCode, String> {
    if std::env::args()
        .skip(1)
        .any(|a| a == "--version" || a == "-V")
    {
        println!("printkoll {}", env!("CARGO_PKG_VERSION"));
        return Ok(ExitCode::SUCCESS);
    }

    let args = parse_args()?;

    if args.help {
        println!("{}", usage());
        return Ok(ExitCode::SUCCESS);
    }

    let single = args.paths.len() == 1 && !Path::new(&args.paths[0]).is_dir();
    if single {
        run_single(&args)
    } else {
        run_sweep(&args)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("printkoll: {msg}");
            eprintln!("{}", usage());
            ExitCode::FAILURE
        }
    }
}
