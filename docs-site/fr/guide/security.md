---
title: Comment fonctionne le bac à sable
description: Ce que Deepsand applique, ce que vous décidez et ce que le bac à sable ne peut pas atteindre.
---

# Comment fonctionne le bac à sable

En clair : l'assistant peut travailler dans le projet que vous avez choisi et dans les dossiers que vous approuvez, et nulle part ailleurs sur votre ordinateur.

La promesse de Deepsand est étroite et testable : le bac à sable peut atteindre le répertoire du projet et les répertoires que vous accordez explicitement, et rien d'autre.

## La frontière

Le conteneur n'a aucune vue sur le système de fichiers hôte autre que les montages de liaison choisis par Deepsand. D'autres chemins d'hôte n'existent pas dans l'espace de noms de montage du conteneur, il n'y a donc pas de fichier hôte vers lequel échapper.

Tout le reste décrit ici est une défense en profondeur au-dessus de cette frontière.

## Ce qui est imposé

- Seuls l'espace de travail et les autorisations explicites sont montés à partir de l'hôte.
- Le spool de réponse et le répertoire d'état sont montés en lecture seule.
- Les sockets d’exécution du conteneur sont rejetées par leur nom.
- Le système de fichiers racine du conteneur est en lecture seule, avec des systèmes de fichiers temporaires dimensionnés pour `/tmp` et `/run`.
- Les liens symboliques sont résolus avant qu'un chemin ne soit vérifié, donc un lien ne peut pas masquer une cible interdite.
- Les privilèges sont supprimés avant l'exécution de DeepCode, et `no-new-privileges` empêche leur récupération.

## Modes réseau

| Mode | Ce qu'il permet |
| --- | --- |
| Aucun | Uniquement le point de terminaison du modèle via le proxy Deepsand. |
| Autorisé | Le point de terminaison du modèle, le proxy et les hôtes ou adresses sur la liste autorisée. |
| Internet | Accès Internet, avec plages locales et privées bloquées à l'intérieur du conteneur. |
| Complet | Accès Internet sans blocage du réseau local. Utilisez-le uniquement lorsque le bac à sable a réellement besoin de votre réseau local. |

Un nom d'hôte sur liste verte passe par le proxy, qui résout le nom lui-même et refuse un résultat dans l'espace d'adressage privé. Une adresse sur liste verte est autorisée directement par les règles du conteneur, car un client de base de données ou un autre programme non HTTP ne peut pas utiliser le proxy. Un port nommé dans une entrée est également publié sur le bouclage de l'hôte, jamais sur chaque interface.

## Les aperçus sont des données, pas du code

Lorsque l'assistant affiche un aperçu HTML ou une image, le contenu est validé sur l'hôte avant que la fenêtre ne le voie. Le HTML est épuré, les scripts et les liens sont supprimés, et il est rendu dans une iframe avec un attribut `sandbox` vide et sa propre politique `default-src 'none'`. JavaScript ne s'exécute pas et l'aperçu ne peut pas charger les ressources réseau ni lire les fichiers hôte.

Une image doit être résolue à l'intérieur de `/workspace` ou d'une subvention, être un fichier PNG, JPEG, GIF ou WebP reconnu et être transmise à la fenêtre en tant que données plutôt qu'en tant que chemin d'hôte. Un carrousel applique la même validation à chaque diapositive et a une limite de taille totale.

Les boutons, champs de texte, champs d'image, champs de fichier et formulaires de questions qui répondent à un aperçu sont des contrôles hôtes natifs en dehors de l'iframe. L'assistant ne peut pas fournir de rappel ni d'URL. Une réponse d'aperçu correspond à des données pour le modèle, jamais à une autorisation : elle ne peut pas ajouter de montage, autoriser un hôte ou exposer un secret. La fermeture et le blocage sont des décisions d'interface ; le blocage désactive la capacité d’affichage du projet. **Terminer l'exécution de l'agent** est une action de l'opérateur local, pas une réponse ou un octroi : elle ferme la requête et envoie la même interruption Esc que le terminal.

Les contrôles de révision des tâches appartiennent à l'hôte de la même manière. Pour une révision de tâche d'image, l'assistant fournit uniquement un identifiant de tâche ; Deepsand le valide, restitue ses propres boutons **Marquer la tâche comme terminée** et **Marquer la tâche comme non terminée** fixes avec des étiquettes et des couleurs fixes, et rejette toutes les étiquettes, couleurs, champs de résultat ou actions de bouton supplémentaires de l’assistant. Le clic met à jour la liste des tâches du projet sur l'hôte : terminé marque la tâche accomplie, et non complet le garde ouvert et refuse l'outil d'achèvement du bac à sable pour cette tâche jusqu'à une approbation ultérieure. La politique d'achèvement des tâches (par tâche ou par défaut global) est une règle de flux de travail de l'opérateur appliquée par l'hôte, pas une capacité de bac à sable ; un clic de révision de tâche n'accorde jamais un dossier, une destination réseau, un outil ou un secret.

