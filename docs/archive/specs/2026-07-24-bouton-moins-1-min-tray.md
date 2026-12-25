# Ajout d'un bouton "-1 min" dans le menu tray pour chaque écran

**Contexte:**
L'utilisateur souhaite pouvoir revenir en arrière rapidement dans la lecture vidéo, même en configuration multi-écrans, directement depuis l'icône de la barre des tâches.

**Proposition:**
Le menu contextuel de l'icône de l'application (tray) doit refléter les écrans sur lesquels une vidéo est en cours de lecture. Pour chaque écran actif, une option "-1 min" sera disponible.

**Comportement attendu:**
- Le menu tray listera les écrans où une vidéo est jouée (par exemple, en tête de menu : "Écran 1", "Écran 2").
- Pour chaque écran listé, une option "Reculer de 1 min" lui sera associée.
- Un clic sur l'option "-1 min" d'un écran spécifique déplace la tête de lecture de la vidéo sur **cet écran uniquement** de 60 secondes vers l'arrière.
- Si aucune vidéo n'est active sur aucun écran, le menu peut soit être simplifié, soit afficher les options grisées.
