# Plan : Remise en ordre de Vitral

> PRD source : `docs/PRD.md`

Dix-neuf tranches. Une tranche = une PR. Chaque tranche laisse l'application
fonctionnelle, la suite de tests verte, et peut être la dernière du chantier.

## Décisions architecturales

Décisions durables qui s'appliquent à toutes les tranches.

- **Ordre des volets** : le volet visuel est entièrement livré avant que le volet état
  ne commence. Aucune tranche ne contient les deux. Un écran n'est jamais modifié pour
  la destylisation et pour le regroupement d'état dans la même PR.

- **Jetons de couleur** : quatre rôles nommés par fonction, jamais par teinte —
  `bg` (`#0A0A0A`), `surface` (`#1C1C1C` et `#2E2E2E`), `accent` (`#AE72F8`),
  `cta` (`#FD723B`). Aucune valeur littérale ne subsiste dans un écran ni dans le menu
  de la zone de notification.

- **Règle des deux couleurs** : `accent` couvre sélection, focus, liens et toutes les
  actions utilitaires (navigation, revue, dossiers, profils). `cta` est strictement
  réservé à Démarrer et Arrêter, avec ses quatre nuances d'état existantes (repos,
  survol, enfoncé, inerte). Aucun autre emploi n'est autorisé.

- **Échelle typographique** : trois valeurs et pas une de plus — corps 14, boutons 14,
  titres 18. Segoe UI Variable avec repli Segoe UI. Bahnschrift uniquement sur le mot
  Vitral. Les polices non latines chargées à la demande restent inchangées.

- **Formes** : rayon unique de 8 sur widgets, fenêtres et menus. Aucune forme en pilule.

- **Quota d'icônes** : par écran de la fenêtre, au plus une icône d'action principale et
  trois icônes secondaires. Les bitmaps d'action embarqués (`+1`, `+10`,
  réinitialisation, corbeille) comptent au même titre qu'un glyphe. Les drapeaux de
  langue sont exemptés. Le menu de la zone de notification est hors quota.

- **Agencement figé** : aucune commande ne change d'écran, de groupe ni de position
  relative. Une icône peut disparaître dès lors que le libellé reste. Aucun espacement
  ni marge n'est augmenté pour compenser la réduction typographique.

- **Blocs d'état** : six blocs de domaine — revue, historique, profils, rotation, média,
  interface. L'objet central devient l'assemblage de ces blocs. Les noms de champs
  conservent leur sens actuel ; seul leur rattachement change.

- **Ordre de migration des domaines** : revue, puis historique, puis profils, puis
  rotation, puis média, puis interface. Les domaines les plus isolés d'abord ; média et
  interface en dernier, leur couplage COM et interface étant le plus fort. Si deux
  domaines s'empruntent au point que les séparer casse la compilation trois fois plus
  que les migrer ensemble, l'appariement est autorisé mais doit être noté dans ce
  fichier. C'est une exception, pas la règle.

- **Format persisté verrouillé** : `config.json` et `state.json` sont inchangés, champ
  pour champ. Le regroupement en mémoire n'introduit aucune imbrication dans la
  sérialisation. Un fichier écrit après le chantier est identique à un fichier écrit
  avant.

- **Invariant d'ordonnancement** : l'ordre des étapes du cycle de rafraîchissement est
  un invariant du produit — extinction, rafraîchissement, bascule, minuterie, vidéos,
  mise en page. Il n'est jamais réorganisé par commodité, y compris pendant le découpage
  du fichier de mise à jour.

