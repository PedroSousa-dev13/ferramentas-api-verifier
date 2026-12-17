fn main() {
    if !std::path::Path::new("icon.ico").exists() {
        println!("cargo:warning=icon.ico nao encontrado: o exe ficara sem icon");
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("icon.ico");
    match res.compile() {
        Ok(()) => {}
        Err(e) => {
            if cfg!(target_os = "windows") {
                panic!("build.rs: falha a embeber icon.ico no exe: {e}");
            }
            println!("cargo:warning=icon nao embutido (build nao-Windows): {e}");
        }
    }
}
