// Entrée de l'application pour le PC (Windows, Linux, macOS).
// Sur Android, le point d'entrée est `android_main` dans src/lib.rs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    abonnements::lancer_pc()
}
