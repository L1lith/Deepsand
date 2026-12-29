---
title: Questions fréquemment posées
description: Réponses courtes sur les projets, les autorisations, les données et les mises à jour.
outline: false
aside: false
---

# Questions fréquemment posées

Choisissez une catégorie pour l'ouvrir. Chaque section peut être fermée à nouveau.

<div class="faq-topics">
<a class="faq-topic" href="#privacy-files-and-data">
<span class="faq-topic-number">01</span>
<span class="faq-topic-title">Confidentialité, des fichiers, et données</span>
<span class="faq-topic-copy">Ce que le bac à sable peut voir, où vivent vos conversations, et ce qu'une subvention change.</span>
</a>
<a class="faq-topic" href="#models-keys-and-secrets">
<span class="faq-topic-number">02</span>
<span class="faq-topic-title">Modèles, clés, et secrets</span>
<span class="faq-topic-copy">Choisir un modèle, payer moins, effort de réflexion, et en gardant les informations d'identification hors des demandes de modèle.</span>
</a>
<a class="faq-topic" href="#running-projects-and-docker">
<span class="faq-topic-number">03</span>
<span class="faq-topic-title">Projets en cours et Docker</span>
<span class="faq-topic-copy">Docker récupération, utilisation hors ligne, et pourquoi un bac à sable ou Docker Desktop s'endort.</span>
</a>
<a class="faq-topic" href="#previews-and-permissions">
<span class="faq-topic-number">04</span>
<span class="faq-topic-title">Aperçus et autorisations</span>
<span class="faq-topic-copy">Les aperçus de l'assistant, formulaires de questions, et les requêtes qui maintiennent le bac à sable immobile.</span>
</a>
<a class="faq-topic" href="#terminal-and-quitting">
<span class="faq-topic-number">05</span>
<span class="faq-topic-title">Terminal et sortie</span>
<span class="faq-topic-copy">Nouvelles lignes, copier et interrompre, pièces jointes, et repartir sans processus caché.</span>
</a>
<a class="faq-topic" href="#updates-tools-and-security">
<span class="faq-topic-number">06</span>
<span class="faq-topic-title">Mises à jour, outils, et sécurité</span>
<span class="faq-topic-copy">Mise à jour de l'application, en utilisant la ligne de commande, et signaler un problème de sécurité de manière responsable.</span>
</a>
<a class="faq-topic" href="#tasks-agents-and-appearance">
<span class="faq-topic-number">07</span>
<span class="faq-topic-title">Tâches, agents, et apparence</span>
<span class="faq-topic-copy">Files d'attente de tâches, examen d'achèvement contrôlé par l'hôte, sous-agents, thèmes et effets sonores.</span>
</a>
</div>

<details id="privacy-files-and-data" class="faq-category">
<summary><h2 class="faq-category-title">Confidentialité, des fichiers, et données</h2></summary>
<div class="faq-category-body">

### DeepCode voit-il mon répertoire personnel ?

Non. Le bac à sable voit le répertoire du projet à `/workspace` et les répertoires que vous accordez explicitement. Le reste du système de fichiers hôte n'est pas monté.

### Que se passe-t-il lorsque j'approuve une demande d'annuaire ?

Deepsand ajoute le répertoire en tant que subvention, recrée le conteneur avec le nouveau support attaché, et reprend la session DeepCode. Un bac à sable en cours d'exécution ne peut pas obtenir de montage lié sans être recréé.

### Où sont stockées mes conversations ?

L'historique des conversations, les sessions, les pièces jointes et les compétences générées vivent dans un volume Docker par projet. Le dossier du projet sur le disque contient uniquement votre code et vos fichiers.

La suppression d'un projet de Deepsand ne supprime pas ce volume. Effacer les données DeepCode d'un projet supprime le volume mais laisse le dossier du projet intact.

</div>
</details>

<details id="models-keys-and-secrets" class="faq-category">
<summary><h2 class="faq-category-title">Modèles, clés, et secrets</h2></summary>
<div class="faq-category-body">

### Où sont stockés les clés et secrets API ?

Les secrets sont chiffrés au repos avec une clé détenue par le magasin de clés du système d'exploitation, et sont injectés dans le bac à sable en tant que variables d'environnement uniquement au démarrage. L'interface affiche les noms et les longueurs, jamais les valeurs stockées.

