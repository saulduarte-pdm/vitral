# Entrées tray Windows dupliquées Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Statut :** **clos** 2026-09-09 (une seule ligne Vitral). Lot 2 GUID **écarté**.

**Goal:** Identifier les cinq lignes « Vitral » dans Autres icônes système. **Aucun patch tray** avant le tableau écrit dans la spec.

**Architecture:** Lot 1 = diagnostic lecture seule (machine utilisateur + relecture code). Lot 2 = **une** piste parmi orphelines / multi-chemins dev / AUMID, choisie après le tableau.

**Tech Stack:** Windows 11, registre HKCU en lecture, `src/tray/construction.rs`.

**Spec:** `docs/specs/2026-09-07-tray-entrees-windows.md`

**Coordinateur :** P5. Parallélisable avec P1–P3. Lot 2 interdit sans le tableau.

---

## Fichiers

Lot 1 ne **modifie pas** le Rust. Livrable = section Constat dans la spec.

Lot 2 (éventuel) toucherait `src/tray/construction.rs` seulement si le constat est « même chemin, plusieurs identités ».

Hors périmètre lot 1 : `reg delete`, GUID, flyout, menu, rotation, installateur.

---

### Task 1: Relecture code (sans diff)

**Files (lecture) :**
- `src/main.rs` — `APP_NAME = "Vitral"`
- `src/tray/construction.rs` — `TrayIconBuilder::new()` sans GUID (~L128–L134)
- `src/tray/etat.rs` — tooltip `"Vitral - …"`
- `src/app_interface.rs` — garde `instance`

- [ ] **Step 1: Confirmer l'absence d'identifiant Shell**

Run: `rg "with_id|Guid|AUMID|AppUserModel" src/tray src/main.rs src/app_interface.rs`

Expected: aucun GUID / AUMID posé par Vitral aujourd'hui. Noter le résultat dans le Constat.

- [ ] **Step 2: Ne pas committer** (pas de changement).

---

### Task 2: Inventaire des exe locaux

- [ ] **Step 1: Processus vivant**

Run (PowerShell) :

```powershell
Get-CimInstance Win32_Process -Filter "Name='vitral.exe'" |
  Select-Object ProcessId, ExecutablePath
```

Noter **chaque** `ExecutablePath`.

- [ ] **Step 2: Chemins connus du dépôt**

Vérifier l'existence (oui/non) :

- `<session>\target\debug\vitral.exe`
- `<session>\target\release\vitral.exe`
- worktrees `vitral-ui-*` s'il y en a (`git worktree list`)

- [ ] **Step 3: Tableau brouillon** « exe sur disque » (pas encore les 5 lignes Windows).

---

### Task 3: Cartographier les lignes « Autres icônes »

Windows 11 : Paramètres → Personnalisation → Barre des tâches → Autres icônes de barre d'état système.

- [ ] **Step 1: Compter les lignes nommées Vitral** (photo ou copier les libellés).

- [ ] **Step 2: Lecture registre, sans suppression**

Les identités d'icônes de notification récentes vivent souvent sous :

`HKCU:\Control Panel\NotifyIconSettings`

Run :

```powershell
Get-ChildItem "HKCU:\Control Panel\NotifyIconSettings" -ErrorAction SilentlyContinue |
  ForEach-Object {
    Get-ItemProperty $_.PSPath |
      Select-Object @{n='Key';e={$_.PSChildName}}, ExecutablePath, IconName, IsPromoted
  } |
  Format-List
```

Filtrer mentalement / dans la sortie ce qui contient `vitral` (insensible à la casse). **Ne pas** `Remove-Item`.

Si la clé n'existe pas ou est vide : le noter (« Windows n'expose pas le chemin ici ») et s'appuyer sur la liste Paramètres + les exe du task 2.

- [ ] **Step 3: Remplir le tableau dans la spec**

En bas de `docs/specs/2026-09-07-tray-entrees-windows.md` :

```markdown
## Constat (YYYY-MM-DD)

| # | Chemin exe (ou introuvable) | Play/pause ? | Sur disque ? | Verdict |
|---|---|---|---|---|
| 1 | | | oui/non | active / orpheline / worktree |
| 2 | | | | |
| 3 | | | | |
| 4 | | | | |
| 5 | | | | |

`rg` GUID/AUMID : …
Décision lot 2 : orphelines / multi-chemins dev / AUMID / stop.
```

- [ ] **Step 4: Commit docs seulement si l'utilisateur le demande**

```bash
git add docs/specs/2026-09-07-tray-entrees-windows.md
git commit -m "docs: constat des entrées tray Vitral dupliquées"
```

**Stop.** Pas de task 4 sans décision dans ce tableau.

---

### Task 4 (lot 2, une seule piste)

Choisir **exactement une** branche :

**A — Orphelines (exe introuvable)**  
Export registre (`reg export`) d'une clé à la fois, puis retrait **manuel** guidé, une ligne, relance Vitral, vérifier le tray vivant. Pas de script qui boucle sur toutes les clés Vitral.

**B — Plusieurs chemins vivants (dev)**  
Pas de code. Documenter dans la spec : un seul `vitral.exe` lancé ; éteindre les worktrees. Objectif produit « une ligne » = une install, pas cinq checkouts.

**C — Même chemin, plusieurs identités**  
Alors seulement : poser un identifiant stable à la construction (`TrayIconBuilder`), sans toucher menu / flyout / mono-instance. Recette : relancer + « mettre à jour » (même chemin) → **pas** de nouvelle ligne.

Tests : pas d'unité COM. Recette manuelle tray : clic droit, clic gauche flyout, play/pause, `--tray`, deuxième instance refusée.

```bash
git commit -m "fix: stabiliser l'identité tray Windows"
```

(uniquement si branche C, et après le constat.)

---

## Interdits (rappel)

- `reg delete` / édition `NotifyIconSettings` au lot 1
- GUID « pour voir »
- Modifier `src/tray/flyout.rs`, menu, rotation
- Force-push, `--amend` registre
