fn main() {
    let named = std::env::var("PROFILE").is_ok_and(|profile| profile != "release");
    let config = slint_build::CompilerConfiguration::new().with_debug_info(named);
    slint_build::compile_with_config("ui/panel.slint", config).expect("slint");
}
