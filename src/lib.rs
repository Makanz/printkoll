//! STL-parsning och utskriftsberäkningar för printkoll.
//! Endast standardbiblioteket används.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }

    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StlType {
    Binary,
    Ascii,
}

impl StlType {
    pub fn as_str(&self) -> &'static str {
        match self {
            StlType::Binary => "binary",
            StlType::Ascii => "ascii",
        }
    }

    pub fn label_sv(&self) -> &'static str {
        match self {
            StlType::Binary => "binär STL",
            StlType::Ascii => "ASCII STL",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mesh {
    pub triangles: Vec<[Vec3; 3]>,
    pub kind: StlType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nozzle {
    Main,
    Aux,
}

impl Nozzle {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "main" => Ok(Nozzle::Main),
            "aux" => Ok(Nozzle::Aux),
            other => Err(format!(
                "okänt munstycke '{other}' (använd main eller aux)"
            )),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Nozzle::Main => "main",
            Nozzle::Aux => "aux",
        }
    }

    /// Maxmått (x, y, z) i mm för munstycket.
    pub fn dimensions(&self) -> (f64, f64, f64) {
        match self {
            Nozzle::Main => (256.0, 256.0, 260.0),
            Nozzle::Aux => (235.5, 256.0, 256.0),
        }
    }

    pub fn dimensions_label(&self) -> &'static str {
        match self {
            Nozzle::Main => "256x256x260",
            Nozzle::Aux => "235.5x256x256",
        }
    }
}

impl fmt::Display for Nozzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name(), self.dimensions_label())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PrintParams {
    pub nozzle: Nozzle,
    pub infill: f64,
    pub density: f64,
    pub price: f64,
    pub flow: f64,
    pub layer: f64,
    pub power: f64,
    pub elpris: f64,
    pub warmup: f64,
    pub layer_overhead: f64,
    pub markup: f64,
}

impl Default for PrintParams {
    fn default() -> Self {
        PrintParams {
            nozzle: Nozzle::Main,
            infill: 20.0,
            density: 1.25,
            price: 0.30,
            flow: 10.0,
            layer: 0.2,
            power: 100.0,
            elpris: 2.83,
            warmup: 300.0,
            layer_overhead: 2.0,
            markup: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Analysis {
    pub kind: StlType,
    pub triangles: usize,
    pub bbox_mm: [f64; 3],
    pub volume_cm3: f64,
    pub area_cm2: f64,
    pub nozzle: Nozzle,
    pub fits: bool,
    pub exceeded: Vec<(usize, f64, f64)>,
    pub weight_solid_g: f64,
    pub weight_est_g: f64,
    pub price_sek: f64,
    pub infill: f64,
    pub density: f64,
    pub price: f64,
    pub layers: u64,
    pub print_seconds: u64,
    pub energy_kwh: f64,
    pub el_cost_sek: f64,
    pub material_cost_sek: f64,
    pub markup: f64,
    pub total_sek: f64,
    pub flow: f64,
    pub layer: f64,
    pub power: f64,
    pub elpris: f64,
}

/// Returnerar sant om datalängden stämmer med binär STL-layout.
pub fn is_binary(data: &[u8]) -> bool {
    if data.len() < 84 {
        return false;
    }
    let n = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
    match n.checked_mul(50).and_then(|v| v.checked_add(84)) {
        Some(expected) => expected == data.len(),
        None => false,
    }
}

pub fn parse_stl(data: &[u8]) -> Result<Mesh, String> {
    if data.is_empty() {
        return Err("filen är tom".to_string());
    }
    if is_binary(data) {
        parse_binary(data)
    } else {
        parse_ascii(data)
    }
}

fn read_f32(data: &[u8], off: usize) -> f64 {
    let bits = u32::from_le_bytes([
        data[off],
        data[off + 1],
        data[off + 2],
        data[off + 3],
    ]);
    f32::from_bits(bits) as f64
}

fn parse_binary(data: &[u8]) -> Result<Mesh, String> {
    let n = u32::from_le_bytes([data[80], data[81], data[82], data[83]]) as usize;
    let mut triangles = Vec::with_capacity(n);
    for i in 0..n {
        let base = 84 + i * 50;
        // Hoppa över normalen (12 byte), läs tre hörn (36 byte).
        let mut verts = [Vec3::new(0.0, 0.0, 0.0); 3];
        for (vi, v) in verts.iter_mut().enumerate() {
            let o = base + 12 + vi * 12;
            *v = Vec3::new(
                read_f32(data, o),
                read_f32(data, o + 4),
                read_f32(data, o + 8),
            );
        }
        triangles.push(verts);
    }
    if triangles.is_empty() {
        return Err("binär STL innehåller inga trianglar".to_string());
    }
    Ok(Mesh {
        triangles,
        kind: StlType::Binary,
    })
}

fn parse_ascii(data: &[u8]) -> Result<Mesh, String> {
    let text = std::str::from_utf8(data)
        .map_err(|_| "filen är varken giltig binär eller ASCII-STL".to_string())?;
    let mut verts = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some(tok) if tok.eq_ignore_ascii_case("vertex") => {
                let x = it
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| "ogiltig vertex-rad i ASCII-STL".to_string())?;
                let y = it
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| "ogiltig vertex-rad i ASCII-STL".to_string())?;
                let z = it
                    .next()
                    .and_then(|s| s.parse::<f64>().ok())
                    .ok_or_else(|| "ogiltig vertex-rad i ASCII-STL".to_string())?;
                verts.push(Vec3::new(x, y, z));
            }
            _ => {}
        }
    }
    if verts.is_empty() {
        return Err("hittade inga 'vertex'-rader (ostödbar fil)".to_string());
    }
    if verts.len() % 3 != 0 {
        return Err(format!(
            "antalet hörn ({}) är inte delbart med 3",
            verts.len()
        ));
    }
    let triangles = verts
        .chunks(3)
        .map(|c| [c[0], c[1], c[2]])
        .collect::<Vec<_>>();
    Ok(Mesh {
        triangles,
        kind: StlType::Ascii,
    })
}

