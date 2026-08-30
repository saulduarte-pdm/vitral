# PRD — Remise en ordre de Vitral

## Problème

Vitral 0.15.1 fonctionne et rend le service attendu : rotation de fonds multi-écran,
discrète, sans gêner une session de production audio. Mais douze features livrées entre
juillet et août 2026 (fonds vidéo, profils, favoris, historique par profil, actions
rapides, pause sélective plein écran, extinction Windows, amorce persistée, six langues)
se sont toutes accumulées au même endroit : l'objet d'état central agrège aujourd'hui
73 champs à plat. Chaque nouvelle feature coûte donc plus cher que la précédente, non
parce que le code est mauvais, mais parce qu'il n'existe plus d'endroit évident où poser
quoi que ce soit.

En parallèle, l'interface a été bâtie sur des maquettes générées, et ça se voit : orange
vif et violet employés côte à côte sans hiérarchie, titres à 32 pixels et boutons à 26
dans une fenêtre utilitaire, arrondis et icônes partout. L'application ne ressemble pas à
ce qu'elle est — un outil système sobre qui tourne en tâche de fond — mais à une page de
présentation. Le décalage est d'autant plus visible que Vitral vit à côté d'une station
audio, entre des fenêtres Windows natives.

Ces deux irritants sont indépendants dans leurs causes mais partagent une contrainte :
l'application marche, elle est utilisée tous les jours, et rien de ce qu'elle fait ne
doit changer.

## Solution

Un chantier de remise en ordre à comportement strictement constant, mené en deux volets
qui ne se croisent pas.

Volet visuel : Vitral prend l'apparence d'un outil Windows 11 moderne, du registre de
PowerToys ou des Paramètres système. La palette reste celle du produit — le violet est
son identité, l'orange son action — mais elle reprend une hiérarchie : le violet porte
l'accent, la sélection, le focus et les actions utilitaires ; l'orange est réservé au seul
Démarrer/Arrêter et n'apparaît nulle part ailleurs. La typographie descend à l'échelle
système. Les icônes deviennent rares et signifiantes. La fenêtre se compacte à mesure que
le texte rétrécit, sans qu'aucun élément ne change de place.

Volet structurel : l'état central cesse d'être une liste plate et devient un assemblage de
blocs par domaine. Ajouter une feature revient alors à toucher un bloc, pas la racine de
l'application.

À l'arrivée, l'utilisateur retrouve exactement l'application qu'il utilisait la veille,
dans une interface qui a l'air choisie, et le mainteneur retrouve une base où la prochaine
feature se pose à un endroit évident.

## Utilisateur cible

Deux profils, servis par le même chantier.

L'utilisateur final est un musicien travaillant sur une station de production audio
Windows 11 multi-écran. Vitral tourne en permanence dans sa zone de notification, il
l'ouvre quelques secondes par jour pour lancer, arrêter, changer de profil ou bannir une
image, et le referme. Il ne veut rien apprendre de nouveau et ne tolère aucune latence
ajoutée pendant une session.

Le mainteneur est le développeur du produit, travaillant en binôme avec des agents de
codage sur des lots courts. Il lit rarement le code en entier : il a besoin qu'un domaine
soit localisable, que la frontière entre deux domaines soit visible, et qu'une
modification ait un rayon d'impact prévisible. C'est lui qui subit les 73 champs.

## User Stories

**US-1** — En tant qu'utilisateur, je veux retrouver après le chantier toutes les
fonctionnalités que j'utilisais avant, afin de ne perdre aucun usage établi.

**US-2** — En tant qu'utilisateur, je veux que mes profils, favoris, historiques,
bannissements et réglages persistés soient lus tels quels après mise à jour, afin de ne
pas reconfigurer l'application.

**US-3** — En tant qu'utilisateur, je veux une fenêtre à la densité d'un outil système
Windows 11, afin qu'elle ne détonne pas à côté de mes autres fenêtres.

**US-4** — En tant qu'utilisateur, je veux que l'orange signale uniquement
Démarrer/Arrêter, afin de repérer l'action principale d'un seul coup d'oeil sans la
confondre avec le reste.

**US-5** — En tant qu'utilisateur, je veux que le violet marque de façon cohérente la
sélection, le focus, les liens et les actions utilitaires, afin de comprendre sans
réfléchir ce qui est actif et ce qui est cliquable.

