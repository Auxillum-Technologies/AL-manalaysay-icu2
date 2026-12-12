fn main() {
    let mut config = slint_build::CompilerConfiguration::new().with_style("material".into());
    // Element debug info lets the tests find shown elements on the Slint testing backend.
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        config = config.with_debug_info(true);
    }
    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI compiles");
}
