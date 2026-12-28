# Charte graphique du rendu pixel

À lire avant d'ajouter ou de changer quoi que ce soit qui se voit avec `--rendu pixel`. Elle dit à quoi ressemble Chronique, pour que ce qu'on y ajoute dans un an ait l'air d'y avoir toujours été. Le code est dans [src/pixel/](src/pixel/). Si un choix d'ici doit changer, on le change ici et dans le code, dans le même commit ; `cargo test`, dans `jeu/`, compare les chiffres et la palette.

## L'intention

Un monde médiéval rude, vu comme une maquette : de la terre, du bois, du chaume, de la pierre grise, et la lumière chaude des hommes au milieu. Le monde est sombre et terreux ; ce qui brille est rare, et veut dire quelque chose (un feu, une fenêtre habitée, de l'or, le don).

Tout est **modelé en volume par le code**, rendu **tout petit**, puis agrandi sans flou. Pas de fichier 3D, pas d'image, pas de texture dessinée à la main.

## Les chiffres

| Quoi | Valeur | Où |
|---|---|---|
| Inclinaison de la vue, depuis l'horizon | 0,74 radian (42°), jamais tournée | `PENTE`, `mod.rs` |
| Hauteur de l'image avant agrandissement | environ 300 lignes | `LIGNES`, `mod.rs` |
| Palette | 64 teintes, les mêmes à toute heure | `PALETTE`, `mod.rs` |
| Niveau de l'eau | 0,35 m sous le sol | `EAU`, `decor.rs` et `ecran.wesl` |
| Unité | 1 = un mètre = une case du plan | partout |

La projection est orthographique : rien ne rapetisse au loin. La vue se cale sur la grille des gros pixels. Le nord est en haut, x va vers l'est, y monte, z va vers le sud, donc vers nous.

## La palette

Tout finit dans l'une de ces teintes, avec un tramage de Bayer 4 × 4 entre deux voisines et un reste (18 %) de la vraie couleur. Les matières s'écrivent librement avec `rvb()`, mais près d'une de ces teintes : une couleur loin de toutes saute de l'une à l'autre quand la lumière change.

- **Pierre, nuit, linge** : #08070c #110f18 #1b1824 #282433 #373344 #4a4657 #625f6c #7f7b82 #9d989a #bdb7b0 #dad3c4 #f4ecd8
- **Terre, bois, chaume** : #1a110f #2b1b16 #3f281d #573826 #724b30 #8f643d #ad814e #c9a168 #e2c48c
- **Sang, rouille, feu, or** : #35141a #4f2813 #7d2b24 #a6422b #c9632f #e58a3c #f7b14f #ffd77a #fff2bd
- **Mousse, herbe, blé vert** : #0e1714 #17251b #223522 #31482a #435d31 #5a743a #768c47 #9aa75a #c3c67e
- **Eau, tuiles vertes** : #0d1f26 #15323a #20494d #326460 #4d8377 #77a391 #a9c3ac
- **Ardoise, nuit bleue, neige** : #0b1026 #131c3b #1e2d55 #2d4472 #42618f #6286ab #8eadc4 #c0d3da
- **Prune, cuir, peau** : #211630 #3a2145 #4a3d18 #5f4a3a #7b6650 #978168 #b59c7e #e0b795 #7a4818 #33302a

Changer une teinte change toutes les images : on ne le fait que pour réparer un défaut vu, et on reprend les photos de contrôle plus bas.

## Les formes

- Tout se construit avec `Glaise` : `boite`, `fut`, `boule`, `quad`, `feuille`. Peu de facettes (5 à 12 côtés), des volumes francs, lisibles de loin.
- Un détail plus fin que 6 cm ne se voit pas : on le grossit ou on l'enlève. Une épée est trop large, un œil est un carré : c'est voulu.
- **Les gens** sont trapus : 1,80 m d'échelle modèle pour une tête de près de 55 cm. Deux yeux carrés, un nez, pas de bouche. On les reconnaît à la silhouette, à l'habit et à la coiffe, jamais au visage. Un enfant est le même, en plus petit.
- **Un noble** porte une cape et un mince cercle d'or, un garde le fer et la couleur de sa maison, un paysan le chapeau de paille. Les épées ont une garde de fer ; seule une lame qui a un nom porte de l'or.
- **Les bâtiments** ont des murs de 2,90 m (le logis) à 4,60 m (le manoir). On sait à quoi sert une maison à son toit : chaume pour le logis et le grenier, tuiles rousses pour la taverne et l'atelier, gris fer pour la forge, ardoise pour la chapelle et le manoir, vert d'eau pour le passeur. La mine n'a pas de toit : une colline de roche, et des bois autour du trou ; au fond, il fait noir hors des chandelles. Une tente se voit à ses laizes cousues, ses cordes et son feu.
- **Rien n'est parfaitement droit ni répété** : planches, pierres et chaume varient avec `sort(x, y, n)`, qui rend toujours le même nombre au même endroit. Ce rendu ne touche jamais à `alea` ni à `verbe`.
- Le volume ne dépasse pas l'emprise du plan au sol, et n'y ajoute aucun obstacle : ce qui a l'air de barrer le passage doit le barrer dans le jeu.

## Les couleurs des choses

- La terre et l'herbe se posent **par taches franches**, trois ou quatre tons, sans dégradé.
- Les habits sont ceux du rendu simple, un peu passés (`teinte()` dans `gens.rs`).
- **Ce que le don a abîmé est froid** : verre bleu nuit, veines vert pâle, éclats qui luisent en plein jour. C'est la seule lumière froide qui vienne du sol, et la neige n'y tient pas.
- Pas de blanc pur ni de noir pur. Le linge, l'os et la neige sont teintés.
- Le rouge vif est réservé au sang, au feu et au blessé qui vient d'être touché.

## La lumière

- Le soleil passe par le sud, bas et orange matin et soir, crème à midi. La lune est bleue et vient de l'est. Les ombres sont franches et tournent avec l'heure.
- **Le chaud est humain, le froid est au ciel.** Torches, fenêtres, lanternes et foyers sont orange ; l'ombre, la nuit et la brume sont bleu violet.
- Ce qui a l'air de luire éclaire vraiment autour : une lanterne, un feu ou un éclat a sa lampe (`PointLight`), pas seulement une couleur vive.
- La nuit doit rester lisible : on voit où l'on marche, et les lampes attirent l'œil.
- Le brouillard boit la couleur avant la lumière ; les lampes le percent.
- Un contour sombre sépare une chose de ce qui est loin derrière, et une arête éclairée marque les coins proches. Ils viennent d'`ecran.wesl` : on ne les peint pas.

## Le mouvement

- Il va **par à-coups**, comme une animation dessinée : 7 à 12 images par seconde pour le vent, l'eau, la fumée et les flammes, 16 directions pour les gens. La vue, elle, glisse.
- Un coup a un avant et un après : on se ramasse, on part, on reste au bout de son geste, on revient. Celui qui le prend recule du côté où on le pousse ; celui qui tombe tombe de plus en plus vite. Tout vient de `poids.rs`, pour les deux rendus, et rien n'en retourne au moteur.
- Le vent couche l'herbe, le blé et les feuilles, plus fort sous la pluie et la tempête. Le bois et la pierre ne bougent pas.
- La fumée est tramée, un pixel sur deux. Jamais de transparence douce.

## L'opacité ne sert pas à voir au travers

C'est la règle la plus facile à casser. Le quatrième nombre d'une couleur (`Teinte`) commande la matière :

| Valeur | Effet |
|---|---|
| moins de 1 | ploie au vent, d'autant plus que c'est petit |
| 1 | rien de spécial |
| de 1 à 4 | fenêtre ou lanterne : s'allume quand la nuit tombe |
| plus de 4 | feu : brille toujours |

Et l'opacité de l'image de travail porte la **hauteur** (plus un mètre) : négative pour l'eau, au-dessus de 50 pour la fumée. Contours, reflets et brume en dépendent. Pour montrer quelqu'un derrière un toit, on perce le toit en pointillé, comme `matiere.wesl` le fait déjà.

## Ce qu'on ne fait pas

- Importer un modèle, une texture ou une image toute faite.
- Flou, dégradé lisse, contour noir uniforme, reflet de plastique, néon, couleurs de bonbon.
- Du pixel plus fin ou plus gros à un endroit de l'image. Seuls les textes sont à la finesse de l'écran.
- Une flèche, une icône ou un halo qui guide le joueur. Le jeu est brut, l'image aussi.
- Une règle de jeu. Ce rendu lit l'état et ne décide de rien.

## Ajouter quelque chose

**Toute chose visible se dessine dans les deux rendus.** Le rendu simple est la référence : il décide de ce qui est là, où, et de ce que cela fait. Le rendu pixel le double.

1. Dessiner la chose dans le rendu simple, avec son composant.
2. La doubler en volume : `decor.rs` si elle tient au lieu, `gens.rs` si elle vit, `effets.rs` si elle arrive et repart (la forme des plus grandes, bateau, bélier ou étals, est dans `passages.rs`).
3. Si elle dépasse du sol et se clique, vérifier qu'on la vise à l'endroit où on la voit (`Relief`, dans `src/commandes.rs`, et `dimensions()`, dans `decor.rs`, pour ce qui a une emprise).
4. La photographier, de jour, de nuit et par mauvais temps, puis **regarder** les images :

```sh
cd jeu
cargo run -- --rendu pixel --photo /tmp/jour.png --heure 15 --mois 7
cargo run -- --rendu pixel --photo /tmp/nuit.png --heure 22 --mois 7
cargo run -- --rendu pixel --photo /tmp/hiver.png --heure 17 --mois 1
cargo run -- --rendu simple --photo /tmp/simple.png --heure 15 --mois 7
```

On reconnaît la chose en une seconde, sans son nom ? Elle a l'air du même pays que les maisons d'à côté ? On la voit encore la nuit ? Le rendu simple n'a pas bougé ? Alors elle est finie.
