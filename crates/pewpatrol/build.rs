// De webapp (crates/pewpatrol-ui) wordt apart naar wasm gebouwd (scripts/build.sh) en hier ingebakken.
// Bestaat dist/ nog niet, dan een tijdelijke pagina, zodat de server altijd compileert.
fn main() {
    let dist = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../pewpatrol-ui/dist");
    let index = dist.join("index.html");
    if !index.exists() {
        std::fs::create_dir_all(&dist).unwrap();
        std::fs::write(
            &index,
            "<!doctype html><meta charset=utf-8><title>PewPatrol</title><p>De webapp is nog niet gebouwd: <code>scripts/build.sh</code>. De API werkt wel (<a href=/api/status>/api/status</a>).",
        )
        .unwrap();
    }
    println!("cargo:rerun-if-changed=../pewpatrol-ui/dist");
}
