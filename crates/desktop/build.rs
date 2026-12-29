use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let dir = out
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "build"))
        .and_then(|p| p.parent())
        .expect("Cargo profile directory");
    let clr =
        PathBuf::from(env::var_os("WINDIR").unwrap()).join(r"Microsoft.NET\Framework64\v4.0.30319");
    for p in [
        "view",
        "view.rc",
        "app.manifest",
        "../../assets/brand",
        "../../assets/fonts",
    ] {
        println!("cargo:rerun-if-changed={p}")
    }
    let mut c = Command::new(clr.join("csc.exe"));
    c.args([
        "/nologo",
        "/optimize+",
        "/target:library",
        "/platform:x64",
        "/codepage:65001",
        "/r:System.Xaml.dll",
        "/r:System.Web.Extensions.dll",
        "/r:Accessibility.dll",
        "/r:System.Drawing.dll",
    ]);
    for name in [
        "PresentationCore",
        "PresentationFramework",
        "WindowsBase",
        "UIAutomationTypes",
        "UIAutomationProvider",
    ] {
        c.arg(format!("/r:{}/WPF/{name}.dll", clr.display()));
    }
    c.arg(format!("/out:{}/RustDeck.View.dll", dir.display()));
    if env::var("PROFILE").unwrap() == "debug" {
        c.arg("/define:DEBUG");
    }
    for path in fs::read_dir("view").unwrap().flatten().map(|e| e.path()) {
        match path.extension().and_then(|e| e.to_str()) {
            Some("cs") => {
                c.arg(path);
            }
            Some("xaml") => {
                c.arg(format!(
                    "/resource:{},{}",
                    path.display(),
                    path.file_name().unwrap().to_string_lossy()
                ));
            }
            _ => {}
        }
    }
    assert!(c.status().unwrap().success(), "View adapter build failed");
    let fonts = dir.join("fonts");
    fs::create_dir_all(&fonts).unwrap();
    for entry in fs::read_dir("../../assets/fonts").unwrap().flatten() {
        fs::copy(entry.path(), fonts.join(entry.file_name())).unwrap();
    }
    let obj = out.join("view.o");
    assert!(
        Command::new("windres")
            .args(["--preprocessor=type", "-i", "view.rc", "-O", "coff", "-o"])
            .arg(&obj)
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg-bin=rustdeck={}", obj.display());
}
