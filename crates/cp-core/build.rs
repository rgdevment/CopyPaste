#[path = "words/maker.rs"]
mod maker;

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo names the manifest folder");
    let locales = std::path::Path::new(&manifest).join("../../locales");
    println!("cargo:rerun-if-changed=../../locales");
    println!("cargo:rerun-if-changed=words/maker.rs");
    match maker::generate(&locales) {
        Ok(made) => {
            for warning in made.warnings {
                println!("cargo:warning={warning}");
            }
            let out = std::env::var("OUT_DIR").expect("cargo names the output folder");
            std::fs::write(std::path::Path::new(&out).join("words.rs"), made.code)
                .expect("the generated words are written");
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            panic!("{} problem(s) in the locales", problems.len());
        }
    }
}