**US-6** — En tant qu'utilisateur, je veux retrouver chaque commande à la place où elle
était, afin de ne pas réapprendre l'interface.

**US-7** — En tant qu'utilisateur, je veux conserver le thème clair / sombre / auto, afin
que la destylisation ne retire pas ce réglage (global, pas par profil).

**US-8** — En tant qu'utilisateur, je veux que le texte reste lisible dans les six
langues, y compris hindi et chinois, afin que la réduction de taille ne casse pas mon
affichage.

**US-9** — En tant qu'utilisateur, je veux que l'empreinte au repos reste ce qu'elle est,
afin que Vitral continue de ne jamais perturber une session audio temps réel.

**US-10** — En tant qu'utilisateur, je veux que le menu et l'icône de la zone de
notification se comportent à l'identique, afin de garder mes réflexes sur l'usage le plus
fréquent.

**US-11** — En tant que mainteneur, je veux que l'état de l'application soit découpé par
domaine plutôt qu'à plat, afin de poser une nouvelle feature sans toucher la racine.

**US-12** — En tant que mainteneur, je veux que la suite de tests existante passe
intégralement avant et après chaque étape, afin de prouver que le comportement n'a pas
bougé.

**US-13** — En tant que mainteneur, je veux qu'aucune valeur de couleur ne subsiste en dur
dans les écrans, afin qu'un changement de palette se fasse en un seul endroit.

**US-14** — En tant que mainteneur, je veux que les jetons de style portent des noms de
rôle et non de teinte, afin qu'une future variante visuelle ne demande pas de renommage.

**US-15** — En tant que mainteneur, je veux que le chantier avance par tranches livrables
et vérifiables une par une, afin de pouvoir m'arrêter à toute étape sur une application
saine.

**US-16** — En tant que mainteneur, je veux qu'un fichier dépassant encore le plafond
après l'éclatement de l'état soit découpé jusqu'à passer sous 800 lignes hors tests, afin
que la taille reste un signal et pas une fatalité.

## Critères de succès

1. La suite de tests unitaires existante passe intégralement, avant le chantier et après
   chaque tranche livrée.
2. L'état central ne comporte plus de champs de domaine à plat : chaque champ appartient à
   un bloc nommé par domaine.
3. Le décompte des fonctionnalités documentées est identique avant et après : aucune
   entrée retirée.
4. Une configuration, un état et des profils produits par la version 0.15.1 sont chargés
   sans erreur ni perte par la version issue du chantier.
5. Aucune valeur de couleur littérale ne subsiste dans les écrans ni dans le menu de la
   zone de notification : toutes passent par un jeton nommé.
6. L'orange n'apparaît qu'aux emplacements Démarrer et Arrêter, et nulle part ailleurs
   dans l'interface.
7. Le corps de texte et les boutons sont à 14 pixels, les titres à 18, sur tous les
   écrans.
8. Le mot Vitral est le seul texte rendu en Bahnschrift.
9. Un rayon d'arrondi unique de 8 est appliqué ; aucune forme en pilule ne subsiste.
10. Chaque écran compte au plus une icône d'action principale et trois icônes secondaires.
11. Chaque écran présente les mêmes commandes, dans le même ordre, sur le même écran qu'en
    0.15.1 ; une icône peut disparaître dès lors que le libellé reste.
12. Après chaque tranche, tout fichier fait au plus 800 lignes hors modules de test. Si un
    fichier dépasse encore, il est découpé et pas seulement rangé dans un dossier. Le
    plafond porte sur le code de production, à l'exclusion de ce qui suit
    `#[cfg(test)]`.
13. La mesure d'empreinte au repos reste dans l'épaisseur du trait par rapport à la mesure
    de référence existante.
14. L'interface s'affiche sans texte tronqué ni chevauchement dans les six langues.

### Critères UI — refonte Claude Design (`f70f755`)

Les critères 1–14 du chantier de remise en ordre restent la base. Les critères
ci-dessous documentent l'état après implémentation de la spec Claude Design.

