#[cfg(windows)]
fn main() {
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("ProductName", "AstroEyes");
    res.set("FileDescription", "AstroEyes — Astronomical Image Enhancement");
    res.compile().expect("Failed to compile Windows resources");
}

#[cfg(not(windows))]
fn main() {}
