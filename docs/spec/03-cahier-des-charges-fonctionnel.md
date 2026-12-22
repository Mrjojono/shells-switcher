# 03 — Cahier des charges fonctionnel

| | |
| --- | --- |
| Statut | Comportements attendus du MVP |
| S'appuie sur | [01](01-vision-objectifs-positionnement.md), [02](02-etude-fonctionnelle-perimetre.md) |
| Identifiants | `PROF`, `COMP`, `IMP`, `EXP`, `STU`, `THM`, `CTX`, `KEY`, `DEP`, `APP`, `SUR`, `ERR` |

Une exigence au présent décrit un comportement du MVP. Une ligne marquée **ultérieur** ou **proposition** ne fait pas partie du contrat de la première version.

## 1. Composants

**COMP-01.** Le produit distingue la définition d'un composant, son installation et sa configuration.

**COMP-02.** Les six axes de statut du document 02 restent indépendants. Aucun axe n'est déduit d'un autre.

**COMP-03.** Une configuration présente ne prouve pas que le logiciel est installé. Le produit affiche les deux faits séparément.

**COMP-04.** Un fichier reconnu par aucun adaptateur reste visible, classé inconnu, et peut être associé à la main à un composant.

**COMP-05.** Un adaptateur propose une détection, une inspection, une validation, une fusion lorsqu'il sait la faire, et un plan. Il ne écrit pas seul sur l'environnement, décision 12.

**COMP-06.** Le registre mélange des définitions intégrées et des définitions fournies par des plugins, décision 11. Une définition de plugin absente laisse le composant en fonctions manquantes, sans inventer son comportement.

## 2. Profils

**PROF-01.** Un profil porte un identifiant stable, un nom, une version, une description et des métadonnées de provenance.

**PROF-02.** Dans le MVP, un profil a au plus un parent, décision 9. Une référence vers un parent absent bloque la résolution et explique le manque.

**PROF-03.** Le résolveur refuse un cycle d'héritage.

**PROF-04.** Un enfant peut conserver, remplacer, compléter, modifier partiellement ou désactiver explicitement un composant hérité, décision 8.

**PROF-05.** L'absence d'un composant dans l'enfant ne le retire pas du profil résolu.

**PROF-06.** La désactivation est explicite. Elle survit à une mise à jour du parent tant que l'enfant ne la retire pas.

**PROF-07.** Le produit montre trois résultats distincts : définition, profil résolu, état souhaité sur cette machine.

**PROF-08.** La résolution vérifie parents, cycles, versions, conflits, compatibilité et dépendances. Elle ne modifie aucun fichier actif.

**PROF-09.** L'activation est hybride, décision 5. Chaque fichier du plan déclare sa stratégie : remplacement ciblé ou fusion. La fusion est explicite, décision 10. Sans stratégie connue, le produit demande un choix et ne fusionne pas par défaut.

**PROF-10.** Un conflit de fusion non résolu empêche l'application de l'élément concerné. Le reste du plan peut rester en attente, il n'est pas appliqué partiellement en silence.

**PROF-11.** **Ultérieur.** L'héritage multiple.

## 3. Importation

**IMP-01.** L'utilisateur peut importer un dépôt Git, un dossier local, une archive ZIP, une URL HTTP ou HTTPS, et un paquet exporté par le produit.

**IMP-02.** L'acquisition se fait dans un espace temporaire. L'environnement actif n'est pas modifié par l'analyse.

**IMP-03.** Le rapport d'importation liste les fichiers acceptés, ignorés, inconnus, invalides, les dépendances manquantes et la provenance.

**IMP-04.** Avant l'enregistrement local, l'utilisateur peut accepter ou ignorer un fichier, associer un inconnu, corriger un chemin, et écarter une configuration invalide.

**IMP-05.** Aucun script, hook ou exécutable importé n'est lancé.

**IMP-06.** Un chemin qui sort du dossier importé, un lien qui pointe hors de cet espace, ou une archive qui dépasse les limites du document 09 est rejeté et signalé.

**IMP-07.** Une importation interrompue est soit reprise depuis un état conservé, soit nettoyée. Elle ne laisse pas un profil à moitié enregistré présenté comme valide.

**IMP-08.** La détection du MVP s'appuie sur les noms, les chemins connus, les signatures, les extensions et les règles des adaptateurs.

**IMP-09.** La lecture structurée n'est exigée que pour les formats qu'un adaptateur déclare savoir lire.

**IMP-10.** **Ultérieur.** L'assistance qui explique, suggère ou convertit une configuration. Une telle suggestion, le jour où elle existera, devra devenir un plan approuvable. Elle n'aura pas le droit d'écrire.

## 4. Exportation et synchronisation

