# De la chronique au jeu, et retour

Il n'y a qu'un monde, [`Monde`](crate::modele::Monde), vu à deux échelles.

| | La chronique | La bulle |
|---|---|---|
| Code | [`sim`](crate::sim) | [`bulle`](crate::bulle) |
| Étendue | tout le royaume | un village, une route ou un champ de bataille |
| Pas | un mois | un tic, vingt par seconde |
| Qui décide | les habitants | les habitants, et le joueur |

La [`Bulle`](crate::bulle::Bulle) possède le `Monde`. Ses habitants sont ceux de la chronique, pas des figurants.

## Le temps

Une journée de bulle vaut un mois. Chaque nuit, à trois heures, la bulle fait avancer la chronique d'un mois, partout, puis regarde ce qui a changé ici : qui est mort, qui est parti, ce qui s'est bâti.

## Dans un sens

La chronique **ne choisit jamais à la place du joueur**, et ne règle rien avec lui dans son dos. Si quelqu'un lui doit la vie ou veut sa mort, elle envoie cette personne avec `aller_trouver()`. La bulle joue la scène, et le joueur répond.

## Dans l'autre

Ce qui arrive dans la bulle devient un événement comme les autres, avec ses causes. Un coup d'épée laisse un souvenir, la famille s'en souvient, et la vengeance peut mettre des années à venir.

## Le joueur

Il ne touche à rien directement. Tout passe par [`Bulle::ordonner()`](crate::bulle::Bulle::ordonner), qui note l'[`Ordre`](crate::bulle::Ordre) et le tic. Une sauvegarde n'est que cette liste, rejouée depuis la même graine : voir [`partie`](crate::bulle::partie).

Le programme du dossier `jeu/` ne fait que montrer la bulle et transmettre les ordres. Aucune règle n'y entre.

## Le texte égale le jeu

Tout ce que le jeu permet au joueur, les habitants le font aussi sans lui. Une règle a donc souvent deux fichiers du même nom, l'un dans `sim/` et l'autre dans `bulle/` : la peste, la chasse, les hameaux, les sièges.