Les informations d'identification peuvent également être héritées de la configuration de votre hôte DeepCode. Ils ne sont pas copiés dans le dossier du projet.

### Des secrets sont-ils envoyés au modèle ?

Les secrets de projet connus et la clé du modèle API sont remplacés par `[SECRET REDACTED]` dans le corps de la demande de modèle avant qu'elle ne quitte le bac à sable. Les fichiers texte dans lesquels Deepsand copie sont rédigés de la même manière. Cela détecte l'accident courant où l'agent fait écho à un jeton ou joint un fichier `.env`, mais ce n'est pas une garantie : valeurs transformées ou très courtes, fichiers binaires ou compressés, et les demandes qui ne transitent pas par le client modèle peuvent toujours y parvenir. Le contenu du fichier Workspace est rédigé lorsqu'il entre dans une demande de modèle ; le fichier sur le disque n'est pas modifié, les outils locaux peuvent donc toujours l'utiliser.

### Chaque projet peut-il utiliser un modèle différent ?

Oui. Un projet peut hériter de la configuration hôte ou remplacer le modèle, l'URL de base et les informations d'identification dans ses propres paramètres. Le sélecteur d'en-tête peut également choisir un modèle pour le projet ; **Reporter à la configuration** signifie que le projet n'en épingle pas.

### Quel modèle dois-je utiliser pour réduire les coûts ?

Utilisez un modèle flash pour la plupart des tâches. Deepsand est par défaut `deepseek-v4-flash`, qui est le choix le moins cher pour le codage quotidien, explications et modifications. Réservez `deepseek-v4-pro` pour les travaux où Flash est clairement en difficulté ou si vous avez besoin de ses capacités supplémentaires, car le modèle professionnel coûte plus cher à exécuter.

Changez de modèle depuis l'en-tête du projet ou avec `/model` dans le terminal DeepCode. Si vous essayez Deepsand pour la première fois, commencez par Flash et passez au pro uniquement lorsque vous avez une tâche qui en a besoin.

### Qu'est-ce que le badge de prix de pointe dans l'en-tête ?

Lorsqu'un projet utilise le propre point de terminaison API de DeepSeek (`api.deepseek.com`), l'en-tête affiche **Tarifs de pointe DeepSeek** pendant les fenêtres de pointe de DeepSeek et **DeepSeek hors pointe** sinon. Les fenêtres de pointe sont de 01h00 à 04h00 UTC et de 06h00 à 10h00 UTC en semaine ; les week-ends et jours fériés chinois sont hors pointe, Bien que le calendrier des fêtes chinois ne soit pas suivi. Les projets utilisant l'URL de base d'un autre fournisseur n'affichent pas le badge.

Passez la souris sur le badge pour obtenir un graphique jour par jour des heures dans votre fuseau horaire local, ou cliquez pour l'épingler. Les heures utilisent le format AM/PM sur 12 heures, les minutes sont affichées uniquement lorsqu'elles sont différentes de zéro et un marqueur lumineux sur la ligne du jour indique l'heure actuelle. Voir [Fonctionnalités du bureau](./desktop#deepseek-pricing-indicator).

### À quoi sert le curseur de réflexion ?

Le curseur de réflexion se trouve à côté du sélecteur de modèle dans l'en-tête du projet. Il contrôle le degré de raisonnement du modèle avant de répondre.

| Arrêter | Qu'est-ce que cela signifie |
| --- | --- |
| **Désactivé** | Ne réfléchissez pas avant de répondre. Le plus rapide, mais le moins prudent. |
| **Rapide** | Un peu de réflexion, pour des petites retouches bien précisées. |
| **Équilibré** | Réflexion modérée. La butée médiane et la valeur par défaut raisonnable pour un vrai travail. |
| **Profond** | Réfléchissez autant que le modèle le peut. Le plus lent et le plus cher. |
| **Défaut** | S'en remettre à l'hôte `settings.json` ; si ça ne dit rien, DeepCode revient à Équilibré. |