- **Plafond de 800 lignes, dette figée** : le plafond porte sur le code de production, à
  l'exclusion de ce qui suit `#[cfg(test)]`.
  - Tout fichier qui commençait sous le seuil y reste. Tout fichier nouveau naît sous le
    seuil.
  - Règle générale de dette figée : tout fichier de production déjà au-dessus de 800
    lignes, touché par une phase, doit finir avec un nombre de lignes inférieur ou égal
    à son nombre au départ de cette phase. La règle s'applique à toutes les phases sans
    exception, qu'elle soit ou non rappelée dans leurs critères d'acceptation. Toute
    exception exige une note explicite dans le Journal des exceptions et une tranche de
    découpage identifiée immédiatement après.
  - Points chauds concernés à l'état des lieux : `tray.rs` (1679), `app_media.rs`
    (1394), `app_update.rs` (1022), `main.rs` (1005).
  - Ces trois fichiers sont soldés par des tranches de découpage dédiées, placées après
    le volet visuel, juste avant ou juste après la PR du domaine concerné, jamais dans
    la même PR qu'une destylisation.
  - Le découpage est un vrai découpage : ranger un fichier dans un dossier ne satisfait
    pas le plafond.
  - La vidéo (615) est conforme et hors de ces tranches de découpage forcé. Son noyau
    WorkerW / mpv n'est pas découpé.

- **Hors périmètre permanent** : aucune fonctionnalité retirée, aucune fonctionnalité
  ajoutée, aucune dépendance externe, aucune chasse au code mort, aucune modification du
  comportement de rotation, rendu vidéo, ancrage au bureau ou zone de notification.

---

## Phase 1 : Filet de compatibilité persistée et mesure de référence

**User stories** : US-2, US-9, US-12

### Ce qu'on livre

Aucun changement de comportement. On installe le filet qui rendra vérifiables les
dix-huit tranches suivantes : des fichiers `config.json` et `state.json` réels produits
par la version 0.15.1 sont figés comme fixtures de test, chargés, puis vérifiés champ par
champ. On relève également l'empreinte au repos avant que quoi que ce soit ne bouge, et
on constate l'état des lieux du plafond de lignes fichier par fichier.

Cette tranche est posée en tête plutôt qu'à l'entrée du volet état : la mesure
d'empreinte n'a de valeur que prise avant la première modification, visuelle comprise.

Le test principal n'est pas une comparaison octet pour octet. `Config::load` applique des
défauts, migre les configurations anciennes où des champs sont absents, et normalise le
profil actif — un fichier ancien parfaitement valide ressort donc légitimement différent
après réécriture. Une comparaison octet pour octet ne serait un test correct que sur des
fixtures déjà au format courant et entièrement normalisées ; elle est admise à ce titre,
en complément, jamais comme test principal.

### Critères d'acceptation

- [ ] Des fixtures réelles de `config.json` et `state.json` issues de 0.15.1 sont
      versionnées, y compris des variantes anciennes à champs absents.
- [ ] Chacune se charge sans erreur.
- [ ] Des assertions sémantiques couvrent tous les champs existants de chaque fixture.
- [ ] Les migrations attendues sont vérifiées non destructives : aucun champ présent en
      entrée n'est perdu ou altéré au chargement.
- [ ] Un cycle sauvegarde puis rechargement rend un état normalisé égal à l'état
      normalisé de départ.
- [ ] Un test échoue si un champ persisté est renommé, supprimé ou déplacé, ou si un
      fichier persistant change de nom ou d'emplacement.
- [ ] La comparaison octet pour octet, si elle est ajoutée, ne porte que sur des fixtures
      déjà au format courant et normalisées.
- [ ] La mesure d'empreinte au repos est relevée et consignée comme référence du
      chantier.
- [ ] Le décompte de lignes de production par fichier est consigné comme état des lieux
      de la dette figée.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

Aucune — démarrable immédiatement.

---

## Phase 2 : Socle de jetons et échelle typographique

**User stories** : US-3, US-13, US-14

### Ce qu'on livre

Le système de design expose les quatre jetons de couleur nommés par rôle, l'échelle
typographique à trois valeurs et le rayon unique. Le style global des widgets les
consomme. Les écrans continuent d'utiliser leurs valeurs littérales : ils sont convertis
un par un dans les tranches suivantes, et comme les valeurs sont identiques, l'interface
reste cohérente pendant la conversion.

Effet visible dès cette tranche : tout ce que porte le style global adopte le rayon 8 et
le corps à 14.

### Critères d'acceptation

- [ ] Les jetons `bg`, `surface`, `accent` et `cta` existent et portent les valeurs du
      PRD.
- [ ] Aucun nom de jeton ne mentionne une teinte.
- [ ] L'échelle typographique n'expose que trois valeurs : corps 14, boutons 14,
      titres 18.
