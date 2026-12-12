#!/usr/bin/env bash
# Construit l'installateur Windows : programme PC puis empaquetage Inno Setup.
# Sortie : dist/Abonnements-4.0.1-Installateur.exe
set -euo pipefail

RACINE="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"

# Le compilateur Inno Setup (ISCC.exe). Modifiable avec la variable ISCC.
ISCC="${ISCC:-$HOME/InnoSetup6/ISCC.exe}"
if [ ! -f "$ISCC" ]; then
  echo "Compilateur Inno Setup introuvable : $ISCC"
  echo "Installez Inno Setup (https://jrsoftware.org/isdl.php), puis relancez :"
  echo "  ISCC=\"/c/Program Files (x86)/Inno Setup 6/ISCC.exe\" bash scripts/construire-installateur.sh"
  exit 1
fi

cd "$RACINE"
echo "1/3 Ressources : icône et images de l'assistant…"
if [ ! -f assets/icone.ico ]; then
  echo "  assets/icone.ico manquant : il est livré avec le dépôt."
  exit 1
fi

echo "2/3 Compilation du programme PC…"
cargo build --release --bin abonnements
cp -f target/release/abonnements.exe dist/Abonnements-PC.exe

echo "3/3 Empaquetage de l'installateur…"
cd installateur
"$ISCC" abonnements.iss

ls -lh "$RACINE/dist/Abonnements-4.0.1-Installateur.exe"
