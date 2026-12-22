# 02 — Étude fonctionnelle et périmètre

| | |
| --- | --- |
| Statut | Référence de périmètre |
| S'appuie sur | [01 — Vision, objectifs et positionnement](01-vision-objectifs-positionnement.md) |
| Décisions couvertes | 1 à 20, au niveau des domaines |
| Suite | Le document 03 décrit les comportements attendus |

Ce document découpe le produit en domaines, acteurs et limites. Il dit ce que chaque domaine couvre dans le MVP, ce qu'il prépare, et ce qu'il laisse pour plus tard. Il ne décrit pas encore les règles pas à pas, les formats, ni les modules logiciels.

## 1. Acteurs

| Acteur | Rôle |
| --- | --- |
| Utilisateur | Décide des profils, revue les imports, approuve les applications, restaure |
| Auteur d'une source | Publie un dépôt, une archive ou un paquet. Cette source est non fiable tant qu'elle n'a pas été revue |
| Auteur d'un plugin | Étend la connaissance d'un composant. Le plugin reste isolé et sans autorité d'écriture |
| Environnement Linux | Machine réelle : logiciels présents, fichiers utilisateur, gestionnaire de paquets |
| Omarchy | Première intégration native. Elle pilote le moteur. Elle ne le réimplémente pas |

Les trois niveaux d'usage (débutant, intermédiaire, avancé) sont ceux du document 01. Ils partagent les mêmes objets. Seule la densité de l'interface change.

Le produit n'a pas de compte, pas d'administrateur distant et pas de service en ligne obligatoire.

## 2. Objets que l'utilisateur manipule

Ces objets existent dès le MVP. Le document 03 fixe leurs règles. Le document 08 fixera leur stockage.

| Objet | Rôle fonctionnel |
| --- | --- |
| Composant | Logiciel ou élément d'environnement que le produit sait reconnaître |
| Installation | Présence réelle d'un logiciel : version, emplacement, ou absence |
| Configuration | Fichiers associés à une installation |
| Profil | Environnement nommé : composants, configurations, preset, parent éventuel, thème |
| Profil résolu | Profil après application de l'héritage |
| État souhaité | Ce que le profil résolu demande à cette machine |
| Preset | Configuration préconstruite d'un composant, applicable puis modifiable |
| Thème | Jeu de tokens visuels partagé entre composants |
| Override | Valeur locale qui prime sur le token global correspondant |
| Contexte | Situation d'usage qui référence un profil et un thème, sans les modifier |
| Raccourci | Combinaison connue, avec sa portée et son action |
| Source | Dépôt, dossier, archive, URL ou paquet d'où vient une configuration |
| Rapport d'importation | Résultat de l'analyse, avant toute écriture dans l'environnement actif |
| Paquet exporté | Profil emportable, après recherche de secrets |
| Dépendance | Logiciel requis, facultatif ou technique, détecté et expliqué |
| Rapport de compatibilité | Écart entre un profil et la machine courante |
| Plan | Liste d'opérations proposées, encore non appliquées |
| Snapshot | État sauvegardé des fichiers concernés par une application |
| Transaction | Application réelle d'un plan, journalisée, restaurable lorsque c'est garanti |

Trois distinctions sont structurantes.

Un composant connu, un logiciel installé et une configuration présente sont trois faits indépendants. Une configuration peut exister sans que le logiciel soit installé. Un logiciel installé peut n'avoir aucune configuration gérée.

Un profil défini, un profil résolu et l'environnement réellement actif sont trois états. Les modifier n'est pas la même action.

L'état distant, l'état local du profil et l'environnement actif restent distincts pendant une synchronisation.

## 3. Domaines

L'étude d'origine cite quatorze responsabilités. Ce document les range en huit domaines fonctionnels. Le document 06 pourra les découper autrement en modules, sans changer ce périmètre.

```mermaid
flowchart TB
  user[Utilisateur]
  surfaces[CLI, interface graphique, Omarchy]
  discover[Découverte et registre]
  profiles[Profils]
  acquire[Acquisition et diffusion]
  studio[Personnalisation]
  usage[Contextes et raccourcis]
  fit[Dépendances et compatibilité]
  apply[Protection et application]

  user --> surfaces
  surfaces --> discover
  surfaces --> profiles
  surfaces --> acquire
  surfaces --> studio
  surfaces --> usage
  discover --> profiles
  acquire --> profiles
  profiles --> fit
  studio --> profiles
  usage --> profiles
  profiles --> apply
  fit --> apply
  apply --> user
```