pub fn analyze(mesh: &Mesh, params: PrintParams) -> Analysis {
    let nozzle = params.nozzle;
    let infill = params.infill;
    let density = params.density;
    let price = params.price;
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut signed_volume = 0.0f64;
    let mut area = 0.0f64;

    for tri in &mesh.triangles {
        let [a, b, c] = *tri;
        for v in [a, b, c] {
            let coords = [v.x, v.y, v.z];
            for i in 0..3 {
                if coords[i] < min[i] {
                    min[i] = coords[i];
                }
                if coords[i] > max[i] {
                    max[i] = coords[i];
                }
            }
        }
        // Tetraedervolym med origo som spets: a · (b × c) / 6.
        signed_volume += a.dot(b.cross(c)) / 6.0;
        // Triangelarea: 0.5 · |(b−a) × (c−a)|.
        area += 0.5 * b.sub(a).cross(c.sub(a)).norm();
    }

    let bbox = [
        (max[0] - min[0]).abs(),
        (max[1] - min[1]).abs(),
        (max[2] - min[2]).abs(),
    ];
    let volume_cm3 = signed_volume.abs() / 1000.0;
    let area_cm2 = area / 100.0;

    let limits = nozzle.dimensions();
    let lim = [limits.0, limits.1, limits.2];
    let mut exceeded = Vec::new();
    for i in 0..3 {
        if bbox[i] > lim[i] {
            exceeded.push((i, bbox[i], lim[i]));
        }
    }
    let fits = exceeded.is_empty();

    let weight_solid_g = volume_cm3 * density;
    let weight_est_g = weight_solid_g * infill / 100.0;
    let price_sek = weight_est_g * price;

    let layers = (bbox[2] / params.layer).ceil() as u64;
    let plastic_mm3 = volume_cm3 * 1000.0 * infill / 100.0;
    let print_seconds_raw =
        plastic_mm3 / params.flow + layers as f64 * params.layer_overhead + params.warmup;
    let print_seconds = print_seconds_raw.round() as u64;
    let energy_kwh = params.power / 1000.0 * print_seconds_raw / 3600.0;
    let el_cost_sek = energy_kwh * params.elpris;
    let material_cost_sek = weight_est_g * price;
    let total_sek = (material_cost_sek + el_cost_sek) * (1.0 + params.markup / 100.0);

    Analysis {
        kind: mesh.kind,
        triangles: mesh.triangles.len(),
        bbox_mm: bbox,
        volume_cm3,
        area_cm2,
        nozzle,
        fits,
        exceeded,
        weight_solid_g,
        weight_est_g,
        price_sek,
        infill,
        density,
        price,
        layers,
        print_seconds,
        energy_kwh,
        el_cost_sek,
        material_cost_sek,
        markup: params.markup,
        total_sek,
        flow: params.flow,
        layer: params.layer,
        power: params.power,
        elpris: params.elpris,
    }
}

