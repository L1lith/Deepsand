---
title: Sous le capot
description: >-
  Architecture, isolation, flux d'autorisations, mise en réseau et outils de ligne de commande
  derrière Deepsand.
---

# Sous le capot

Cette page est destinée aux développeurs qui souhaitent connaître la forme technique du système. Si vous recherchez une explication en langage simple, commencez par [Qu'est-ce que Deepsand ?](./what-is-deepsand).

## Architecture

Deepsand est une application de bureau Tauri avec trois couches principales :

- **La fenêtre** est une interface SolidJS. Il rend l'état et envoie des intentions ; il ne décide pas de la politique.
- **La couche Tauri** expose les commandes de bureau et traduit la même surface de commande en un serveur HTTP de bouclage pour les clients distants.
- **`deepsand-core`** possède les règles. La validation du chemin, le plan `docker run`, le courtier d'autorisations, le proxy de sortie, le magasin de secrets chiffrés et le magasin d'état y résident tous.

L'application de bureau et le pilote de ligne de commande `deepsandctl` utilisent le même noyau, ils ne peuvent donc pas se séparer sur une décision de sécurité.

## Aperçus des agents

Le pont MCP expose deux outils d'affichage lorsque le mode résolu du projet le permet : `deepsand_present_html` pour une page statique et `deepsand_show_image` pour une image ou un carrousel. `deepsand_core::presentation` est la porte entre l'agent et la fenêtre privilégiée.

Le module nettoie le HTML, construit le document iframe et son CSP, résout les chemins d'image à l'intérieur de `/workspace` ou d'une subvention, vérifie le format de l'image et la taille totale et valide la réponse à l'action. La fenêtre restitue le HTML dans une iframe de bac à sable vide et restitue les actions de manière native en dehors de celle-ci. Les deux outils acceptent les mêmes contrôles natifs : `actions` pour les boutons et les champs de texte, et `questions` comme raccourci pour un commentaire facultatif ou une série de questions. Une réponse de présentation contient toutes les valeurs saisies, l'index et le nombre d'images sélectionnés pour un carrousel, et il s'agit de données pour le modèle plutôt que d'une décision d'autorisation.

Les outils d'affichage sont des capacités à trois états par projet (par défaut/activé/désactivé) et ne font pas partie de la file d'attente des demandes d'autorisation. `Default` résout d'abord via les valeurs par défaut globales personnalisées et ensuite les valeurs par défaut intégrées de Deepsand ; La valeur par défaut intégrée de l'affichage des images est activée et les aperçus HTML sont désactivés. Une réponse explicite du projet l’emporte sur les deux. En bloquer un stocke la capacité désactivée pour le projet et répond immédiatement à toute présentation en attente.

## Un projet, un conteneur

Chaque projet obtient son propre conteneur Docker et son propre volume d'état. Le répertoire du projet est monté sur `/workspace` ; d'autres répertoires hôtes nécessitent des subventions explicites.

`policy::plan_run` construit l'argv `docker run` complet en un seul endroit. L'onglet Activité affiche ce plan exact, y compris les montages, les capacités, le mode réseau et les chemins en lecture seule.

Le conteneur est volontairement contraint :

- Le système de fichiers racine est en lecture seule, avec des montages tmpfs dimensionnés pour `/tmp` et `/run`.
- Le spool de réponse et le répertoire d'état sont montés en lecture seule.
- Les sockets d’exécution du conteneur sont rejetées par leur nom.
- Les capacités sont supprimées avant l'exécution de DeepCode et `no-new-privileges` est défini.
- Les sockets d'exécution du conteneur et autres montages interdits ne se ferment pas plutôt que de produire un plan plus faible.

## Demandes d'inactivité, de mise en veille et de restauration

L'inactivité est une décision de ressources dans `deepsand_core::idle`, pas une décision de sécurité. Cinq minutes tranquilles mettent le conteneur en pause ; trente minutes tranquilles avec chaque bac à sable déjà en pause, arrêtez Docker Desktop. La première étape nécessite l'horloge silencieuse de l'opérateur et le rapport d'activité rédigé par `runtime/bin/patch-deepcode-activity.mjs`. Une fenêtre contextuelle en attente utilise la propre RFC 3339 `created_at` de la requête comme horloge lorsque l'opérateur est resté silencieux, et `note_popup_activity` réinitialise cette horloge en fonction des événements de pointeur ou de clé dans une fenêtre contextuelle. Des preuves manquantes, obsolètes ou occupées signifient que le bac à sable reste éveillé.

Les chemins d'arrêt explicites réutilisent la même machinerie. Avec `AppSettings::stop_docker_on_quit` activé - la valeur par défaut - Quitter vers le bureau, Quitter dans la barre d'état système et une véritable fermeture de fenêtre demandent un arrêt de Docker Desktop ; `shutdown_cleanup` revendique cette demande une fois, après chaque session et la disparition des orphelins, et refuse lorsque la sonde n'est pas Docker Desktop ou que l'inventaire du conteneur n'est pas vide, car `docker desktop stop` met fin à chaque conteneur sur la machine. La requête est un indicateur plutôt qu'un hook de sortie, donc un redémarrage de mise à jour ne la définit jamais. Une attente de quinze secondes limite l'arrêt, et le même marqueur `idle-docker-stopped` fait le prochain rapport de lancement `idle_sleep` et démarre Docker Desktop lors de la première exécution.

Avant qu'une session inactive ne soit arrêtée, `stop_broker` écrit ses identifiants de requête sans réponse dans un side-car `deferred-requests.json` réservé à l'hôte. Les fichiers de requête restent dans le spool. Lors de l'exécution suivante, la dernière conversation reprend, le courtier réannonce chaque demande avec `deferred: true` et `deepsand_check_request` reste le collecteur. Répondre à une fenêtre contextuelle restaurée met en file d'attente une invite de relecture ; une fois que le CLI est à une invite non occupée, l'hôte le soumet en tant que nouvel utilisateur. L'appel MCP suspendu lui-même n'est pas relu. Un fichier de requête ne peut pas revendiquer `deferred` et le side-car réside dans le répertoire d'état, que le bac à sable voit en lecture seule.

Voir [Fonctionnalités du bureau](./desktop) pour le comportement face à l'opérateur.

## Autorisations

Le bac à sable peut demander un accès supplémentaire, mais il ne peut pas l'accorder. Une demande d'autorisation est écrite dans un spool ; le courtier hôte le valide et met le conteneur en pause. L'opérateur voit la demande et décide.

L'approbation d'une demande de répertoire recrée le conteneur avec le nouveau montage de liaison et reprend la session. Un refus est l'une des deux réponses possibles, et on indique au modèle laquelle : **Ne demande plus** est définitive, tandis que **Pas maintenant** refuse cette fois et indique que le modèle pourra demander à nouveau plus tard. Un refus final est stocké sur le projet et appliqué par l'hôte : aucun montage n'est jamais créé pour le chemin ou quoi que ce soit en dessous, et un hôte refusé devient une règle de refus couvrant ses sous-domaines. Les blocages sont répertoriés dans les autorisations et peuvent y être levés, car une décision sans retour est un piège plutôt qu'un choix.

Une demande concernant quelque chose que le bac à sable possède déjà est refusée avec une explication. Il n’existe pas de processus d’approbation automatique, car une approbation silencieuse serait un consentement que l’opérateur n’a jamais donné.

DeepCode impose normalement une limite de 60 secondes à chaque appel d'outil MCP. Une invite étant une conversation, le correctif d'exécution `runtime/bin/patch-deepcode-mcp-timeout.mjs` exempte les outils d'autorisation et de prévisualisation de cette limite ; un appel MCP sur deux le conserve. Le pont attend la réponse dans le même appel et un tour interrompu envoie `notifications/cancelled`, qui retire la demande afin que la fenêtre contextuelle ne puisse pas survivre à son tour. `PENDING` et `deepsand_check_request` restent la solution de repli en cas de réponse tardive et de popups restaurés.

## Rédaction secrète

`deepsand_core::redaction` crée une correspondance de valeurs exactes à partir des secrets du projet, de la clé de modèle à l'échelle de l'application et de la substitution de clé propre à un projet. Il correspond à la valeur brute, à sa forme avec échappement JSON et à ses formes codées en URL/formulaire, la plus longue en premier, et ignore les valeurs inférieures à huit caractères.

L'hôte l'applique aux fichiers texte qu'il copie dans le bac à sable. Les fichiers déjà présents dans l'espace de travail ne sont jamais réécrits. Le `runtime/bin/patch-deepcode-redact-model.mjs` de l'image enveloppe le OpenAI `fetch` de DeepCode, lit `deepsandRedactionNames` à partir du `settings.json` généré et réécrit uniquement le corps de la requête avant TLS. L’en-tête Authorization n’est pas modifié, car c’est ce qui authentifie l’appel du modèle.

Il s’agit d’une réduction des accidents, pas d’une limite. Il ne couvre pas les valeurs transformées, les valeurs très courtes, les fichiers binaires ou compressés, un autre client HTTP ou un fournisseur ayant déjà connu un tournant antérieur. `PENDING` et la gestion des autorisations restent des contrôles distincts.

## Réseautage

La politique de réseau comporte quatre modes :

| Mode | Comportement |
| --- | --- |
| `none` | Uniquement le point de terminaison du modèle via le proxy de sortie Deepsand. |
| `allowlisted` | Le point de terminaison du modèle, le proxy et les hôtes, adresses et ports nommés. |
| `internet` | Accès Internet, avec plages locales et privées bloquées à l'intérieur du conteneur. |
| `full` | Accès Internet sans blocage du réseau local. |

Une entrée de nom d'hôte est résolue par le proxy, qui refuse les résultats privés, de bouclage, de lien local et réservés. Une entrée d'adresse est appliquée directement par le conteneur, ce qui permet à un client de base de données ou à un autre programme non HTTP de se connecter. Un port nommé est publié uniquement sur le bouclage de l'hôte.

## Secrets et mises à jour

Les secrets sont chiffrés au repos avec une clé détenue par le magasin de clés du système d'exploitation. Ils sont transmis au conteneur via un fichier d'environnement, jamais en tant que valeur de ligne de commande, et sont injectés uniquement au démarrage du bac à sable.

Les versions de version vérifient les mises à jour signées avant de les installer. La clé de signature n'est jamais stockée dans le référentiel.

## Ligne de commande

`deepsandctl` fournit la surface sans tête :

```bash
deepsandctl doctor
deepsandctl plan <project> --offline
deepsandctl run <project>
deepsandctl watch <project>
deepsandctl requests <project>
deepsandctl network <project> <mode>
```

`plan --offline` imprime l'argv `docker run` exact sans démarrer de conteneur, ce qui est utile pour examiner une stratégie modifiée.

## En savoir plus

- [Le modèle de sécurité complète](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md)
- [Notes d'architecture](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md)
- [Comment fonctionne le bac à sable](./security)
