# Charte graphique du rendu pixel

À lire avant d'ajouter ou de changer quoi que ce soit qui se voit avec `--rendu pixel`. Elle dit à quoi ressemble Chronique, pour que ce qu'on y ajoute dans un an ait l'air d'y avoir toujours été. Le code est dans [src/pixel/](src/pixel/). Si un choix d'ici doit changer, on le change ici et dans le code, dans le même commit ; `cargo test`, dans `jeu/`, compare les chiffres et la palette.

## L'intention

Un monde médiéval rude, peint comme un tableau : de la terre, du bois, du chaume, de la pierre, et la lumière chaude des hommes au milieu. Les couleurs sont pleines, jamais criardes ; ce qui brille est rare, et veut dire quelque chose (un feu, une fenêtre habitée, de l'or, le don).

Le code **modèle les masses en volume**, **peint les surfaces au pixel près**, rend le tout **tout petit**, puis l'agrandit sans flou. Pas de fichier 3D, pas d'image importée. Un pan de mur, une porte, un visage se dessinent en toutes lettres dans le code, un caractère par pixel.

## Les chiffres

| Quoi | Valeur | Où |
|---|---|---|
| Inclinaison de la vue, jamais tournée | un mètre de sol fait 0,6 m vers le fond, un mètre de haut 0,8 m vers le haut | `SOL`, `HAUT`, `mod.rs` |
| Hauteur de l'image avant agrandissement | environ 400 lignes | `LIGNES`, `mod.rs` |
| Une case, de près | 16 gros pixels : le sol peint tombe alors juste sur l'écran | `CASE_EN_PIXELS`, `mod.rs` |
| Un gros pixel, en mètres | `PX` en largeur, `PY` sur un mur, `PZ` par terre | `glaise.rs` |
| Palette | 128 teintes en 14 rampes, les mêmes à toute heure | `PALETTE`, `palette.rs` |
| Niveau de l'eau | 0,35 m sous le sol | `EAU`, `decor.rs` et `ecran.wesl` |
| Unité | 1 = un mètre = une case du plan | partout |

La projection est orthographique : rien ne rapetisse au loin. La vue se cale sur la grille des gros pixels. Le nord est en haut, x va vers l'est, y monte, z va vers le sud, donc vers nous. On ne voit que deux côtés des choses, leur dessus et leur face sud : c'est là que va le détail.

## La palette

Tout finit dans l'une de ces teintes, **sans tramage**. `palette.rs` cherche d'abord la rampe, puis le ton : une couleur qui s'assombrit descend sa rampe, elle ne saute pas dans une autre. Chaque rampe va du froid de l'ombre au chaud de la lumière. Le mauve ne se donne qu'à ce qui l'est franchement : sinon, tout ce qu'une lampe touche la nuit rosirait par plaques.

- **Gris, linge** : #111019 #1e1d26 #2b2a33 #3b3941 #4b494f #5d595e #716d70 #888182 #9d9792 #b3ada5 #cac3b9 #e2dacb #f9efdb
- **Bruns, terre, bois** : #231413 #321e1b #432b24 #54382d #674738 #7b5743 #8d6850 #a37d60 #b69472 #cbaf8c #dfcbab
- **Ors, chaume, blé** : #462814 #5c391a #724c21 #86612c #9b763a #af8d4a #c2a45f #d5bb75 #e6d497 #f4e9b5
- **Olives** : #222b14 #37421d #505b28 #6d7333 #8d8c41 #aca456
- **Rouges, feu** : #330814 #510e1a #6f181a #8d2611 #a63c03 #bb5603 #ce7006 #dd8d26 #e8aa4d #f0c87a #f8e5ad
- **Briques, tuiles** : #3e1e1e #5b2c27 #763e31 #8f523e #a56950 #ba8468
- **Verts, herbe, feuilles** : #0f2a1e #193826 #26462c #345431 #446235 #56713b #6a8143 #7f924c #95a459 #afb96e #c9cd89 #e2e2a9
- **Verts-de-gris, sapins** : #0c2724 #16342e #23433a #325245 #446352 #5a7763 #758e77 #95a891
- **Sarcelles, eau** : #021621 #062431 #0d3340 #174351 #215561 #316a74 #437f86 #5d989a #7fb3b0
- **Bleus, nuit, neige, ardoise** : #070517 #0f0e26 #171835 #202446 #293156 #344068 #405179 #4e638b #61799c #758ead #8ca4be #aabdce #c8d7e1 #e3edf3
- **Prunes, étoffes, fleurs** : #1b1027 #301d3b #462c4f #633d66 #83537c #a36b91 #c28ca6 #ddb4c1
- **Peaux** : #50322a #664337 #815846 #9a6f56 #b28869 #c9a27f #ddbe9c #f1dabb
- **Encres** : #030d13 #09171e #12232a #1e3137 #2c4146 #3f5457
- **Acier** : #464d5c #5d6775 #76828e #909da7 #acbac1 #cad7dc

Une matière s'écrit avec `rvb()`, au milieu d'une rampe. Entre deux rampes, elle hésite, et l'image se couvre de courbes de niveau. Pour la même raison, une lumière ou une tache varie **par paliers** (`paliers()`, `step()`), jamais en fondu.

Changer une teinte change toutes les images : on ne le fait que pour réparer un défaut vu, et on reprend les photos de contrôle plus bas.

## Les formes

- Tout se construit avec `Glaise`. Les masses : `boite`, `fut`, `boule`, `pans`. Les dessins : `motif` (des lignes de caractères) et `dessin` (une couleur par pixel), posés sur un pan qui nous fait face ; `nappe` pour ce qui est à plat.
- Une grande surface prend une **peau** (`g.en(Peau::Chaume)`) : `matiere.wesl` la peint pixel par pixel, rang par rang. Une surface unie de plus d'un mètre a l'air d'un oubli.
- Un détail plus fin qu'un gros pixel ne se voit pas : on le grossit ou on l'enlève. Une épée est trop large, un œil fait deux pixels : c'est voulu. De loin, ce qui ne tient plus dans un pixel se simplifie au lieu de grésiller, comme le blé.
- **Les gens** sont trapus, la tête grosse. Le corps est modelé, la tête est peinte (`visages.rs`) : deux yeux, un nez, du rouge aux joues des jeunes, pas de bouche. On les reconnaît à la silhouette, à l'habit et à la coiffe. Un enfant est le même, en plus petit.
- **Un noble** porte une robe ou une cape et un mince cercle d'or, un garde le fer et la couleur de sa maison, un paysan le chapeau de paille l'été, le bonnet l'hiver. Seule une lame qui a un nom porte de l'or.
- **Les bâtiments** ont des murs de 3,20 m (le logis) à 5,20 m (le manoir). On sait à quoi sert une maison à son toit et à son enseigne : chaume pour le logis et le grenier, tuiles rousses pour la taverne, bardeaux pour l'atelier, vert d'eau pour le passeur, gris fer pour la forge, ardoise bleue pour la chapelle et le manoir. Les murs, eux, disent le pays : colombages en plaine, enduit clair sur la côte, moellons en montagne, planches en forêt.
- **Une pièce ouverte** montre son mur du fond en entier ; les autres sont coupés au ras du plancher, d'un trait d'encre. Un meuble se dessine dans les quatre sens où une pièce peut s'ouvrir.
- **Rien n'est parfaitement droit ni répété** : planches, pierres et chaume varient avec `sort(x, y, n)`, qui rend toujours le même nombre au même endroit. Ce rendu ne touche jamais à `alea` ni à `verbe`.
- Le volume ne dépasse pas l'emprise du plan au sol, et n'y ajoute aucun obstacle : ce qui a l'air de barrer le passage doit le barrer dans le jeu.

## Les couleurs des choses

- La terre et l'herbe se posent **par grands aplats calmes**, trois ou quatre tons, puis quelques marques à la main : touffes, cailloux, fleurs. L'œil doit pouvoir s'y reposer.
- **Le mois se voit** (`saison.rs`) : vergers en fleur au printemps, blé qui lève, mûrit et tombe, pommes en septembre, feuilles rousses, branches nues, neige.
- Les habits sont ceux du rendu simple, un peu passés (`teinte()` dans `gens.rs`).
- **Ce que le don a abîmé est froid** : verre bleu nuit, veines vert pâle, éclats qui luisent en plein jour. C'est la seule lumière froide qui vienne du sol, et la neige n'y tient pas.
- Pas de blanc pur ni de noir pur. Le linge, l'os et la neige sont teintés, l'ombre est bleue ou prune.
- Le rouge vif est réservé au sang, au feu et au blessé qui vient d'être touché.

## La lumière

- Le soleil passe par le sud, bas et doré matin et soir, crème à midi. La lune est bleue et vient de l'est. Les ombres sont franches et tournent avec l'heure ; de grands nuages passent.
- **Le soir, le soleil quitte le sol, puis les murs, et les toits en dernier** ; à l'aube, il les touche d'abord. L'ombre est déjà bleue quand les toits flambent encore : l'œil y perd les couleurs avant que le ciel ne s'éteigne (`oeil`, dans `mod.rs`).
- Trois lumières, trois couleurs : le soleil, le ciel, la terre qui renvoie. C'est leur écart qui fait bleuir les ombres (`JOURNEE`, dans `mod.rs`, heure par heure).
- **Le chaud est humain, le froid est au ciel.** Torches, fenêtres, lanternes et foyers sont orange ; l'ombre, la nuit et la brume sont bleues. La nuit, l'herbe tourne au sarcelle, et les couleurs ne reviennent que là où il y a une lampe. Entre l'or et le bleu, on passe par le gris, jamais par le mauve ni le kaki.
- Une lampe fixe est cuite d'avance dans une carte du lieu (`lueurs.rs`), et ses murs l'arrêtent. Ce qui bouge en brûlant, torche portée ou toit en feu, a une vraie lampe (`PointLight`). Rien n'a l'air de luire sans éclairer autour.
- Les gens s'éclairent comme un dessin : quatre tons, la lumière toujours en haut à gauche, quelle que soit l'heure.
- La nuit doit rester lisible : on voit où l'on marche, on voit les gens mieux que le reste, avec leur teint, et les lampes attirent l'œil.
- Le brouillard boit la couleur avant la lumière, d'une seule teinte, d'acier le jour et bleue la nuit ; toits et cimes en sortent, et chaque lampe y fait un halo d'or. Sous la pluie, tout fonce, et l'eau reste dans les creux des chemins.
- Quand on est dans une pièce, le dehors s'éteint et bleuit. Sans connaissance, il ne reste qu'un rond couleur de sang séché autour du corps. Au-delà du plan, le pays continue douze mètres, puis s'enfonce dans la nuit.
- Un contour sombre sépare une chose de ce qui est loin derrière, une arête éclairée marque les coins proches, et les gens sont cernés d'une ombre de leur propre couleur. Tout cela vient d'`ecran.wesl` : on ne le peint pas.

## Le mouvement

- Il va **par à-coups**, comme une animation dessinée : 7 à 12 images par seconde pour le vent, l'eau, la fumée et les flammes, 16 directions pour les gens. La vue, elle, glisse.
- Un coup a un avant et un après : on se ramasse, on part, on reste au bout de son geste, on revient. Celui qui le prend recule du côté où on le pousse ; celui qui tombe tombe de plus en plus vite. Tout vient de `poids.rs`, pour les deux rendus, et rien n'en retourne au moteur.
- Le vent couche l'herbe, le blé et les feuilles, plus fort sous la pluie et la tempête. Le bois et la pierre ne bougent pas.
- La fumée se déchire en vieillissant ; elle ne pâlit pas.
- **Les petites vies** (`volee.rs`) : papillons, moineaux, vols de passage, feuilles qui tombent, canards, chauves-souris. Elles n'existent que dans ce rendu, parce qu'elles ne comptent pour rien. On n'y met donc aucune bête qu'on pourrait vouloir chasser, vendre ou soigner : le joueur s'y tromperait.

## L'opacité ne sert pas à voir au travers

C'est la règle la plus facile à casser. Le quatrième nombre d'une couleur (`Teinte`) commande la matière :

| Valeur | Effet |
|---|---|
| moins de 1 | ploie au vent, d'autant plus que c'est petit |
| 1 | rien de spécial |
| 1,5 | fenêtre vue du dedans : le jour la remplit |
| 1,9 | trait d'encre, que rien n'éclaire |
| 2,6 | vitrail : s'allume quand la nuit tombe |
| 3,4 | vitre : sombre et reflétant le ciel de jour, allumée la nuit |
| 3,9 | lanterne : s'allume quand la nuit tombe |
| plus de 4 | feu : brille toujours |

L'opacité du petit tableau, elle, porte la **hauteur**, plus un mètre ; vingt de plus pour les gens ; -1 pour le fleuve, -2 pour une flaque. Contours, reflets et brume en dépendent. Ce qui ne doit pas la changer a sa matière à part (`Atelier`, dans `mod.rs`) : `fumee`, `ombre`, et `air` pour ce qui vole.

Pour montrer quelqu'un derrière un toit ou un arbre, `matiere.wesl` déchire ce qui le cache, et ne mêle rien.

## L'interface

- Elle est du même dessin que l'image : la police (`police.rs`), les cadres de bronze, les pancartes et la carte sur parchemin sont faits de gros pixels, posés sur la même grille. Les couleurs des panneaux sont opaques.
- **Les mots restent ceux du rendu simple.** Ses textes continuent de vivre, cachés, et `interface.rs` en affiche le double. Une phrase ne s'écrit donc jamais ici.
- Les touches sont en or. Une lettre nouvelle s'ajoute dans `LETTRES` : un test vérifie que tout ce que le jeu écrit y est.
- Rien ne cache celui qu'on mène : au comptoir, la scène remonte au-dessus du panneau.

## Ce qu'on ne fait pas

- Importer un modèle, une texture ou une image toute faite.
- Flou, dégradé lisse, tramage, contour noir uniforme, reflet de plastique, néon, couleurs de bonbon.
- Du pixel plus fin ou plus gros à un endroit de l'image, textes compris.
- Une flèche, une icône ou un halo qui guide le joueur. Le jeu est brut, l'image aussi.
- Une règle de jeu. Ce rendu lit l'état et ne décide de rien.

## Ajouter quelque chose

**Toute chose visible se dessine dans les deux rendus.** Le rendu simple est la référence : il décide de ce qui est là, où, et de ce que cela fait. Le rendu pixel le double. Seul ce qui n'a aucun effet, fumées ou petites vies, peut n'être que dans le second.

1. Dessiner la chose dans le rendu simple, avec son composant.
2. La doubler ici, là où elle a sa place :

| Ce que c'est | Fichier |
|---|---|
| le sol peint, les rives | `terre.rs`, `decor.rs` |
| une maison, ce qui s'entasse contre ses murs | `batiments.rs` |
| une pièce, un meuble | `interieurs.rs` |
| un rempart, un pont | `ouvrages.rs` |
| ce qui pousse, les pierres | `flore.rs`, avec le mois dans `saison.rs` |
| un endroit perdu, hors des routes | `merveilles.rs` |
| ce qui s'installe pour un temps : bateau, siège, foire, tente | `passages.rs` |
| quelqu'un, une bête | `gens.rs`, `visages.rs` |
| ce qui arrive et repart : flèche, sang, feu | `effets.rs` |
| une lampe fixe | `lueurs.rs` |
| un écran | `interface.rs`, `parchemin.rs` pour la carte |

3. Si elle dépasse du sol et se clique, vérifier qu'on la vise à l'endroit où on la voit (`Relief`, dans `src/commandes.rs`, et `dimensions()`, dans `batiments.rs`, pour ce qui a une emprise).
4. La photographier, de jour, de nuit et par mauvais temps, puis **regarder** les images :

```sh
cd jeu
cargo run -- --rendu pixel --photo /tmp/jour.png --heure 15 --mois 7
cargo run -- --rendu pixel --photo /tmp/nuit.png --heure 22 --mois 7
cargo run -- --rendu pixel --photo /tmp/hiver.png --heure 17 --mois 1
cargo run -- --rendu simple --photo /tmp/simple.png --heure 15 --mois 7
```

`--cadre 60,60,2` regarde la case 60,60 deux fois plus près, `--nu` enlève les panneaux, `--page sac` ouvre une page, `--apres 15` attend quinze secondes, `--reprendre` part d'une partie sans rien y écrire.

On reconnaît la chose en une seconde, sans son nom ? Elle a l'air du même pays que les maisons d'à côté ? On la voit encore la nuit ? Le rendu simple n'a pas bougé ? Alors elle est finie.
