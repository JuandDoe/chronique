# Regarder le monde

Trois façons de suivre une histoire sans y entrer. Chaque maison y porte la même couleur.

## En direct

```sh
cargo run --release -- vivre --graine 10
```

Le monde se regarde de deux façons, en même temps si tu veux :

- **La carte en direct**, à l'adresse affichée dans le terminal, en général http://localhost:8010. Elle ne quitte pas ta machine. Pause, vitesse et sauts se règlent aussi depuis la page. On peut remonter dans le passé pendant que le monde continue, puis « Revenir au direct ».
- **Le dossier `monde-10-vivant`**, à ouvrir comme coffre dans Obsidian. Garde `En direct.md` sous les yeux.

Dans le terminal, tape une commande puis Entrée :

| Commande | Effet |
|---|---|
| Entrée seule | pause ou reprise |
| `+` / `-` | plus vite / moins vite (au départ : un mois toutes les 5 secondes) |
| `10` | sauter 10 ans d'un coup |
| `q` | quitter |

Relancer la même commande reprend où l'on s'était arrêté, même après un `Ctrl+C`. La vitesse, elle, revient à sa valeur de départ. `monde.db` n'est refaite qu'aux pauses et en quittant avec `q`.

- **Tes notes** : écris-les dans tes propres fichiers. Le programme n'y touche pas, mais il réécrit ses pages à lui dès qu'elles changent.
- **Changer de version** : un monde vivant se reprend tant que seul le dernier chiffre a changé, de 0.9.0 à 0.9.1 par exemple. Au-delà, d'autres règles donneraient une autre histoire. Le programme refuse alors sans rien toucher.

## Dans une page à garder : l'observatoire

```sh
cargo run --release -- observer --graine 10
xdg-open observatoire-10.html
```

La même carte, dans une page à garder ou à partager. Les territoires changent de couleur, les batailles s'allument, et le temps défile dans les deux sens.

- **Suivre quelqu'un** : clique sur un point de la carte ou sur un nom, ou cherche-le. Le panneau raconte sa vie jusqu'à la date affichée.
- **Comprendre** : clique sur un événement pour le lire et remonter à ses causes.
- **Se déplacer** : molette pour zoomer, glisser pour bouger. Espace met en pause, `N` et `P` sautent au grand événement suivant ou précédent.

`--annees`, `--population` et `--sortie` fonctionnent aussi. Relancer la commande remplace la page.

## Dans une base de données

`monde.db` contient tout, en SQLite. Par exemple, qui a une raison de haïr un chef de maison ?

```sql
SELECT p.nom, s.poids, s.motif, c.nom AS envers
FROM souvenirs s JOIN personnes p ON p.id = s.personne JOIN personnes c ON c.id = s.cible
JOIN maisons m ON m.chef = c.id
WHERE p.mort IS NULL AND s.poids < -60 ORDER BY s.poids;
```

## Limites

- En mode vivant, les récits sont recalculés à chaque pas : ils peuvent changer de numéro ou disparaître pendant qu'on les lit.
- Les textes restent des tournures choisies au hasard, sans deux fois la même de suite. Ils varient, ils n'inventent pas.
- Une seule unité de calcul travaille. Un monde de 20 000 personnes demande des dizaines de secondes, et son dossier contient des centaines de milliers de fichiers.

`cargo build --release --no-default-features` compile sans SQLite, donc sans aucune dépendance externe.

