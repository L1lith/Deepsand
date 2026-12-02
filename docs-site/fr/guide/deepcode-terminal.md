---
title: Utilisation du terminal DeepCode
description: >-
  Comment utiliser le DeepCode CLI dans Deepsand, ses principales commandes slash et raccourcis
  clavier.
---

# Utilisation du terminal DeepCode

Deepsand exécute le [DeepCode CLI](https://github.com/lessweb/deepcode-cli) dans le bac à sable. L'onglet **Terminal** est une session DeepCode en direct : saisissez une requête en langage normal ou utilisez l'une des commandes slash de DeepCode pour contrôler la session.

Vous n'installez pas DeepCode sur votre propre ordinateur. Deepsand démarre le CLI dans le conteneur du projet, où il peut voir `/workspace` et les répertoires que vous avez partagés.

Apprenez-en davantage sur le [Page d'accueil du projet DeepCode](https://deepcode.vegamo.cn/) ou sur le [Dépôt DeepCode](https://github.com/lessweb/deepcode-cli).

## Démarrer une session

1. Sélectionnez un projet dans la barre latérale.
2. Appuyez sur **Courir**.
3. Attendez que le bac à sable démarre. Si l'image est manquante, Deepsand la construit en premier et affiche la sortie de construction dans **Activité**.
4. Le terminal DeepCode apparaît lorsque le CLI est prêt.

L'arrêt du bac à sable met fin au conteneur. Le redémarrage du projet reprend la conversation DeepCode précédente lorsqu'elle existe.

## Demandez à DeepCode de faire quelque chose

Tapez une demande normale et appuyez sur **Entrer**. Par exemple:

```text
Find the failing test in this project and explain what is wrong.
```

DeepCode peut lire et modifier des fichiers dans l'espace de travail, exécuter des commandes et utiliser les outils sélectionnés pour le projet. Vous gardez le contrôle : lorsqu'il a besoin de quelque chose en dehors de l'espace de travail, Deepsand met le bac à sable en pause et vous le demande en premier.

## Principales commandes de barre oblique

Les commandes Slash commencent par `/`. Taper `/` seul ouvre le menu de commande.

| Commande | Ce qu'il fait |
| --- | --- |
| `/new` | Démarrer une nouvelle conversation |
| `/resume` | Choisissez une conversation précédente pour continuer |
| `/fork` | Forkez la conversation en cours |
| `/continue` | Continuez la conversation active ou choisissez-en une pour la reprendre |
| `/model` | Changer de modèle, de mode de pensée et d'effort de raisonnement |
| `/raw` | Basculer le mode d'affichage : Défilement Normal, Lite ou Raw |
| `/init` | Créez un fichier `AGENTS.md` avec les instructions du projet |
| `/skills` | Répertoriez les compétences disponibles pour DeepCode |
| `/mcp` | Afficher l'état du serveur MCP et les outils disponibles |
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
| `Ctrl+V`, `Ctrl+Shift+V` ou `Shift+Insert` | Coller du texte, une image ou des fichiers |
| `Ctrl+D` deux fois | Quitter DeepCode |

`Enter` envoie. `Shift+Enter` et `Ctrl+J` insèrent un saut de ligne et le texte multiligne collé est normalisé en sauts de ligne afin qu'il conserve ses lignes au lieu de le soumettre une fois par ligne. Ceci est important car un terminal ne peut pas mettre Shift dans l'octet envoyé par Enter ; Deepsand traduit le raccourci dans le même chemin de nouvelle ligne que CLI comprend déjà.

`Ctrl+C` copie la sélection, et sans sélection il ne fait rien : ce n'est plus l'interruption. Utilisez `Ctrl+T` pour interrompre un tour ou une commande en cours ; `Esc` interrompt également le tour du modèle en cours. Après l'interruption, vous pouvez saisir une autre demande ; le bac à sable n'est pas redémarré.

## Coller des fichiers et des captures d'écran

`Ctrl+V` (ou `Ctrl+Shift+V`, `Shift+Insert` ou **Coller** du menu contextuel) gère le texte, les images et les fichiers :

- Le texte est inséré dans l'invite, sans la soumettre. Le texte multiligne conserve ses sauts de ligne.
- Une image ou un fichier du presse-papiers est copié dans le bac à sable et son chemin est inséré dans l'invite.
- Vérifiez le texte ou le chemin inséré et appuyez sur `Enter` lorsque vous êtes prêt à l'envoyer.

## Déposer des fichiers dans le terminal

Faites glisser un ou plusieurs fichiers sur le terminal et leurs chemins sont insérés dans l'invite sous forme de texte ; rien n'est envoyé tant que vous n'appuyez pas sur `Enter`.

- Un fichier dans le dossier du projet, ou dans un répertoire que vous avez partagé avec le projet, est référencé là où le bac à sable le voit déjà (`/workspace/...` ou `/grants/...`). Rien n'est copié.
- Un fichier provenant de n'importe où ailleurs est copié dans `/tmp/deepsand-incoming` à l'intérieur du bac à sable, et Deepsand le demande en premier. Ce dossier ne fait partie d'aucun référentiel, donc un fichier supprimé ne peut pas aboutir dans une validation et il disparaît lorsque le bac à sable est recréé. La boîte de dialogue comporte un commutateur **Ne me préviens plus**, qui correspond au même paramètre que **Paramètres → Comportement → Avertir avant de supprimer des fichiers depuis l'extérieur du projet**.
- Si un fichier ne peut pas être joint, les autres sont quand même insérés et la raison est signalée ; une mauvaise goutte n’écarte pas les bonnes.
- Lorsque Deepsand copie un fichier texte, il remplace les secrets de projet connus et la clé de modèle par `[SECRET REDACTED]`. Un fichier déjà présent dans le projet n'est jamais réécrit ; les demandes de modèles sont rédigées séparément à titre de filet de sécurité.

## Aperçus de l'assistant

Le terminal n'est pas le seul endroit où DeepCode peut communiquer. Si le mode interface agent du projet est activé (l'affichage des images est activé par défaut, tandis que les aperçus HTML sont activés) l'assistant peut afficher un aperçu HTML statique, une capture d'écran ou un carrousel d'images en superposition sur le terminal. Il peut ajouter des boutons, des champs de texte ou un court formulaire de question sous l'aperçu, et leurs étiquettes sont son propre libellé.

Un aperçu n'est pas une boîte de dialogue d'autorisation. Il ne peut pas exécuter JavaScript, charger du contenu distant, lire des fichiers hôtes ou accorder l'accès. Le **×** rouge le ferme, le bouton aux quatre coins le met en plein écran et le menu **…** peut bloquer cette capacité d'affichage pour le projet. Le plein écran est mémorisé séparément pour le HTML et les images.

Si un aperçu ou une demande d'autorisation sans réponse est ouvert lorsque la session s'arrête, que l'application se ferme ou que Docker Desktop se met en veille, Deepsand la met en cache et la rouvre lors de la prochaine exécution. La fenêtre contextuelle indique qu'il a été restauré ; y répondre renvoie la décision dans la reprise de la conversation. Voir [Fonctionnalités du bureau](./desktop) pour le comportement des fenêtres contextuelles restaurées et des temps d'inactivité.

## Rester à jour

Le DeepCode CLI est installé dans l'image du bac à sable et le bac à sable ne peut pas se mettre à jour. Avant chaque démarrage, Deepsand demande à npm quelle est la dernière version et, si l'image en possède une plus ancienne, reconstruit d'abord cette partie de l'image — afin que le terminal ne s'ouvre jamais sur une version qui vous demande déjà de mettre à jour. La réponse est mémorisée pendant un quart d'heure, il s'agit donc d'une requête plutôt que d'une par exécution, et si npm n'est pas joignable le sandbox démarre sur la version qu'il possède déjà.

## Sessions, modèles et annulation

- `/new` recommence avec une conversation claire. Les fichiers du projet ne sont pas supprimés.
- `/resume` et `/continue` ramènent une conversation antérieure.
- `/model` modifie le modèle, le mode de réflexion et l'effort de raisonnement pour la session. L'en-tête du projet comporte également un sélecteur de modèle et un curseur de réflexion ; **Équilibré** est la butée centrale et le réglage recommandé pour la plupart des travaux.
- `/undo` restaure le code, la conversation ou les deux à un point antérieur. C’est le moyen le plus rapide de revenir sur un changement que vous ne souhaitiez pas.

L'historique des conversations se trouve dans le volume d'état Deepsand du projet, et non dans votre référentiel.

## Autorisations et bac à sable

Le terminal se trouve à l'intérieur du conteneur, il voit donc le projet sur `/workspace` et les répertoires que vous avez explicitement partagés, et rien d'autre sur votre ordinateur.

Lorsque DeepCode demande un autre répertoire, une destination réseau, un outil ou une autre ressource, Deepsand gèle le bac à sable et affiche une boîte de dialogue d'autorisation.

- **Accorder l'accès** applique la demande et reprend la session.
- **Pas maintenant** le refuse cette fois-ci ; DeepCode pourra demander à nouveau plus tard.
- **Ne demande plus** le refuse, et Deepsand refuse alors ce chemin (et tout ce qu'il contient) ou cet hôte (et ses sous-domaines) lui-même, pas seulement en paroles. Chaque blocage est répertorié dans Autorisations, où vous pouvez le lever à nouveau.
- L'approbation d'un répertoire recrée le conteneur avec le nouveau montage.

Lisez [Comment fonctionne le bac à sable](./security) avant de partager un répertoire contenant des fichiers sensibles.

## Si le terminal ne démarre pas

- **Il manque l'image :** Deepsand le construit en premier. Regardez **Activité** pour connaître la progression de la construction.
- **Docker Desktop ne fonctionne pas ou est bloqué :** démarrez-le et attendez que le moteur ait fini de démarrer. Si Docker Desktop est en cours d'exécution mais que son moteur ne répond pas, redémarrez Docker Desktop. Utilisez le contrôle **Redémarrez Docker Desktop…** intégré à l'application lorsque Deepsand l'affiche. Sinon, sur Windows, cliquez avec le bouton droit sur la baleine Docker dans la zone de notification et choisissez **Redémarrage** ; sur macOS, utilisez l'icône de la barre de menu Docker ; sur Linux, ouvrez le menu **Dépanner** de Docker Desktop. Le redémarrage de Docker Desktop met fin à chaque conteneur de la machine. Voir [la FAQ Docker](./faq#what-if-docker-desktop-is-not-running-or-has-stopped-responding).
- **La clé API est manquante ou rejetée :** ouvrez **Paramètres** et enregistrez une clé valide.
- **DeepCode est sorti :** appuyez à nouveau sur **Courir**. La session précédente peut être reprise avec `/resume`.

## Pages connexes

- [Commencer](./getting-started)
- [Obtenez une clé DeepSeek API](./deepseek-api)
- [Comment fonctionne le bac à sable](./security)
- [Page d'accueil du projet DeepCode](https://deepcode.vegamo.cn/)
