# S2 — Signature de code : note de decision

Date : 2026-07-02. Statut : investigation terminee, decision en attente de l'utilisateur.

## Contexte

Les releases (exe Windows) declenchent l'avertissement SmartScreen a l'installation.
Trois pistes ont ete evaluees le 2026-07-02.

## Piste 1 — SignPath Foundation (signature OSS gratuite)

Conditions verifiees :

- Licence OSI : le projet est sous MIT. Condition remplie.
- Projet activement maintenu. Condition remplie.
- Releases deja publiees : v0.1.0 et v0.2.0. Condition remplie.
- Fonctionnalite decrite sur la page de telechargement : rempli via le README.
- Depot publiquement accessible : **non rempli**. Le depot `github.com/Sauldu/iwallpaper`
  est actuellement prive. L'offre SignPath Foundation exige un depot public.

Cout : 0 EUR.

Effort : candidature (quelques jours a quelques semaines de traitement par SignPath)
puis integration du pipeline de signature dans le fichier GitHub Actions `release.yml`
existant.

Prerequis decisif : passer le depot en public.

## Piste 2 — Azure Artifact Signing (ex Trusted Signing)

Conditions d'eligibilite verifiees :

- Pour les certificats "Public Trust", les developpeurs individuels ne sont acceptes
  qu'aux USA et au Canada.
- Les organisations sont acceptees aux USA, Canada, UE et Royaume-Uni.
- Un individu situe en UE n'est donc pas eligible aujourd'hui.

Cout theorique : 9,99 USD/mois (jusqu'a 5 000 signatures). La validation d'identite
se fait via le compte de facturation Azure (type "Individual"), uniquement via le
portail Azure.

Conclusion : piste ecartee tant que l'eligibilite individuelle n'est pas etendue a l'UE.

## Piste 3 — Certificat OV classique (~100 EUR/an)

SmartScreen ne disparait pas immediatement avec un certificat OV : la reputation doit
s'accumuler au fil des telechargements. Seul un certificat EV (plus cher, personne
morale generalement requise) donne une reputation immediate.

Rapport cout/benefice defavorable pour un projet personnel gratuit. Piste ecartee.

## Decision recommandee

La seule piste viable et gratuite est SignPath Foundation, conditionnee au passage
du depot en public. C'est un arbitrage utilisateur : le depot a ete volontairement
publie en prive.

Deux issues possibles :

- **Si le depot passe en public** : candidater a SignPath Foundation, puis integrer
  la signature dans `release.yml`.
- **Si le depot reste prive** : rester non signe. Les checksums SHA256 deja attaches
  aux releases (chantier S1) restent la seule garantie d'integrite disponible.
  Reevaluer Azure Artifact Signing si l'eligibilite individuelle s'ouvre a l'UE.

## Sources

- [Conditions SignPath Foundation](https://signpath.org/terms.html)
- [Offre open source SignPath](https://signpath.io/solutions/open-source-community)
- [Tarifs Azure Artifact Signing](https://azure.microsoft.com/en-us/pricing/details/artifact-signing/)
- [Eligibilite par pays — Azure Artifact Signing FAQ](https://learn.microsoft.com/en-us/azure/artifact-signing/faq)