- [ ] Un rayon unique de 8 est exposé et appliqué par le style global.
- [ ] Les échelles intermédiaires (22, 26, 20, 24) ne sont plus référencées par le style
      global.
- [ ] L'application démarre, tourne et s'arrête sans régression fonctionnelle.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 1

---

## Phase 3 : Ossature de fenêtre et sélecteur de thème

**User stories** : US-3, US-5, US-6, US-7, US-13

### Ce qu'on livre

L'ossature de fenêtre passe aux jetons : ses six valeurs littérales disparaissent. Le mot
Vitral reste le seul texte en Bahnschrift, tout le reste de l'ossature descend à
l'échelle système. Le sélecteur de thème clair / sombre / auto garde son emplacement, son
ordre et ses trois options ; seule sa forme en pilule disparaît au profit du rayon 8.

### Critères d'acceptation

- [ ] Aucune valeur de couleur littérale ne subsiste dans l'ossature.
- [ ] Le mot Vitral est le seul texte de l'ossature rendu en Bahnschrift.
- [ ] Les trois options de thème sont au même emplacement, dans le même ordre, et
      restent fonctionnelles.
- [ ] Aucune forme en pilule ne subsiste dans l'ossature.
- [ ] L'accent violet porte la sélection et le focus ; aucun orange n'apparaît dans
      l'ossature.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 2

---

## Phase 4 : Bas de fenêtre et action Démarrer / Arrêter

**User stories** : US-4, US-6, US-13

### Ce qu'on livre

Le bas de fenêtre passe aux jetons : ses six valeurs littérales disparaissent. Démarrer
et Arrêter deviennent le seul emploi de `cta`, avec ses quatre nuances d'état conservées.
Toute autre commande du bas de fenêtre bascule sur `accent`. À l'issue de cette tranche,
l'orange doit avoir disparu partout ailleurs dans le bas de fenêtre.

### Critères d'acceptation

- [ ] Aucune valeur de couleur littérale ne subsiste dans le bas de fenêtre.
- [ ] `cta` n'est employé que par Démarrer et Arrêter.
- [ ] Les quatre nuances d'état (repos, survol, enfoncé, inerte) sont conservées et
      distinguables.
- [ ] Les commandes du bas de fenêtre sont dans le même ordre et au même emplacement
      qu'en 0.15.1.
- [ ] Démarrer et Arrêter pilotent la rotation exactement comme avant.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 2

---

## Phase 5 : Zone centrale et zone de revue

**User stories** : US-3, US-5, US-6, US-13

### Ce qu'on livre

La zone centrale passe aux jetons : ses cinq valeurs littérales disparaissent. La zone de
revue défilante adopte l'accent pour la sélection et le focus, l'échelle à trois valeurs
et le rayon 8. Les commandes de revue, de gestion des dossiers et de profils sont toutes
en accent.

### Critères d'acceptation

- [ ] Aucune valeur de couleur littérale ne subsiste dans la zone centrale.
- [ ] Aucun orange n'apparaît dans la zone centrale ni dans la zone de revue.
- [ ] La sélection et le focus de la zone de revue sont portés par l'accent.
- [ ] Les commandes de revue, dossiers et profils sont au même emplacement et dans le
      même ordre qu'en 0.15.1.
- [ ] Bannir, restaurer et naviguer dans la revue fonctionnent comme avant.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 2

---

## Phase 6 : Les deux composants peints à la main

**User stories** : US-3, US-4, US-5, US-13, US-14

### Ce qu'on livre

Le bouton principal pleine largeur et le bouton centré icône plus texte sont peints à la
main et ne passent pas par le style global : ils n'ont donc suivi automatiquement ni les
jetons, ni l'échelle, ni le rayon. Cette tranche les traite explicitement pour qu'ils
consomment les jetons, le corps à 14 et le rayon 8 comme le reste.

C'est le point de risque identifié au PRD : tant qu'elle n'est pas livrée, ces deux
composants sont les seuls endroits où l'ancienne échelle subsiste.

### Critères d'acceptation

- [ ] Les deux composants peints à la main consomment les jetons et ne contiennent plus
      de valeur de couleur littérale.
