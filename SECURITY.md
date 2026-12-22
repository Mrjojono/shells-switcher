# Politique de sécurité

**Please report security issues privately via [GitHub Security Advisories](https://github.com/Mrjojono/shells-switcher/security/advisories/new).**
Reports in French or English are welcome.

Le projet est en préversion. Les corrections ciblent `main` et la prochaine
version. Aucun maintien des anciennes préversions n'est garanti.

## Signaler un problème

Utilise le [formulaire privé GitHub](https://github.com/Mrjojono/shells-switcher/security/advisories/new)
plutôt qu’un ticket public. Précise la version ou le commit, le système,
la fonctionnalité concernée, le comportement observé et son impact.
Utilise des fichiers fictifs. N’envoie ni identifiants, ni fichiers personnels,
ni journaux complets de session. Attends une réponse avant toute divulgation.

## Utilisation

- N’exécute pas le sélecteur avec `sudo`. Le QML d’un bureau activé et les
  scripts d’un adaptateur de confiance s’exécutent avec les droits du compte.
- Garde l’interface HTTP sur la boucle locale. Ne l’expose pas au réseau.
- Vérifie l’origine des variantes, les aperçus et les fichiers ciblés.
  Les contrôles de dépendances ne garantissent pas l’innocuité du code.
- Conserve une copie indépendante de tes configurations et protège les
  sauvegardes locales, qui peuvent contenir des données privées.
