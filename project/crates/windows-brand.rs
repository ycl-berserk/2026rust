//! Both Windows launchers use the same resources, including when installed with Cargo.
use std::{env, error::Error, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=../windows-brand.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }

    const ICONS: &str = "../tcanvas-desktop/icons";
    println!("cargo:rerun-if-changed={ICONS}/tcanvas.rc");
    println!("cargo:rerun-if-changed={ICONS}/icon.ico");
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let source = out.join("tcanvas.rc");
    let version = env!("CARGO_PKG_VERSION");
    let version_num = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let template = include_str!("tcanvas-desktop/icons/tcanvas.rc");
    fs::write(
        &source,
        template
            .replace("@VERSION@", version)
            .replace("@VERSION_NUM@", &version_num),
    )?;
    let (mut tool, resource) = if env::var("CARGO_CFG_TARGET_ENV")? == "msvc" {
        let resource = out.join("tcanvas.res");
        let mut rc = Command::new("rc.exe");
        rc.args(["/nologo", "/fo"]).arg(&resource).arg(&source);
        (rc, resource)
    } else {
        let resource = out.join("tcanvas.o");
        let mut rc = Command::new("windres");
        rc.arg("-i")
            .arg(&source)
            .args(["-O", "coff", "-o"])
            .arg(&resource);
        (rc, resource)
    };
    match tool.current_dir(ICONS).status() {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg-bins={}", resource.display());
        }
        Err(err) => {
            println!(
                "cargo:warning=Skipping TCanvas icon, could not run {:?}: {err}",
                tool.get_program()
            );
        }
        Ok(status) => return Err(format!("Windows resource compiler failed: {status}").into()),
    }
    Ok(())
}
