# Recette manuelle

Ces points ne sont pas couverts par les tests automatiques (COM, interface,
multi-écran). Les vérifier à la main. Les contrôles automatiques avant une
contribution sont dans [CONTRIBUTING.md](../CONTRIBUTING.md).

- [ ] Sélection de plusieurs dossiers (ajout successif).
- [ ] Affichage correct de la liste des dossiers.
- [ ] Suppression d'un dossier de la liste.
- [ ] Démarrer puis Arrêter la rotation.
- [ ] Rafraîchir après ajout ou retrait de fichiers dans un dossier.
- [ ] **Inclure les sous-dossiers** : cocher ou décocher la case, vérifier que le
      total d'un dossier contenant des sous-dossiers d'images change en
      conséquence.
- [ ] **Recommencer grisé** : un dossier à 0 vue affiche le bouton
      « Recommencer » inactif (grisé) ; un dossier avec des vues l'affiche actif.
- [ ] Changement d'intervalle (y compris valeur < 1 s, qui doit être clampée).
- [ ] Comportement réel sur 1, 2 et 3 écrans (une image distincte par écran).
- [ ] Affichage FIT : image entière visible, centrée, mise à l'échelle.
- [ ] Lancement au démarrage : cocher la case, redémarrer la session Windows,
      vérifier que l'application se lance masquée dans la zone de notification ;
      décocher, vérifier qu'elle ne se lance plus.
- [ ] Persistance : fermer puis rouvrir l'application, la config est conservée.
- [ ] **Revoir en cours** : ouvrir le panneau, vérifier numéro d'écran,
      résolution et nom de fichier pour chaque écran ; vérifier chemin complet
      au survol.
- [ ] **Revoir précédentes** : même vérification sur le lot précédent.
- [ ] **Ouvrir** : cliquer Ouvrir sur une image, vérifier qu'elle s'ouvre dans
      la visionneuse Windows par défaut sans que l'application décode l'image.
- [ ] **Bannir** : bannir une image du lot en cours, vérifier que l'écran
      reçoit immédiatement un remplacement et que l'image n'apparaît plus après
      Rafraîchir ; vérifier qu'elle est présente dans `config.json` (champ
      `banned`) et que le fichier source est intact.
- [ ] **Corbeille** : envoyer une image du lot en cours à la Corbeille, vérifier
      le remplacement automatique, puis restaurer depuis la Corbeille pour
      vérifier le caractère réversible.
- [ ] **Persistance des images bannies** : redémarrer l'application, rafraîchir ;
      les images bannies ne doivent pas réapparaître.
- [ ] **Raccourci Win+Maj+V (Revoir en cours)** : fenêtre active puis fenêtre
      masquée, le panneau de revue s'ouvre dans les deux cas.
- [ ] **Raccourci Win+Maj+B (Revoir précédentes)** : même test.
- [ ] **Raccourci Win+Maj+N (Fond suivant)** : les fonds changent immédiatement.
- [ ] **Raccourci Win+Maj+P (Fond précédent)** : après plusieurs rotations,
      cinq appuis montrent cinq fonds distincts (du plus récent au plus
      ancien) ; le sixième affiche « Aucun fond précédent » sans changer
      l'affichage. Fond suivant, puis un recul, ramène le fond qu'on vient
      de quitter.
- [ ] **Raccourci Win+Maj+Espace (Pause / Reprise)** : la rotation se suspend
      puis reprend.
- [ ] **Raccourci Win+Maj+W (Afficher / masquer la fenêtre)** : la fenêtre
      bascule entre visible et masquée.
- [ ] **Changer un raccourci** : modifier les modificateurs et la touche
      principale dans la section Raccourcis, vérifier que le nouveau raccourci
      fonctionne et l'ancien non ; vérifier la persistance dans `config.json`.
- [ ] **Conflit signalé** : saisir une combinaison déjà réservée, vérifier
      l'affichage en rouge avec la mention « déjà utilisé ».
- [ ] **Réinitialiser les raccourcis** : cliquer le bouton, vérifier le retour
      aux valeurs par défaut.
- [ ] **X ou réduire masquent la fenêtre** : fermer ou réduire la fenêtre,
      vérifier que l'icône est présente et que la rotation continue (les
      fonds changent à l'heure prévue).
