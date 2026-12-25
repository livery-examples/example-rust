use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=conanfile.py");
    let pkg_config = env::var("PKG_CONFIG").expect("PKG_CONFIG must be set");
    let out = Command::new(&pkg_config)
        .args(["--libs", "example-cpp-codec"])
        .output()
        .expect("failed to invoke pkgconf");
    assert!(
        out.status.success(),
        "pkgconf failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let flags = String::from_utf8(out.stdout).expect("utf-8 pkgconf output");
    let mut expect_dir = false;
    let mut expect_lib = false;
    for tok in flags.split_whitespace() {
        if expect_dir {
            println!("cargo:rustc-link-search=native={tok}");
            expect_dir = false;
        } else if expect_lib {
            println!("cargo:rustc-link-lib={tok}");
            expect_lib = false;
        } else if tok == "-L" {
            expect_dir = true;
        } else if tok == "-l" {
            expect_lib = true;
        } else if let Some(path) = tok.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={path}");
        } else if let Some(lib) = tok.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}
