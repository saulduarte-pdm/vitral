# Bug: le bouton Demarrer de la vue compacte ne donne aucun retour au clic

## Contexte

Au lancement de l'application, en vue compacte, le bouton "Demarrer" semble ne pas repondre.
Il faut cliquer plusieurs fois, de maniere insistante, pour que la lecture parte. Le bouton
"Play" du menu de la barre des taches, lui, reagit des le premier clic.

## Diagnostic

Le clic n'est PAS perdu. Instrumentation posee le 2026-08-15 (trace des evenements pointeur
et des commandes viewport, horodatage a la milliseconde), journal de production :

```
21:09:14.573  pointeur pressed=true   pos=(56,130)  outer[x=3029 y=857 w=416 h=540]
21:09:14.660  pointeur pressed=false  pos=(56,129)  outer[x=3029 y=857 w=416 h=540]
21:09:14      running=true cause=bouton demarrer/arreter
21:09:16      lot applique: 2 ecran(s)
```

Un seul appui, un seul relachement, clic enregistre du premier coup. Le rectangle `outer` est
identique avant et apres : l'hypothese d'un clic mange par un deplacement de fenetre est
REFUTEE.

Deux causes reelles, cumulatives :

1. **Aucun retour visuel.** `button_primary_full` (src/ds/widgets.rs) est peint a la main et
   remplissait toujours avec `PRIMARY`, sans jamais consulter `ui.style().interact()`. Seul
   bouton du design system dans ce cas : ni survol, ni etat enfonce. Rien ne bouge sous le
   doigt, donc rien n'indique que le clic a porte.

2. **Environ deux secondes de gel.** L'action etait executee dans la frame du clic :
   `apply_next()` pose les fonds via COM, cree les fenetres hotes WorkerW, lance mpv et
   interroge le Shell, le tout synchronement dans le thread UI. Aucune frame n'est peinte
   pendant ce temps, pas meme le passage du libelle a "Arreter".

Aggravant : chaque clic fait `self.running = !self.running`. Les clics d'insistance emis
pendant le gel sont mis en file par Windows et delivres a la reprise, ou ils rebasculent
l'etat. Insister empire reellement les choses et ne reussit qu'en nombre impair de clics.

Le menu tray echappe aux deux causes : c'est un menu Win32, il se ferme de lui-meme au clic
et fournit donc son propre retour.

## Comportement attendu

Un clic sur "Demarrer" doit etre percu immediatement, et l'insistance ne doit jamais defaire
ce que le premier clic a obtenu.

## Correctif

1. `button_primary_full` choisit sa nuance via `couleur_bouton_primaire` (fonction pure) :
   survol eclairci, etat enfonce assombri, curseur en main au survol.
2. La bascule d'etat est immediate (le libelle passe a "Arreter" des la frame suivante) et le
   travail lourd est repousse d'une frame, le temps qu'une frame portant le nouvel etat soit
   peinte ET presentee (`App::pending_bascule`, `bascule_prete`).
3. Le bouton reste inerte pendant l'action et durant un delai de grace de 600 ms apres, ce qui
   absorbe les clics d'insistance remis en file par Windows.

La latence de deux secondes elle-meme n'est pas traitee : sortir COM et WorkerW du thread UI
est un chantier distinct, aux contraintes de thread fortes sous Windows.