- [ ] Ils sont à 14 pixels et au rayon 8.
- [ ] Le bouton principal pleine largeur emploie `cta` s'il porte Démarrer ou Arrêter,
      `accent` sinon.
- [ ] Aucune forme en pilule ne subsiste sur ces deux composants.
- [ ] Leur comportement au clic, au survol et à l'état inerte est inchangé.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 2

---

## Phase 7 : Jetons du menu de la zone de notification

**User stories** : US-10, US-13

### Ce qu'on livre

Les deux valeurs littérales du menu de la zone de notification passent aux jetons. Rien
d'autre ne bouge : le menu garde ses entrées, son ordre, ses bitmaps et son comportement,
et l'icône de la zone de notification est intacte. Les bitmaps de ce menu restent hors
quota.

Contrainte de dette figée : la zone de notification est hors plafond (1679 lignes). Cette
tranche ne doit pas augmenter son décompte de lignes de production.

### Critères d'acceptation

- [ ] Aucune valeur de couleur littérale ne subsiste dans le menu de la zone de
      notification.
- [ ] Les entrées du menu, leur ordre et leurs bitmaps sont identiques à 0.15.1.
- [ ] Le clic simple, le clic droit et le survol de l'icône se comportent à l'identique.
- [ ] Le décompte de lignes de production de la zone de notification est inférieur ou
      égal à celui d'avant la tranche.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 2

---

## Phase 8 : Paramètres — contenu, et quota d'icônes par écran

**User stories** : US-1, US-3, US-6, US-13

### Ce qu'on livre

Deux volets dans la même tranche, le premier préparant le second. `docs/DESIGN.md`
(session `/design` du 2026-08-17) a identifié que le contenu de la page Paramètres —
cartes Profils, sept cases à cocher, Écrans, Raccourcis, Bannissements, Intégrité mpv,
dans `src/ui_parametres/`, hors des lignes 30-156 de `src/ui_parametres/mod.rs` déjà
couvertes par l'ossature de la Phase 3 — ne relevait d'aucune tranche du plan initial.
Plutôt qu'une 20e tranche, ce contenu est fusionné ici avec le quota d'icônes : les deux
volets balaient déjà tous les écrans de la fenêtre, et le contenu Paramètres doit être
passé aux jetons avant que son quota d'icônes ne soit compté.

Contenu Paramètres : aucune couleur littérale ni forme pilule n'y subsiste (audit
`docs/DESIGN.md`) — le travail se limite à l'échelle typographique (corps et boutons à
14, titres à 18) et au rayon 8 partout où un widget resterait sur l'échelle intermédiaire.
Comportement, commandes, ordre et emplacement inchangés.

Quota d'icônes : chaque écran de la fenêtre est ramené à au plus une icône d'action
principale et trois icônes secondaires. Les icônes en excès sont remplacées par leur
libellé seul — jamais retirées sans libellé, jamais déplacées. Les bitmaps `+1`, `+10`,
réinitialisation et corbeille comptent dans le quota. Les drapeaux de langue en sont
exemptés. Le menu de la zone de notification n'est pas touché.

### Critères d'acceptation

- [ ] Aucune valeur de couleur littérale ne subsiste dans le contenu de la page
      Paramètres (déjà vrai ; cette tranche le vérifie).
- [ ] Le contenu de la page Paramètres (profils, cases à cocher, écrans, raccourcis,
      bannissements, intégrité mpv) est à 14 px (corps, boutons) et 18 px (titres).
- [ ] Aucune forme en pilule ne subsiste dans le contenu de la page Paramètres.
- [ ] Les commandes de la page Paramètres sont dans le même ordre et au même
      emplacement qu'en 0.15.1 ; leur comportement est inchangé.
- [ ] Chaque écran compte au plus une icône d'action principale et trois icônes
      secondaires, bitmaps d'action inclus.
- [ ] Toute icône supprimée laisse un libellé lisible à la même place.
- [ ] Aucune commande n'a changé d'écran, de groupe ni de position relative.
- [ ] Les drapeaux de langue sont tous conservés.
- [ ] Le menu de la zone de notification est inchangé.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 3, Phase 4, Phase 5, Phase 6

