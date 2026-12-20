//! Application de gestion d'abonnements.
//!
//! Le même code d'interface sert pour Android et pour le PC.
//! Sur Android, seuls les rappels (notifications) utilisent du code Java.

pub mod calc;
pub mod model;
pub mod notify;
pub mod storage;
pub mod ui;

use std::path::PathBuf;

use eframe::egui;

/// Dossier de sauvegarde sur le PC.
fn dossier_pc() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("Abonnements");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/abonnements");
    }
    PathBuf::from(".")
}

/// Logo de l'application, utilisé comme icône de la fenêtre.
/// Image 64 × 64 : assez nette pour la barre des tâches, et 16 Ko au lieu de 256 Ko en mémoire.
fn icone_fenetre() -> Option<std::sync::Arc<egui::IconData>> {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icone-64.png"))
        .ok()
        .map(std::sync::Arc::new)
}

/// Lance l'application de bureau (Windows, Linux, macOS).
pub fn lancer_pc() -> eframe::Result<()> {
    let chemin = dossier_pc().join(storage::FICHIER);
    let mut fenetre = egui::ViewportBuilder::default()
        .with_inner_size([460.0, 880.0])
        .with_min_inner_size([340.0, 560.0])
        .with_title("Mes abonnements");
    if let Some(icone) = icone_fenetre() {
        fenetre = fenetre.with_icon(icone);
    }
    let options = eframe::NativeOptions {
        viewport: fenetre,
        ..Default::default()
    };
    eframe::run_native(
        "Mes abonnements",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, chemin.clone())))),
    )
}

/// Prépare les appels Java, sur le fil principal, pendant `Activity.onCreate`.
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_on_create(state: &android_activity::OnCreateState<'_>) {
    notify::preparer(state);
}

/// Point d'entrée Android (appelé par la bibliothèque native).
#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    notify::initialiser(&app);
    let chemin = app
        .internal_data_path()
        .map(|dossier| dossier.join(storage::FICHIER))
        .unwrap_or_else(|| PathBuf::from(storage::FICHIER));

    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let resultat = eframe::run_native(
        "Mes abonnements",
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, chemin.clone())))),
    );
    if let Err(erreur) = resultat {
        eprintln!("Erreur de démarrage : {erreur}");
    }
}