| # | Critère | État |
|---|---|---|
| 15 | Bahnschrift pour le seul titre « Vitral » (chrome / accent) | OK |
| 16 | Mode compact 480 px (`COMPACT_W`) | OK |
| 17 | Mode étendu 760 px (`WINDOW_MIN_W`) | OK |
| 18 | Bascule compact ↔ étendu depuis le pied ou la bande statut | OK |
| 19 | Palette oxide (Graphite / Ardoise / Papier), rayon 2 | OK |
| 20 | `TemoinEtat` : pause = anneau oxide, lecture = pastille pleine | OK |
| 21 | Filtre IMG en 5e onglet HISTORIQUE (TOUT / FAVORIS / BANNIS / VID / IMG) | OK |
| 22 | i18n six langues (FR, EN, ES, PT, HI, ZH) exposée dans Paramètres | OK |
| 23 | Couleurs de bandes configurables (`couleurs_bandes` en config) | Config seule — onglet UI à venir |
| 24 | Intervalles de session avec presets (`intervalles_session` en config) | Config seule — onglet UI à venir |
| 25 | Suite de tests verte, 0 warning clippy, binaire release ~4,3 Mo | OK (réf. `f70f755`) |

## Hors périmètre

- Toute réécriture, partielle ou totale.
- La suppression de la moindre fonctionnalité, y compris peu utilisée.
- La réduction du volume de code pour elle-même : chasse au code mort, déduplication ou
  compression de lignes ne sont pas des objectifs et ne justifient aucune modification.
- Tout déplacement, regroupement, réordonnancement ou fusion de commandes dans
  l'interface.
- Toute augmentation d'espacement ou de marge pour compenser la réduction typographique.
- Le retrait du violet ou de l'orange de la palette.
- La suppression du choix de thème clair / sombre / auto.
- Le passage à une interface entièrement neutre, sans couleur d'identité.
- Toute nouvelle fonctionnalité, aussi petite soit-elle, pendant la durée du chantier.
- Le changement de police au-delà des tailles : la police système et la police d'accent
  restent celles en place.
- Toute modification du comportement de la rotation, du rendu vidéo, de l'intégration au
  bureau ou de la zone de notification.
- Toute intervention sur le mécanisme d'ancrage au bureau, sur l'interface de gestion des
  fonds du système, ou sur le dialogue avec le lecteur vidéo externe.
- L'ajout d'une dépendance externe.
- Le support d'une autre version de Windows ou d'une autre plateforme.
- La restructuration en dossiers menée comme chantier propre : ranger un fichier ne
  satisfait pas le plafond de taille, seul le découpage le fait.

## Décisions d'implémentation

