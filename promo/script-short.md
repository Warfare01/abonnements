# Short de présentation « Abonnements »

Format : vertical 1080 × 1920, 30 images par seconde, 43 secondes.
Voix : femme, français de France (voix neuronale Microsoft, « Denise »).
Fichier : `promo/short-abonnements.mp4` (son inclus, prêt pour YouTube, TikTok ou Instagram).

## Texte et minutage

| # | Durée | Voix (ce qu'on entend) | Texte à l'écran | Image |
|---|-------|------------------------|-----------------|-------|
| 1 | 9,7 s | « Combien vous coûtent vraiment vos abonnements ? Netflix, Spotify, la salle de sport : la note monte vite, et personne ne la surveille. » | Combien ça coûte, vraiment ? | Accueil avec 4 abonnements |
| 2 | 6,8 s | « Abonnements garde tout au même endroit. Vous voyez d'un seul coup d'œil ce que vous payez par mois et par an. » | Tout au même endroit / par mois et par an | Détail d'un abonnement |
| 3 | 6,8 s | « Ajoutez un service en quelques secondes : le prix, la date de renouvellement, et une catégorie de couleur. » | Ajouté en 10 secondes | Formulaire |
| 4 | 8,8 s | « Avant chaque renouvellement, une notification vous prévient. Un jour, trois jours, une semaine, ou le délai que vous choisissez. » | Un rappel avant / chaque prélèvement | Écran Rappels |
| 5 | 10,8 s | « Pas de publicité, pas de compte à créer. L'application est gratuite, sur Android et sur PC. Le lien de téléchargement est dans la description. » | Gratuit / Android et PC | Accueil |

Total : 42,9 secondes.

## Réglages de publication

- YouTube Shorts : le format vertical est accepté tel quel. Mettre le lien du dépôt dans la description.
- TikTok et Instagram : ajouter la légende et 3 à 5 mots-clés (`#abonnements #budget #android`).
- Sous-titres : le texte à l'écran reprend la voix, mais les sous-titres automatiques de la plateforme restent utiles.
- Musique : aucune. La voix seule suffit ; ajouter une musique douce à 20 % si besoin sur la plateforme.

## Comment refaire la vidéo

1. Installer Node puis, dans un dossier de travail : `npm install msedge-tts ffmpeg-static`.
2. Écrire les 5 phrases dans un script Node qui appelle `msedge-tts` avec `fr-FR-DeniseNeural` (une sortie MP3 par phrase).
3. Passer chaque phrase dans ffmpeg avec la capture d'écran correspondante (voir `faire.sh` dans l'historique de travail) : 1080 × 1920, fond `#0B0F16`, capture réduite à 720 × 1440 avec un cadre `#1A2130`, titre au-dessus.
4. Assembler les 5 parties avec ffmpeg (`concat`), son en AAC 128 kb/s.

Autre voix possible : `fr-FR-RemyMultilingualNeural` (homme) ou `fr-FR-VivienneMultilingualNeural`.
