---
title: Fonctionnalités du bureau
description: >-
  Aperçus des agents et révisions des tâches, la file d'attente des tâches et les sous-agents,
  thèmes et effets sonores, terminer une course, reprise et poursuite automatique des projets,
  arrêter complètement, comportement au démarrage et dans la barre d'état, mises à jour, Docker
  Desktop récupération et partages, Windows compatibilité et accès à distance.
---

# Fonctionnalités du bureau

Cette page couvre les fonctionnalités utiles une fois Deepsand installé. Si vous êtes encore en train de configurer votre premier projet, commencez par [Commencer](./getting-started).

Les paramètres sont organisés en onglets : **Général**, **Thème**, **Agent**, **Bac à sable**, **Informations d'identification**, **Bruitage**, **Accès à distance** et **Mises à jour**. Les sections ci-dessous nomment l'onglet où se trouve chaque contrôle.

## Aperçus des agents

L'assistant peut afficher une page ou une image dans la propre fenêtre de Deepsand au lieu de la décrire uniquement dans le terminal. Le contenu est restitué par l'hôte et non par le bac à sable.

**L'affichage de l'image est activé par défaut** pour les nouveaux projets ; **Les aperçus HTML sont opt-in**. Chaque capacité a trois réponses dans **Outils → Interface agent** : **Défaut**, **Activé** et **Désactivé** :

- **Aperçus HTML** — une page statique pour une maquette, un choix de mise en page ou une comparaison visuelle.
- **Affichage des images** — une image ou un carrousel contenant jusqu'à 12 images du projet ou d'un dossier partagé.

**Défaut** suit votre valeur par défaut globale personnalisée dans **Paramètres → Agent → Nouveaux paramètres par défaut du projet**, puis la valeur par défaut intégrée de Deepsand (image activée, HTML désactivé). Le choix **Activé** ou **Désactivé** du projet l'emporte. Les projets existants antérieurs à l'introduction de ce paramètre conservent la réponse qu'ils avaient déjà jusqu'à ce que vous la modifiiez.

Les outils de catalogue utilisent la même réponse à trois voies. **Outils → Configurer les valeurs par défaut globales…** définit la valeur par défaut personnalisée pour chaque outil ; les nouveaux projets démarrent par défaut, et le choix Activé ou Désactivé d'un projet l'emporte toujours.

### Ce que l'aperçu peut montrer

Un aperçu HTML est nettoyé sur l'hôte. JavaScript ne s'exécute jamais et l'aperçu ne peut pas charger de pages, de formulaires ou de fichiers distants depuis votre ordinateur. C'est délibéré : un agent doit pouvoir vous montrer un résultat sans recevoir de navigateur en direct dans la fenêtre privilégiée.

Un aperçu d'image accepte les fichiers PNG, JPEG, GIF et WebP de `/workspace` ou d'un dossier partagé. L'hôte valide le fichier et envoie les données d'image de la fenêtre, jamais un chemin d'hôte. Un carrousel peut contenir plusieurs images ; utilisez les flèches, les points ou les touches fléchées gauche et droite pour les parcourir.

### Boutons, champs de texte, champs d'image et champs de fichier

Pour un aperçu ordinaire, l'assistant peut ajouter des boutons, des champs de texte, des champs d'image, des champs de fichier ou un court formulaire de question sous l'aperçu. Ces contrôles sont facultatifs et l'assistant choisit leurs étiquettes. Un bouton envoie son identifiant d'action ; un champ de texte envoie ce que vous tapez. Une réponse carrousel indique également à l’assistant quelle image vous regardiez. Les boutons de révision des tâches décrits ci-dessous constituent la seule exception : Deepsand est propriétaire de ces contrôles.