Gardez le curseur sur **Équilibré** pour la plupart des tâches. Il s'agit du paramètre intermédiaire et il donne de bons résultats sans avoir à payer pour le raisonnement le plus lent et le plus coûteux à chaque requête. Passez à **Profond** uniquement pour les problèmes véritablement difficiles, et utilisez **Désactivé** ou **Rapide** pour les petits, modifications prévisibles.

### Deepsand fonctionne-t-il uniquement avec DeepSeek ?

Non. DeepSeek est la valeur par défaut car il s'agit du modèle et du point de terminaison avec lesquels Deepsand est livré, mais Deepsand configure le DeepCode CLI avec un nom de modèle, URL de base et clé API. Vous pouvez le pointer vers un autre fournisseur qui expose un API que le CLI peut appeler, généralement un point de terminaison compatible OpenAI.

Définissez l'URL de base et le modèle du fournisseur dans **Paramètres → Informations d'identification**, ou dans les propres références d'un projet, et stockez la clé API de ce fournisseur au même endroit. La politique réseau du bac à sable doit également autoriser le point de terminaison du fournisseur.

</div>
</details>

<details id="running-projects-and-docker" class="faq-category">
<summary><h2 class="faq-category-title">Projets en cours et Docker</h2></summary>
<div class="faq-category-body">

### Que se passe-t-il si Docker Desktop ne s'exécute pas ou ne répond plus ?

Deepsand ne peut pas démarrer un bac à sable sans le moteur Docker. Si Docker Desktop est arrêté, appuyer sur **Courir** le démarre et attend le moteur ; la bande d'état indique qu'il démarre plutôt que de vous demander de démarrer le démon vous-même. Deepsand revérifie lorsque la fenêtre retrouve le focus.

Parfois, Docker Desktop est toujours en cours d'exécution mais son moteur ne répond plus. Le redémarrage de Deepsand ne résout pas ce problème ; Docker Desktop lui-même doit être redémarré.

Docker peut également répondre à son plan de contrôle (`version`, `ps`, `create`) tandis que sa couche de partage de fichiers cesse de traiter l'appel `docker cp` derrière la sonde de montage de Deepsand. La sonde attend 15 secondes, puis signale que le runtime du conteneur ne répond pas plutôt que de blâmer le répertoire. Deepsand empêche le nettoyage du conteneur de s'exécuter pendant qu'un démarrage est en cours, donc la suppression d'un conteneur périmé ne peut pas faire courir la sonde et coincer la même couche.

- **Utilisez le contrôle intégré à l'application lorsqu'il apparaît.** Si Deepsand détecte Docker Desktop, il affiche **Redémarrez Docker Desktop…** dans la bande d'état ou l'avertissement du terminal. Ce contrôle redémarre le moteur Docker, y compris le processus WSL qu'il utilise sur Windows, et attend qu'un conteneur puisse redémarrer.
- **Windows :** cliquez avec le bouton droit sur la baleine Docker dans la zone de notification et choisissez **Redémarrage**. Si cette option est manquante, ouvrez Docker Desktop, sélectionnez **Dépanner**, puis **Redémarrer Docker Desktop**.
- **macOS :** cliquez sur la baleine Docker dans la barre de menu et choisissez **Redémarrage**.
- **Linux :** ouvre le menu Docker Desktop, sélectionnez **Dépanner**, puis **Redémarrer Docker Desktop**. Si vous utilisez Docker Engine au lieu de Docker Desktop, redémarrer son service, par exemple `sudo systemctl restart docker`.

