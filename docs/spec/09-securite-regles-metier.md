# 09 — Sécurité et règles métier

| | |
| --- | --- |
| Statut | Règles opposables |
| S'appuie sur | [01](01-vision-objectifs-positionnement.md) section 4, [03](03-cahier-des-charges-fonctionnel.md), [07](07-architecture-plugins.md) |

La sécurité est une condition des parcours, pas une couche ajoutée après l'interface.

## 1. Principes

| Principe | Règle |
| --- | --- |
| Moindre privilège | Le processus agit comme l'utilisateur. Il ne demande pas root |
| Pas de changement silencieux | Toute écriture active a un plan approuvé, `APP-03` |
| Réversibilité honnête | Seule une opération restaurable est marquée réversible, `APP-06` |
| Isolation | Importations et plugins sont non fiables |
| Intégrité | Les paquets sont vérifiés par somme avant enregistrement |
| Transparence | Diff, provenance et journal sont montrables |
| Autonomie locale | Aucun compte ni service en ligne n'est requis |

## 2. Périmètre d'écriture

Une cible d'opération est refusée lorsque, après normalisation :

- elle contient une traversée qui sort du dossier autorisé ;
- sa résolution réelle, liens symboliques compris, sort du périmètre utilisateur du document 04 ;
- elle désigne un périphérique, une socket, ou un type de fichier que l'opération n'a pas annoncé ;
- elle est illisible ou non inscriptible par l'utilisateur ;
- elle a changé depuis la construction du plan, `APP-07`.

Le produit ne « répare » pas un chemin rejeté en le réécrivant vers un autre fichier. Il refuse et montre le chemin demandé.

Les liens créés par le produit pointent vers une cible elle-même dans le périmètre, ou vers un fichier du profil géré. Un lien du paquet qui pointe vers `/etc` ou vers un secret est un rejet d'import, `IMP-06`.

## 3. Importation non fiable

Limites à fixer en paramètres, avec des valeurs par défaut conservatrices au moment de l'implémentation :

| Menace | Parade |
| --- | --- |
| Traversée `..` | Rejet du membre |
| Lien symbolique vers un fichier sensible | Rejet, sans suivre le lien pour le copier |
| Archive énorme ou très profonde | Arrêt avant expansion complète |
| Nombre de fichiers excessif | Arrêt et nettoyage de l'espace temporaire |
| Fichiers spéciaux | Ignorés et signalés |
| Scripts et binaires | Jamais exécutés, `IMP-05` |
| Secrets | Signalés à la revue, exclus de l'export par défaut |

L'espace temporaire est créé pour l'importation et détruit après abandon, échec ou enregistrement. Il ne sert pas de dossier de configuration active.

Un dépôt Git est cloné avec les options qui empêchent le dépôt de fournir sa propre commande au cloneur. Si l'implémentation de Git retenue ne peut pas l'assurer, l'import Git reste désactivé plutôt que de tourner sans cette garantie.

## 4. Plugins

Un plugin ne peut pas contourner le moteur :

- pas d'API hôte générique « lis ce chemin » ou « lance cette commande » ;
- les lectures sont des fichiers que le moteur a déjà décidé de montrer ;
- le manifeste de capacités est une déclaration, l'octroi est une décision de l'hôte par appel ;
- le résultat est revalidé ;
- le temps et la mémoire sont bornés ;
- l'échec isole le plugin, `COMP-06`.

Un adaptateur natif est relu avec le produit, mais il passe par le même planneur. La confiance dans son code ne lui donne pas `apply`.

## 5. Transaction

Ordre obligatoire, document 06 :

1. proposition ;
2. plan ;
3. contrôles de cette section ;
4. aperçu ;
5. approbation ;
6. snapshot des cibles réversibles ;
7. exécution ;
8. vérification ;
9. conclusion ou retour arrière.

Règles complémentaires :

- l'espace disque nécessaire au snapshot est vérifié avant de commencer. S'il manque, refus sans écriture ;
- une écriture utilise un remplacement aussi atomique que le système de fichiers le permet. Le document d'implémentation choisira la technique. Le comportement visible reste `ERR-01` ;
- un changement de permissions qui ne peut pas être restauré est annoncé non réversible avant l'approbation ;
- le journal reçoit le succès et l'échec ;
- deux applications sur les mêmes fichiers ne s'entrelacent pas. La seconde voit un conflit ou attend la fin de la première.

La stratégie hybride de stockage des snapshots reste une recommandation. Elle ne dispense pas des règles ci-dessus.

## 6. Secrets et vie privée

Les données du produit restent locales.

L'export et le pull vers un dépôt que l'utilisateur poussera plus tard, lorsque le push existera, appliquent `EXP-02` : recherche de secrets, exclusion par défaut, consentement par fichier.

La recherche couvre au minimum les noms et les formes habituelles de clés privées, jetons et fichiers d'identifiants. Elle ne promet pas de trouver tout secret. Le rapport doit dire qu'elle est une aide, et lister ce qu'elle a retenu.

Les futures fonctions communautaires héritent de cette règle. Aucune télémétrie n'est exigée par le MVP, et aucune n'est autorisée par ce document tant qu'elle n'a pas fait l'objet d'une décision explicite.

## 7. Règles métier qui bloquent une action

| Règle | Issue de |
| --- | --- |
| Pas de fusion implicite | `PROF-09` |
| Pas de suppression héritée par simple absence | `PROF-05` |
| Pas d'application d'un import non revu | `IMP-04` |
| Pas d'installation de paquet | `DEP-04` |
| Pas de contexte automatique | `CTX-03` |
| Pas de remappage de raccourci sans plan accepté | `KEY-04` |
| Pas de thème qui efface un override | `THM-03` |
| Pas de restauration qui écrase une modification plus récente non sauvegardée | `APP-08` |
| Pas de succès affiché après un échec | `ERR-01` |

## 8. Essais de sécurité minimaux

À exécuter avant la première version qui écrit vraiment chez l'utilisateur, document 10 :

- écriture hors du dossier autorisé ;
- archive ZIP malformée et archive trop grosse ;
- chemin contenant `..` ;
- lien vers un fichier sensible ;
- plugin qui demande une capacité non accordée ;
- configuration contenant un secret, à l'import et à l'export ;
- fichier modifié entre le plan et l'application ;
- échec injecté au milieu d'une transaction réversible.

Un de ces essais qui passe en silence est un blocage de publication.