---

## Phase 9 : Compaction dimensionnelle et validation six langues

**User stories** : US-3, US-6, US-8, US-9

### Ce qu'on livre

Dernière tranche du volet visuel. Les dimensions suivent la réduction typographique, de
l'ordre de 30 % : largeur de colonne de libellé, largeur et hauteur minimales de fenêtre,
hauteur de la zone de revue défilante, largeur de revue, hauteurs de boutons. Aucun
espacement ni marge n'est augmenté. Le mode compact reste ancré en bas à droite, le mode
étendu reste en pleine hauteur.

Validation d'affichage dans les six langues, hindi et chinois compris, qui sont le point
de rupture le plus probable de tout le volet.

### Critères d'acceptation

- [ ] Les dimensions recalibrées suivent la réduction typographique sans augmentation
      d'espacement ni de marge.
- [ ] Aucune commande n'a changé d'écran, de groupe ni de position relative.
- [ ] Le mode compact reste ancré en bas à droite et le mode étendu en pleine hauteur.
- [ ] Aucun texte tronqué ni chevauchement dans les six langues, hindi et chinois
      inclus.
- [ ] La mesure d'empreinte au repos reste dans l'épaisseur du trait par rapport à la
      référence de la Phase 1.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 8

---

## Phase 10 : Bloc de domaine revue

**User stories** : US-1, US-2, US-11, US-12, US-15

### Ce qu'on livre

Première tranche du volet état, et premier des six domaines parce que le plus isolé. Les
champs de revue quittent la racine plate et forment un bloc nommé. L'objet central les
adresse par ce bloc. Le format persisté ne bouge pas : les champs de revue qui sont
sérialisés le restent au même nom et à la même profondeur.

### Critères d'acceptation

- [ ] Les champs de revue ne sont plus à plat sur l'objet central.
- [ ] L'objet central expose un bloc revue nommé par domaine.
- [ ] Les noms de champs conservent leur sens.
- [ ] Les tests de compatibilité persistée de la Phase 1 passent sans modification des
      fichiers de référence.
- [ ] Le comportement de la revue est identique : navigation, bannissement,
      restauration.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 9

---

## Phase 11 : Bloc de domaine historique

**User stories** : US-1, US-2, US-11, US-12, US-15

### Ce qu'on livre

Les champs d'historique par profil, et ce qui alimente les actions rapides, quittent la
racine plate et forment un bloc nommé.

### Critères d'acceptation

- [ ] Les champs d'historique ne sont plus à plat sur l'objet central.
- [ ] L'objet central expose un bloc historique nommé par domaine.
- [ ] Les tests de compatibilité persistée passent sans modification des fichiers de
      référence.
- [ ] L'historique par profil et les actions rapides se comportent à l'identique.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 10

---

## Phase 12 : Bloc de domaine profils

**User stories** : US-1, US-2, US-11, US-12, US-15

### Ce qu'on livre

Les champs de profils et de favoris quittent la racine plate et forment un bloc nommé. Le
bloc historique livré en Phase 11 est indexé par profil : la frontière entre les deux
doit ressortir explicitement à l'issue de cette tranche.

### Critères d'acceptation

- [ ] Les champs de profils et de favoris ne sont plus à plat sur l'objet central.
- [ ] L'objet central expose un bloc profils nommé par domaine.
- [ ] La frontière entre profils et historique est explicite et documentée dans le code.
- [ ] Les tests de compatibilité persistée passent sans modification des fichiers de
      référence.
- [ ] Changer de profil, marquer un favori et lire l'historique du profil se comportent à
      l'identique.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 11

---

## Phase 13 : Bloc de domaine rotation

**User stories** : US-1, US-2, US-11, US-12, US-15

### Ce qu'on livre

Les champs de rotation — minuterie, bascule, amorce persistée, pause sélective plein
écran, extinction — quittent la racine plate et forment un bloc nommé. C'est le domaine
que traverse le cycle de rafraîchissement : l'ordre des étapes est un invariant et n'est
pas réorganisé par cette tranche.

### Critères d'acceptation

