# Ajout de l'option "Bannir / Débannir" dans le menu tray

## Contexte

L'application permet de "bannir" des fichiers pour les filtrer ou les masquer. Cette action n'est actuellement accessible que depuis l'interface principale, ce qui n'est pas pratique pour une action rapide.

## Proposition

Intégrer l'action de "bannir" et "débannir" un fichier directement dans le menu contextuel de l'icône de la barre des tâches (tray), avec une logique par écran.

## Comportement attendu

- Le menu tray liste les écrans où un fichier est affiché.
- Pour chaque écran, une option contextuelle permet de gérer le bannissement du fichier en cours :
    - Si le fichier n'est pas banni, l'option est "Bannir le fichier". Un clic l'ajoute à la liste de bannissement.
    - Si le fichier est déjà banni, l'option devient "Débannir le fichier". Un clic le retire de la liste.
- L'action est immédiate et ne requiert pas l'ouverture de la fenêtre de l'application.
- Le nom du fichier pourrait être affiché dans le menu pour plus de clarté.

## Exemple de structure de menu

- Écran 1 (Fichier: `document_A.pdf`)
  - ... (autres options)
  - **Bannir `document_A.pdf`**
- Écran 2 (Fichier: `video_B_banni.mp4`)
  - ... (autres options)
  - **Débannir `video_B_banni.mp4`**
- ---
- Gérer la liste de bannissement...
