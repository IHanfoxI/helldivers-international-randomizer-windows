fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Helldivers International Randomizer");
        res.set("FileDescription", "Helldivers International Randomizer");
        res.compile().expect("no se pudo incrustar el icono");
    }
}
