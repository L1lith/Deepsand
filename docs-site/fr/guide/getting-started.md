---
title: Commencer
description: Installez Deepsand, créez votre premier projet et exécutez son bac à sable.
---

# Commencer

Deepsand vous aide à travailler avec un assistant de codage IA sur un projet réel sans donner à cet assistant l'accès au reste de votre ordinateur. Vous n'avez pas besoin de comprendre Docker ou la ligne de commande pour utiliser le flux de base.

Si vous voulez d’abord avoir une vue d’ensemble, lisez [Qu'est-ce que Deepsand ?](./what-is-deepsand).

## Exigences

- Docker Desktop sur Windows ou macOS, ou Docker Engine sur Linux.
- Un Windows, macOS ou Linux ordinateur. Le [page de téléchargements](../download) détecte le système et répertorie les installateurs correspondants.
- Aucune installation Node.js ou Rust n'est nécessaire, sauf si vous construisez Deepsand à partir des sources.

Docker Desktop doit être installé. S'il est arrêté, appuyer sur **Courir** le démarre et attend le moteur ; la bande d'état indique qu'il démarre plutôt que de vous demander de démarrer le démon vous-même. Si le démon démarre toujours, la bande d'état l'indique et propose de vérifier à nouveau. Docker Desktop peut également être en cours d'exécution mais ne pas répondre ; si Deepsand dit que le démon ne répond pas, redémarrez Docker Desktop. Lorsque Deepsand détecte Docker Desktop, il affiche un contrôle **Redémarrez Docker Desktop…**. Voir [que faire si Docker Desktop ne fonctionne pas ou ne répond plus](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).

## Installer

Ouvrez le [Deepsand page de téléchargements](../download). Il détecte votre système d'exploitation et répertorie les derniers Windows, macOS et Linux installateurs de la version actuelle GitHub. Choisissez le package pour votre ordinateur, installez-le, puis démarrez Deepsand.

Si vous développez Deepsand lui-même, le référentiel README contient les commandes source-build et hot-reload.

## Première course

Vous n'avez pas besoin d'installer ou de configurer DeepCode avant d'utiliser Deepsand. Deepsand exécute DeepCode dans le bac à sable et est livré avec des valeurs par défaut raisonnables pour le modèle et le point de terminaison.

La seule chose dont vous avez besoin est une clé modèle API. La section suivante explique comment obtenir une clé DeepSeek, ou vous pouvez utiliser une clé d'un autre fournisseur. Enregistrez-le dans **Paramètres → Informations d'identification → Clé API**.

Si vous utilisez déjà le DeepCode CLI sur cet ordinateur, Deepsand peut à la place hériter du modèle, URL de base et clé de votre configuration DeepCode existante. Un projet peut également remplacer ces informations d'identification dans ses propres paramètres.

## Obtenez une clé API

Deepsand a besoin d'une clé API d'un fournisseur de modèles avant que l'assistant puisse s'exécuter.

- **Si vous n'en avez pas :** suivez [Obtenez une clé DeepSeek API](./deepseek-api). Il passe par la création d'un compte, l'ajout de crédit, la création d'une clé et le retour à Deepsand.
- **Si vous en avez déjà un :** ouvre **Paramètres → Informations d'identification**, collez-le dans le champ **API clé** et sélectionnez **Enregistrer la clé**.
- **Si vous souhaitez une clé spécifique au projet :** ouvrez les paramètres de ce projet et saisissez-les ici à la place.

La clé à l'échelle de l'application est conservée dans le magasin de clés de votre système d'exploitation, et non dans le fichier d'état de Deepsand. La fenêtre affiche uniquement les quatre derniers caractères après l'enregistrement.

## Créer un projet

1. Sélectionnez **Nouveau projet** dans la barre latérale.
2. Donnez un nom au projet.
3. Choisissez le répertoire de travail.
4. Créez le projet.

Le répertoire de travail devient `/workspace` dans le bac à sable. Deepsand refuse les chemins tels que la racine du système de fichiers, votre répertoire personnel, les magasins d'informations d'identification et son propre répertoire de données.

## Choisissez un modèle

Utilisez un **modèle flash** pour la plupart des tâches. Deepsand est par défaut `deepseek-v4-flash`, qui est le choix le moins cher pour le codage quotidien, explications et modifications. Basculez vers `deepseek-v4-pro` uniquement lorsque Flash est clairement en difficulté avec une tâche ; le modèle professionnel coûte plus cher à exécuter.

Vous pouvez changer de modèle dans **Paramètres**, à partir de l'en-tête du projet, ou avec `/model` dans le terminal DeepCode.

## Choisissez un niveau de réflexion

Le curseur de réflexion se trouve à côté du sélecteur de modèle dans l'en-tête du projet. Il contrôle le degré de raisonnement du modèle avant de répondre.

- **Désactivé:** pas de réflexion. Le plus rapide, mais le moins prudent.
- **Rapide:** un peu de réflexion, pour des petites retouches bien précisées.
- **Équilibré:** réflexion modérée et arrêt intermédiaire. C'est la valeur par défaut raisonnable pour un travail réel.
- **Profond:** raisonnement maximum. Le plus lent et le plus cher.
- **Défaut:** s'en remet à l'hôte `settings.json` ; si ça ne dit rien, DeepCode revient à Équilibré.

Gardez le curseur sur **Équilibré** pour la plupart des tâches. Il donne de bons résultats sans avoir à payer pour le raisonnement le plus lent et le plus coûteux à chaque demande. Utilisez **Profond** uniquement pour les problèmes véritablement difficiles, et **Désactivé** ou **Rapide** pour les petits, modifications prévisibles.

## Exécuter un projet

1. Sélectionnez le projet.
2. Appuyez sur **Courir**.
3. Si l'image est manquante, Deepsand la construit d'abord et affiche le résultat de la construction dans l'onglet Activité.
4. Le DeepCode CLI démarre à l'intérieur du conteneur et apparaît dans le terminal.

L'arrêt du bac à sable met fin au conteneur. Le redémarrer reprend la session DeepCode précédente lorsqu'elle existe. **Paramètres → Général → Comportement → Reprendre les projets au lancement** (désactivé par défaut) peut démarrer des projets qui étaient en cours d'exécution à la fermeture de Deepsand, tandis que **Continuer automatiquement au démarrage** (activé par défaut) envoie `/continue` lorsqu'une conversation reprise a encore du travail inachevé. Une tâche terminée n'est pas poursuivie ; chaque projet peut remplacer le paramètre global de poursuite automatique dans **Autorisations → Au lancement**.

## Utilisation du terminal DeepCode

L'onglet **Terminal** est la session DeepCode CLI en direct. Tapez une demande et appuyez sur **Entrer**, ou utilisez une commande slash pour contrôler la session. `/new` démarre une nouvelle conversation, `/resume` continue un précédent, `/model` change de modèle, et `/` ouvre le menu de commandes. Le commutateur **Agent / Coquille** au-dessus du terminal peut ouvrir un `bash` normal dans le même bac à sable sans interrompre l'agent.

`Shift+Enter` ou `Ctrl+J` ajoute un saut de ligne. `Ctrl+C` copie la sélection, tandis que `Ctrl+T` interrompt le tour en cours. Appuyez sur `Ctrl+F` pour rechercher le terminal, `Ctrl+Delete` ou `Ctrl+Backspace` pour supprimer un mot, et `Up`/`Down` pour parcourir l'historique sans perdre un brouillon non envoyé. Faites glisser des fichiers ou des dossiers sur le terminal ou collez une capture d'écran et Deepsand insère le chemin du bac à sable pour vous ; un dossier déposé peut être accordé ou copié à la place, et les gros fichiers demandent avant de copier.

Lisez [Utilisation du terminal DeepCode](./deepcode-terminal) pour les commandes principales, les raccourcis clavier et les étapes de récupération.

L'onglet **Tâches** vous permet de mettre en file d'attente le travail de l'agent, de joindre des fichiers ou des dossiers et de choisir l'envoi automatique. Lorsqu'une image termine une tâche, Deepsand peut afficher les boutons **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** contrôlés par l'hôte ; l'assistant ne peut pas changer leurs étiquettes ou leurs couleurs. Une tâche peut nécessiter l'approbation d'une image par tâche ou via **Paramètres → Agent → Achèvement de la tâche**. L'onglet **Agents** affiche l'agent principal et tous les sous-agents qu'il exécute, qui partagent le même bac à sable. Voir [Fonctionnalités du bureau](./desktop#tasks-and-completion-approval) pour la file d'attente des tâches et le flux de révision.

## Répondre aux demandes d'autorisation

Lorsque DeepCode a besoin d'un répertoire, une destination réseau, un outil ou une autre ressource, Deepsand met le bac à sable en pause et affiche la requête.

- **Accorder l'accès** autorise la demande et reprend la session.
- **Pas maintenant** le refuse cette fois ; le modèle peut demander à nouveau plus tard.
- **Ne demande plus** le refuse, et Deepsand refuse alors ce chemin (et tout ce qui se trouve en dessous) ou cet hôte (et ses sous-domaines) lui-même, pas seulement en mots. Chaque blocage est répertorié dans Autorisations, où vous pouvez le lever à nouveau.
- Une autorisation de répertoire recrée le conteneur avec le nouveau montage attaché.

Les aperçus de l'assistant utilisent la même idée : ce sont des questions pour vous, pas des autorisations, et le bac à sable reste en pause lorsqu'il est ouvert. Après cinq minutes calmes, la liste des projets affiche **inactif** ; la saisie dans le terminal le reprend. Après trente minutes tranquilles avec chaque bac à sable inactif, Docker Desktop peut afficher **Docker endormi** ; Exécutez ou **Démarrer Docker Desktop** le réveille.

Si une demande sans réponse ou un aperçu est ouvert lorsque la session s'arrête ou que l'application se ferme, Deepsand le restaure lors de la prochaine exécution et réinjecte votre réponse dans la conversation reprise. La réponse en file d'attente est soumise une fois que CLI est inactif et les entrées saisies attendent entre-temps qu'elles se terminent.

Lisez [Comment fonctionne le bac à sable](./security) avant d'accorder l'accès à un répertoire contenant des fichiers sensibles.

## Faites-le vôtre

Ouvrez **Paramètres** pour ajuster l'application sans modifier ce que le bac à sable peut atteindre :

- **Thème** choisit l'un des sept thèmes : Minuit (par défaut), Bonbons Crépuscule, Lumière du jour, Frutiger Aéro, Coucher de soleil braise, T-Rex Runner ou Vaporwave Sunset – et contrôle la vitesse d'animation et le mouvement par thème.
- **Bruitage** est désactivé par défaut. Allumez-le pour choisir les sons et les volumes par événement, télécharger de l'audio personnalisé, et limiter les sons lorsque vous êtes loin du clavier, lorsque la fenêtre n'est pas focalisée, ou les deux.
- **Agent → Achèvement de la tâche** définit si les tâches peuvent se terminer silencieusement ou nécessiter l'approbation de l'image par défaut ; chaque tâche peut la remplacer dans l'onglet Tâches.

## Où trouver des choses

| Zone | Ce que cela montre |
| --- | --- |
| Borne | La session en direct DeepCode à l'intérieur du bac à sable. |
| Agents | L'arborescence des agents et les transcriptions en lecture seule pour l'agent principal et ses sous-agents ; concentre le terminal partagé. |
| Tâches | La file d'attente des tâches du projet, les pièces jointes, les suggestions de suivi et l'approbation de l'achèvement. |
| Autorisations | Répertoires partagés, liste blanche du réseau et piste d'audit. |
| Outils | Outils intégrés à l'image du projet, regroupés Capacités, Langues, Gestionnaires de packages, Utilitaires, Rétro-ingénierie. Chaque outil peut être **Défaut**, **Activé** ou **Désactivé** ; **Défaut** suit vos valeurs par défaut globales personnalisées, puis celles de l'application Deepsand. Les outils de catalogue sont désactivés par défaut, l'affichage de l'image est activé et la modification d'un outil reconstruit l'image. |
| Secrets | Valeurs cryptées injectées en tant que variables d'environnement au démarrage. |
| Activité | Les arguments exacts `docker run`, le journal de construction et les tentatives de sortie bloquées. |

## Prochaines étapes

- [Comment fonctionne le bac à sable](./security)
- [Questions fréquemment posées](./faq)
