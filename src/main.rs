fn main() {
    println!("Orion core {}", orion_core::dispatch("app.version", &["app.version"]).unwrap());
}
