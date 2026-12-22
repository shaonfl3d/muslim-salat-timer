fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint UI compile failed");

    // Embed the icon into the .exe (Windows only)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Muslim Salat Timer");
        res.set("FileDescription", "Muslim Salat Timer");
        res.compile().expect("Windows resource compile failed");
    }
}
