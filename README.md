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

`cargo test` vérifie les lois du monde : aucun mort n'agit, l'or ne vient que des mines, toute cause précède son effet, les parents ont l'âge de l'être, aucun lien n'est cassé, et une même graine redonne le même monde.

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

## Interroger le monde

`monde.db` contient tout, en SQLite. Par exemple, qui a une raison de haïr un chef de maison ?

```sql
SELECT p.nom, s.poids, s.motif, c.nom AS envers
FROM souvenirs s JOIN personnes p ON p.id = s.personne JOIN personnes c ON c.id = s.cible
JOIN maisons m ON m.chef = c.id
WHERE p.mort IS NULL AND s.poids < -60 ORDER BY s.poids;
```

## Limites de cette version

- La chronique est écrite à la fin. On ne peut pas encore mettre en pause ni reprendre un monde.
- Les textes restent des tournures choisies au hasard, sans deux fois la même de suite. Ils varient, ils n'inventent pas.
- Une seule unité de calcul travaille. Un monde de 20 000 personnes demande des dizaines de secondes, et son dossier contient des centaines de milliers de fichiers.

`cargo build --release --no-default-features` compile sans SQLite, donc sans aucune dépendance externe.
