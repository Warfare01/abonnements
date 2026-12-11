# Abonnements

Application de gestion d'abonnements, hors ligne et en français.
Même code en Rust pour Android (APK) et pour le PC (Windows).

![Logo de l'application](assets/icone-256.png)

## Fonctions

- Noter un abonnement : nom, prix, périodicité (mensuel ou annuel), date, catégorie.
- Résumé en euros : total par mois, total par an, nombre d'abonnements actifs.
- Liste triée par date de renouvellement, avec code couleur : vert, orange à moins de 7 jours, rouge à moins de 3 jours.
- Fiche détaillée avec modification et suppression (avec confirmation).
- Rappels avant chaque renouvellement : interrupteur, choix 1, 3 ou 7 jours, liste des rappels prévus.
- Notifications Android avec le nom, le prix et la date. Elles marchent application fermée et après un redémarrage du téléphone.
- Données stockées sur le téléphone ou le PC, sans compte et sans serveur.

## Installation

Télécharger les fichiers sur la page des versions : https://github.com/Warfare01/abonnements/releases

### Téléphone Android

1. Copier `Abonnements-1.0-Android.apk` sur le téléphone.
2. Toucher le fichier pour l'installer.
3. Autoriser l'installation depuis cette source si Android le demande.
4. Ouvrir l'application, puis écran « Rappels » : activer les rappels et autoriser les notifications.

Configuration : Android 7.0 (API 24) ou plus récent, processeurs arm64 et armv7.

### PC Windows

Lancer `Abonnements-PC.exe`. Les données sont dans `%APPDATA%\Abonnements`.

## Construire

Prérequis : Rust, Android SDK, NDK, Gradle 8.7, Java 21.

### PC

```bash
cargo build --release --bin abonnements
```

### APK Android

```bash
bash scripts/construire-apk.sh
```

Le script compile la bibliothèque Rust pour arm64-v8a et armeabi-v7a, puis empaquette l'APK avec Gradle.
Sortie : `android/app/build/outputs/apk/release/app-release.apk`.

L'APK est signé avec la clé de débogage : il s'installe par sideload, sans Play Store.

### Vérifications

```bash
cargo test --lib
```

### Envoyer sur GitHub

```bash
bash scripts/publier.sh "message de la mise à jour"
```

Le script enregistre les fichiers et les envoie sur `https://github.com/Warfare01/abonnements`.
Les dossiers `target/`, `android/app/build/`, `android/.gradle/` et le fichier `android/local.properties` ne sont pas envoyés : ils se recréent à la compilation ou dépendent de la machine.
Les bibliothèques `android/app/src/main/jniLibs/*.so` sont envoyées : elles permettent de construire l'APK même sans Rust installé.

## Organisation du code

| Chemin | Rôle |
| --- | --- |
| `src/model.rs` | Abonnement, catégories, périodicités, réglages |
| `src/calc.rs` | Totaux, dates de renouvellement, textes en français |
| `src/storage.rs` | Sauvegarde locale au format JSON |
| `src/notify.rs` | Appel des alarmes Android (aucune action sur PC) |
| `src/ui/` | Écrans : accueil, formulaire, détail, rappels, thème |
| `src/lib.rs` | Démarrage PC et Android |
| `android/` | Projet Gradle, activité, notifications et démarrage automatique |
| `android/app/src/main/jniLibs/` | Bibliothèques Rust compilées pour arm64 et armv7 |
| `scripts/construire-apk.sh` | Construction de l'APK |
| `assets/icone-512.png` | Logo : carré bleu arrondi avec un signe euro |
| `assets/icone-256.png` | Même logo, utilisé comme icône de la fenêtre sur PC |
| `android/app/src/main/res/mipmap-*` | Icônes Android selon la densité de l'écran |

## Limites connues

- L'APK est signé avec une clé de débogage. Pour le Play Store, il faut une vraie clé.
- Les rappels exacts peuvent être décalés par l'économie de batterie de certains téléphones.