- [ ] **Menu — Fond suivant** : vérifier le changement immédiat des fonds.
- [ ] **Menu — Fond précédent** : même comportement que Win+Maj+P
      (remontée de pile).
- [ ] **Menu — Pause / Reprise** : vérifier la suspension et la reprise.
- [ ] **Menu — en-tête Vitral** : vérifier que la fenêtre revient au
      premier plan.
- [ ] **Restauration du dernier mode** : ouvrir Paramètres sur un onglet autre
      que Général, masquer (X), double-cliquer sur l'icône ; vérifier que
      Paramètres se rouvrent **sur le même onglet**. Répéter depuis la vue
      étendue, puis depuis la vue compacte.
- [ ] **Revue non restaurée** : ouvrir le panneau de revue, masquer, réafficher ;
      vérifier que la revue est fermée et que la fenêtre a la largeur de son mode.
- [ ] **Menu — Quitter** : vérifier que l'application se termine
      complètement (icône disparue, processus absent du Gestionnaire des tâches).
- [ ] **Argument `--tray`** : lancer `vitral.exe --tray`, vérifier
      qu'aucune fenêtre n'apparaît et que l'icône est présente.
- [ ] **Démarrage Windows masqué** : activer « Lancer au démarrage de Windows »,
      redémarrer la session, vérifier que l'application démarre uniquement dans
      la zone de notification (aucune fenêtre).

## Interface Moderne

Sur un binaire release reconstruit juste avant, deux écrans au moins,
`mpv.exe` à côté de l'exécutable.

- [ ] **Première ouverture** : avec un `%APPDATA%` vide, Vitral s'ouvre en
      Moderne ; avec un `config.json` de la 0.20.0, il s'ouvre en Legacy.
- [ ] **Couleurs de Moderne** : Thème → « Perso », glisser dans le sélecteur ;
      l'interface suit aussitôt. Cliquer un modèle : il s'applique, et les
      couleurs composées restent au bout de la rangée. Relancer : les couleurs sont gardées. Passer
      en Legacy : son habillage n'a pas changé.
- [ ] **Forçage sans écriture** : noter l'empreinte de `config.json` et
      `state.json` dans `%APPDATA%\Vitral`, lancer `vitral.exe --moderne` à
      l'arrêt, quitter ; `config.json` n'a pas changé d'interface.
- [ ] **Bascule en marche** : pendant une vidéo, passer Legacy → Moderne →
      Legacy depuis Paramètres, puis depuis le tray. Fonds, vidéo et pause ne
      bougent pas.
- [ ] **Compact** : largeur 512 px, hauteur au contenu ; ouvrir puis annuler
      « Choisir… » agrandit et rétrécit la fenêtre sans quitter son coin.
- [ ] **Deux écrans** : une seule rangée par écran, boutons alignés d'une
      rangée à l'autre, avec une vidéo sur l'un et une image sur l'autre.
- [ ] **Choisir puis poser une image** : rien ne change avant « Poser » ;
      ensuite seul cet écran change et la voie ne commente pas la réussite.
- [ ] **Poser une vidéo** sur M2 pendant qu'une image est sur M1 : M1 ne bouge
      pas.
- [ ] **Transport** : aucun rond dans les boutons ; Pause en vigueur montre
      l'icône lecture, Pause et Noir en vigueur sont en jaune plein.
- [ ] **Poser une image sur une vidéo** : l'image remplace la vidéo, sans
      écran noir durable.
- [ ] **Échec** : choisir un fichier, le renommer, « Poser » : message de
      refus, le fond reste.
- [ ] **En pause** : poser une vidéo ; elle s'affiche figée et démarre à la
      reprise.
- [ ] **Suivant par écran** : avec une vidéo sur M1, faire avancer M2 ; la
      vidéo de M1 continue.
- [ ] **Précédent** (les deux interfaces) : avec une vidéo sur un écran sans
      historique, « Fond précédent » ne la coupe pas.
- [ ] **Clavier** : Tab parcourt les commandes de gauche à droite avec
      un anneau visible, Entrée
      et Espace les activent, Échap ferme la liste de choix.
- [ ] **Clair, sombre, étendu, six langues** : aucun texte coupé sans infobulle ni
      superposé, en particulier en hindi et en chinois.
- [ ] **Repos** : fenêtre ouverte sur des images seules, l'usage processeur
      reste nul entre deux changements.
