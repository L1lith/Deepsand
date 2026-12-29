---
title: "Qu'est-ce que Deepsand\_?"
description: >-
  Un guide en langage simple expliquant ce que fait Deepsand, à qui il s'adresse et pourquoi il est
  plus sûr que de confier l'intégralité de votre ordinateur à un assistant IA.
---

# Qu'est-ce que Deepsand ?

Deepsand est une application de bureau qui permet à un assistant de codage IA de vous aider dans un projet dans son propre espace de travail séparé.

Considérez-le comme un établi dans une autre pièce. Vous apportez le projet pour lequel vous souhaitez de l’aide. L'assistant peut utiliser cet établi et les matériaux que vous lui remettez, mais il ne peut pas se promener dans le reste de votre maison.

## A quoi ça sert

- Correction d'un bug dans un site Web ou un petit programme.
- Ajout d'une fonctionnalité à un projet existant.
- Expliquer le code dont vous avez hérité ou que vous ne reconnaissez pas.
- Rédaction de tests, de documentation ou d'une première ébauche.
- Explorer un référentiel inconnu sans donner à un assistant accès à tout le reste sur votre machine.
- Examiner une page générée, une capture d'écran ou un ensemble d'images et choisir ce qu'il faut modifier.

Vous n'avez pas besoin de savoir comment fonctionne Docker, et vous n'avez pas besoin d'être un développeur professionnel pour commencer. Si vous pouvez choisir un dossier et appuyer sur un bouton, vous pouvez utiliser le flux de base.

## Pourquoi ne pas simplement utiliser une fenêtre de discussion ?

Une fenêtre de discussion peut suggérer du code, mais elle ne peut pas exécuter votre projet, lire les fichiers qui l'entourent ou vérifier si sa suggestion fonctionne réellement.

Deepsand donne à l'assistant un vrai projet et de vrais outils. Il peut exécuter des commandes, modifier des fichiers et tester le résultat, tandis que l'espace de travail éloigne ce travail du reste de votre ordinateur.

## Voir ce que l'assistant a fait

Lorsque les aperçus sont activés, l'assistant peut afficher une maquette de page, une capture d'écran ou un carrousel d'images dans la fenêtre de Deepsand. Pour les aperçus ordinaires, il peut également ajouter des boutons, des champs de texte ou un court formulaire de questions, vous pouvez donc choisir une option ou décrire un changement au lieu de le saisir dans le terminal.

Lorsqu'une image termine une tâche, vous pouvez le consulter avec les boutons **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** de Deepsand. Deepsand choisit ces étiquettes et leur style vert/rouge, pas l'assistant, et un clic met directement à jour la liste des tâches. Vous pouvez exiger l’approbation de l’image pour une tâche ou comme valeur par défaut pour les nouvelles tâches.

C'est une façon de voir le résultat, pas un navigateur en direct. Les pages d'aperçu ne peuvent pas exécuter JavaScript, charger du contenu distant ou accéder à vos fichiers, et y répondre ne donne jamais accès à quoi que ce soit. Si vous ne souhaitez plus cette fonctionnalité, ouvrez le menu **…** dans l'aperçu et bloquez-la pour le projet.

Si vous laissez une demande d'aperçu ou d'autorisation sans réponse lorsque la session s'arrête, Deepsand le restaure lors de la prochaine exécution et réinjecte votre réponse dans la conversation reprise.

## Une liste de tâches et des aides

L'onglet **Tâches** vous permet de noter le travail de l'assistant, de joindre des fichiers ou des dossiers et de choisir si chaque tâche est envoyée automatiquement. L'assistant peut lire la file d'attente, poser des questions sur une tâche et suggérer des tâches de suivi que vous pouvez accepter ou rejeter. Vous pouvez également décider qu'une tâche doit être approuvée à partir d'une image révisée avant de pouvoir être marquée comme terminée.

Pour les tâches plus volumineuses, DeepCode peut exécuter des sous-agents aux côtés de l'assistant principal. L'onglet **Agents** affiche l'arborescence des agents et les transcriptions en lecture seule, afin que vous puissiez voir quel assistant travaille sur quoi tout en conservant le même bac à sable et les mêmes autorisations.

## Que signifie « un espace de travail séparé »

L'assistant voit le dossier de projet que vous choisissez et les dossiers que vous partagez délibérément. Il ne voit pas automatiquement vos documents, photos, téléchargements, autres projets, mots de passe ou le reste de votre disque.

Lorsqu’il a besoin de quelque chose en dehors de l’espace de travail, il doit le demander. Deepsand met l'assistant en pause et vous montre la demande. Rien n'est partagé jusqu'à ce que vous l'approuviez.

## Pour qui c'est

- **Les personnes qui débutent dans le codage :** obtenez de l'aide pour un petit projet sans apprendre au préalable un outil de conteneur.
- **Développeurs expérimentés :** donne à un agent IA un environnement délimité, inspectez la commande exacte Docker, et contrôler l’accès au réseau et aux outils.
- **Quiconque souhaite une deuxième paire de mains :** permet à l'assistant de se concentrer sur un seul projet au lieu d'exposer une machine entière.

## Ce dont vous gardez le contrôle

- Quel dossier chaque projet utilise.
- Quels dossiers supplémentaires, le cas échéant, l'assistant peut atteindre.
- Quels sites Web il peut contacter.
- Quels outils sont installés dans l'espace de travail.
- Quel modèle et informations d'identification sont utilisés.
- Lorsque l'espace de travail démarre et s'arrête.
- Si les tâches peuvent se terminer silencieusement ou nécessiter votre approbation d'une image révisée.

## Apprendre encore plus

- [Installez Deepsand et créez votre premier projet](./getting-started)
- [Comment fonctionne le bac à sable](./security)
- [Sous le capot](./for-developers) pour la conception technique
- [Questions fréquemment posées](./faq)
