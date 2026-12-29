//! Turns the drawing of Nako (components/Nakar/Nako/shaders/crab.frag) into what Rune understands. There is only one drawing: change it there and run `cargo run`.
use naga::{back::wgsl, front::glsl, valid::{Capabilities, ValidationFlags, Validator}};

/// What arrives from Rune: sixteen groups of four numbers, in the order `draw` gives them (rune/settings/src/nako.rs).
const NAMES: &str = "more zone color air pose eyes looks faceSet mouth clawI clawD outside feet1 feet2 feet3 carries";

fn main() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let from = std::fs::read_to_string(here.join("../../../components/Nakar/Nako/shaders/crab.frag")).unwrap();
    let (head, rest) = from.split_once("layout(std140, binding = 0)").unwrap();
    let body = rest.split_once("};").unwrap().1;
    let mut to = head.replace("#version 440", "#version 450");
    to += "layout(std140, set = 0, binding = 2) uniform buf {\n    float stride;\n";
    for n in NAMES.split(' ') { to += &format!("    vec4 {n};\n"); }
    to += "};\nconst float qt_Opacity = 1.0;\nconst vec4 ink = vec4(.13, .07, .10, 1);\n";
    // more: size of the squares, nacre. air: bubble, clock. In a window it holds nothing and is not under the sand
    let body = body.replace("grid", "more.x").replace("shineOn", "more.y").replace("raises", "vec4(0, 0, air.xy)").replace("hand.", "vec4(0).").replace("sandCover", "vec4(0)");
    // The other way round of a square matrix, by hand: not every translator has it
    let body = body.replace("inverse(mat2(dFdx(p0), dFdy(p0)))", "turnback(dFdx(p0), dFdy(p0))");
    to += "mat2 turnback(vec2 a, vec2 b) { float d = a.x * b.y - a.y * b.x; return mat2(b.y, -a.y, -b.x, a.x) / d; }\n";
    // What is called has to come before who calls it
    let body: String = body.lines().filter(|l| !(l.ends_with(");") && !l.starts_with(' ') && !l.contains('{'))).map(|l| format!("{l}\n")).collect();
    let (before, main) = body.split_once("void main() {").unwrap();
    let (main, after) = main.split_once("\n}\n").unwrap();
    to += &format!("{before}{after}\nvoid main() {{{main}\n}}\n");
    let module = glsl::Frontend::default().parse(&glsl::Options::from(naga::ShaderStage::Fragment), &to).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&to)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty()).validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&to)));
    let out = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty()).unwrap();
    // From here on it is about how Rune hands things over: its own block, and pixels of its own
    let out = out.split_once("@fragment").unwrap().0.replace("@group(0) @binding(2) \nvar<uniform> global: buf;", "var<private> global: buf;");
    let mut all = String::from("// Made by rune/nako/shader from components/Nakar/Nako/shaders/crab.frag. Do not edit.\n") + &out;
    all += "@fragment\nfn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {\n    global.stride = u_rune.params[1].z / u_rune.pixel_size.x;\n";
    for (i, n) in NAMES.split(' ').enumerate() { all += &format!("    global.{} = u_rune.params[{i}];\n", if n.ends_with(|c: char| c.is_ascii_digit()) { format!("{n}_") } else { n.to_owned() }); }
    // The colors go out as they are, already multiplied: with `rune_from_srgb` the window draws nothing
    all += "    qt_TexCoord0_1 = in.uv;\n    main_1();\n    return fragColor;\n}\n";
    std::fs::write(here.join("../crab.wgsl"), &all).unwrap();
}