Les téléchargements d'images et de champs de fichiers passent par le même chemin de pièce jointe que les dépôts dans le terminal : un fichier déjà dans `/workspace` ou une subvention est nommée en place, un fichier externe nécessite une confirmation avant d'être copié, et seuls les chemins du bac à sable atteignent le modèle. Pendant qu'un aperçu maintient le bac à sable en pause, l'hôte décongèle le conteneur uniquement pour cette copie et le met à nouveau en pause ; le tour de l'agent reste bloqué sur la popup sans réponse. Les octets collés ou sélectionnés sont limités à 25 Mo et les fichiers volumineux suivent les mêmes règles de confirmation et de stockage persistant décrites ci-dessous.

Une fenêtre contextuelle restaurée est le même fichier de requête et passe par le même chemin de validation et de réponse. Le marqueur `deferred` est écrit par l'hôte dans le répertoire d'état, que le bac à sable voit en lecture seule ; un dossier de demande ne peut pas le réclamer. La relecture d'une réponse indique au modèle repris de la récupérer avec `deepsand_check_request` ; il n'accorde rien par lui-même. La rediffusion est soumise une fois que CLI est inactif et les entrées saisies attendent entre-temps qu'elles se terminent.

## Dossiers que vous joignez

La suppression d'un dossier est une décision explicite de l'opérateur, et non quelque chose que le modèle peut déclencher par lui-même. La boîte de dialogue propose une autorisation de lecture, une autorisation de lecture/écriture, une copie dans le dossier entrant temporaire du bac à sable ou une annulation.

Une subvention passe par la même canonisation, vérifie les chemins bloqués et la politique de montage comme tout autre répertoire partagé, et peut redémarrer le bac à sable afin que le nouveau support puisse être ajouté. Une copie va à `/tmp/deepsand-incoming`, qui se trouve en dehors de chaque montage et disparaît lorsque le conteneur est recréé. Les liens symboliques et les fichiers spéciaux sont ignorés, la copie est limitée et le modèle reçoit des chemins de bac à sable plutôt que des chemins d'hôte. L'annulation n'attache rien et laisse l'invite ou la fenêtre contextuelle telle qu'elle était.

Un seul fichier déposé au-dessus de 64 Mio est copié dans `/home/deepcode/.deepcode/attachments` dans le volume d'état sauvegardé sur disque du bac à sable au lieu du `/tmp` sauvegardé par RAM, un téléchargement très volumineux ne peut donc pas épuiser la mémoire du conteneur. Les fichiers d'une taille égale ou supérieure à 128 Mio nécessitent également une confirmation de taille avant que des octets ne soient copiés. et un fichier à la fois volumineux et extérieur au projet est confirmé une fois dans la même boîte de dialogue. Aucune des deux destinations ne se trouve dans le montage ou dans une subvention du projet, et aucune n'expose de chemin d'accès hôte au modèle.

## Rédaction secrète

Avant qu'une demande de modèle ne quitte le bac à sable, Deepsand remplace les valeurs secrètes du projet connues et la clé du modèle API dans le corps de la demande par `[SECRET REDACTED]`. Il supprime également ces valeurs des fichiers texte que l'hôte copie dans le bac à sable, donc un `.env` abandonné, JSON ou le journal ne contient pas d'informations d'identification dans la conversation par accident. Les fichiers déjà présents dans le projet ne sont jamais réécrits.

Il s’agit ici d’une réduction des accidents et non d’une limite de confidentialité. Il correspond aux valeurs exactes et à leurs encodages JSON ou URL communs ; il peut manquer une valeur qui a été divisée, transformé ou codé d'une autre manière, une valeur inférieure à huit caractères, fichiers binaires ou compressés, et le trafic que l'agent envoie via un autre client. Cela ne modifie pas l’en-tête Authorization qui authentifie l’appel du modèle.

## Ce que tu décides

Deepsand n'accorde jamais l'accès automatiquement. Une requête vous parvient avec le chemin, l'hôte, l'outil ou la ressource qu'elle demande, et le bac à sable reste en pause jusqu'à ce que vous décidiez.

Une demande concernant quelque chose que le bac à sable possède déjà est refusée avec une explication, car une autorisation automatique serait un consentement que vous n'avez jamais donné. Tout ce qui est ambigu vous parvient.

## Contre quoi il ne protège pas

- Le fournisseur de modèles peut voir le contenu que vous lui envoyez.
- Les fichiers que vous placez dans l'espace de travail sont visibles dans le bac à sable et peuvent être modifiés ou supprimés.
- Un outil ou une instruction de modèle mal formé peut toujours demander un accès. La décision vous appartient.
- Docker lui-même est en dehors de la limite. Gardez Docker Desktop et le système d'exploitation hôte à jour.

## En savoir plus

Le modèle de sécurité complet, y compris les tests qui affirment chaque propriété, se trouve dans [docs/SÉCURITÉ.md](https://github.com/L1lith/Deepsand/blob/master/docs/SECURITY.md).

L'architecture est décrite dans [docs/ARCHITECTURE.md](https://github.com/L1lith/Deepsand/blob/master/docs/ARCHITECTURE.md).