**EXP-01.** L'exportation produit soit un paquet autonome, soit un dépôt Git.

**EXP-02.** Avant de copier un fichier dans le paquet ou le dépôt, le produit recherche secrets, clés privées, jetons, identifiants et données personnelles. Un fichier suspect est exclu, sauf consentement explicite sur ce fichier.

**EXP-03.** Le paquet emporte le manifeste, les configurations retenues, les métadonnées, les sommes de contrôle, et les aperçus lorsqu'ils existent. Le nom `.lcp` reste provisoire.

**EXP-04.** Le pull contrôlé enchaîne : récupération, comparaison, détection des changements locaux, aperçu, validation, résolution des conflits, mise à jour du profil local, décision 14.

**EXP-05.** La mise à jour du profil local n'applique pas l'environnement. L'application est une action séparée, facultative, qui repasse par `APP`.

**EXP-06.** Le produit distingue l'état distant, l'état local du profil et l'environnement actif. Un écart entre le profil local et les fichiers actifs est montré avant une application.

**EXP-07.** **Ultérieur.** Le push, les branches et la synchronisation bidirectionnelle.

**EXP-08.** **À formaliser.** Le profil déclare dès le MVP les composants requis et facultatifs, les contraintes de version, les plateformes et les chemins configurables, afin qu'une autre machine puisse le lire. La synchronisation automatique entre machines n'est pas un comportement du MVP.

## 5. Studio, presets et prévisualisation

**STU-01.** Le studio ouvre la configuration d'un composant sans écrire les fichiers actifs.

**STU-02.** Les modes visuel, structuré et brut peuvent coexister. Le mode brut est toujours disponible lorsqu'un fichier texte existe. Les deux autres n'apparaissent que si l'adaptateur les fournit, décision 16.

**STU-03.** Une édition passe par une validation syntaxique, une prévisualisation du niveau disponible, puis un plan.

**STU-04.** L'adaptateur déclare son niveau de prévisualisation : statique, isolée, active. Le produit n'affiche pas un niveau non déclaré, décision 17.

**STU-05.** La prévisualisation active n'est proposée que si l'adaptateur garantit un rechargement temporaire sûr, avec retour à l'état précédent.

**STU-06.** Un preset s'applique à un composant d'un profil, reste modifiable, et peut être enregistré comme nouveau preset.

**STU-07.** Abandonner le studio laisse les fichiers actifs inchangés.

## 6. Thèmes

**THM-01.** Un thème est un ensemble de tokens. Chaque adaptateur capable de les traduire produit la configuration native de son composant.

**THM-02.** La valeur effective d'un token suit cet ordre : override utilisateur, adaptation du composant, valeur du thème, décision 18.

**THM-03.** Changer ou mettre à jour le thème recalcule les valeurs non overridées et conserve les overrides.

**THM-04.** Un token qu'un composant ne peut pas représenter est signalé sur ce composant. Les autres composants continuent d'être générés.

**THM-05.** La génération d'un thème produit un plan. Elle n'écrit pas directement.

## 7. Contextes

**CTX-01.** Un contexte référence un profil existant. La suppression ou le renommage du profil est signalé sur le contexte, qui ne pointe pas vers un profil imaginaire.

**CTX-02.** Un contexte peut associer un thème et des réglages complémentaires. Il ne modifie pas le profil référencé, décision 19.

**CTX-03.** Un seul contexte est actif. L'utilisateur le choisit. Aucune règle d'heure, de réseau ou d'application ne le change dans le MVP.

**CTX-04.** L'activation d'un contexte résout le profil puis soumet un plan au domaine d'application.

## 8. Raccourcis

**KEY-01.** Le produit collecte les raccourcis déclarés par les adaptateurs, avec identifiant, composant, combinaison, action et portée.

**KEY-02.** Les combinaisons sont normalisées avant comparaison.

**KEY-03.** Chaque rencontre est classée en conflit réel, conflit potentiel, doublon non conflictuel ou inconnu, décision 20.

**KEY-04.** Une correction proposée est un plan. Sans acceptation, les raccourcis restent inchangés.

**KEY-05.** **Ultérieur.** Un éditeur unique qui réécrit les raccourcis de tous les composants.

## 9. Dépendances et compatibilité

**DEP-01.** Le produit classe chaque dépendance en requise, facultative ou technique.

**DEP-02.** Il détecte le ou les gestionnaires présents parmi pacman, apt, dnf, zypper, Flatpak, AppImage et Nix, et n'en invente pas d'autre.

**DEP-03.** Pour une dépendance manquante, il montre le composant demandeur et une instruction adaptée au gestionnaire détecté.

