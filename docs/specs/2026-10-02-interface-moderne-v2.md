# Spec — Interface Moderne v2

**Date :** 2026-10-02  
**Statut :** référence V2, prête à l’emploi (2026-10-02). Le jalon C est codé hors `main`. Le dessin, le suivant par écran et le P4 sont prévus pour cette V2 ; aucun des trois n’est signé pour le codage.  
**Mise à jour du 2026-12-24 :** jalon C, jalon P, suivant par écran et dessin Moderne sont codés. Les décisions qui manquaient sont dans « [Décisions d’implémentation](#décisions-dimplémentation-2026-12-24) » ; là où elles diffèrent du texte plus bas, elles font foi. Restent ouverts : la recette Windows, le P4 et les vignettes.  
**Source :** audit du 2026-09-24, conversation « Vitral interface design audit ».  
**Fiche :** [`BACKLOG-INTERFACE-MODERNE-V2.md`](../archive/BACKLOG-INTERFACE-MODERNE-V2.md)

Cette spec est le point d’entrée. On la relit avant de rouvrir la réflexion ou le code. On ne reprend pas depuis le chat.

---

## Décisions d’implémentation (2026-12-24)

Le mainteneur a demandé de finir l’interface sans validation intermédiaire. Chaque point ouvert a reçu la réponse la plus simple qui reste réversible.

### Coquille

- Reprise depuis zéro sur `main`, selon le contrat du jalon C : le stash local n’a pas servi.
- Moderne est le défaut d’une installation neuve (`config.json` absent), décision du mainteneur du 2026-12-26 après l’essai à deux écrans. Une config existante sans `coquille`, ou illisible, reste en Legacy.
- Moderne propose Clair, Sombre, Auto et, depuis le 2026-12-26, Perso (un fond et une couleur principale). Les habillages sombres et les jetons Perso restent à Legacy et ne sont pas effacés.

### Les trois blocages du jalon P

1. **État après échec.** Deux vérités séparées. `current_batch` reste le dernier média *enregistré* : le tick, le tray, l’historique et les favoris ne lisent que lui. Le résultat de la dernière *tentative* est tenu à part, par écran, en mémoire seulement (`src/app_media/voies.rs`). Après un échec, la voie nomme le fichier tenté, l’échec, puis « Dernier média enregistré : X. Affichage non relu. » Rien n’est reposé. Une vidéo en place n’est coupée qu’après une pose réussie.
2. **Précédent.** Corrigé dans le moteur partagé, donc aussi pour Legacy : un écran sans entrée d’historique garde sa vidéo.
3. **Retenue.** Un média posé à la main tient un intervalle complet de temps actif. Le minuteur est commun à tous les écrans : la pose le réarme, comme un ban ou une corbeille. En pause, l’intervalle plein est mis en réserve et ne s’écoule qu’à la reprise. Un échec ne réarme rien. Une vidéo tient jusqu’à sa fin. Rien n’est persisté : après un redémarrage, l’amorce habituelle s’applique.

### Poser

- Actif seulement rotation lancée et hors écran noir. Possible en pause : une vidéo démarre alors figée sur sa première image.
- Possible sur un écran gelé par le plein écran, parce que le geste est explicite. « Suivant » y est inactif.
- L’appel est différé d’une frame, pour que « En cours » soit peint avant le blocage du shell ou de mpv.
- Le moniteur est identifié par son chemin d’appareil, capturé à l’ouverture de la liste. S’il a disparu, la pose est refusée.
- « Plusieurs vidéos » décochée et vidéo déjà sur un autre écran : la pose est refusée et la raison affichée.
- **Fichier hors dossiers : autorisé**, mention « hors dossiers ». Il reste jusqu’au tirage suivant et n’entre pas dans `seen`. Banni, absent ou non pris en charge : refusé.

### Suivant par écran

Tirage dans la playlist courante pour un seul écran. Les autres écrans, leurs vidéos et la pause ne bougent pas. Sans média à tirer, un message le dit : ce geste ne noircit rien et n’arrête pas la rotation. Présent dans la voie Moderne ; aussi par le pipe local (`rotation.advance_display`) ; pas encore dans le tray ni les raccourcis.

### Disposition : retour du mainteneur (2026-12-24)

La disposition des maquettes, une voie de trois rangées par écran, est **rejetée** à l’essai : avec deux écrans la vue compacte doublait, et les actions étaient trop loin de « Choisir… ». Le rendu est gardé. Moderne reprend l’organisation de Legacy, une rangée par écran, en y ajoutant « Choisir… » et le suivant par écran à côté des autres actions. En étendu, transport, voies et pied sont en bas, comme dans Legacy. Cette section fait foi sur les maquettes et sur le reste du texte.

### Écarts avec les maquettes

- Voie image : nom du fichier, sans heure du prochain fond ni compteur « 00:31 / 00:45 ». Un compteur réveillerait l’interface chaque seconde pour chaque écran, ce que la règle de sobriété exclut. Les vidéos gardent position et durée : la boucle tourne déjà pour elles.
- Bouton Suivant ajouté à côté de « Choisir… », boutons ± ajoutés à l’intervalle.
- Retours du mainteneur à l’essai (2026-12-24) : pas de rond dans les boutons de lecture, et pas de « Confirmé par Windows ». La voie ne montre plus que « En cours » et les échecs ; « Lancée » et « Non relu » sont retirés avec, pour la même raison. Les verdicts restent distincts dans le code.
- Couleurs : le mainteneur a jugé le premier rendu trop fade (2026-12-24). Les rôles de Legacy reviennent, dans les teintes d’Instrument avivées ; Poser est en cuivre plein, Démarrer et Arrêter sont cernés de cuivre comme dans Legacy (le pavé plein a été essayé et rejeté), VID, IMG et les sauts sont colorés, le favori est violet. Table dans [`DESIGN.md`](../DESIGN.md).
- La page Paramètres garde sa structure et prend les couleurs Instrument.
- Vignettes absentes : elles contredisent « aucune image décodée ni chargée en RAM ».

### Pas fait

- **P4**, dossier assigné à un écran : le modèle n’est pas tranché (assignation ou pools, écran débranché, épuisement).
- **Recette Windows** : à faire sur un binaire release reconstruit, liste dans [`RECETTE.md`](../RECETTE.md).

---

## Deux portes

| Porte | On reprend quand | On ne fait pas |
|--------|------------------|----------------|
| **Réflexion** | Fermer les trois blocages du jalon P, puis le suivant par écran et le P4, dans cet ordre | Coder `poser_choisi`, un suivant ciblé, ou une assignation dossier → écran |
| **Implémentation** | Rejouer le jalon C sur le `main` d’aujourd’hui, puis la recette témoin | Appliquer le stash tel quel ; dessiner Moderne ; changer le moteur média |

Moderne par défaut pour les nouvelles installations : acquis le 2026-12-26 (voir « Coquille » plus haut).

---

## Direction tranchée

Vitral gagne une seconde interface, **Moderne**, à côté de **Legacy** (l’interface actuelle, inchangée).

Le choix est un choix d’**interface**. Il reste distinct du thème clair/sombre, du compact/étendu, et de la version du programme. Les deux coquilles partagent le même `App`, le même moteur de rotation, les mêmes `config.json` / `state.json` métier.

La direction associe :

- les principes de Dieter Rams : utilité, compréhension immédiate, honnêteté des états, retenue, pérennité, précision des détails ;
- l’énergie d’un instrument compact : commandes franches, hiérarchie lisible, plaisir de piloter un outil précis.

On ne copie ni Braun, ni Teenage Engineering, ni Windows : pas de disposition reconnaissable, pas de faux afficheur, pas de palette empruntée, pas de typographie signature, pas de décor « rétro-technique ». L’identité vient de la fonction : voir et commander ce qui est affiché sur chaque moniteur. Les fonds restent le contenu riche ; l’interface est un cadre calme.

Aucune fonction actuelle ne disparaît, ne devient inaccessible, ni ne change de sens dans Legacy.

---

## Jalon C — coquille

**Accord du 2026-09-24 : chantier autonome, autorisé.**  
**Code :** stash git `wip coquille avant recette pause` (2026-09-24 13:52, base `df44db5`). **Absent de `main`.**  
**Dessin :** les deux coquilles peignent encore la régie actuelle. Moderne n’est pas l’interface du produit.

### Contrat

- Défaut : `Moderne` sans `config.json`, `Legacy` pour toute config existante. Le champ `coquille` n’est pas écrit dans le JSON tant qu’il vaut Legacy, pour ne pas réécrire une config antérieure.
- `--legacy` et `--moderne` ne valent que pour ce processus. Le dernier des deux l’emporte. `--tray` ne force rien. Ils n’appellent pas `persist` ni `persist_state`.
- Une seconde instance sort **avant** de lire ces drapeaux. Elle réveille la fenêtre. Elle ne change pas la coquille du processus déjà vivant.
- Le choix durable passe par Paramètres → Général → bande Interface, ou par le menu tray « Interface » placé **après** Quitter (pour ne pas décaler les sous-menus d’écran). Ce geste écrit `config.json` et laisse `state.json` intact. Il ne change ni le lot, ni la pause, ni un scan en cours.
- JSON illisible : `Config::load` retombe sur Legacy en mémoire. Un forçage `--moderne` de session s’applique quand même, sans écrire.
- Si le thread UI est bloqué, le retour est : terminer le processus, relancer avec `--legacy`. Ce drapeau restaure **l’état déjà persisté**. Il ne restaure pas le lot en mémoire, ni nécessairement le fond encore visible sur le bureau. L’interface ne doit pas laisser croire qu’elle a relu le bureau.

### Ce que le stash contient

Fichiers suivis (160 lignes) : `src/config.rs` (`enum Coquille`), `src/main.rs` (module + commentaire d’instance), `src/app_interface.rs`, `src/app_new.rs`, `src/app_update/mod.rs`, `src/app_update/tray.rs`, `src/app_update/tests_support.rs`, `src/tray/*`, `src/ui_parametres/mod.rs`, `src/i18n/*`.

Fichiers non suivis, dans le même stash : `src/coquille.rs` (forçage, `choisir_coquille`, six tests), `src/ui_parametres/coquille.rs` (bande Interface).

Les six tests couvrent : dernier drapeau, instance secondaire, JSON illisible sans écriture, secours `--legacy` (octets, date, journal de persistance à zéro), geste durable sans toucher au lot ni à `state.json`, et le fait que des octets identiques ne prouvent pas l’absence d’écriture.

### Ce que le stash ne contient pas

`poser_choisi`, le correctif de Précédent, les vignettes, le dessin Moderne.

### Reprise d’implémentation

`main` a bougé depuis `df44db5` (pause plein écran, intervalle, sonde cloaked, accrochage barre, extraction de `App::new`). Un `stash pop` sur `main` actuel va casser.

1. Branche `feat/coquille-interface` depuis le `main` courant. Ne pas committer sur `main`.
2. Relire `src/coquille.rs` et `src/ui_parametres/coquille.rs` depuis le stash (`stash@{0}^3` tant que le message reste `wip coquille avant recette pause`). Réappliquer le contrat sur les fichiers d’aujourd’hui, en particulier l’unicité d’instance et la persistance.
3. `cargo test --bin vitral coquille::` puis les tests de persistance de `config.json` / `state.json`.
4. Recette manuelle, pas encore faite :
   - fichiers témoins avant/après : `--legacy` ne réécrit ni `config.json` ni `state.json` ;
   - Legacy affiche son état quand le bureau montre encore un ancien fond ; le décalage est libellé, pas nié ;
   - bascule pendant une opération (rotation, scan, vidéo) : le lot ne bouge pas ;
   - processus vivant mais fenêtre inutilisable : le tray reste le retour ; une seconde instance avec `--legacy` ne fait que réveiller.

Le stash se supprime seulement après que cette branche compile et que la recette témoin est notée ici.

---

## Jalon P — poser un média sur un seul écran

**Base de spec sérieuse le 2026-09-24. Pas signé pour le codage.**

Parcours visé, absent de Legacy :

1. **Choisir** (historique de cet écran, favoris, puis un fichier) ne pose rien. Échap annule.
2. Le puits montre **ce qui est affiché**. Le fichier choisi apparaît à côté, plus petit, « choisi · non posé ».
3. **Poser** n’est actif que si le choix diffère de l’affiché. Il ne passe ni par le suivant global, ni par `kill_all_videos`, ni par `apply_batch_on`.
4. Les autres écrans ne sont pas le sujet du geste.

« Suivant cet écran » (tirage) n’est pas ce parcours. Il est prévu à part, plus bas.

### Trois blocages à fermer par écrit avant tout code

1. **État après échec.** « Échec sans restauration » laisse le dernier chemin enregistré alors que la voie dit que l’image n’est peut-être plus à l’écran. Il faut séparer **dernier média enregistré** et **résultat de la dernière tentative** (vérifié, non relu, inconnu), et dire ce que font le tick, le tray et l’historique dans cet écart. Le libellé de la voie ne suffit pas. Ne pas confondre « repose tentée », « chemin accepté mais non relu » et « image précédente confirmée par Windows » (`GetWallpaper` confirme un chemin, pas les pixels).
2. **Précédent.** Le moteur peut tuer la vidéo d’un écran sans entrée d’historique et ne rien lui reposer. Décider : parité immédiate avec Legacy plus un correctif métier à part, ou correction du moteur partagé avec tests Legacy. Ne pas présenter ça comme une conséquence acceptable du nouveau parcours.
3. **Retenue.** Règle calculable du temps actif restant : quand il décrémente, comment pause, STOP, plein écran et « pose réussie mais non relue » se combinent, ce qui arrive à l’échéance, ce que font un changement d’intervalle et un redémarrage. « Geler l’horloge comme le tick » n’est pas encore cette règle.

### Décision produit encore ouverte

Poser un fichier **hors** profil et dossiers actifs : autorisé ou non ; affiché seulement jusqu’au prochain tirage ou entré dans `seen` ; comment l’interface dit la provenance. Le profil et la playlist ne changent pas ; l’explication de ce cas manque.

### Vérité d’affichage (piste, à garder quand P s’ouvrira)

| Verdict | Sens |
|---------|------|
| En cours | Pose non terminée |
| Confirmé par Windows | Image, `GetWallpaper` égale le chemin après la dernière tentative |
| Non relu | `SetWallpaper` accepté, lecture impossible ou non refaite |
| Lancée | Vidéo : mpv a démarré. Ce n’est pas « à l’écran » |
| Échec image / moniteur / vidéo | Fichier illisible, moniteur, ou mpv |

« Confirmé » n’est jamais déduit du lot interne ni d’un clic. Legacy continue de n’afficher que les erreurs.

Identité du moniteur au clic : chemin d’appareil capturé, pas le numéro de ligne. Migrer `disabled_screens` vers ce chemin : **pas dans le jalon C**.

---

## Vignettes

Prototype autorisé **en parallèle**, pas un engagement.

Puits fixe paysage 96×54 comme piste. Portrait et ultralarge : ajuster dans le cadre, bandes neutres, le puits ne fait pas croire qu’il montre le recadrage du bureau. Vidéo : pas de second mpv. Échec ou délai : VID/IMG + nom, chemin complet au survol.

Source à prouver : miniature seule via l’usine d’images du Shell (`GetImage`), qui échoue s’il n’y a pas de miniature — alors repli textuel. Le cache de fonds Windows n’est pas un contrat par moniteur. Budget à mesurer sur la machine de travail (décodage, textures, concurrence), pas seulement les ~20 Ko RGBA d’une vignette.

---

## Direction visuelle — piste, non signée

Maquette CSS hors dépôt, cadre mesuré **480×505**. Hauteurs de voie : focus image **111**, vidéo avec seeks **109**, choix en attente **140**. Cette maquette est antérieure à la largeur retenue. Compact Moderne fait **512** (décision du 2026-12-24, largeur miniature du design system Instrument) ; Legacy reste à **480** (`COMPACT_W`). En dessous, on ne rétrécit pas. Au-delà de la hauteur utile, la liste des voies défile ; transport et pied restent.

Piste, pas signature : le seul aplat coloré est le média. Poser est le seul bouton plein, et seulement quand il y a quelque chose à engager. Clair et sombre restent le thème déjà persisté.

La validation artistique est distincte du moteur : prototype **egui** réel, clair et sombre, compact et étendu, images portrait et ultralarges, clavier, au moins trois écrans. Les 480×505 ne sont pas une recette Windows.

---

## Prévu pour la V2, avec le design

Même statut que le dessin Moderne : inscrits dans la V2, pas encore spécifiés pour le code. Le geste global « tout le monde » reste.

### Suivant par écran

Fiche : [`BACKLOG-SUIVANT-PAR-ECRAN.md`](../archive/BACKLOG-SUIVANT-PAR-ECRAN.md).

Le suivant global avance tous les écrans et coupe la vidéo de l’autre. Il manque un geste manuel sur **un** écran, qui laisse l’autre en place. Le tick automatique épargne déjà une vidéo encore active : ce n’est pas le sujet.

Ce geste tire le média suivant. Il ne choisit pas un fichier. Il n’assigne pas un dossier.

### P4 — dossier assigné à un écran

Gelé le 2026-07-02 faute d’un besoin avéré. **Le 2026-10-02, le gel est levé comme report : le P4 est prévu pour la V2.** Toujours pas de code tant qu’une spec n’a pas tranché le modèle.

Assigner des dossiers à un écran, ou figer un écran pendant que les autres tournent. Plus large que le suivant ciblé : playlist, config, state, UI. Décisions encore ouvertes : assignation dossier → écran ou pools par écran ; écran débranché ; épuisement par dossier. Détail d’origine : [`specs/2026-07-02-backlog.md`](../archive/specs/2026-07-02-backlog.md), section P4.

Ordre de réflexion : d’abord les trois blocages du jalon P, ensuite le suivant ciblé, ensuite le P4. Le P4 s’appuie sur le fait qu’un écran peut déjà vivre sans que l’autre bouge.

---

## Hors périmètre de cette v2

- Imposer Moderne aux installations existantes, ou aux nouvelles, avant signature du jalon P.
- Harmoniser visuellement Legacy.
- Copier une marque.
- Veille d’écran.
- Miniatures comme fonction livrée tant que le prototype n’a pas de mesure.