| Domaine | Question à laquelle il répond |
| --- | --- |
| Découverte et registre | Qu'est-ce qui est installé, connu, configuré ? |
| Profils | Quel environnement nommé veut-on, une fois l'héritage résolu ? |
| Acquisition et diffusion | D'où vient une configuration, et sous quelle forme repart-elle ? |
| Personnalisation | Comment ajuste-t-on un composant et un thème sans écrire tout de suite ? |
| Contextes et raccourcis | Quelle situation est active, et quelles combinaisons se gênent ? |
| Dépendances et compatibilité | Que manque-t-il, et qu'est-ce qui est risqué sur cette machine ? |
| Protection et application | Qu'est-ce qui change réellement, et comment revenir en arrière ? |
| Surfaces | Comment l'utilisateur pilote-t-il le même moteur ? |

## 4. Découverte et registre

Le domaine détecte l'environnement et tient le catalogue de ce que le produit sait gérer.

Un composant entre dans le registre de deux façons : définition intégrée, ou apport d'un plugin. C'est le registre hybride de la décision 11.

Les statuts restent indépendants :

| Axe | Valeurs |
| --- | --- |
| Enregistrement | Intégré, fourni par un plugin |
| Installation | Installé, absent, inconnu |
| Détection | Détecté, non détecté, non vérifié |
| Configuration | Configurée, non configurée, invalide |
| Lien au profil | Activé, désactivé, hérité |
| Compatibilité | Compatible, avertissement, non supporté |

Le MVP reconnaît un premier ensemble utile à un poste de travail Linux, en priorité là où l'intégration Omarchy a du sens : shells et terminaux, éléments de bureau, outils de développement, personnalisation visuelle. La liste fermée des adaptateurs du premier livrable est un sujet du document 04. Ce document fixe seulement que le registre est extensible et que l'absence d'adaptateur laisse le fichier visible comme inconnu, au lieu de le faire disparaître.

Hors de ce domaine : installer le logiciel manquant, modifier le système, et prétendre couvrir tous les formats Linux.

## 5. Profils

Le profil est l'objet central. Il réunit des métadonnées, une compatibilité, un parent éventuel, des composants, des presets, un thème et des overrides.

Exemples de profils : Developer, Minimal, Gaming, Productivity, Creative, Security. Ce sont des illustrations, pas un catalogue livré.

### Héritage

Le MVP autorise un seul parent. L'héritage multiple vient après.

Un enfant peut conserver un composant hérité, remplacer sa configuration, en ajouter un, le modifier partiellement, ou le désactiver explicitement. L'absence d'un composant dans l'enfant ne le retire pas.

### Résolution

Le résolveur produit le profil résolu, puis l'état souhaité pour la machine courante. Il signale les parents manquants, les cycles, les versions incompatibles, les conflits, les écarts de compatibilité et les dépendances. Il ne écrit pas sur les fichiers actifs.

### Activation

L'activation est hybride, décision 5 : remplacement ciblé pour ce qui doit être remplacé, fusion explicite pour ce qui doit être fusionné, décision 10. La stratégie précise par type de fichier appartient au document 03.

## 6. Acquisition et diffusion

### Importation

Sources du MVP :

- dépôts GitHub, GitLab, Codeberg et autres dépôts Git ;
- dossiers locaux ;
- archives ZIP ;
- URLs HTTP et HTTPS ;
- paquets de profils exportés par le produit.

Le parcours s'arrête sur une revue humaine avant de créer un profil local. L'utilisateur peut accepter ou ignorer un fichier, examiner les inconnus, associer un fichier à un composant, corriger un chemin, traiter une configuration invalide, voir les dépendances manquantes et lire la provenance.

Aucun script importé n'est exécuté. L'importation interrompue laisse un état récupérable, ou nettoie le travail temporaire. Le document 09 fixe les protections contre les archives dangereuses.

La compréhension des fichiers a trois niveaux. Les deux premiers entrent dans le périmètre. Le troisième non.

| Niveau | Contenu | Périmètre |
| --- | --- | --- |
| Détection déterministe | Noms, chemins connus, signatures, extensions, règles d'adaptateurs | MVP |
| Compréhension structurée | Paramètres et sections des formats que l'adaptateur sait lire | MVP, là où un adaptateur existe |
| Assistance intelligente | Explication, suspicion, suggestion, migration, conversion | Ultérieure. Aucune proposition ne s'applique seule |

Le nom « Configuration Intelligence Engine » est une proposition de module, pas une décision.

### Exportation

Deux modes sont acquis : paquet autonome, et dépôt Git. Le nom `.lcp` reste provisoire.

Avant export, le produit recherche secrets, clés privées, jetons, identifiants et données personnelles, et demande un consentement pour tout fichier sensible.