Le redémarrage de Docker Desktop termine chaque conteneur sur la machine, y compris les conteneurs sans rapport avec Deepsand. Deepsand propose le redémarrage mais ne le fait pas automatiquement. Voir [Documentation de dépannage de Docker](https://docs.docker.com/desktop/troubleshoot-and-support/troubleshoot/) pour le menu spécifique à la plateforme.

Sur Windows, Docker Desktop nécessite Windows 10 22H2 (build 19044) ou plus récent. Si Deepsand avertit que cette version n'est pas prise en charge ou que l'hôte a un historique d'arrêts inattendus, il s'agit d'un problème d'hôte plutôt que d'un échec de projet ; `deepsandctl doctor` imprime la build Windows, enregistrements d'arrêts inattendus récents et la dernière vérification de bug. L'avertissement ne bloque jamais un démarrage et peut être désactivé dans **Paramètres → Général → Comportement**.

### Comment faire revenir les projets à l'ouverture de Deepsand ?

Deux commutateurs au démarrage du contrôle **Paramètres → Général → Comportement** :

- **Reprendre les projets au lancement** (désactivé par défaut) démarre les projets qui étaient en cours d'exécution lors de la dernière fermeture de Deepsand. Le commutateur **Au lancement** par projet dans **Autorisations** démarre uniquement ce projet.
- **Continuer automatiquement au démarrage** (activé par défaut) envoie `/continue` lorsqu'un démarrage reprend une conversation antérieure avec `--last`, afin que le travail inachevé puisse reprendre sans invite.

Avant d'envoyer `/continue`, Deepsand lit le propre état de session de DeepCode à partir du volume du projet. Il ne continue qu'un tour inachevé (`processing`, `pending` ou `failed`). Une tâche `completed` est laissée seule, `interrupted` enregistre un arrêt volontaire, et une session en attente de votre réponse (`waiting_for_user`, `ask_permission`, `permission_denied`) ne bénéficie pas d'un tour synthétique. Il est également ignoré lorsqu'il n'y a pas de conversation antérieure, quand vous avez arrêté vous-même la dernière exécution (`Ctrl+T`, `Esc`, **Arrêt**, ou **Terminer l'exécution de l'agent**), lorsqu'une réponse contextuelle restaurée est déjà en file d'attente, lorsque la session est assise sur une invite GUI restaurée, ou lorsqu'une fenêtre contextuelle d'autorisation ou d'aperçu attend votre réponse. Deepsand attend que le CLI repris ait chargé sa saisie d'invite avant de soumettre `/continue` ou une réponse en file d'attente, et conserve les entrées saisies jusqu'à la fin de la soumission. Chaque projet peut remplacer le paramètre global de poursuite automatique dans **Autorisations → Au lancement** (**Utiliser le paramètre global**, **Continuez toujours** ou **Ne jamais continuer automatiquement**). La poursuite automatique démarre les bacs à sable et peut dépenser des jetons de modèle, de sorte que le paramètre global peut être désactivé.

### Puis-je utiliser Deepsand sans accès à Internet ?

Le modèle a besoin de son point de terminaison. Avec le mode réseau `none`, seul ce point de terminaison est accessible via le proxy Deepsand. Les installations de packages et autres accès au réseau échoueront à moins que vous n'autorisiez les hôtes dont ils ont besoin.

### Pourquoi le bac à sable s'est-il arrêté ou Docker Desktop s'est-il endormi ?

Après cinq minutes de silence, Deepsand met le bac à sable en pause pour économiser le processeur. Après trente minutes de silence, lorsque chaque sandbox est déjà en pause, il s'arrête Docker Desktop pour libérer la mémoire de la VM. Interagir avec une fenêtre contextuelle compte comme une activité, donc en lire ou en remplir une ne déclenche pas le minuteur d'inactivité. La liste des projets affiche **inactif** ou **détenu**, et le statut Docker affiche **Docker endormi** avec un bouton Démarrer ; la prochaine exécution le réveille automatiquement.

</div>
</details>

<details id="previews-and-permissions" class="faq-category">
<summary><h2 class="faq-category-title">Aperçus et autorisations</h2></summary>
<div class="faq-category-body">

### Que sont les aperçus HTML et l'affichage des images ?

Ils laissent l'assistant afficher quelque chose dans la fenêtre Deepsand au lieu de le décrire uniquement dans le terminal : une maquette de page statique, une capture d'écran, un tableau, ou un carrousel d'images. L'affichage de l'image est activé par défaut ; Les aperçus HTML sont désactivés par défaut. Chacun a trois réponses dans **Outils → Interface agent** : **Défaut**, **Activé** et **Désactivé**. **Défaut** suit votre valeur par défaut globale personnalisée dans **Paramètres → Agent → Nouveaux paramètres par défaut du projet**, puis la valeur par défaut intégrée de Deepsand, et le choix **Activé** ou **Désactivé** d'un projet l'emporte.

Un aperçu HTML est nettoyé sur l'hôte, n'exécute aucun JavaScript et ne peut pas charger de pages ou de fichiers distants depuis votre ordinateur. Un aperçu d'image accepte les formats PNG, JPEG, GIF et WebP du projet ou d'un dossier partagé. Un carrousel peut contenir jusqu'à 12 images, consultables avec des flèches, des points ou les touches fléchées.

Pour les contrôles d'aperçu ordinaires, l'assistant peut ajouter des boutons, champs de texte, champs d'image et champs de fichier, et l'un ou l'autre type d'aperçu peut comporter un court formulaire de question : un commentaire facultatif ou une série de questions soumises ensemble. Ils sont facultatifs et leurs étiquettes sont rédigées par l'assistant. L'exception est une révision de tâche d'image : Deepsand affiche ses propres boutons fixes **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée**, et l'assistant fournit uniquement l'identifiant de la tâche. Les champs d'image et de fichier acceptent un sélecteur natif ou un dépôt ; un dossier supprimé peut bénéficier d'un accès en lecture ou en lecture/écriture, ou copié dans le dossier entrant temporaire du bac à sable. Une réponse en aperçu n'est pas une autorisation : elle n'accorde jamais de dossier, de destination réseau ou de secret. Utilisez le menu **…** pour mettre fin à l'exécution actuelle de l'agent ou bloquer une fonctionnalité d'affichage pour le projet ; le blocage est définitif jusqu'à ce que vous le réactiviez dans Outils. Voir [Fonctionnalités du bureau](./desktop) pour le flux complet.

### Pourquoi les boutons dans un aperçu HTML ne font-ils rien ?

Ils font partie d'une page statique et non de contrôles en direct. JavaScript est délibérément désactivé, de sorte qu'un agent ne peut pas exécuter de code dans la fenêtre privilégiée de Deepsand. Si l'assistant veut avoir le choix, il doit ajouter des boutons rendus par l'hôte, des champs de texte ou un formulaire de question sous l'aperçu ; ce sont les contrôles qui envoient une réponse.

### Qu'arrive-t-il à un aperçu ouvert ou à une demande d'autorisation lorsque Deepsand se ferme ?

Deepsand le met en cache. Lors de l'exécution suivante, il reprend la dernière conversation et rouvre la fenêtre contextuelle avec une note **Restauré à partir d'une session précédente**. Y répondre renvoie la décision dans cette reprise de la conversation ; l'ancien appel à l'outil intégré au conteneur n'est jamais réexécuté, donc la fenêtre contextuelle ne se rouvre pas après que vous y ayez répondu. Deepsand attend que le CLI repris signale que sa saisie rapide est prête, soumet ensuite la réponse en file d'attente et réessaye si la première soumission est fusionnée, ainsi le travail n'est pas perdu avec le processus arrêté. Les entrées saisies lors de la soumission sont conservées et transmises par la suite. Une réponse contextuelle restaurée n'est pas suivie d'un `/continue` automatique ; la réponse est déjà la suite.

</div>
</details>

<details id="terminal-and-quitting" class="faq-category">
<summary><h2 class="faq-category-title">Terminal et sortie</h2></summary>
<div class="faq-category-body">

### Comment ajouter une nouvelle ligne à une invite ?

Appuyez sur `Shift+Enter` ou `Ctrl+J` à l'endroit où vous souhaitez faire la pause. `Enter` envoie seul l'invite. Le texte multiligne collé est inséré avec ses sauts de ligne intacts plutôt que d'être envoyé ligne par ligne.

### Que fait Ctrl+C maintenant ?

Il copie la sélection du terminal. Sans sélection, il ne fait rien et n'interrompt jamais. Utilisez `Ctrl+T` pour interrompre le tour ou la commande en cours ; `Esc` interrompt également le tour du modèle en cours. `Ctrl+Shift+C` est un autre raccourci de copie.

L'interruption d'un tour retire également toute demande d'autorisation ou aperçu que ce tour attendait, de sorte que la fenêtre contextuelle ne survit pas à la conversation qui l'a demandé.

### Comment effectuer une recherche dans le terminal ?

Appuyez sur `Ctrl+F`. Une barre de recherche s'ouvre sur le terminal et prend le focus du clavier ; la saisie met en évidence chaque correspondance dans le défilement et affiche la position actuelle et le total. `Enter` passe au match suivant, `Shift+Enter` au précédent, et `Esc` ferme la barre et ramène le focus là où il se trouvait auparavant. L'ouverture ou la fermeture de la barre ne redimensionne pas le terminal.

`Ctrl+Delete` et `Ctrl+Backspace` suppriment le mot suivant ou précédent dans l'invite et dans les réponses aux questions en texte libre. Si vous appuyez sur `Up` pour parcourir l'historique des invites, puis sur `Down` en arrière après l'entrée la plus récente, tout brouillon non envoyé que vous étiez en train de saisir est restauré.

### Puis-je utiliser une coque normale ?

Oui. Au-dessus du terminal, passer de **Agent** à **Coquille**. Le mode Shell ouvre `bash -l` en tant qu'utilisateur sandbox dans le même conteneur en cours d'exécution, avec le projet à `/workspace` et les mêmes subventions. C'est utile pour inspecter des fichiers ou exécuter une commande sans demander au modèle. L'agent conserve son propre processus et sa propre conversation, et le retour en arrière repeint le terminal au lieu de le laisser vide. Le shell est toujours à l'intérieur de la racine en lecture seule et des limites d'autorisation, il ne peut donc pas installer de packages ni accéder à tout ce que le conteneur ne possède pas déjà.

### Comment joindre une capture d'écran ou un fichier ?

Faites glisser un ou plusieurs fichiers ou dossiers sur le terminal, ou collez une capture d'écran ou un fichier avec `Ctrl+V`. Deepsand insère le chemin du bac à sable dans l'invite sous forme de texte ; examinez-le et appuyez sur `Enter` pour l'envoyer. Un fichier à l'intérieur du projet ou un dossier accordé est référencé là où le bac à sable le voit déjà. Un petit fichier provenant d'ailleurs est copié dans un dossier entrant éphémère après votre confirmation, et le choix **Ne me préviens plus** est dans **Paramètres → Général → Comportement**. Un dossier supprimé ouvre le choix entre une autorisation de lecture, une autorisation de lecture/écriture, sa copie ou son annulation ; l'annulation laisse le texte de l'invite en place.

Les fichiers de plus de 64 Mio sont placés dans le dossier des pièces jointes sauvegardées sur disque du bac à sable dans son volume d'état persistant au lieu du dossier `/tmp` sauvegardé par RAM. Les fichiers de 128 Mio ou plus affichent leur taille et demandent une confirmation avant la copie ; la même boîte de dialogue gère la question extérieure au projet lorsque les deux s'appliquent. Les fichiers collés ou sélectionnés sont limités à 25 Mo. Un très gros fichier placé dans le dossier du projet est déjà visible dans `/workspace` et ne nécessite aucune copie.

### Comment puis-je quitter complètement Deepsand ?

Utilisez le bouton d'alimentation en bas de la barre latérale gauche et choisissez **Quitter vers le bureau**. Il supprime l'icône de la barre d'état, ferme la fenêtre et arrête les bacs à sable, même lorsque **près du plateau** est activé. Le même menu contient **Réduire dans le plateau** et une action Docker qui démarre ou redémarre Docker Desktop. Quitter quitte également Docker Desktop par défaut, après l'arrêt des sandbox et uniquement lorsqu'aucun autre conteneur n'est en cours d'exécution, donc la VM ne reste pas résidente ; **Paramètres → Général → Fermeture → Quitter Docker Desktop lorsque Deepsand se ferme** le désactive. Le **Quittez et arrêtez les bacs à sable** du bac suit la même règle. Le bouton de fermeture normal suit **Paramètres → Général → Fermeture** à la place.

</div>
</details>

<details id="updates-tools-and-security" class="faq-category">
<summary><h2 class="faq-category-title">Mises à jour, outils, et sécurité</h2></summary>
<div class="faq-category-body">

### Comment mettre à jour Deepsand ?

Ouvrez **Paramètres**, puis **Mises à jour**, et recherchez une version plus récente. Les versions de version téléchargent les mises à jour signées et redémarrent l'application après en avoir installé une. L'installation d'une mise à jour arrête l'exécution des sandbox.

### Existe-t-il une interface de ligne de commande ?

Oui. `deepsandctl` fournit des commandes sans tête telles que `doctor`, `plan`, `run`, `watch`, `requests` et `network`. L'application de bureau et CLI partagent le même code de stratégie dans `deepsand-core`.

### Comment signaler un problème de sécurité ?

N'ouvrez pas de problème public pour un problème de sécurité. Contactez les responsables en privé via le canal de rapport de sécurité du référentiel et incluez suffisamment de détails pour reproduire le problème.

</div>
</details>

<details id="tasks-agents-and-appearance" class="faq-category">
<summary><h2 class="faq-category-title">Tâches, agents, et apparence</h2></summary>
<div class="faq-category-body">

### Comment mettre en file d'attente les tâches de l'agent ?

Ouvrez l'onglet **Tâches**, écrivez une tâche dans le composer et choisissez **Envoi automatique** si l'agent doit la démarrer dès qu'il reçoit son invite. Vous pouvez joindre des fichiers ou des dossiers, modifier ou réorganiser des tâches, répondre à la question d'un agent et accepter ou rejeter les tâches de suivi suggérées. La file d'attente est constituée de données pour l'agent, pas d'une autorisation : rien dans une tâche ne peut élargir ce que le bac à sable peut atteindre. Voir [Tâches et approbation de l'achèvement](./desktop#tasks-and-completion-approval).

### Que sont les boutons de révision des tâches et l’approbation des images ?

Lorsqu'une image termine une tâche active, Deepsand peut afficher ses propres boutons fixes **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** sous l'image. Leurs étiquettes et leur style vert/rouge sont contrôlés par Deepsand, et non par l'assistant, qui fournit uniquement l'identifiant de la tâche. Terminé marque la tâche terminée ; incomplet le maintient ouvert et bloque l'outil `deepsand_task_complete` de l'assistant pour cette tâche jusqu'à ce que vous approuviez une révision ultérieure.

Choisissez **Paramètres → Agent → Achèvement de la tâche** pour définir **Autoriser l'achèvement silencieux** (par défaut) ou **Exiger l'approbation de l'image** comme valeur par défaut globale. Chaque tâche peut la remplacer grâce à son sélecteur **Achèvement**. Un clic de révision de tâche n’est jamais une autorisation ; il met uniquement à jour la liste des tâches.

### Qu'est-ce que l'onglet Agents ?

Il montre l'agent DeepCode principal et les sous-agents qu'il exécute au sein du même processus CLI. L'arborescence répertorie l'état et l'utilisation des jetons, et vous pouvez ouvrir des transcriptions en lecture seule pour plusieurs agents. La sélection d'un agent concentre le terminal partagé sur cette session ; il ne démarre pas un deuxième agent. Les sous-agents héritent du même bac à sable et des mêmes autorisations du projet et ne peuvent pas accorder d'accès supplémentaire.

### Comment changer le thème ou activer les effets sonores ?

Ouvrez **Paramètres → Thème** pour choisir Midnight, Candy Dusk, Daylight, Frutiger Aero, Sunset Ember, T-Rex Runner ou Vaporwave Sunset. Les thèmes s'appliquent immédiatement, et **Mouvement thématique** ou **Vitesse d'animation** peuvent atténuer ou supprimer les animations décoratives. Le thème Vaporwave comporte également des commandes de palette, de vitesse d'horizon (60 à 160 BPM) et de ligne de balayage CRT.

Ouvrez **Paramètres → Effets sonores** pour activer les sons d'alerte (désactivés par défaut), choisir un son et un volume par événement, téléchargez de l'audio personnalisé jusqu'à 8 Mo par fichier, et limiter la lecture lorsque vous êtes loin du clavier, lorsque la fenêtre n'est pas focalisée, ou les deux. Les thèmes et les sons sont des préférences locales et ne changent jamais le bac à sable.

</div>
</details>

<script setup>
import { onBeforeUnmount, onMounted } from "vue";

function openHashedCategory() {
  const hash = window.location.hash;
  if (!hash) return;
  const target = document.querySelector(hash);
  const category = target?.closest?.("details.faq-category");
  if (category instanceof HTMLDetailsElement) category.open = true;
}

onMounted(() => {
  openHashedCategory();
  window.addEventListener("hashchange", openHashedCategory);
});

onBeforeUnmount(() => {
  window.removeEventListener("hashchange", openHashedCategory);
});
</script>