fn trim_num(v: f64) -> String {
    if (v.fract()).abs() < 1e-9 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v)
    }
}

fn format_duration(total_seconds: u64) -> String {
    if total_seconds < 3600 {
        format!("{} min {} s", total_seconds / 60, total_seconds % 60)
    } else {
        format!("{} h {} min", total_seconds / 3600, (total_seconds % 3600) / 60)
    }
}

impl Analysis {
    fn axis_sv(i: usize) -> &'static str {
        match i {
            0 => "X",
            1 => "Y",
            _ => "Z",
        }
    }

    pub fn text(&self, filename: &str) -> String {
        let mut s = String::new();
        s.push_str(&format!("printkoll – {filename}\n"));
        s.push_str(&format!("  Typ:          {}\n", self.kind.label_sv()));
        s.push_str(&format!("  Trianglar:    {}\n", self.triangles));
        s.push_str(&format!(
            "  Bounding box: {:.1} × {:.1} × {:.1} mm\n",
            self.bbox_mm[0], self.bbox_mm[1], self.bbox_mm[2]
        ));
        s.push_str(&format!("  Volym:        {:.2} cm³\n", self.volume_cm3));
        s.push_str(&format!("  Yta:          {:.2} cm²\n", self.area_cm2));
        if self.fits {
            s.push_str(&format!(
                "  Munstycke:    {} – får plats\n",
                self.nozzle
            ));
        } else {
            let details = self
                .exceeded
                .iter()
                .map(|(i, dim, lim)| {
                    format!("{} {:.1} > {:.1}", Self::axis_sv(*i), dim, lim)
                })
                .collect::<Vec<_>>()
                .join(", ");
            s.push_str(&format!(
                "  Munstycke:    {} – får INTE plats: {}\n",
                self.nozzle, details
            ));
        }
        s.push_str(&format!(
            "  Vikt ({} %):  {:.2} g (solid {:.2} g)\n",
            trim_num(self.infill),
            self.weight_est_g,
            self.weight_solid_g
        ));
        s.push_str(&format!(
            "  Kompispris:   {:.2} kr @ {:.2} kr/g\n",
            self.price_sek, self.price
        ));
        s.push_str(&format!(
            "  Tid:          {} ({} lager)\n",
            format_duration(self.print_seconds),
            self.layers
        ));
        s.push_str(&format!(
            "  El:           {:.3} kWh x {:.2} kr/kWh = {:.2} kr ({} W)\n",
            self.energy_kwh,
            self.elpris,
            self.el_cost_sek,
            trim_num(self.power)
        ));
        s.push_str(&format!(
            "  Material:     {:.2} kr @ {:.2} kr/g\n",
            self.material_cost_sek, self.price
        ));
        if self.markup > 0.0 {
            s.push_str(&format!(
                "  Totalpris:    {:.2} kr (inkl. {} % påslag)\n",
                self.total_sek,
                trim_num(self.markup)
            ));
        } else {
            s.push_str(&format!("  Totalpris:    {:.2} kr\n", self.total_sek));
        }
        s
    }

    fn exceeded_json(&self) -> String {
        let items = self
            .exceeded
            .iter()
            .map(|(i, dim, lim)| {
                let axis = match i {
                    0 => "x",
                    1 => "y",
                    _ => "z",
                };
                format!("{{\"axis\":\"{axis}\",\"dim_mm\":{dim:.2},\"limit_mm\":{lim:.2}}}")
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("[{items}]")
    }

    pub fn json(&self) -> String {
        format!(
            "{{\"type\":\"{}\",\"triangles\":{},\"bbox_mm\":[{:.2},{:.2},{:.2}],\"volume_cm3\":{:.2},\"area_cm2\":{:.2},\"nozzle\":\"{}\",\"fits\":{},\"exceeded\":{},\"placement\":\"{}\",\"weight_est_g\":{:.2},\"weight_solid_g\":{:.2},\"price_sek\":{:.2},\"layers\":{},\"print_seconds\":{},\"energy_kwh\":{:.3},\"el_cost_sek\":{:.2},\"material_cost_sek\":{:.2},\"markup_pct\":{},\"total_sek\":{:.2}}}",
            self.kind.as_str(),
            self.triangles,
            self.bbox_mm[0],
            self.bbox_mm[1],
            self.bbox_mm[2],
            self.volume_cm3,
            self.area_cm2,
            self.nozzle.name(),
            self.fits,
            self.exceeded_json(),
            placement_label(&self.bbox_mm),
            self.weight_est_g,
            self.weight_solid_g,
            self.price_sek,
            self.layers,
            self.print_seconds,
            self.energy_kwh,
            self.el_cost_sek,
            self.material_cost_sek,
            trim_num(self.markup),
            self.total_sek
        )
    }

    /// JSON-objekt för en rad i svepläget: samma nycklar som singelkörningen,
    /// men med `"file"` (basename) först.
    pub fn json_with_file(&self, file: &str) -> String {
        let body = self.json();
        format!(
            "{{\"file\":\"{}\",{}",
            escape_json(file),
            &body[1..]
        )
    }
}

/// Passform oberoende av `--nozzle`: `main` om bbox ryms i 256x256x260,
/// annars `aux` om den ryms i 235.5x256x256, annars `nej`.
pub fn placement_label(bbox: &[f64; 3]) -> &'static str {
    fn fits(bbox: &[f64; 3], lim: [f64; 3]) -> bool {
        (0..3).all(|i| bbox[i] <= lim[i])
    }
    if fits(bbox, [256.0, 256.0, 260.0]) {
        "main"
    } else if fits(bbox, [235.5, 256.0, 256.0]) {
        "aux"
    } else {
        "nej"
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// En rad i sveptabellen.
pub struct SweepRow<'a> {
    pub name: &'a str,
    pub analysis: &'a Analysis,
}

fn pad(s: &str, width: usize, right: bool) -> String {
    let len = s.chars().count();
    let fill = width.saturating_sub(len);
    if right {
        format!("{}{}", " ".repeat(fill), s)
    } else {
        format!("{}{}", s, " ".repeat(fill))
    }
}

/// Renderar sveptabellen. Kolumnbredd = max(header, värden), 2 mellanslag
/// mellan kolumner. Sista kolumnen (`Passar`) lämnas utan utfyllnad.
pub fn table(rows: &[SweepRow<'_>]) -> String {
    let headers = ["Fil", "Volym cm³", "Vikt g", "Tid", "El kr", "Total kr", "Passar"];

    let mut data: Vec<[String; 7]> = Vec::with_capacity(rows.len());
    for r in rows {
        let a = r.analysis;
        data.push([
            r.name.to_string(),
            format!("{:.2}", a.volume_cm3),
            format!("{:.2}", a.weight_est_g),
            format_duration(a.print_seconds),
            format!("{:.2}", a.el_cost_sek),
            format!("{:.2}", a.total_sek),
            placement_label(&a.bbox_mm).to_string(),
        ]);
    }

    let mut widths = [0usize; 7];
    for (i, h) in headers.iter().enumerate() {
        widths[i] = h.chars().count();
    }
    for row in &data {
        for i in 0..7 {
            widths[i] = widths[i].max(row[i].chars().count());
        }
    }

    let mut out = String::new();
    let header_cells: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| {
            if i == 6 {
                h.to_string()
            } else {
                pad(h, widths[i], i != 0)
            }
        })
        .collect();
    out.push_str(&header_cells.join("  "));
    out.push('\n');

    for row in &data {
        let cells: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if i == 6 {
                    v.clone()
                } else {
                    pad(v, widths[i], i != 0)
                }
            })
            .collect();
        out.push_str(&cells.join("  "));
        out.push('\n');
    }

    out
}
