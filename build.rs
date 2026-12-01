fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut resource: winresource::WindowsResource = winresource::WindowsResource::new();

        resource.set_icon("assets/icon/icon.ico");
        resource
            .compile()
            .expect("failed to embed application icon");
    }
}
