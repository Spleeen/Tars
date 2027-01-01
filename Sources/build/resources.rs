// Tars - Ressources de l’exécutable Windows - 29/12/2026 - Nicolas Richard
use std::{env,path::PathBuf,process::Command};
fn main(){
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("version.o");
    for f in ["version.rc","app.manifest","app.ico"]{println!("cargo:rerun-if-changed=assets/{}",f);}
    let result=Command::new("windres.exe").current_dir("assets").args(["--codepage=65001","version.rc","-O","coff","-o"]).arg(&out).status().expect("windres");
    assert!(result.success());
    println!("cargo:rustc-link-arg-bin=Tars={}",out.display());
    println!("cargo:rustc-link-arg-bin=Tars=-Wl,--nxcompat,--dynamicbase,--high-entropy-va");
}
