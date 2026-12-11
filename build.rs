//! Donne au programme Windows son icône (celle du logo).
//! Sur Android, rien ne change.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/application.rc");
    println!("cargo:rerun-if-changed=assets/icone.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc) = trouver_rc() else {
        println!("cargo:warning=rc.exe introuvable : le programme garde l'icône par défaut");
        return;
    };

    let sortie = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("application.res");
    let resultat = Command::new(&rc)
        .args(["/nologo", "/fo"])
        .arg(&sortie)
        .arg("assets/application.rc")
        .status();

    match resultat {
        Ok(etat) if etat.success() => {
            println!("cargo:rustc-link-arg-bins={}", sortie.display());
        }
        _ => println!("cargo:warning=compilation de l'icône échouée"),
    }
}

/// Cherche rc.exe dans le kit de développement Windows.
fn trouver_rc() -> Option<PathBuf> {
    let kits = std::env::var("ProgramFiles(x86)")
        .or_else(|_| std::env::var("ProgramFiles"))
        .ok()?;
    let base = PathBuf::from(kits).join("Windows Kits/10/bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&base)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.reverse();
    for version in versions {
        for machine in ["x64", "x86"] {
            let candidat = version.join(machine).join("rc.exe");
            if candidat.is_file() {
                return Some(candidat);
            }
        }
    }
    None
}
