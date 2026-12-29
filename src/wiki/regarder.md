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

## Le dossier

Le dossier est une arborescence de pages markdown, ouverte comme coffre. Chaque page est un fichier, et chaque lien mène à un fichier ou à un endroit précis du fichier.

- `Accueil.md`, `En direct.md`, `Reliques.md`, `Chansons.md` et `Destins.md` à la racine.
- `lieux/`, `maisons/`, `recueils/`, `rumeurs/` et `recits/`, avec la carte `lieux/carte.svg`.
- `evenements/<an>/`, un fichier par année : « L'an 1234 Annales.md ».
- `.obsidian/graph.json` configure l'affichage des liens, mais le programme ne y touche pas : c'est à toi.

Les vies ne sont pas des pages à part : les recueils regroupent celles qui naissent dans la même tranche de cinq ans et la même initiale. Les rumeurs sont rangées en volumes de vingt ans. Un événement lourd (poids ≥ 20) a son bloc dans les annales de son année, avec qui, pourquoi, suites et rumeurs ; les autres passent en une ligne. Chaque personne porte l'ancre `^p<id>`, chaque événement `^e<id>`, chaque rumeur `^r<id>`.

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

## Dans le terminal

Quand tu lances une histoire ou que tu la regardes en direct, le texte s'habille selon le terminal : couleurs, cadres, graphiques, récits repliés à la largeur de la fenêtre. Les gens sont en gras, les lieux en vert, les maisons en bleu. À la fin d'une histoire, un bilan montre ce qui s'est passé au fil des ans et qui tient le pays. Une histoire longue montre une barre qui avance, puis s'efface.

Chaque événement porte le signe et la couleur de sa famille : ▲ le sang, ■ le pouvoir, ● la vie, ◆ le cœur et la magie, † le deuil, ○ le reste.

Rien ne casse quand le terminal ne suit pas :

- les couleurs suivent ce que le terminal annonce : 16 millions, 256, 16 ou aucune. Nos nuances se lisent sur fond clair comme sur fond sombre ;
- dans la console de Linux, les signes rares cèdent la place à des signes simples ; avec une langue réglée sans UTF-8 (`LC_ALL=C`), tous les ornements sont en ASCII ;
- `chronique … | head` s'arrête sans erreur ;
- si la sortie est redirigée ou capturée, tout reste en texte simple, sans code d'échappement ;
- `NO_COLOR=1` ou `CLICOLOR=0` enlève les couleurs (les cadres restent) ;
- `TERM=dumb` enlève couleurs et ornements ;
- `CLICOLOR_FORCE=1` force couleurs et ornements même vers un fichier ou un pager, `FORCE_COLOR=1`, `2` ou `3` choisit 16, 256 ou 16 millions de couleurs. Par exemple `CLICOLOR_FORCE=1 cargo run --release -- --graine 10 --annees 20 --population 100 --sans-fichiers --recits 3 | less -R`.

Tout est fait avec la bibliothèque standard de Rust, sans dépendance supplémentaire. Sur Windows, le mode ANSI du terminal est activé s'il le permet ; sinon le texte reste simple.

## Limites

- En mode vivant, les récits sont recalculés à chaque pas : ils peuvent changer de numéro ou disparaître pendant qu'on les lit.
- Les textes restent des tournures choisies au hasard, sans deux fois la même de suite. Beaucoup finissent sur une chose vraie de plus : un deuil de l'année, une vieille rancune, la neige, « trois fois en six ans ». Ils varient, ils n'inventent pas.
- Une seule unité de calcul travaille. Un monde de 20 000 personnes demande des dizaines de secondes, et son dossier contient des centaines de milliers de fichiers.

`cargo build --release --no-default-features` compile sans SQLite, donc sans aucune dépendance externe.