Un **champ d'image** ouvre le sélecteur d'images natif ou accepte un fichier PNG, JPEG, GIF ou WebP déposé. Un **champ de fichier** accepte n'importe quel fichier. L'un ou l'autre peut également accepter un dossier supprimé : Deepsand demande s'il faut accorder un accès en lecture au dossier, donnez-lui un accès en lecture/écriture, ou copiez-le dans le dossier entrant temporaire du bac à sable. Un fichier ou un dossier à l'intérieur de `/workspace` ou une subvention est nommé là où le bac à sable le voit déjà ; tout ce qui vient d'ailleurs est copié dans `/tmp/deepsand-incoming` après votre confirmation. Les fichiers volumineux suivent les règles du terminal : au-delà de 64 Mio, ils vont dans le dossier des pièces jointes sauvegardées sur disque dans le volume d'état persistant du bac à sable au lieu du `/tmp` sauvegardé par RAM, les fichiers de 128 Mio ou plus demandent d'abord une confirmation de taille, et les questions externes et celles portant sur des fichiers volumineux sont combinées dans une seule boîte de dialogue lorsque les deux s'appliquent. Les sélecteurs et les octets collés sont limités à 25 Mo. Seuls les chemins sandbox sont renvoyés au modèle, jamais un chemin hôte.

Les aperçus HTML et les images peuvent également comporter un **formulaire de questions** : un commentaire facultatif ou une courte série de questions soumises ensemble. Chaque question reçoit une étiquette native et un espace réservé ou un champ multiligne facultatif en dehors de l’aperçu. La réponse arrive avec le reste de la réponse de présentation ; il s'agit toujours de données pour le modèle, pas d'une décision d'autorisation.

### Examen des tâches contrôlées par l'hôte

Lorsqu'une image termine une tâche active, l'assistant peut transmettre `task_review: { task_id }` à `deepsand_show_image`. Deepsand ajoute ses propres boutons fixes **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** sous l'image, avec des étiquettes localisées et un style vert/rouge fixe. L'assistant fournit uniquement l'identifiant de la tâche : il ne peut pas choisir leurs étiquettes, couleurs, indicateur de résultat ou d’approbation, et il ne peut pas ajouter d'actions de bouton parallèlement à une révision de tâche (il peut toujours poser des questions de commentaires). Cela permet de garder les contrôles de décision hors des mains de l'assistant.

Votre clic met à jour la file d'attente des tâches elle-même :

- **Marquer la tâche comme terminée** marque la tâche terminée.
- **Marquer la tâche comme non terminée** maintient la tâche ouverte et bloque le propre outil d'achèvement de l'assistant pour cette tâche jusqu'à ce que vous approuviez une révision ultérieure.