- [ ] Les champs de rotation ne sont plus à plat sur l'objet central.
- [ ] L'objet central expose un bloc rotation nommé par domaine.
- [ ] L'ordre des étapes du cycle de rafraîchissement est inchangé : extinction,
      rafraîchissement, bascule, minuterie, vidéos, mise en page.
- [ ] Les tests de compatibilité persistée passent sans modification des fichiers de
      référence.
- [ ] Rotation, amorce persistée, pause sélective plein écran et extinction Windows se
      comportent à l'identique.
- [ ] Le décompte de lignes de production de la mise à jour est inférieur ou égal à celui
      d'avant la tranche.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 12

---

## Phase 14 : Découpage de la mise à jour sous 800 lignes

**User stories** : US-16, US-12, US-15

### Ce qu'on livre

Le fichier de mise à jour (1022 lignes de production) est découpé jusqu'à passer sous le
plafond. Découpage, pas rangement : les étapes du cycle deviennent des unités séparées et
adressables. Cette tranche suit immédiatement la migration du domaine rotation, dont elle
est le corollaire, et ne contient aucune destylisation.

L'ordre des six étapes reste strictement celui du produit.

### Critères d'acceptation

- [ ] Le fichier de mise à jour fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] Chaque fichier issu du découpage fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] L'ordre extinction, rafraîchissement, bascule, minuterie, vidéos, mise en page est
      inchangé et vérifié par un test.
- [ ] Aucun comportement de rotation, de rendu vidéo ou d'intégration au bureau n'est
      modifié.
- [ ] Aucune valeur de couleur, taille ou rayon n'est touchée par cette tranche.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 13

---

## Phase 15 : Bloc de domaine média

**User stories** : US-1, US-2, US-11, US-12, US-15

### Ce qu'on livre

Les champs média — fonds vidéo, dialogue avec le lecteur externe, état des surfaces —
quittent la racine plate et forment un bloc nommé. Avant-dernier domaine à cause de son
couplage COM. Le mécanisme d'ancrage au bureau, l'interface système de gestion des fonds
et le dialogue avec le lecteur vidéo externe sont intouchables : seuls les champs
changent de rattachement.

### Critères d'acceptation

- [ ] Les champs média ne sont plus à plat sur l'objet central.
- [ ] L'objet central expose un bloc média nommé par domaine.
- [ ] Le dialogue avec le lecteur vidéo externe et l'ancrage au bureau sont inchangés.
- [ ] Le noyau WorkerW / mpv n'est pas découpé ni déplacé.
- [ ] Les tests de compatibilité persistée passent sans modification des fichiers de
      référence.
- [ ] Les fonds vidéo se lancent, tournent et s'arrêtent comme avant sur plusieurs
      écrans.
- [ ] Le décompte de lignes de production du média est inférieur ou égal à celui d'avant
      la tranche.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 14

---

## Phase 16 : Découpage du média sous 800 lignes

**User stories** : US-16, US-12, US-15

### Ce qu'on livre

Le fichier média (1394 lignes de production) est découpé jusqu'à passer sous le plafond.
Découpage réel, pas rangement en dossier. Corollaire immédiat de la Phase 15, sans
destylisation.

La vidéo (615 lignes) est déjà conforme : elle est hors de cette tranche, et son noyau
WorkerW / mpv n'est pas découpé pour faire tenir un décompte.

### Critères d'acceptation

- [ ] Le fichier média fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] Chaque fichier issu du découpage fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] Le fichier vidéo n'est pas modifié par cette tranche.
- [ ] Aucun comportement de rendu vidéo, d'ancrage au bureau ou de dialogue avec le
      lecteur externe n'est modifié.
- [ ] Aucune valeur de couleur, taille ou rayon n'est touchée par cette tranche.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 15

---

## Phase 17 : Bloc de domaine interface

**User stories** : US-1, US-2, US-7, US-11, US-12, US-15

### Ce qu'on livre

Dernier domaine : les champs d'interface — thème clair / sombre / auto, langue, mode
compact ou étendu, état des écrans — quittent la racine plate et forment un bloc nommé.
Le thème reste global et non par profil. À l'issue de cette tranche, l'objet central
n'est plus qu'un assemblage de six blocs.

