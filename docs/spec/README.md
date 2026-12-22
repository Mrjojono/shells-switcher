# Spécification du gestionnaire de personnalisation Linux

Ces documents décrivent le produit envisagé : un gestionnaire local de personnalisation des environnements Linux, avec une intégration privilégiée à Omarchy.

Le nom du produit, l'identifiant `linux-customizer` et l'extension `.lcp` sont provisoires. Ils servent de repères dans les exemples. Ils ne sont pas des décisions de nommage.

Ce dossier est distinct du CLI `omarchy-shells` décrit dans le README racine. Ce CLI bascule des shells Quickshell. La spécification décrit le produit plus large dont cette bascule n'est qu'un cas d'usage possible.

## Statut

| Document | Titre | Statut |
| --- | --- | --- |
| 01 | [Vision, objectifs et positionnement](01-vision-objectifs-positionnement.md) | Rédigé |
| 02 | [Étude fonctionnelle et périmètre](02-etude-fonctionnelle-perimetre.md) | Rédigé |
| 03 | [Cahier des charges fonctionnel](03-cahier-des-charges-fonctionnel.md) | Rédigé |
| 04 | [Analyse Linux et Omarchy](04-analyse-linux-omarchy.md) | Rédigé |
| 05 | [Étude technique et choix technologiques](05-etude-technique.md) | Rédigé |
| 06 | [Architecture logicielle détaillée](06-architecture-logicielle.md) | Rédigé |
| 07 | [Architecture du système de plugins](07-architecture-plugins.md) | Rédigé |
| 08 | [Modèle de données et manifestes](08-modele-donnees-manifestes.md) | Rédigé |
| 09 | [Sécurité et règles métier](09-securite-regles-metier.md) | Rédigé |
| 10 | [Roadmap et stratégie de développement](10-roadmap.md) | Rédigé |
| 11 | [Manifestes et métadonnées](11-manifestes-et-metadonnees.md) | Validé, décisions 21 et 22 |

## Règle de lecture

Les décisions du document 01 font foi, y compris les décisions 21 et 22 sur le schéma 1 et la décision 23 sur l'API locale. Un document ultérieur les détaille. Il ne les contredit pas et ne transforme pas une recommandation en décision validée.

Les sujets encore ouverts (sauvegardes exactes, runtime WASM, interface graphique, nom du paquet, mises à jour, packaging) restent marqués comme propositions jusqu'à validation explicite. Le document 11 détaille le schéma 1 sans rouvrir les décisions 21 et 22.