Une tâche peut nécessiter l'approbation d'une image par tâche, ou via la valeur par défaut globale dans **Paramètres → Agent → Achèvement de la tâche**. Voir [Tâches et approbation de l'achèvement](#tasks-and-completion-approval). Une réponse de révision de tâche constitue toujours des données pour le modèle et n'accorde jamais l'accès, un dossier, une destination réseau ou un secret.

Les trois réponses possibles sont :

- **Soumis** — vous avez choisi un bouton ou envoyé un champ. L'assistant reçoit le choix et les éventuels chemins de texte ou de pièce jointe. Avec une révision de tâche, la réponse porte votre décision de tâche et l'hôte a déjà mis à jour la tâche.
- **Fermé** — vous avez fermé l'aperçu sans choisir. Il est demandé à l'assistant de ne pas rouvrir le même.
- **Bloqué** — vous avez également désactivé cette fonctionnalité d'affichage pour le projet. C'est définitif pour le projet ; rallumez-le dans **Outils** si vous changez d'avis.

Un aperçu est **pas une boîte de dialogue d'autorisation**. Répondre à une question n'accorde jamais un dossier, une destination réseau ou un secret. Lorsque l'assistant a besoin d'un accès, il utilise toujours la demande d'autorisation normale.

### Plein écran, terminaison et blocage

Utilisez le bouton aux quatre coins pour étendre un aperçu à toute la fenêtre et le rouge **×** pour le fermer. Le menu **…** contient **Terminer l'exécution de l'agent** et **Bloquer pour ce projet**.

**Fermer** ferme la fenêtre contextuelle et laisse le modèle continuer avec le résultat. **Terminer l'exécution de l'agent** arrête le tour en cours à la place : Deepsand clôture la requête, dégèle le bac à sable si le popup le tenait, et envoie la même interruption Esc que le terminal. Le projet et son conteneur continuent de fonctionner. Le blocage désactive la capacité d'affichage du projet, et cela est définitif jusqu'à ce que vous la réactiviez dans **Outils**.

Deepsand mémorise le plein écran séparément pour les aperçus HTML et les images, de sorte que l'aperçu suivant du même type s'ouvre comme vous l'avez laissé en dernier.

### Popups restaurés

Une demande d'autorisation ou un aperçu sans réponse n'est pas supprimé lorsque la session s'arrête, que l'application se ferme ou que Docker Desktop se met en veille. L'hôte met la demande en cache ; lors de la prochaine exécution, il reprend la dernière conversation et rouvre la fenêtre contextuelle avec **"Rétabli à partir d'une session précédente. Votre réponse reprendra la conversation."**

Y répondre enregistre la décision normale et met la réponse en file d'attente dans la conversation reprise. L'ancien appel à l'outil intégré au conteneur n'est jamais réexécuté, donc la même boîte de dialogue ne peut pas rouvrir après que vous y ayez répondu ; la décision est transmise au modèle plutôt que perdue avec le processus arrêté. Une fois que le CLI repris signale que sa session est chargée et que sa saisie rapide est prête, Deepsand soumet lui-même le message en file d'attente et réessaye si la première soumission est fusionnée. Les entrées saisies attendent la fin de cette soumission au lieu de la rejoindre. Une réponse contextuelle restaurée n'est pas suivie d'un `/continue` automatique, car la réponse est déjà la suite.

## Tâches et approbation de l'achèvement

L'onglet **Tâches** contient une file d'attente de tâches pour le projet. Écrivez une tâche dans le composeur, joignez éventuellement des fichiers ou des dossiers et choisissez si **Envoi automatique** doit la soumettre dès que l'agent y est invité. Les pièces jointes sont copiées ou résolues dans le bac à sable lorsque la tâche est distribuée, et l'agent reçoit les chemins du bac à sable plutôt que les chemins de l'hôte. La même file d'attente est exposée à l'agent via ses outils de tâches (`deepsand_tasks_list`, `deepsand_task_claim`, et outils associés).

Une tâche peut être **En attente**, **Envoyé**, **En attente de réponse**, ou **Fait**, et peut être marqué **Sauté**. Vous pouvez modifier, réorganiser, marquer comme terminé, rouvrir ou supprimer une tâche de sa ligne. Lorsque l'agent pose une question sur une tâche, la tâche est garée sous **En attente de réponse** afin que l'agent puisse continuer avec une autre tâche ; répondez-y dans l'onglet Tâches et la tâche redevient en attente. L'agent peut également proposer des tâches de suivi dans une fiche de suggestion non bloquante ; les entrées acceptées sont ajoutées en tant que tâches en attente avec envoi automatique. La file d'attente est constituée de données pour l'agent, jamais d'une autorisation : rien n'élargit ce que le bac à sable peut atteindre.

### Approbation d'achèvement

Chaque tâche a une règle d'achèvement :

- **Paramètres → Agent → Achèvement de la tâche** définit la valeur par défaut à l'échelle de l'application : **Autoriser l'achèvement silencieux** (valeur par défaut) permet à l'agent de terminer avec `deepsand_task_complete` ; **Exiger l'approbation de l'image** refuse cet outil.
- Chaque tâche peut remplacer la valeur par défaut du sélecteur **Achèvement** dans sa ligne ou dans le composeur de nouvelle tâche : **Utiliser la valeur par défaut globale**, **Autoriser l'achèvement silencieux**, ou **Exiger l'approbation de l'image**. Un paramètre par tâche l'emporte sur la valeur par défaut globale.

Lorsqu'une tâche nécessite l'approbation d'une image, l'agent doit la terminer par une revue de tâche d'image (`deepsand_show_image` avec `task_review: { task_id }`), qui nécessite l'affichage de l'image activé, ou vous pouvez marquer la tâche effectuée vous-même dans l'onglet Tâches. `deepsand_task_complete` est refusé par l'hôte pour ces tâches. Après avoir choisi **Marquer la tâche comme non terminée** dans une révision, l'hôte refuse l'outil d'achèvement de l'agent pour cette tâche jusqu'à ce que vous approuviez une révision ultérieure. Le marquage d'une tâche terminée et les boutons de révision des tâches sont des actions de l'opérateur ; il ne s'agit pas d'autorisations et n'élargissent jamais le bac à sable.

## Agents et sous-agents

L'onglet **Agents** affiche l'arborescence des agents et les volets de transcription en lecture seule pour le projet actif. DeepCode peut exécuter des sous-agents dans le même processus CLI, donner à chaque enfant son propre contexte tout en gardant le bac à sable et les autorisations partagés. L'arborescence répertorie l'agent principal et ses sous-agents avec le statut et le nombre de jetons ; **Agents actifs ouverts** vous permet de visionner plusieurs transcriptions côte à côte.

La sélection d'un agent concentre le terminal partagé sur cette session, et le dock terminal dans l'onglet Agents utilise le même terminal que l'onglet **Terminal** : changer d'agent change la vue, pas le processus d'agent sous-jacent. Les sous-agents sont utiles pour les tâches indépendantes dans la file d'attente ; ils héritent du même bac à sable du projet et ne peuvent pas s'octroyer, ou l'agent parent, tout accès supplémentaire.

## Thèmes et effets sonores

**Paramètres → Thème** change l'apparence de la fenêtre et du terminal. Les thèmes s'appliquent immédiatement et sont enregistrés avec vos paramètres :

- **Minuit** — le thème sombre d'origine et celui par défaut.
- **Bonbons Crépuscule** — un thème violet foncé avec des accents roses.
- **Lumière du jour** — un thème de lumière épurée.
- **Frutiger Aéro** — dégradés bleus et verts brillants avec animation de bulles en option.
- **Coucher de soleil braise** — dégradés chauds d'ambre foncé et de rose.
- **Coureur T-Rex** — un thème de papier chaleureux avec un coureur de pixels automatique derrière les vitres. Appuyez sur `W`, `↑` ou `Space` pour prendre le relais et sauter ; le pilote automatique reprend après quelques secondes. Désactivez le mouvement pour retirer complètement le coureur.
- **Coucher de soleil sur les vagues de vapeur** — une scène procédurale de coucher de soleil au néon avec trois palettes (**Coucher de soleil magenta**, **Miami Aqua** et **Chrome Minuit**), un curseur **Vitesse à l'horizon** de 60 à 160 BPM (112 par défaut) et **Lignes de balayage CRT** en option.

**Mouvement thématique** peut être désactivé globalement pour supprimer les couches décoratives telles que les bulles Frutiger Aero, le coureur T-Rex et la scène Vaporwave. **Vitesse d'animation** met à l'échelle le mouvement du thème sélectionné ; 100% c'est normal. Les thèmes et les paramètres d'animation sont des préférences de fenêtre locales et ne modifient pas le bac à sable, les autorisations ou la politique réseau.

**Paramètres → Effets sonores** émet un son court lorsque Deepsand a besoin de votre attention. Les effets sonores sont désactivés par défaut. Lorsqu'il est activé, vous pouvez choisir un son et un volume pour chaque événement — l'agent demande la permission ou a besoin d'une réponse, l'agent montre une présentation, la construction d'une image d'exécution se termine, ou un bac à sable s'arrête de manière inattendue ou ne démarre pas. Tout événement peut utiliser un préréglage intégré ou un fichier audio personnalisé que vous téléchargez (MP3, WAV, OGG, M4A, AAC, FLAC ou WebM, jusqu'à 8 Mo chacun). Les volumes sont des pourcentages du volume normal et peuvent être augmentés jusqu'à 1 000 %. Deux conditions facultatives limitent la lecture des sons : uniquement lorsque vous vous êtes éloigné du clavier pendant la durée choisie (30 secondes à 15 minutes), et/ou uniquement lorsque la fenêtre Deepsand n'est pas focalisée. Si les deux sont activés, les deux doivent être vrais. **Jouer le son de test** émet un son même lorsque les effets sonores sont désactivés. Les sons sont une fonctionnalité locale de l'interface utilisateur ; ils n'affectent pas le comportement de l'agent ou le bac à sable.

