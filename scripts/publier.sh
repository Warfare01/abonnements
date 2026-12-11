#!/usr/bin/env bash
# Enregistre les changements et les envoie sur GitHub.
# Usage : bash scripts/publier.sh "message de la mise à jour"
set -euo pipefail

RACINE="$(cd "$(dirname "$0")/.." && pwd)"
MESSAGE="${1:-Mise à jour}"
cd "$RACINE"

git add -A
if git diff --cached --quiet; then
  echo "Rien à enregistrer : le projet est déjà à jour."
  exit 0
fi

git commit -m "$MESSAGE"
git push origin main
echo "Envoyé sur GitHub."