**DEP-04.** Il n'installe rien et ne demande pas de privilège, décision 13.

**DEP-05.** Un profil dont un composant requis est absent, ou dont la plateforme est incompatible, produit un rapport. L'application des éléments incompatibles est bloquée. Les éléments compatibles ne partent pas sans que l'utilisateur ait vu le rapport.

**DEP-06.** Une version hors contrainte est un avertissement ou un blocage, selon la sévérité déclarée par l'adaptateur. Sans sévérité déclarée, c'est un avertissement, pas un blocage silencieux.

## 10. Plans, sauvegardes, application

**APP-01.** Toute écriture sur un fichier actif est une opération d'un plan : créer, remplacer, supprimer, copier, lier, fusionner, créer un dossier, régler des permissions, restaurer un snapshot.

**APP-02.** Chaque opération a un identifiant, une cible, une description, ses dépendances éventuelles, un état avant et après lorsque c'est connaissable, un indicateur de réversibilité et un statut d'approbation.

**APP-03.** Le plan est montré avant exécution. L'approbation est explicite. Un mode non interactif n'existe que si l'appelant fournit cette approbation dans l'appel.

**APP-04.** Avant d'écrire, le produit vérifie les chemins, les permissions, les liens symboliques, les conflits et les modifications concurrentes, document 09.

**APP-05.** Il crée un snapshot des fichiers concernés, applique, vérifie le résultat, puis conclut ou revient en arrière.

**APP-06.** Une opération n'est marquée réversible que si le snapshot permet de la restaurer. Sinon le plan le dit avant l'approbation.

**APP-07.** Une modification manuelle d'un fichier suivi depuis le dernier snapshot ou la dernière application est montrée en diff et demande confirmation, décision 6.

**APP-08.** L'utilisateur peut restaurer une transaction entière ou une sélection de fichiers, comparer avant restauration, et refuser une restauration qui écraserait une modification plus récente non sauvegardée.

**APP-09.** Les historiques d'opérations, de snapshots et de versions de profils restent consultables séparément.

**APP-10.** La sauvegarde transactionnelle est exigée. Le choix entre copie complète, différentiel, compression et rétention reste ouvert, document 01.

## 11. Surfaces

**SUR-01.** La CLI, l'interface graphique et l'intégration Omarchy appellent les mêmes comportements. Aucune surface n'a de règle de fusion ou d'application qui lui soit propre.

**SUR-02.** Les commandes d'inspection fonctionnent sans privilège élevé et sans modifier l'environnement.

**SUR-03.** Les sorties destinées aux scripts sont structurées. Le format JSON est la proposition actuelle, pas une grammaire figée.

**SUR-04.** **Proposition de commandes**, à figer au moment de la CLI :

```text
status
component list | inspect
profile list | create | inspect | resolve
import | import-review
plan apply | apply | rollback
snapshot list | restore
export | sync pull
theme list
context list
```

**SUR-05.** L'interface graphique couvre les parcours du document 02 : tableau de bord, profils, composants, studio, import et revue, compatibilité, plan, conflits, historique, snapshots, thèmes, contextes, raccourcis, plugins, réglages.

**SUR-06.** Le découpage visuel en Workspace, Discovery et System est une recommandation d'organisation. Il ne contraint pas la structure des menus tant que `SUR-05` est couvert.

**SUR-07.** Depuis Omarchy, l'utilisateur peut voir le profil actif, changer de contexte, examiner les composants, prévisualiser, lire les conflits et appliquer. Ces actions passent par le moteur commun.

## 12. Erreurs

| Situation | Comportement |
| --- | --- |
| Composant absent | Dépendance signalée, élément non appliqué comme s'il était là |
| Configuration invalide | Application bloquée sur cet élément, correction demandée |
| Profil incompatible | Rapport montré avant toute application |
| Fichier modifié à la main | Diff et confirmation |
| Plugin indisponible | Fonctions manquantes nommées |
| Import interrompu | Reprise ou nettoyage, jamais un profil valide fictif |
| Snapshot inutilisable | Restauration bloquée |
| Espace disque insuffisant | Transaction refusée avant écriture |
| Conflit d'écriture | Interruption et revue |
| Échec pendant l'application | Retour arrière si la réversibilité a été garantie, sinon état d'échec explicite |
| Schéma inconnu | Refus, ou demande de migration lorsqu'une migration existe |

**ERR-01.** L'interface ne présente une réussite que si la vérification après écriture a réussi.

## 13. Hors contrat du MVP

Installation de paquets, élévation de privilèges, catalogue communautaire, contextes automatiques, push, exécution de scripts importés, héritage multiple, éditeur universel de raccourcis, synchronisation automatique entre machines, assistance intelligente autonome.