**Palette et jetons.** Quatre rôles nommés par fonction et non par teinte : fond
`#0A0A0A`, surfaces `#1C1C1C` et `#2E2E2E`, accent `#AE72F8`, action `#FD723B`. Les jetons
portent les noms `bg`, `surface`, `accent`, `cta`. Aucune couleur littérale n'est écrite
dans un écran : les 19 occurrences restantes hors du système de design (6 dans le bas de
fenêtre, 6 dans l'ossature, 5 dans la zone centrale, 2 dans la zone de notification) sont
converties en jetons.

**Règle d'emploi des deux couleurs.** L'accent violet couvre la sélection, les liens, le
focus et toutes les actions utilitaires : navigation, revue, gestion des dossiers,
profils. L'action orange est strictement réservée aux boutons Démarrer et Arrêter, avec
ses quatre nuances d'état existantes (repos, survol, enfoncé, inerte). Aucun autre emploi
n'est autorisé.

**Typographie.** Segoe UI Variable pour tout le texte, avec repli sur Segoe UI, tel que
déjà chargé. Corps 14, boutons 14, titres 18. Les échelles intermédiaires actuelles
(bouton pleine largeur 22, bouton principal 26, libellé fort 20, libellé seul 24)
disparaissent au profit de cette échelle à trois valeurs. Bahnschrift est réservée au seul
mot Vitral. Les polices non latines chargées à la demande selon la langue restent
inchangées.

**Formes et icônes.** Rayon unique de 8 sur tous les états de widget, les fenêtres et les
menus. Aucune forme en pilule. Par écran : au plus une icône sur l'action principale et
trois icônes sur les actions secondaires ; les icônes en excès sont remplacées par leur
libellé seul.

**Quota d'icônes et bitmaps.** Le quota porte sur les écrans de la fenêtre. Les drapeaux
de langue en sont exemptés : ils sont le seul moyen d'identifier une langue sans la
parler. Les bitmaps d'action embarqués comptent dans le quota au même titre qu'un glyphe :
`+1`, `+10`, la réinitialisation et la mise à la corbeille. Les bitmaps du menu de la zone
de notification sont hors quota, ce menu étant inchangé par US-10.

**Sélecteur de thème.** Les trois options clair / sombre / auto restent au même
emplacement et dans le même ordre. Seule leur forme en pilule disparaît.

**Dimensions.** La fenêtre et les emplacements suivent la réduction typographique, de
l'ordre de 30 %. Sont recalibrées : la largeur de colonne de libellé, les largeur et
hauteur minimales de fenêtre, la hauteur de la zone de revue défilante, la largeur de
revue, et les hauteurs de boutons. L'espacement et les marges ne sont pas augmentés.

**Agencement.** Le mode compact reste ancré en bas à droite, le mode étendu reste en
pleine hauteur. Aucune commande ne change d'écran, de groupe ni de position relative.

**État de l'application.** Les 73 champs à plat de l'objet central sont regroupés en blocs
par domaine — rotation, historique, revue, profils, média, interface. L'objet central
devient l'assemblage de ces blocs. Les noms de champs conservent leur sens actuel ; seul
leur rattachement change.

**Format persisté verrouillé.** Le regroupement de l'état en mémoire ne change ni les noms
ni la forme des fichiers de configuration et d'état sur disque. Aucune imbrication n'est
introduite dans la sérialisation : les fichiers écrits après le chantier sont identiques,
champ pour champ, à ceux écrits avant.

**Invariant d'ordonnancement.** L'ordre des étapes du cycle de rafraîchissement est un
invariant du produit et ne doit pas être réorganisé par commodité : extinction, puis
rafraîchissement, puis bascule, puis minuterie, puis vidéos, puis mise en page.

**Découpage des fichiers.** Il ne s'applique qu'aux fichiers dépassant 800 lignes de code
de production. À l'état des lieux : la zone de notification (1679 lignes de production),
le média (1394) et la mise à jour (1022) doivent être découpés ; la racine (1005) doit
passer sous le plafond par le seul effet de l'éclatement de l'état ; la vidéo (615) est
déjà conforme et n'est pas touchée.

**Ordre d'exécution.** Cadrage, puis plan, puis rédaction du système de design cible, puis
schémas d'architecture, puis implémentation par tranches. Les deux volets sont implémentés
séparément : les écrans ne sont jamais modifiés pour le visuel et pour l'état dans la même
tranche.

**Livraison.** Chaque tranche est autonome : elle laisse l'application fonctionnelle, la
suite de tests verte, et peut être la dernière sans laisser le produit à moitié
transformé.

## Notes complémentaires

**Risques.**

- Le regroupement de l'état central produit un diff mécanique large touchant presque tous
  les modules ; les 549 tests unitaires existants sur 29 modules constituent le seul
  filet, et il faut vérifier qu'ils couvrent bien les domaines déplacés avant de
  commencer.
- La lecture des fichiers de configuration et d'état produits par 0.15.1 doit être testée
  explicitement : un regroupement de champs peut modifier silencieusement le format
  persisté, ce que la décision « format persisté verrouillé » interdit.
- La racine doit perdre 205 lignes de production pour passer sous le plafond, et la
  déclaration de l'objet central en représente environ 180. La marge est étroite : si
  l'éclatement ne suffit pas, il faudra découper la racine et pas seulement la dégonfler.
- La réduction typographique de 30 % est le point le plus risqué pour les langues à fort
  encombrement, en particulier hindi et chinois, dont les glyphes tolèrent mal les petites
  tailles.
- Deux composants sont peints à la main et ne passent pas par le style global : le bouton
  principal pleine largeur et le bouton centré icône plus texte. Ils ne suivront
  automatiquement ni les jetons de couleur, ni l'échelle typographique, ni le rayon
  d'arrondi, et doivent être traités explicitement.

**Dépendances et hypothèses.**

- Aucune dépendance externe nouvelle. La police système est déjà chargée depuis le système
  d'exploitation, avec repli silencieux si absente.
- L'audit consolidé du 2026-07-23 est archivé et soldé : il ne constitue pas un backlog
  concurrent.
- Le chantier suppose qu'aucune feature n'est livrée en parallèle.
- Une mesure de référence de l'empreinte au repos existe déjà et sert de comparatif.
- Le mécanisme d'ancrage au bureau, l'interface système de gestion des fonds et le
  dialogue avec le lecteur vidéo externe sont considérés comme acquis et intouchables pour
  la durée du chantier.
