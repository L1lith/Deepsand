---
title: Obtenez une clé DeepSeek API
description: >-
  Inscrivez-vous à la plateforme DeepSeek API, ajouter du crédit, créer une clé, et stockez-le en
  toute sécurité dans Deepsand.
---

# Obtenez une clé DeepSeek API

Deepsand a besoin d'un fournisseur de modèles pour alimenter l'assistant. La configuration par défaut utilise DeepSeek. Cette page explique la création d'un compte, ajouter du crédit, créer une clé API, et en l'enregistrant dans Deepsand.

Si vous disposez déjà d'une clé API d'un autre fournisseur, passer à [Utilisez une clé que vous possédez déjà](#use-a-key-you-already-have).

## Avant de commencer

Vous aurez besoin de :

- Une adresse e-mail ou un compte de connexion pris en charge.
- Un mode de paiement pour le crédit API.
- Quelques minutes pour créer la clé et la coller dans Deepsand.

Le DeepSeek API est facturé séparément du site Web de chat DeepSeek et de l'application mobile. L'ajout de crédit sur la plateforme API est ce qui permet à l'assistant de faire des requêtes.

## 1. Créez un compte DeepSeek

1. Ouvrez le [Plateforme DeepSeek API](https://platform.deepseek.com/).
2. Sélectionnez **S'inscrire** ou **Se connecter**.
3. Créez un compte avec votre adresse e-mail ou utilisez l'une des options de connexion prises en charge.
4. Vérifiez votre adresse e-mail ou votre numéro de téléphone si la plateforme vous le demande.

## 2. Ajouter du crédit

1. Connectez-vous à la plateforme API.
2. Ouvrez la section de facturation ou de recharge dans le tableau de bord.
3. Ajoutez le montant du crédit que vous souhaitez utiliser.
4. Terminez le paiement.

L'utilisation API est déduite de ce solde. La plateforme affiche le solde actuel, l'utilisation et les prix. Commencez avec une petite quantité pendant que vous essayez Deepsand ; vous pourrez en ajouter d'autres plus tard.

## 3. Créez une clé API

1. Ouvrez la section **API touches** de la plateforme.
2. Sélectionnez **Créer une nouvelle clé API** ou le bouton équivalent.
3. Donnez à la clé un nom que vous reconnaîtrez, tel que **Deepsand**.
4. Créez la clé et copiez-la immédiatement.

La clé n'est généralement affichée qu'une seule fois. Traitez-le comme un mot de passe : toute personne qui le possède peut dépenser le crédit sur votre compte.

## 4. Enregistrez la clé dans Deepsand

1. Ouvrez Deepsand.
2. Ouvrez **Paramètres → Informations d'identification**.
3. Recherchez le champ **API clé** sous les informations d'identification par défaut.
4. Collez la clé.
5. Sélectionnez **Enregistrer la clé**.

Deepsand stocke la clé dans le magasin de clés de votre système d'exploitation, et non dans son fichier de paramètres. La fenêtre affiche uniquement les quatre derniers caractères après l'enregistrement, vous pouvez donc confirmer qu'une clé est présente sans l'exposer à nouveau.

La clé à l'échelle de l'application est utilisée lorsque ni la configuration de l'hôte DeepCode ni un projet ne fournissent sa propre clé. Une clé au niveau du projet est toujours prioritaire.

## Utilisez une clé que vous possédez déjà

Si vous disposez déjà d'une clé API, vous n'avez pas besoin de créer un compte DeepSeek.

- Pour l'utiliser pour chaque projet, ouvrez **Paramètres → Informations d'identification**, saisissez la clé dans le champ **API clé**, et enregistrez-le.
- Pour utiliser un point de terminaison ou un modèle différent, définissez également l'URL de base et le modèle dans **Paramètres → Informations d'identification** ou dans les informations d'identification du projet.
- Pour conserver une clé uniquement pour un projet, ouvrez les paramètres de ce projet et saisissez-la à la place.

Le fournisseur doit exposer un API que le DeepCode CLI peut appeler. Si vous utilisez un fournisseur autre que DeepSeek, saisissez son URL de base et le nom du modèle plutôt que les valeurs par défaut de DeepSeek.

## Tarifs heures de pointe et heures creuses

Les taux officiels de DeepSeek API facturent des pics (« augmentation ») pendant deux fenêtres de la semaine : **01h00 à 04h00 UTC** et **06h00-10h00 UTC**, Du lundi au vendredi. Toutes les autres heures, ainsi que les week-ends et les jours fériés chinois, sont hors pointe.

Lorsqu'un projet est résolu sur le propre point de terminaison de DeepSeek, Deepsand affiche un badge **Tarifs de pointe DeepSeek** ou **DeepSeek hors pointe** dans l'en-tête. Passez la souris dessus pour voir les heures de pointe de chaque jour dans votre fuseau horaire local, ou cliquez pour épingler le graphique. Le graphique utilise des heures AM/PM sur 12 heures avec un marqueur mobile pour l'heure actuelle. Les projets utilisant l'URL de base d'un autre fournisseur ne reçoivent pas le badge. Le calendrier des jours fériés chinois n'est pas suivi, de sorte que l'indicateur suit les fenêtres de la semaine plutôt que les exceptions des jours fériés. Voir [Fonctionnalités du bureau](./desktop#deepseek-pricing-indicator) pour le comportement d'affichage complet.

## Si quelque chose ne fonctionne pas

- **La clé est rejetée :** crée une nouvelle clé sur la plateforme et remplace celle stockée.
- **Le solde est vide :** ajoute du crédit au compte API. Un abonnement au chat ne finance pas automatiquement l'utilisation de API.
- **L'assistant ne parvient pas à joindre le prestataire :** vérifie le mode réseau et la liste autorisée du projet. Le point de terminaison du modèle doit être accessible.
- **Vous souhaitez supprimer la clé :** ouvrez **Paramètres → Informations d'identification** et sélectionnez **Supprimer la clé**.

## Pages connexes

- [Commencer](./getting-started)
- [Qu'est-ce que Deepsand ?](./what-is-deepsand)
- [Comment fonctionne le bac à sable](./security)
