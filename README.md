# Chronique

Un monde médiéval avec magie qui vit tout seul, puis se raconte en markdown. Par défaut : cinq maisons, environ 500 personnes suivies en même temps, 200 ans d'histoire. Au-delà de mille personnes, la carte et le nombre de maisons grandissent avec la population.

## Lancer

1. Installer Rust : https://rustup.rs (sur Windows, accepter les « Visual Studio Build Tools » proposés).
2. Dans ce dossier :

```sh
cargo run --release -- --graine 10
```

Le dossier `monde-10` apparaît. Dans Obsidian : « Ouvrir un dossier comme coffre », puis `Accueil.md`.

| Option | Effet |
|---|---|
| `--graine N` | même graine, même monde |
| `--annees N` | durée de l'histoire (200) |
| `--population N` | personnes suivies en même temps (500) |
| `--sortie DOSSIER` | où écrire ; le programme refuse d'écraser un dossier existant |
| `--recits N` | affiche N récits dans le terminal |
| `--sans-fichiers` | simule sans rien écrire |

## Faire vivre le monde en direct

```sh
cargo run --release -- vivre --graine 10
```

Le dossier `monde-10-vivant` apparaît et change au fil des mois. Dans Obsidian, ouvre-le comme coffre et garde `En direct.md` sous les yeux. Dans le terminal, tape une commande puis Entrée :

| Commande | Effet |
|---|---|
| Entrée seule | pause ou reprise |
| `+` / `-` | plus vite / moins vite (au départ : un mois toutes les 5 secondes) |
| `10` | sauter 10 ans d'un coup |
| `q` | quitter |

Relancer la même commande reprend où l'on s'était arrêté, même après un `Ctrl+C`. La vitesse, elle, revient à sa valeur de départ. `monde.db` n'est refaite qu'aux pauses et en quittant avec `q`.

- **Tes notes** : écris-les dans tes propres fichiers. Le programme n'y touche pas, mais il réécrit ses pages à lui dès qu'elles changent.
- **Changer de version** : un monde vivant ne se reprend qu'avec la version du programme qui l'a créé, car d'autres règles donneraient une autre histoire. Le programme refuse alors sans rien toucher.

`cargo test` vérifie les lois du monde : aucun mort n'agit, l'or ne vient que des mines, toute cause précède son effet, les parents ont l'âge de l'être, aucun lien n'est cassé, une même graine redonne le même monde, et un monde vécu par à-coups est le même que d'une traite.

## Ce qui produit les histoires

- **Croyances.** Chacun agit selon ce qu'il croit. Un deuil cherche un coupable et se trompe parfois ; les rumeurs passent de bouche à oreille et se déforment.
- **Mémoire.** Un affront pèse des décennies, et les enfants héritent des rancunes de leurs parents.
- **Causes.** Chaque événement garde ce qui l'a provoqué. Les récits sont retrouvés après coup en remontant ces liens.
- **Rareté.** Le blé, l'or et les terres sont limités. Une mauvaise récolte peut finir en guerre.
- **Politique.** Le Haut-Siège nomme, taxe et tranche les disputes, et chaque décision fait un déçu. La vengeance passe d'abord par la justice, l'or ou l'humiliation ; le meurtre demande beaucoup de haine et peu de scrupules.
- **Otages.** Après une défaite, un enfant grandit chez le vainqueur. Il en revient attaché, ou plein de haine.
- **Magie.** Il faut deux allèles pour que le don s'éveille : il saute donc des générations. Chaque sort coûte des années de vie ou de la raison.

## Où toucher quoi

| Fichier | Contenu |
|---|---|
| `src/modele.rs` | les données, et `opinion()`, qui décide de ce que chacun pense des autres |
| `src/sim/vie.rs` | naissances, mariages, amours, successions |
| `src/sim/intrigue.rs` | rumeurs, vengeances, meurtres, procès, chantages |
| `src/sim/pouvoir.rs` | récoltes, impôts, révoltes, pactes, guerres |
| `src/sim/magie.rs` | le don et son prix |
| `src/sim/haut_siege.rs` | charges, impôts, arbitrages, tournois, otages |
| `src/textes.rs` | toutes les tournures ; on peut les réécrire sans changer l'histoire |
| `src/noms.rs` | prénoms, maisons, devises, lieux |
| `src/export.rs` | les pages markdown et la recherche des récits |
| `src/vivant.rs` | le mode vivant : avancer, tenir le dossier à jour, reprendre |

## Interroger le monde

`monde.db` contient tout, en SQLite. Par exemple, qui a une raison de haïr un chef de maison ?

```sql
SELECT p.nom, s.poids, s.motif, c.nom AS envers
FROM souvenirs s JOIN personnes p ON p.id = s.personne JOIN personnes c ON c.id = s.cible
JOIN maisons m ON m.chef = c.id
WHERE p.mort IS NULL AND s.poids < -60 ORDER BY s.poids;
```

## Limites de cette version

- En mode vivant, les récits sont recalculés à chaque pas : ils peuvent changer de numéro ou disparaître pendant qu'on les lit.
- Les textes restent des tournures choisies au hasard, sans deux fois la même de suite. Ils varient, ils n'inventent pas.
- Une seule unité de calcul travaille. Un monde de 20 000 personnes demande des dizaines de secondes, et son dossier contient des centaines de milliers de fichiers.

`cargo build --release --no-default-features` compile sans SQLite, donc sans aucune dépendance externe.