### Critères d'acceptation

- [ ] Les champs d'interface ne sont plus à plat sur l'objet central.
- [ ] L'objet central ne comporte plus aucun champ de domaine à plat : il est
      l'assemblage des six blocs.
- [ ] Le thème reste un réglage global, pas un réglage par profil.
- [ ] Les six langues restent sélectionnables et persistées à l'identique.
- [ ] Les tests de compatibilité persistée passent sans modification des fichiers de
      référence.
- [ ] Le décompte de lignes de production de la zone de notification est inférieur ou
      égal à celui d'avant la tranche.
- [ ] Aucun fichier qui commençait sous 800 lignes ne le dépasse.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 16

---

## Phase 18 : Découpage de la zone de notification sous 800 lignes

**User stories** : US-16, US-10, US-12, US-15

### Ce qu'on livre

Le fichier de la zone de notification (1679 lignes de production, le plus lourd du
chantier) est découpé jusqu'à passer sous le plafond. Découpage réel. Le menu, ses
entrées, son ordre, ses bitmaps et le comportement de l'icône sont strictement inchangés.

### Critères d'acceptation

- [ ] Le fichier de la zone de notification fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] Chaque fichier issu du découpage fait au plus 800 lignes hors `#[cfg(test)]`.
- [ ] Les entrées du menu, leur ordre et leurs bitmaps sont identiques à 0.15.1.
- [ ] Le clic simple, le clic droit et le survol de l'icône se comportent à l'identique.
- [ ] Les actions rapides du menu déclenchent exactement les mêmes effets.
- [ ] Aucune valeur de couleur, taille ou rayon n'est touchée par cette tranche.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 17

---

## Phase 19 : Racine sous le plafond et clôture du chantier

**User stories** : US-1, US-9, US-12, US-15, US-16

### Ce qu'on livre

La racine (1005 lignes de production) doit être passée sous le plafond par le seul effet
de l'éclatement de l'état, la déclaration de l'objet central pesant environ 180 lignes
pour 205 à perdre. La marge est étroite : si l'éclatement n'a pas suffi, cette tranche
découpe la racine, elle ne la dégonfle pas.

Puis clôture : on vérifie sur pièces les quatorze critères de succès du PRD contre l'état
livré, et on consigne le résultat.

### Critères d'acceptation

- [ ] La racine fait au plus 800 lignes hors `#[cfg(test)]`, par éclatement de l'état ou
      par découpage.
- [ ] Aucun fichier du dépôt ne dépasse 800 lignes hors `#[cfg(test)]`.
- [ ] Une configuration, un état et des profils produits par 0.15.1 sont chargés sans
      erreur ni perte.
- [ ] Aucune valeur de couleur littérale ne subsiste dans les écrans ni dans le menu de
      la zone de notification.
- [ ] L'orange n'apparaît qu'à Démarrer et Arrêter.
- [ ] Corps et boutons à 14, titres à 18, sur tous les écrans ; Bahnschrift sur le seul
      mot Vitral ; rayon unique de 8 et aucune pilule.
- [ ] Le décompte des fonctionnalités documentées est identique à celui d'avant le
      chantier.
- [ ] La mesure d'empreinte au repos reste dans l'épaisseur du trait par rapport à la
      référence de la Phase 1.
- [ ] Aucun texte tronqué ni chevauchement dans les six langues.
- [ ] La suite de tests existante passe intégralement.

## Bloquée par

- Phase 18

---

## Journal des exceptions

**Phase 13 — Bloc rotation.**

- Fichiers : `src/app_update.rs` et `src/app_media.rs`.
- Écart :
  - `src/app_update.rs` : 1039 → 1053 lignes de production (+14).
  - `src/app_media.rs` : 1399 → 1403 lignes de production (+4).
- Cause : migration structurelle obligatoire des accès plats vers
  `self.rotation.<champ>`, dont les replis `rustfmt` ajoutent des lignes.
- Justification : aucune logique, aucun ordre du cycle et aucun comportement
  n'a changé ; les alternatives examinées (nom `rotation` plus court, alias,
  variables locales, fusion de code et suppression de blancs) sont soit
  insuffisantes, soit contraires au périmètre ou au style du projet.
