---
title: Utilisation du terminal DeepCode
description: >-
  Comment utiliser le DeepCode CLI à l'intérieur de Deepsand, ses principales commandes slash et
  raccourcis clavier.
---

# Utilisation du terminal DeepCode

Deepsand exécute le [DeepCode CLI](https://github.com/lessweb/deepcode-cli) à l'intérieur du bac à sable. L'onglet **Terminal** est une session DeepCode en direct : tapez une demande dans un langage normal, ou utilisez l'une des commandes slash de DeepCode pour contrôler la session.

Vous n'installez pas DeepCode sur votre propre machine. Deepsand démarre le CLI dans le conteneur du projet, où il peut voir `/workspace` et les répertoires que vous avez partagés.

Apprenez-en plus sur le [DeepCode page d'accueil du projet](https://deepcode.vegamo.cn/) ou dans le [DeepCode référentiel](https://github.com/lessweb/deepcode-cli).

## Démarrer une session

1. Sélectionnez un projet dans la barre latérale.
2. Appuyez sur **Courir**.
3. Attendez que le bac à sable démarre. Si l'image manque, Deepsand le construit en premier et affiche le résultat de la construction dans **Activité**.
4. Le terminal DeepCode apparaît lorsque le CLI est prêt.

L'arrêt du bac à sable met fin au conteneur. Le redémarrage du projet reprend la conversation DeepCode précédente lorsqu'elle existe.

## Modes Agent et Shell

Le terminal dispose de deux modes, sélectionnés au dessus du terminal :

- **Agent** est la session DeepCode décrite sur cette page.
- **Coquille** ouvre `bash -l` en tant qu'utilisateur sandbox dans le même conteneur en cours d'exécution. Il voit `/workspace` et les subventions du projet, et il est utile pour inspecter des fichiers ou exécuter une commande sans demander au modèle.

Le passage d'un mode à l'autre laisse le processus et la conversation de l'agent tranquilles. Deepsand repeint le terminal sur un commutateur plutôt que de laisser un volet vide. Le mode **Coquille** s'exécute toujours à l'intérieur de la racine en lecture seule et des limites d'autorisation du bac à sable ; il ne peut pas installer de packages ni accéder à tout ce que le conteneur ne possède pas déjà.

## Tâches et agents

L'onglet **Tâches** est une file d'attente de travail pour l'agent. Vous pouvez écrire une tâche, joindre des fichiers ou des dossiers, choisissez **Envoi automatique**, et définissez une règle **Achèvement** par tâche. L'agent lit la même file d'attente via ses outils de tâches, peut réclamer des tâches, poser des questions à leur sujet (la tâche est garée sous **En attente de réponse** pour que l'agent puisse continuer ailleurs), et peut suggérer des tâches de suivi dans une carte non bloquante. La règle d'achèvement d'une tâche peut autoriser l'achèvement silencieux ou nécessiter l'approbation de l'image ; la valeur par défaut globale est dans **Paramètres → Agent → Achèvement de la tâche**. Voir [Tâches et approbation de l'achèvement](./desktop#tasks-and-completion-approval) pour le flux complet.

DeepCode peut déléguer un travail indépendant à des sous-agents au sein du même processus CLI. L'onglet **Agents** affiche l'arborescence des agents et les transcriptions en lecture seule pour ces sous-agents. et vous permet d'ouvrir un volet de transcription ou de concentrer le terminal partagé sur un seul agent. Ce terminal est la même session que l'onglet **Terminal**, pas un deuxième agent. Les sous-agents partagent le bac à sable et les autorisations du projet, ils ne peuvent donc pas accéder à l'accès que l'agent parent ne possède pas.

## Demandez à DeepCode de faire quelque chose

Tapez une requête normale et appuyez sur **Entrer**. Par exemple:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode peut lire et modifier des fichiers dans l'espace de travail, exécuter des commandes et utiliser les outils sélectionnés pour le projet. Vous gardez le contrôle : lorsqu'il a besoin de quelque chose en dehors de l'espace de travail, Deepsand met le bac à sable en pause et vous le demande en premier.

## Principales commandes de barre oblique

Les commandes Slash commencent par `/`. Taper `/` seul ouvre le menu de commandes.

| Commande | Ce qu'il fait |
| --- | --- |
| `/new` | Démarrer une nouvelle conversation |
| `/resume` | Choisissez une conversation précédente pour continuer |
| `/fork` | Forkez la conversation en cours |
| `/continue` | Continuez la conversation active ou choisissez-en une pour la reprendre |
| `/model` | Changer de modèle, de mode de pensée et d'effort de raisonnement |
| `/raw` | Basculer le mode d'affichage : Défilement Normal, Lite ou Raw |
| `/init` | Créez un fichier `AGENTS.md` avec les instructions du projet |
| `/skills` | Énumérez les compétences disponibles pour DeepCode |
| `/mcp` | Afficher MCP l'état du serveur et les outils disponibles |
| `/undo` | Restaurer le code, la conversation ou les deux à un point antérieur |
| `/exit` | Quitter DeepCode |

Un projet peut déjà avoir un `AGENTS.md` ; vérifiez avant d'utiliser `/init` afin de ne pas remplacer les instructions déjà présentes.

## Raccourcis clavier

| Clé | Actions |
| --- | --- |
| `Enter` | Envoyer l'invite |
| `Shift+Enter` | Insérez une nouvelle ligne au lieu de soumettre |
| `Ctrl+J` | Insérer une nouvelle ligne |
| `Ctrl+C` ou `Ctrl+Shift+C` | Copiez la sélection du terminal |
| `Ctrl+T` | Interrompre le tour ou le processus du modèle en cours |
| `Esc` | Interrompre le tour du modèle en cours |
| `Ctrl+F` | Ouvrir ou fermer la barre de recherche du terminal |
| `Ctrl+Delete` | Supprimez le mot après le curseur |
| `Ctrl+Backspace` | Supprimez le mot avant le curseur |
| `Ctrl+V`, `Ctrl+Shift+V` ou `Shift+Insert` | Coller du texte, une image ou des fichiers |
| `Up` / `Down` | Parcourez l'historique des invites sans perdre un brouillon non envoyé |
| `Ctrl+D` deux fois | Quitter DeepCode |

`Enter` envoie. `Shift+Enter` et `Ctrl+J` insèrent un saut de ligne, et le texte multiligne collé est normalisé en sauts de ligne afin qu'il conserve ses lignes au lieu de le soumettre une fois par ligne. Ceci est important car un terminal ne peut pas mettre Shift dans l'octet envoyé par Enter ; Deepsand traduit le raccourci dans le même chemin de nouvelle ligne que CLI comprend déjà.

`Ctrl+C` copie la sélection, et sans sélection cela ne fait rien : ce n'est plus l'interruption. Utilisez `Ctrl+T` pour interrompre un tour ou une commande en cours ; `Esc` interrompt également le tour du modèle en cours. Après l'interruption, vous pouvez saisir une autre demande ; le bac à sable n'est pas redémarré.

`Ctrl+Delete` et `Ctrl+Backspace` suppriment des mots entiers dans l'invite et dans les réponses aux questions en texte libre. Si vous commencez à rédiger un brouillon, appuyez sur `Up` pour consulter l'historique, puis appuyez sur `Down` en arrière après l'entrée la plus récente, votre brouillon non envoyé revient exactement tel que vous l’avez tapé.

## Recherche du terminal

Appuyez sur `Ctrl+F` pour ouvrir la barre de recherche dans le coin supérieur droit du terminal. Il concentre immédiatement le champ de recherche et met en évidence chaque correspondance dans le tampon du terminal pendant que vous tapez, avec un compteur affichant la correspondance active et le total.

- `Enter` passe au match suivant et `Shift+Enter` au précédent.
- Les boutons fléchés font la même chose lorsque le champ n'est pas focalisé.
- `Esc` ou le bouton **×** ferme la barre de recherche et efface les surlignages.

L'ouverture de la barre de recherche mémorise ce qui avait le focus et la fermeture y renvoie le focus ; si cet élément a disparu, le focus revient au terminal. La barre flotte au-dessus du terminal, donc son ouverture ou sa fermeture ne redimensionne pas le volet ni n'envoie de signal de redimensionnement au processus en cours d'exécution. La recherche couvre le tampon de défilement du terminal, pas seulement ce qui est actuellement à l'écran.

## Coller des fichiers et des captures d'écran

`Ctrl+V` (ou `Ctrl+Shift+V`, `Shift+Insert`, ou le **Coller** du menu contextuel gère le texte, images et fichiers :

- Le texte est inséré dans l'invite, sans la soumettre. Le texte multiligne conserve ses sauts de ligne.
- Une image ou un fichier du presse-papiers est copié dans le bac à sable et son chemin est inséré dans l'invite.
- Vérifiez le texte ou le chemin inséré et appuyez sur `Enter` lorsque vous êtes prêt à l'envoyer.

## Déposer des fichiers et des dossiers dans le terminal

Faites glisser un ou plusieurs fichiers sur le terminal et leurs chemins sont insérés dans l'invite sous forme de texte ; rien n'est envoyé tant que vous n'appuyez pas sur `Enter`.

- Un fichier dans le dossier du projet, ou dans un répertoire que vous avez partagé avec le projet, est référencé là où le bac à sable le voit déjà (`/workspace/...` ou `/grants/...`). Rien n'est copié.
- Un petit fichier provenant de n'importe où ailleurs est copié dans `/tmp/deepsand-incoming` à l'intérieur du bac à sable, et Deepsand demande en premier. Ce dossier ne fait partie d'aucun référentiel, donc un fichier supprimé ne peut pas aboutir dans une validation et il disparaît lorsque le bac à sable est recréé. La boîte de dialogue a un commutateur **Ne me préviens plus**, qui est le même paramètre que **Paramètres → Général → Comportement → Avertir avant de supprimer des fichiers depuis l'extérieur du projet**.
- Un fichier de plus de 64 Mio ne va pas dans le système de fichiers temporaire `/tmp` sauvegardé en RAM, où un téléchargement très volumineux pourrait épuiser la mémoire du conteneur. Il va plutôt dans le dossier des pièces jointes sauvegardées sur disque du bac à sable dans son volume d'état persistant. Les fichiers de 128 Mio ou plus demandent également une confirmation et affichent leur taille avant que quoi que ce soit ne soit copié ; si un fichier est à la fois volumineux et extérieur au projet, un dialogue pose les deux questions. Les fichiers volumineux ne sont jamais placés dans votre dossier de projet.
- Un dossier supprimé ouvre une décision à la place : **Donner un accès en lecture**, **Donner un accès en lecture/écriture**, **Copiez-le dans**, ou **Annuler**. Une subvention ajoute le dossier aux autorisations du projet et peut redémarrer le bac à sable afin qu'il puisse être monté ; une copie est envoyée immédiatement à `/tmp/deepsand-incoming`. Les liens symboliques et les fichiers spéciaux sont ignorés et les dossiers volumineux sont limités.
- Les octets collés ou sélectionnés (une image du presse-papiers ou un fichier choisi avec le sélecteur natif) sont limités à 25 Mo ; un choix plus grand est refusé avec un message avant que les octets ne soient copiés.
- **Annuler** revient au même terminal ou fenêtre contextuelle sans rien joindre et laisse tout texte déjà saisi en place.
- Si un fichier ne peut pas être joint, les autres sont quand même insérés et la raison est signalée ; une mauvaise goutte n’écarte pas les bonnes.
- Lorsque Deepsand copie un fichier texte, il remplace les secrets de projet connus et la clé de modèle par `[SECRET REDACTED]`. Un fichier déjà présent dans le projet n'est jamais réécrit ; les demandes de modèles sont rédigées séparément à titre de filet de sécurité.

## Aperçus de l'assistant

Le terminal n'est pas le seul endroit où DeepCode peut communiquer. Si le mode interface agent du projet est activé — l'affichage des images est activé par défaut, tandis que les aperçus HTML sont opt-in — l'assistant peut afficher un aperçu HTML statique, une capture d'écran, ou un carrousel d'images en superposition sur le terminal. Pour un aperçu ordinaire, il peut ajouter des boutons, champs de texte, champs d'images, des champs de fichier ou un court formulaire de question sous l'aperçu, avec sa propre formulation pour ces contrôles.

Lorsqu'une image termine une tâche active, l'assistant peut à la place transmettre `task_review: { task_id }`. Deepsand ajoute ensuite ses propres boutons fixes **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** avec des étiquettes localisées et un style vert/rouge fixe. L'assistant fournit uniquement l'identifiant de la tâche : il ne peut pas définir les étiquettes, les couleurs, le résultat ou l'indicateur d'approbation, et il ne peut pas ajouter d'actions de bouton à côté d'une révision de tâche. Votre clic met à jour la file d'attente des tâches elle-même : terminé marque la tâche accomplie, bien qu'il ne soit pas terminé, il reste ouvert et bloque le propre outil d'achèvement de l'assistant pour cette tâche jusqu'à ce que vous approuviez une révision ultérieure. Une tâche peut nécessiter l'approbation d'une image par tâche ou via **Paramètres → Agent → Achèvement de la tâche**. Voir [Examen des tâches contrôlées par l'hôte](./desktop#host-controlled-task-review).

Un aperçu n'est pas une boîte de dialogue d'autorisation. Il ne peut pas exécuter JavaScript, charger du contenu distant, lire des fichiers hôtes ou accorder l'accès. Le rouge **×** le ferme, le bouton aux quatre coins le rend en plein écran, et le menu **…** peut mettre fin à l'exécution actuelle de l'agent ou bloquer cette capacité d'affichage pour le projet. **Terminer l'exécution de l'agent** ferme la fenêtre contextuelle et envoie Esc à l'agent ; le projet reste en cours. La fermeture permet normalement au modèle de continuer avec le résultat. Le plein écran est mémorisé séparément pour le HTML et les images.

Si un aperçu ou une demande d'autorisation sans réponse est ouvert lorsque la session s'arrête, l'application se ferme ou Docker Desktop se met en veille, Deepsand le met en cache et le rouvre lors de la prochaine exécution. La fenêtre contextuelle indique qu'il a été restauré ; y répondre renvoie la décision dans la reprise de la conversation, et Deepsand soumet cette réponse en file d'attente une fois que CLI est inactif. Les entrées saisies lors de la soumission attendent jusqu'à ce qu'elles se terminent. Voir [Fonctionnalités du bureau](./desktop) pour le comportement des fenêtres contextuelles restaurées et des temps d'inactivité.

## Rester à jour

Le DeepCode CLI est installé dans l'image du bac à sable et le bac à sable ne peut pas se mettre à jour. Deepsand épingle la version CLI pour chaque version dans `runtime/deepcode-version.txt` ; l'image enregistre cette épingle et la balise d'image inclut la révision d'exécution, donc changer la broche reconstruit la couche CLI lors de la prochaine exécution. Le terminal s'ouvre donc sur la version avec laquelle la version a été testée plutôt que de suivre npm à chaque démarrage.

## Sessions, modèles et annulation

- `/new` recommence avec une conversation claire. Les fichiers du projet ne sont pas supprimés.
- `/resume` et `/continue` ramènent une conversation antérieure.
- `/model` modifie le modèle, le mode de réflexion et l'effort de raisonnement de la session. L'en-tête du projet comporte également un sélecteur de modèle et un curseur de réflexion ; **Équilibré** est la butée médiane et le réglage recommandé pour la plupart des travaux.
- `/undo` restaure le code, la conversation ou les deux à un point antérieur. C’est le moyen le plus rapide de revenir sur un changement que vous ne souhaitiez pas.

L'historique des conversations se trouve dans le volume d'état Deepsand du projet, et non dans votre référentiel.

## Autorisations et bac à sable

Le terminal se trouve à l'intérieur du conteneur, il voit donc le projet à `/workspace` et les répertoires que vous avez explicitement partagés, et rien d'autre sur votre ordinateur.

Lorsque DeepCode demande un autre répertoire, une destination réseau, un outil ou une autre ressource, Deepsand gèle le bac à sable et affiche une boîte de dialogue d'autorisation.

- **Accorder l'accès** applique la demande et reprend la session.
- **Pas maintenant** le refuse cette fois ; DeepCode pourra demander à nouveau plus tard.
- **Ne demande plus** le refuse, et Deepsand refuse alors ce chemin (et tout ce qui se trouve en dessous) ou cet hôte (et ses sous-domaines) lui-même, pas seulement en mots. Chaque blocage est répertorié dans Autorisations, où vous pouvez le lever à nouveau.
- L'approbation d'un répertoire recrée le conteneur avec le nouveau montage.

Lisez [Comment fonctionne le bac à sable](./security) avant de partager un répertoire contenant des fichiers sensibles.

## Si le terminal ne démarre pas

- **Il manque l'image :** Deepsand le construit en premier. Regardez **Activité** pour connaître la progression de la construction.
- **Docker Desktop n'est pas en cours d'exécution ou est bloqué :** démarrez-le et attendez que le moteur ait fini de démarrer. Si Docker Desktop tourne mais que son moteur ne répond pas, redémarrez Docker Desktop. Utilisez le contrôle **Redémarrez Docker Desktop…** intégré à l'application lorsque Deepsand l'affiche. Sinon, sur Windows, faites un clic droit sur la baleine Docker dans la zone de notification et choisissez **Redémarrage** ; sur macOS, utilisez l'icône de la barre de menu Docker ; sur Linux, ouvrez le menu **Dépanner** de Docker Desktop. Le redémarrage de Docker Desktop met fin à chaque conteneur sur la machine. Voir [la FAQ Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **La clé API est manquante ou rejetée :** ouvrez **Paramètres → Informations d'identification** et enregistrez une clé valide.
- **DeepCode est sorti :** appuyez à nouveau sur **Courir**. La session précédente peut être reprise avec `/resume`.

## Pages connexes

- [Commencer](./getting-started)
- [Obtenez une clé DeepSeek API](./deepseek-api)
- [Comment fonctionne le bac à sable](./security)
- [DeepCode page d'accueil du projet](https://deepcode.vegamo.cn/)