## Temps d'inactivité et statuts

Deepsand met un bac à sable en pause après cinq minutes silencieuses. Lire ou remplir une fenêtre contextuelle compte comme une activité ; une popup sans réponse est traitée comme inactive une fois qu'elle a été ouverte pendant la même période, et sa demande est mise en cache pour la prochaine exécution.

Après trente minutes tranquilles, quand chaque bac à sable est déjà inactif, Deepsand arrête Docker Desktop pour libérer sa mémoire. Un conteneur dont il ne peut pas tenir compte (celui d'une autre application, une autre instance Deepsand ou un orphelin) maintient la VM en marche.

La fenêtre affiche l'état à trois endroits :

- **Liste des projets :** **demander** pour une demande en attente, **détenu** alors qu'une décision est ouverte, et **inactif** lorsque le bac à sable est en pause pour inactivité.
- **Bornier :** « en pause pendant l'inactivité — tapez pour reprendre », « en pause en attendant votre réponse » ou « en reprenant… » lors de la première frappe.
- **Docker statut :** **Docker endormi** après la deuxième étape, avec un bouton **Démarrer Docker Desktop**. L'action Docker du menu d'alimentation passe de **Commencer** à **Redémarrage** de la même manière.

## Quitter vers le bureau et la barre d'état

Le bouton d'alimentation en bas de la barre latérale gauche ouvre un petit menu avec **Réduire dans le plateau**, une action Docker qui affiche **Démarrer Docker Desktop** lorsqu'il est en veille et **Redémarrer Docker Desktop** lorsqu'il est en cours d'exécution, et **Quitter vers le bureau**. Quitter est une véritable sortie : il supprime l'icône de la barre d'état, ferme la fenêtre et arrête les bacs à sable. Il ne laisse pas de processus caché dans la barre des tâches.

Quitter quitte également Docker Desktop par défaut, une fois les bacs à sable arrêtés, donc la VM de Docker ne reste pas résidente. Docker Desktop n'est arrêté que lorsqu'aucun autre conteneur ne l'utilise, car son arrêt met fin à tous les conteneurs de la machine. **Paramètres → Général → Fermeture → Quitter Docker Desktop lorsque Deepsand se ferme** désactive cette fonction ; le **Quittez et arrêtez les bacs à sable** du bac suit la même règle.

Le bouton de fermeture normal suit **Paramètres → Général → Fermeture** :

- Avec **près du plateau** désactivé, fermer la fenêtre arrête les bacs à sable et quitte, et le paramètre Docker Desktop s'applique comme pour le menu d'alimentation.
- Lorsqu'elle est activée, la fenêtre se cache et l'icône de la barre d'état indique le chemin du retour ; Docker Desktop reste seul.

**Paramètres → Général → Démarrage** contrôle si Deepsand démarre, avec une fenêtre, ou en arrière-plan sans un. Un démarrage en arrière-plan maintient l'icône de la barre d'état disponible afin que la fenêtre puisse être ouverte.

## Reprise des projets et poursuite des conversations

Deux paramètres distincts dans **Paramètres → Général → Comportement** contrôlent ce qui se passe lorsqu'un projet démarre :

- **Reprendre les projets au lancement** (désactivé par défaut) démarre chaque projet en cours d'exécution lors de la dernière fermeture de Deepsand. Le commutateur **Au lancement** par projet dans **Autorisations** reste disponible pour démarrer uniquement ce projet.
- **Continuer automatiquement au démarrage** (activé par défaut) envoie `/continue` lorsqu'un démarrage reprend une conversation antérieure avec `--last`, que vous ayez appuyé sur **Courir** ou que le projet ait repris au lancement.

Avant d'envoyer `/continue`, Deepsand lit le propre index de session de DeepCode à partir du volume d'état du projet et vérifie l'état de la conversation que `--last` va ouvrir. Uniquement les tours inachevés — `processing`, `pending` ou `failed` — se poursuivent. Une session `completed` est laissée seule car la tâche est déjà terminée, `interrupted` enregistre un arrêt volontaire, et les états appartenant à une réponse d'opérateur (`waiting_for_user`, `ask_permission`, `permission_denied`) ne bénéficient pas d'un tour synthétique. Un état illisible ignore la poursuite automatique plutôt que de deviner.

Une nouvelle session ne reçoit jamais `/continue`. Il est également ignoré lorsqu'une réponse contextuelle restaurée est déjà en file d'attente, lorsque la session est assise sur une invite GUI restaurée (répondre à cette invite est la suite), ou lorsqu'une fenêtre contextuelle d'autorisation ou d'aperçu apparaît en premier, ou lorsque vous avez arrêté vous-même l'exécution précédente avec `Ctrl+T`, `Esc`, **Arrêt**, ou **Terminer l'exécution de l'agent**. Deepsand attend que le CLI repris signale que sa saisie d'invite est prête avant de soumettre `/continue` ou une réponse en file d'attente, réessaye une soumission qui a été fusionnée avec l'invite, et conserve les entrées saisies jusqu'à la fin de la soumission au lieu de les laisser rejoindre le message. La poursuite automatique dépense les jetons de modèle sans nouvelle invite, il peut donc être désactivé globalement ou remplacé par projet dans **Autorisations → Au lancement** (**Utiliser le paramètre global**, **Continuez toujours**, ou **Ne jamais continuer automatiquement**).

## Indicateur de prix DeepSeek

Lorsque le modèle résolu du projet sélectionné API est le propre point de terminaison de DeepSeek (`api.deepseek.com`, y compris ses chemins versionnés), l'en-tête affiche un badge **Tarifs de pointe DeepSeek** ou **DeepSeek hors pointe**. Les projets pointés vers un autre fournisseur ne reçoivent aucun badge, même s'ils nomment un modèle DeepSeek.

Le API officiel de DeepSeek facture des tarifs de pointe pendant deux fenêtres de la semaine : **01h00 à 04h00 UTC** et **06h00-10h00 UTC**, Du lundi au vendredi. Les week-ends et les jours fériés chinois sont hors pointe ; l'indicateur ne suit pas le calendrier des jours fériés chinois, et le graphique l'indique.

- **Flotter** sur le badge pour afficher le graphique hebdomadaire pendant que le pointeur reste sur le badge ou le graphique.
- **Cliquez** pour épingler le graphique ouvert jusqu'à ce que vous cliquiez à nouveau sur le badge, que vous cliquiez ailleurs ou que vous appuyiez sur Échap.
- Le graphique est organisé par jour dans votre fuseau horaire local, avec les plages de pointe sous forme de 12 heures AM/PM. Les minutes ne sont affichées que lorsqu'elles sont différentes de zéro, donc `11PM` est affiché plutôt que `11:00PM`, tandis qu'une zone d'une demi-heure affiche `6:30AM`.
- Un marqueur vertical lumineux sur la ligne du jour indique l'heure locale actuelle et se déplace avec l'horloge, y compris sur la ligne du lendemain après minuit.

## Mises à jour et outils en cache

**Paramètres → Mises à jour** affiche la version actuelle, recherche une version plus récente et installe les mises à jour signées. L'installation d'une mise à jour redémarre Deepsand et arrête l'exécution des sandbox.

Deepsand conserve les outils qu'il crée dans un cache afin que la prochaine génération d'image puisse les copier au lieu de les compiler ou de les télécharger à nouveau. La cache peut être laissée tranquille :

- Une entrée est reconstruite au bout de deux semaines.
- L'application demande à npm et crates.io ce qu'ils proposent pour les versions mises en cache peu de temps après le démarrage et toutes les six heures. **Vérifiez maintenant** exécute immédiatement la même vérification.
- Une entrée de cache incorrecte pour la construction est ignorée et n'est pas approuvée. Le DeepCode CLI est épinglé à la version testée de la version et fait partie de la révision d'exécution, donc la modification de la broche reconstruit cette couche lors de la prochaine exécution.

## Docker Desktop actions

Docker Desktop enregistre chaque dossier utilisé comme montage de liaison et ne supprime pas les entrées lorsqu'un dossier disparaît. Une longue liste d'entrées obsolètes peut rendre sa couche de partage de fichiers Windows plus lente et plus susceptible de se bloquer.

**Paramètres → Sandbox → Docker Desktop partages** indique combien de partages sont configurés et combien n'existent plus. **Élaguer les actions périmées** arrête Docker Desktop, sauvegarde son fichier de paramètres, supprime uniquement les partages dont les chemins sont manquants, redémarre Docker Desktop et vérifie que le moteur répond. Les chemins existants ne sont jamais supprimés.

Il s'agit d'une action de maintenance et non de quelque chose que Deepsand effectue lors d'une utilisation normale. L'élagage arrête tous les conteneurs de la machine pendant que Docker Desktop redémarre.

## Lorsque Docker Desktop ne répond plus

Avant le démarrage d'un bac à sable, Deepsand exécute une sonde de lecture limitée sur chaque répertoire hôte qu'il est sur le point de monter. Docker Desktop peut toujours répondre à son plan de contrôle (`version`, `ps`, `create`) tandis que sa couche de partage de fichiers cesse de traiter l'appel `docker cp` derrière cette sonde. La sonde attend 15 secondes, signale ensuite que le runtime du conteneur ne répond pas plutôt que de blâmer le répertoire, et la bande d'état et la boîte d'erreur proposent **Redémarrer Docker Desktop** et réessayez.

Deepsand ne redémarre pas Docker Desktop automatiquement, parce que cela met fin à chaque conteneur sur la machine. Il empêche également le nettoyage du conteneur de s'exécuter lors d'un démarrage : le balayage orphelin de démarrage et le saut de balayage périodique pendant qu'un départ est en vol, et un nettoyage déjà en cours se termine avant le début de la sonde de montage, donc la suppression d'un conteneur obsolète monté sur une liaison ne peut pas faire courir la sonde.

## Windows avertissement de compatibilité

Docker Desktop nécessite Windows 10 22H2 (build 19044) ou plus récent. Sur une ancienne version Windows, ou lorsque l'hôte a un historique d'arrêts ou de vérifications de bugs inattendus, Deepsand affiche un avertissement après l'ouverture de la fenêtre. Il ne bloque jamais un démarrage : **Continuer quand même** le rejette pour ce lancement, et **Ne montre plus ça** le désactive dans **Paramètres → Général → Comportement → Avertir lorsque cette version Windows n'est pas prise en charge par Docker Desktop**. Un gel de l'hôte sur une version non prise en charge est un problème d'hôte ; `deepsandctl doctor` imprime la build Windows, enregistrements d'arrêts inattendus récents et la dernière vérification de bug afin qu'il puisse être diagnostiqué après un redémarrage.

## Accès à distance

**Paramètres → Accès à distance** peut diffuser la fenêtre Deepsand sur un autre appareil via HTTP. Il est désactivé par défaut.

Lorsqu'il est activé, chaque écouteur dispose d'un jeton de support, d'un verrouillage après des tentatives infructueuses répétées et d'une durée de vie facultative lors des redémarrages. Conservez la durée de vie par défaut désactivée, sauf si vous avez besoin d'une session à distance de longue durée : une fenêtre ouverte pendant un après-midi ne devrait pas encore être ouverte le mois prochain.

Les clients distants peuvent utiliser le même projet et la même surface de terminal, mais ils ne peuvent pas remplacer les informations d'identification du modèle de l'hôte, installer une mise à jour ou quitter le processus hôte. Ces actions restent réservées au bureau.

## Pages connexes

- [Utilisation du terminal DeepCode](./deepcode-terminal)
- [Comment fonctionne le bac à sable](./security)
- [Questions fréquemment posées](./faq)