### Synchronisation

Le MVP se limite au pull contrôlé, décision 14 : récupérer, comparer, détecter les changements locaux, prévisualiser, faire valider, résoudre les conflits, mettre à jour le profil, puis proposer une application transactionnelle. Cette application reste facultative et séparée de la mise à jour du profil.

Le push, les branches et la synchronisation bidirectionnelle sont ultérieurs.

### Multi-machines

Le MVP prépare un profil portable : composants nécessaires et facultatifs, contraintes de version, plateformes, chemins configurables, dépendances, et emplacement prévu pour des adaptations par machine. Il ne synchronise pas automatiquement plusieurs ordinateurs. Cette frontière est une recommandation de l'étude, encore à formaliser. Le document 03 ne devra pas la présenter comme une décision 21.

## 7. Personnalisation

### Studio

Trois modes d'édition coexistent, décision 16.

| Mode | Ce que l'utilisateur manipule |
| --- | --- |
| Visuel | Formulaires, sélecteurs, boutons, curseurs |
| Structuré | Paramètres reconnus par un adaptateur |
| Brut | Fichier de configuration lui-même |

Un composant peut n'offrir que le mode brut. Le studio charge, édite, valide la syntaxe, prévisualise, puis produit un plan. Il ne modifie pas les fichiers actifs. L'écriture passe par le domaine d'application, après approbation.

Un preset est une configuration préconstruite pour un composant. L'utilisateur peut l'appliquer à un profil, le modifier, et l'enregistrer comme nouveau preset.

### Prévisualisation

Trois niveaux progressifs, décision 17.

1. Statique : diff, couleurs, polices, représentation des paramètres.
2. Isolée : configuration temporaire et instance de test lorsque c'est possible.
3. Active : essai sur le composant réel lorsque le rechargement temporaire est sûr.

L'adaptateur déclare ses capacités. Il ne peut pas annoncer un niveau qu'il ne fournit pas.

### Thèmes

Un thème global porte des tokens : couleurs, typographie, et les autres valeurs visuelles que les adaptateurs savent traduire. Chaque adaptateur les convertit dans le format de son composant.

Trois niveaux de valeur coexistent, décision 18 :

1. la valeur du thème ;
2. l'adaptation propre au composant ;
3. l'override explicite de l'utilisateur.

L'override local prime. Changer de thème ne détruit pas les personnalisations individuelles. Si un composant ne peut pas représenter un token, le produit le signale.

La bibliothèque étendue de thèmes et les éditeurs spécialisés au-delà du studio hybride sont des évolutions.

## 8. Contextes et raccourcis

### Contextes

Un contexte nomme une situation. Il pointe vers un profil existant et peut porter des réglages complémentaires, dont un thème. L'utilisateur choisit le contexte actif. L'activation passe par la résolution du profil et par le domaine d'application.

Le contexte ne modifie pas le profil qu'il référence. L'activation selon l'heure, le réseau ou les applications ouvertes est hors MVP, décision 19.

### Raccourcis

Le produit collecte les raccourcis déclarés par les adaptateurs, normalise les combinaisons, identifie leur portée et classe les rencontres :

| Classe | Sens |
| --- | --- |
| Conflit réel | Deux actions incompatibles dans le même contexte d'exécution |
| Conflit potentiel | Les informations ne suffisent pas à trancher |
| Doublon non conflictuel | Même combinaison, contextes d'exécution distincts |
| Inconnu | Composant ou raccourci non analysable |

Le MVP explique et propose une correction. Il n'applique aucun remappage silencieux, décision 20. L'éditeur centralisé qui réécrit les raccourcis de tous les composants vient plus tard.

## 9. Dépendances et compatibilité

Le MVP détecte. Il n'installe pas, décision 13.

| Type | Exemple |
| --- | --- |
| Logiciel requis | Starship pour un preset qui l'utilise |
| Dépendance facultative | Une police pour certains symboles |
| Dépendance technique | Une bibliothèque nécessaire à un plugin |

Le produit reconnaît progressivement les gestionnaires présents sur la machine, parmi pacman, apt, dnf, zypper, Flatpak, AppImage et Nix. Il ne suppose pas qu'ils sont tous là. Il prépare des instructions adaptées au gestionnaire détecté. L'utilisateur installe avec son outil habituel.

Un profil incompatible produit un rapport. Il n'est pas appliqué comme s'il était compatible. Le composant absent est signalé. Le plugin indisponible est signalé avec les fonctions qui manquent.

L'installation assistée est une évolution. Elle reste hors du MVP, y compris lorsqu'une instruction est évidente.

## 10. Protection et application

