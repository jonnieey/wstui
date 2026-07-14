use std::{env, path::PathBuf, process::Command};

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Update whatsmeow to the latest commit on every build.
    // whatsmeow has no semver releases, only pseudo-versions from git.
    let update = Command::new("go")
        .args(["get", "go.mau.fi/whatsmeow@latest"])
        .current_dir("./lib")
        .status()
        .unwrap();
    if !update.success() {
        panic!("Failed to update go.mau.fi/whatsmeow:\n {:?}", update);
    }

    let tidy = Command::new("go")
        .args(["mod", "tidy"])
        .current_dir("./lib")
        .status()
        .unwrap();
    if !tidy.success() {
        panic!("Failed to run go mod tidy:\n {:?}", tidy);
    }

    let status = Command::new("go")
        .env("CGO_ENABLED", "1")
        .args([
            "build",
            "-C",
            "./lib",
            "-buildmode=c-archive",
            "-o",
            out_dir.join("libgo.a").to_str().unwrap(),
        ])
        .status()
        .unwrap();

    if !status.success() {
        panic!("Failed to build go library:\n {:?}", status);
    }

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=lib");
    println!("cargo:rerun-if-changed=lib/go.mod");
    println!("cargo:rerun-if-changed=lib/go.sum");
    println!(
        "cargo::rustc-link-search=native={}",
        out_dir.to_str().unwrap()
    );
    println!("cargo::rustc-link-lib=static=go");
}