- Remédiation planifiée :
  - Phase 14 pour la réduction structurelle de `app_update.rs` ;
  - future phase Média pour `app_media.rs`.
- Portée : exception limitée à ces deux écarts et à cette migration.

**Phase 19 — Clôture : trois critères de succès non satisfaits.**

- Critères du PRD : 7 (échelle typographique), 8 (Bahnschrift sur le seul mot Vitral),
  9 (rayon unique de 8).
- Écart : des tailles hors échelle (13, 16, 22), la famille d'accent sur les libellés de
  colonne et le rayon `RADIUS_LG` (12) subsistent dans `src/ds/widgets.rs`,
  `src/ui_bas/`, `src/ui.rs`, `src/ui_central.rs` et `src/ui_parametres/`.
- Cause : conversions prévues écran par écran par les Phases 2 à 9, non menées jusqu'au
  bout. Aucune régression introduite par la Phase 19.
- Relevé complet, ligne à ligne : `docs/baselines/2026-08-20-cloture-chantier.md`.
- Remédiation : une tranche de reprise sur les Phases 2 à 9 reste à planifier. Les
  critères 13 (empreinte au repos) et 14 (six langues) restent à vérifier manuellement.

**Phase 19 — Résolution du 2026-08-21.**

Le constat ci-dessus est conservé pour la trace ; il ne décrit plus l'état livré.

- La tranche de reprise annoncée pour les Phases 2 à 9 **a été réalisée** : lots A, B, C,
  D, E, G puis F1/F2 du 2026-08-20, et lots 7A et 7B du 2026-08-21.
- **Critères 7, 8 et 9 : satisfaits.** L'échelle typographique ne compte plus que trois
  valeurs (`TEXT_SMALL` est devenu un alias de rôle de `FONT_BODY`, plus aucune taille
  littérale hors échelle dans `src/`), Bahnschrift n'est plus atteinte que par le titre
  « Vitral », et `RADIUS_LG` a été supprimé, ce qui interdit la réintroduction d'un
  second rayon.
- **Critère 14 : satisfait**, après validation manuelle des six langues du 2026-08-21
  (Fr, En, Pt, Es, Hi, Zh) sur binaire release, aux dimensions minimales de design, en
  thèmes clair et sombre, menu de la zone de notification compris.
- **Seul critère encore ouvert : le 13** (empreinte au repos), qui **reste non vérifié**.
  Une première mesure S2 a bien été exécutée le 2026-08-21 : les contrôles C2, C3, C5 et
  C7 ne signalent aucune régression bloquante, et la comparaison historique de M1 ne
  montre aucun signal défavorable, mais le verdict canonique C1 reste non établi faute
  d'un scénario S0 associé dans la même session. Elle est en revanche
  **non concluante pour l'exigence d'« épaisseur du trait »** du critère : Vitral n'était
  pas suffisamment stabilisé au moment du relevé, et la machine portait une charge de
  fond importante. La clôture du critère exige donc une campagne contrôlée ultérieure :
  `pwsh -File tools/bench_idle.ps1` en session administrateur et sur machine inactive,
  d'abord un scénario S0 sans Vitral lancé, puis un scénario S2 après stabilisation de
  Vitral, fenêtre de dix minutes chacun, puis comparaison à
  `docs/baselines/2026-08-17-empreinte-au-repos.md`.
- **Référence de statut** : `docs/baselines/2026-08-20-cloture-chantier.md` fait foi sur
  l'état des quatorze critères. En cas de divergence avec le présent plan, c'est la
  baseline qui prime.
- **Aucune nouvelle fonctionnalité n'est dégelée** par cette mise à jour, et aucune ne
  l'est tant que le critère 13 reste ouvert : le gel posé par le PRD (« Toute nouvelle
  fonctionnalité, aussi petite soit-elle, pendant la durée du chantier ») reste en
  vigueur.

Toute déviation aux décisions architecturales est consignée ici avec sa justification.
Cas prévu au découpage : deux domaines appariés dans une même tranche parce que les
séparer casserait la compilation nettement plus que les migrer ensemble.