Toute modification de l'environnement réel passe par un plan, des contrôles, une approbation, une sauvegarde, une exécution, une vérification, puis un aboutissement ou un retour arrière.

Trois historiques restent distincts :

| Historique | Ce qu'il conserve |
| --- | --- |
| Opérations | Actions exécutées sur la machine |
| Snapshots | États sauvegardés des fichiers |
| Profils | Versions des définitions de profils |

L'utilisateur peut restaurer une transaction entière ou seulement certains fichiers, comparer un fichier à sa sauvegarde, lire les différences avant restauration, et refuser une restauration qui écraserait une modification récente non sauvegardée.

Une modification manuelle d'un fichier suivi est détectée, montrée en diff et soumise à confirmation, décision 6.

La sauvegarde transactionnelle est dans le MVP. La stratégie de stockage — déduplication, compression, différentiel, rétention, quota — est une optimisation dont le choix exact n'est pas validé. La recommandation actuelle est une sauvegarde transactionnelle hybride. Le document 09 pourra la détailler comme recommandation, en attendant une décision explicite.

Une opération n'est marquée réversible que si sa restauration peut être garantie. Un échec en cours d'application déclenche un retour arrière lorsque c'est possible, et ne présente jamais l'environnement comme correctement modifié dans le cas contraire.

## 11. Surfaces

Trois surfaces pilotent le même moteur. Aucune ne porte une seconde copie des règles de profils, de fusion ou de transaction.

| Surface | Place dans le MVP |
| --- | --- |
| CLI | Interface de premier ordre. Inspection sans privilège. Sorties lisibles par une machine. Mode non interactif seulement avec une approbation explicite de l'appelant |
| Interface graphique | Parcours complet du MVP : découverte, profils, studio, import, plan, historique |
| Omarchy | Accès natif aux mêmes actions. Les fonctions propres à Omarchy restent dans l'intégration |

L'organisation visuelle en trois zones — Workspace, Discovery, System — et la liste des vingt écrans sont une recommandation d'expérience, pas une décision validée. Le document 03 reprendra les écrans comme besoins fonctionnels. Le choix de GPUI, des sockets Unix et d'un éventuel daemon reste ouvert, document 01 section 11.

## 12. Parcours du MVP

Ces parcours définissent le périmètre utilisable. Le document 03 les détaillera.

1. Découvrir la machine et lire l'état de chaque composant connu.
2. Créer un profil, éventuellement enfant d'un seul parent, et y placer des composants.
3. Importer une source, lire le rapport, corriger les associations, enregistrer un profil local.
4. Ajuster un composant dans le studio et prévisualiser selon les capacités déclarées.
5. Appliquer un thème global sans effacer les overrides locaux.
6. Produire un plan, l'approuver, l'appliquer, puis restaurer.
7. Exporter le profil en paquet ou en dépôt Git, après recherche de secrets.
8. Récupérer une mise à jour distante en pull contrôlé, sans l'appliquer automatiquement à la machine.
9. Activer manuellement un contexte.
10. Examiner les conflits de raccourcis et accepter ou refuser une correction proposée.
11. Faire tout le parcours principal sans Omarchy, puis le retrouver depuis Omarchy.

## 13. Limites transverses

Reste hors du MVP, en plus des exclusions du document 01 :

- écrire hors des configurations utilisateur ;
- élever les privilèges ;
- lancer un gestionnaire de paquets pour le compte de l'utilisateur ;
- exécuter un script, un hook ou un binaire venu d'une source importée ;
- traiter une capacité déclarée par un plugin comme un droit déjà accordé ;
- synchroniser seule une deuxième machine ;
- publier vers un catalogue ;
- deviner une prévisualisation, une fusion ou une compatibilité qu'aucun adaptateur ne sait établir ;
- masquer une erreur d'application derrière un succès.

Le produit peut refuser une action. Le refus explique le motif : composant absent, configuration invalide, profil incompatible, snapshot inutilisable, espace insuffisant, conflit d'écriture, schéma inconnu, chemin hors périmètre.

## 14. Frontière avec les documents suivants

| Sujet laissé ouvert ici | Document qui le reprend |
| --- | --- |
| Comportements, cas d'erreur, règles d'héritage et de fusion | 03 |
| Composants Linux concrets, distributions, intégration Omarchy | 04 |
| Technologies encore proposées | 05 |
| Découpage en modules et flux internes | 06 |
| Contrat, sandbox et capacités des plugins | 07 |
| Entités stockées, manifestes, versions de schéma | 08 |
| Menaces, transactions, secrets, restauration | 09 |
| Ordre de construction et essais | 10 |
