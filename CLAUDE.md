# Chronique

Un monde médiéval avec magie qui vit tout seul, en Rust, et se raconte dans un dossier markdown ouvert avec Obsidian. Le [README](README.md) dit comment lancer, le wiki (`cargo wiki`) comment jouer et comment ça marche ; ce fichier dit comment travailler sur le code.

Parle français avec l'utilisateur. Donne des commandes complètes à copier (Linux) et explique Git et GitHub simplement.

**Chantier en cours** : [CHANTIER.md](CHANTIER.md) dit ce qui reste à faire, point par point, et comment le reprendre. Le lire d'abord.

## Décisions prises

Pas de LLM dans le moteur : ne pas le reproposer. Les autres, avec leurs raisons et les pièges déjà rencontrés, sont dans [src/wiki/decisions.md](src/wiki/decisions.md) : les lire avant de proposer un changement de fond.

## Règles à ne pas casser

1. **Même graine, même monde.** Tout hasard passe par `alea` (l'histoire) ou `verbe` (les tournures). Pas de `HashMap` dans le moteur : son ordre change à chaque lancement, et clippy la refuse.
2. **L'or ne circule que par `payer()`.** Seules les mines en créent, comptées dans `or_frappe`. L'or enterré est `Bourse::Cache`. Les champs sont privés : on lit par `or()` et `cache()`. Kani prouve `payer()` et les index, et `./verifier` refait la preuve dès que `src/modele*` change.
3. **Un mort n'agit pas**, ne reste dans aucune liste de vivants (`lois_des_vivants()`), et une cause précède toujours son effet. Chaque événement cite ses causes : c'est le cœur du projet.
4. **Index justes** : déplacer par `placer()`, changer de maison par `affilier()`.
5. **Mariages, amours et liaisons à partir de 18 ans.** Dans la bulle, personne ne frappe un enfant.
6. **Le moteur (`modele`, `sim`, `bulle`, `textes`, `alea`, `noms`) n'utilise que la bibliothèque standard.** Bevy reste dans `jeu/`, qui n'affiche que l'image et transmet les ordres : aucune règle n'y entre.
7. Les textes d'événements désignent les entités par jetons : `{p:3}` personne, `{f:3}` prénom, `{dp:3}` « de + nom », `{l:}` `{al:}` `{dl:}` lieu, `{m:}` maison.
8. **Le mode vivant n'efface que ce qu'il a écrit**, et ne touche plus à `.obsidian/` après la création.
9. **La bulle compte en nombres entiers**, et tout ce que fait le joueur passe par `Bulle::ordonner()` : mêmes ordres aux mêmes tics, même partie. La chronique ne choisit jamais à la place de `joueur`, et ne règle rien avec lui dans son dos : elle envoie quelqu'un (`aller_trouver()`), et la bulle joue la scène.
10. **Le texte égale le jeu.** Tout ce que le jeu permet au joueur, les habitants le font aussi sans lui, dans `src/sim/`. Un test vérifie que cela arrive.
11. **L'image suit la charte.** Lire [jeu/CHARTE_GRAPHIQUE.md](jeu/CHARTE_GRAPHIQUE.md) avant de toucher à ce qui se voit. Toute chose visible se dessine dans les deux rendus, le simple d'abord, puis le pixel.

## Où est quoi

`src/modele.rs` tient les données, `src/sim/` les règles de la chronique, `src/bulle/` un lieu vu de près, `jeu/` l'image, `src/wiki/` la documentation. Une affaire a souvent le même nom des deux côtés : `src/sim/peste.rs`, `src/bulle/peste.rs`. Chaque fichier s'ouvre sur ce qu'il fait et sur ses repères ; un fichier nouveau aussi. La carte :

```sh
grep -rm1 '^//!' src jeu/src examples tests --include='*.rs'
```

## Travailler

- Une branche par sujet. Commits au format Conventional Commits, en français : `feat: ajoute les amitiés`.
- **Chaque fusion dans `main` donne une version** : un tag annoté `vX.Y.Z`, celui de `Cargo.toml`, et une release GitHub aux notes écrites sur le modèle [.github/patchnote.md](.github/patchnote.md). La fusion n'est finie qu'une fois la release en ligne, avec ses deux archives. Le dernier chiffre augmente à chaque fusion ; le deuxième, si les mondes ou les parties d'avant ne se reprennent plus.
- Avant chaque commit : `cargo test`, et `cargo build` dans `jeu/` si la bulle ou le jeu a changé. Sans `--release` : c'est là que les nombres qui débordent se voient.
- **Avant d'envoyer `main` : `./verifier`**, sur le dernier commit. Il joue tous les contrôles, et Git refuse l'envoi sans lui. Ne pas le contourner.
- **Un garde-fou ne se desserre pas en silence.** Borne élargie, empreinte changée, essai supprimé, avertissement éteint : une ligne `Garde-fou : lequel, pourquoi` dans le message du commit, recopiée dans les notes de version (`cargo run --release --no-default-features --example garde -- notes`).
- **Jamais de cas particulier pour faire passer un essai.** S'il est faux, le dire. Ce qu'on annonce fini se montre : la commande, et ce qu'elle a répondu.
- **Une règle qui se vérifie s'écrit pour la machine**, pas ici : d'abord le compilateur (champ privé), sinon `Monde::lois()`, sinon une mesure de `sante`. Kani seulement pour une petite fonction pure dont tout dépend. Voir [src/wiki/lois.md](src/wiki/lois.md).
- **Un essai pose sa scène, il ne l'attend pas** : donner l'or, l'arme, le caractère qu'il faut, plutôt que d'ajouter des graines jusqu'à ce que cela arrive. Avant une version, lancer deux ou trois autres séries de mondes avec `GRAINES` : ce qui tombe est un essai fragile, ou un vrai bug.
- **Toute nouveauté du jeu passe par les robots** : leur apprendre à s'en servir dans `vouloir()`, lancer `cargo run --release --no-default-features --example equilibre -- verifier` (trois minutes) avant et après, et dire dans les notes de version ce qui a bougé. Une borne ne s'élargit que si c'est voulu. `-- neuves` joue des mondes que personne n'a vus.
- **Toute règle du monde passe par mille ans** : `cargo run --release --no-default-features --example sante -- verifier` (moins d'une minute) avant et après, et dire dans les notes de version ce qui a bougé. Quand une mesure progresse, resserrer ce qu'elle doit `tenir`. `-- neuves` aussi.
- Une fonctionnalité et sa documentation vont dans le même commit : `src/wiki/jouer.md` pour le joueur, `src/wiki/histoires.md` pour les habitants. Le README ne change que si la façon de lancer change. Partout, on remplace plutôt qu'on n'ajoute.
- **Une décision s'écrit** dans [src/wiki/decisions.md](src/wiki/decisions.md) : quoi, pourquoi, ce qu'on a écarté. Un piège où l'on est tombé aussi.
- Une règle qui surprend s'explique dans une page de `src/wiki/`, avec un exemple que `cargo test` exécute. `cargo wiki` ouvre le tout.
- Supprimer ce qui ne sert plus. Demander à l'utilisateur avant d'ajouter une dépendance.
- Ne pas lancer `cargo fmt` : le code a un style compact, qu'il réécrirait en grande partie.
- Pas de ligne de plus de 300 caractères, sauf dans `textes.rs`. `cargo clippy` ne doit rien signaler de nouveau.

**Changer l'histoire est permis, jamais par accident.** Si le test des empreintes échoue après un changement voulu : recopier les nouvelles empreintes, augmenter le deuxième chiffre de la version dans `Cargo.toml` et prévenir l'utilisateur. L'augmenter aussi si le nom ou le dossier des pages change, car les mondes vivants en cours en dépendent. Pour la bulle, augmenter en plus `REGLES`, dans `src/bulle/partie.rs` : un test le rappelle, et les parties sauvegardées en dépendent.
