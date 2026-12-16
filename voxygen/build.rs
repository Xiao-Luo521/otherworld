#[cfg(windows)]
fn main() {
    //Set executable logo with winres here:
    let mut res = winres::WindowsResource::new();
    if let Ok(path) = std::env::var("WINRES_TOOLKIT_PATH") {
        res.set_toolkit_path(&path);
    }
    res.set_icon("../assets/voxygen/logo.ico");
    res.compile().expect("failed to build executable logo.");
}

#[cfg(not(windows))]
fn main() {}
