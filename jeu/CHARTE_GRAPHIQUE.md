# Charte graphique du rendu pixel

À lire avant d'ajouter ou de changer quoi que ce soit qui se voit avec `--rendu pixel`. Elle dit à quoi ressemble Chronique, pour que ce qu'on y ajoute dans un an ait l'air d'y avoir toujours été. Le code est dans [src/pixel/](src/pixel/). Si un choix d'ici doit changer, on le change ici et dans le code, dans le même commit. Une partie se vérifie toute seule : voir « Ce qui la fait tenir ».

## L'intention

Un monde médiéval rude, peint comme un tableau : de la terre, du bois, du chaume, de la pierre, et la lumière chaude des hommes au milieu. Les couleurs sont pleines, jamais criardes ; ce qui brille est rare, et veut dire quelque chose (un feu, une fenêtre habitée, de l'or, le don).

Le code **modèle les masses en volume**, **peint les surfaces au pixel près**, rend le tout **tout petit**, puis l'agrandit sans flou. Ce qui vit est peint, pas modelé. Pas de fichier 3D, pas d'image importée. Un pan de mur, une porte, un visage se dessinent en toutes lettres dans le code, un caractère par pixel.

## Les chiffres

| Quoi | Valeur | Où |
|---|---|---|
| Inclinaison de la vue, jamais tournée | un mètre de sol fait 0,6 m vers le fond, un mètre de haut 0,8 m vers le haut | `SOL`, `HAUT`, `mesure.rs` |
| Hauteur de l'image avant agrandissement, au zoom de départ | environ 400 lignes | `LIGNES`, `mesure.rs` |
| Une case | 16 gros pixels, à tous les zooms : le sol peint tombe toujours juste sur l'écran | `CASE_EN_PIXELS`, `mesure.rs` |
| Un gros pixel, à l'écran | un nombre entier de pixels : la molette va par crans | `gros()`, `Crans`, `mesure.rs` |
| Un gros pixel, en mètres | `PX` en largeur, `PY` sur un mur, `PZ` par terre | `mesure.rs` |
| Un adulte | 36 gros pixels de haut, la tête 11 de large | `corps.rs`, `visages.rs` |
| Palette | 128 teintes en 14 rampes, les mêmes à toute heure | `PALETTE`, `palette.rs` |
| Niveau de l'eau | 0,35 m sous le sol ; elle affleure au marais et en crue | `EAU` et `CRUE`, `decor.rs` ; `ecran.wesl` |
| Autour du plan | 10 m de pays peints ; la vue déborde de 8 m sur les côtés, 14 m en haut et en bas | `AILLEURS`, `terre.rs` ; `AU_BORD`, `mod.rs` |
| Unité | 1 = un mètre = une case du plan | partout |

La projection est orthographique : rien ne rapetisse au loin. La vue se cale sur la grille des gros pixels, comptée du coin de la fenêtre ; elle ne la quitte que le temps de glisser. Le nord est en haut, x va vers l'est, y monte, z va vers le sud, donc vers nous. On ne voit que deux côtés des choses, leur dessus et leur face sud : c'est là que va le détail.

## La palette

Tout finit dans l'une de ces teintes, **sans tramage**, panneaux et carte compris : le vernis (`vernis.rs`), dernière passe avant la fenêtre, y ramène ce qui n'y est pas. `palette.rs` cherche d'abord la rampe, puis le ton : une couleur qui s'assombrit descend sa rampe, ou glisse vers la voisine. Chaque rampe va du froid de l'ombre au chaud de la lumière. Le mauve ne se donne qu'à ce qui l'est franchement : sinon, tout ce qu'une lampe touche la nuit rosirait par plaques.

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

Une matière s'écrit avec `rvb()`, au milieu d'une rampe. Entre deux rampes, elle hésite, et l'image se couvre de courbes de niveau. Pour la même raison, une lumière ou une tache varie **par paliers** (`paliers()`, `step()`), jamais en fondu. Ce qui s'éteint quand même peu à peu, les coins de l'image ou le bord du pays, se déchire d'abord avec `bruit()` : sinon la palette y trace un grand cercle bien net.

Changer une teinte change toutes les images : on ne le fait que pour réparer un défaut vu, et on reprend les photos de contrôle plus bas.

## Les formes

- Tout se construit avec `Glaise`. Les masses : `boite`, `fut`, `boule`, `pans`. Les dessins : `motif` (des lignes de caractères) et `dessin` (une couleur par pixel), posés sur un pan qui nous fait face ; `nappe` pour ce qui est à plat.
- Une grande surface prend une **peau** (`g.en(Peau::Chaume)`) : `matiere.wesl` la peint pixel par pixel, rang par rang. Une surface unie de plus d'un mètre a l'air d'un oubli.
- Un détail plus fin qu'un gros pixel ne se voit pas : on le grossit ou on l'enlève. Une épée est trop large, un œil fait deux pixels : c'est voulu. De loin, ce qui ne tient plus dans un pixel se simplifie au lieu de grésiller, comme le blé.
- **Les gens et les bêtes** sont des images : une par pose et par direction, peinte à la première fois qu'on la voit (`corps.rs`, `visages.rs`, `betail.rs`, avec les pinceaux de `toile.rs`), et toujours posée sur la grille. On ne tourne pas une image, on ne l'étire pas : on en peint une autre.
- **Les gens** sont trapus, la tête grosse : deux yeux, un nez, du rouge aux joues des jeunes, pas de bouche. On les reconnaît à la silhouette, à l'habit et à la coiffe. Un enfant est le même, en plus petit.
- **Un noble** porte une robe ou une cape et un mince cercle d'or, un garde le fer et la couleur de sa maison, un paysan le chapeau de paille l'été, le bonnet l'hiver. Seule une lame qui a un nom porte de l'or.
- **Les bâtiments** ont des murs de 3,20 m (le logis) à 5,20 m (le manoir). On sait à quoi sert une maison à son toit et à son enseigne : chaume pour le logis et le grenier, tuiles rousses pour la taverne, bardeaux pour l'atelier, vert d'eau pour le passeur, gris fer pour la forge, ardoise bleue pour la chapelle et le manoir. Les murs, eux, disent le pays : colombages en plaine, enduit clair sur la côte, moellons en montagne, planches en forêt.
- **Une pièce ouverte** montre son mur du fond en entier ; les autres sont coupés au ras du plancher, d'un trait d'encre. Un meuble se dessine dans les quatre sens où une pièce peut s'ouvrir.
- **Rien n'est parfaitement droit ni répété** : planches, pierres et chaume varient avec `sort(x, y, n)`, qui rend toujours le même nombre au même endroit. Ce rendu ne touche jamais à `alea` ni à `verbe`.
- **Une boule lisse n'est jamais du foin ni un sac** : on la prend pour un rocher, un melon, une citrouille. La paille se monte en jupes de brins (`flore::jupe`, `foin`) ; un sac a un col noué, ou s'ouvre sur son grain (`batiments::sac`).
- **Chaque chose s'abîme selon sa matière** : une lame casse en travers, une dalle se soulève entière, un mur descend par assises et ses angles tiennent les derniers. Une tache ronde a l'air d'un trou dans l'image.
- **Ce qui n'a plus de toit est à ciel ouvert** (`a_ciel_ouvert()`, dans `src/ciel.rs`) : dans une ruine, un hameau désert ou une maison brûlée, le soleil entre, il pleut, et l'herbe prend par les joints. Un incendie laisse l'âtre debout, des poteaux noirs, de la cendre et un rond d'herbe roussie.
- Le volume ne dépasse pas l'emprise du plan au sol, et n'y ajoute aucun obstacle : ce qui a l'air de barrer le passage doit le barrer dans le jeu.

## Les couleurs des choses

- La terre et l'herbe se posent **par grands aplats calmes**, trois ou quatre tons, puis quelques marques à la main : touffes, cailloux, fleurs. L'œil doit pouvoir s'y reposer.
- **Le mois se voit** (`saison.rs`) : vergers en fleur au printemps, blé qui lève, mûrit et tombe, pommes en septembre, feuilles rousses, branches nues, neige. En avril et en novembre, un chêne est nu par le bas et garde ses bouquets en haut (`Clairseme`).
- **L'eau dit d'où elle vient** : claire et bordée d'écume au fleuve, verte entre les mottes du marais, brune dans les rues en crue. On y entre jusqu'au mollet, et ce qui la touche ne s'y dédouble pas.
- Les habits sont ceux du rendu simple, un peu passés (`teinte()` dans `gens.rs`).
- **Ce que le don a abîmé est froid** : verre noir et bleu nuit, éclats qui luisent en plein jour. Il s'est fendu d'un coup, en étoile, et chaque éclat rend le ciel un peu de travers ; les bêtes blêmes n'y ont pas de reflet. La neige n'y tient pas.
- Pas de blanc pur ni de noir pur. Le linge, l'os et la neige sont teintés, l'ombre est bleue ou prune.
- Le rouge vif est réservé au sang, au feu et au blessé qui vient d'être touché.

## La lumière

- Le soleil passe par le sud, bas et doré matin et soir, crème à midi. La lune est bleue et vient de l'est. Les ombres sont franches et tournent avec l'heure ; de grands nuages passent.
- **Le soir, le soleil quitte le sol, puis les murs, et les toits en dernier** ; à l'aube, il les touche d'abord. L'ombre est déjà bleue quand les toits flambent encore : l'œil y perd les couleurs avant que le ciel ne s'éteigne (`oeil`, dans `mod.rs`).
- Trois lumières, trois couleurs : le soleil, le ciel, la terre qui renvoie. C'est leur écart qui fait bleuir les ombres (`JOURNEE`, dans `mod.rs`, heure par heure).
- **Le chaud est humain, le froid est au ciel.** Torches, fenêtres, lanternes et foyers sont orange ; l'ombre, la nuit et la brume sont bleues. La nuit, l'herbe et les feuilles tournent au sarcelle, même rousses, et les couleurs ne reviennent que là où il y a une lampe. Entre l'or et le bleu, on passe par le gris, jamais par le mauve ni le kaki.
- Une lampe fixe est cuite d'avance dans une carte du lieu (`lueurs.rs`), et ses murs l'arrêtent. Ce qui bouge en brûlant, torche portée ou toit en feu, a une vraie lampe (`PointLight`). Rien n'a l'air de luire sans éclairer autour. Le rond d'une lampe se défait dans l'herbe, vu de dehors comme de dedans : jamais de bord au compas. Sur la neige, une lampe reste de l'or : la nuit recule devant elle au lieu de griser.
- **Le bleu se méfie du soleil** : sous l'or du soir et sous un ciel bas, l'ardoise et le drap bleu grisent, sinon ils tourneraient au mauve.
- **La peau reste de la peau** : sous la neige et la pluie, le ciel bleuit tout, sauf les gens. Grise, une tête passe pour de la pierre, et l'on ne lit plus qui est là. Le drap bleu, lui, garde le bleu du ciel : une maison ne change pas de couleur avec le temps.
- Les gens s'éclairent comme un dessin : quatre tons, la lumière toujours en haut à gauche, quelle que soit l'heure.
- La nuit doit rester lisible : on voit où l'on marche, on voit les gens mieux que le reste, avec leur teint, et les lampes attirent l'œil.
- Le brouillard boit la couleur avant la lumière, d'une seule teinte, d'acier le jour et bleue la nuit ; il va par bancs, on voit clair autour de soi, toits et cimes en sortent, et chaque lampe y fait un halo d'or. Dans la tempête, c'est la neige qui file au ras du sol. Sous la pluie, tout fonce, et l'eau reste dans les creux des chemins. Quel que soit le temps, la nuit est bleue.
- Quand on est dans une pièce, le dehors s'éteint et bleuit. Sans connaissance, il ne reste qu'un rond couleur de sang séché autour du corps. Au-delà du plan, le pays continue, mais ce ne sont plus que des formes bleues qui s'enfoncent dans la nuit.
- Un contour sombre sépare une chose de ce qui est loin derrière, une arête éclairée marque les coins proches, et les gens sont cernés d'une ombre de leur propre couleur. Tout cela vient d'`ecran.wesl` : on ne le peint pas.

## Le mouvement

- Il va **par à-coups**, comme une animation dessinée : 7 à 12 images par seconde pour le vent, l'eau, la fumée et les flammes, 16 directions pour les gens. La vue, elle, glisse.
- Un coup a un avant et un après : on se ramasse, on part, on reste au bout de son geste, on revient. Celui qui le prend recule du côté où on le pousse ; celui qui tombe tombe de plus en plus vite. Tout vient de `poids.rs`, pour les deux rendus, et rien n'en retourne au moteur.
- Le vent couche l'herbe, le blé et les feuilles, plus fort sous la pluie et la tempête. Le bois et la pierre ne bougent pas.
- **Un bateau tient au fleuve** (`mer.rs`) : il en suit le milieu, vire avec lui, ouvre l'eau devant lui, et couche ses rames en arrivant. Il ne passe ni sur une berge ni à travers un pont, et il s'en va comme il est venu, au lieu de disparaître.
- La fumée se déchire en vieillissant ; elle ne pâlit pas.
- **Rien ne se montre à moitié bâti** (`rideau.rs`) : on bâtit un lieu derrière le rideau, puis l'image sort de la nuit, les lampes d'abord. Seule la neige tombe et fond sous nos yeux.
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

L'opacité du petit tableau, elle, porte la **hauteur**, plus un mètre ; vingt de plus pour les gens et les bêtes, quarante pour les blêmes ; -1 pour le fleuve, -2 pour une flaque, un marais ou une crue, de -3 à -11 pour le verre, un nombre par façon de pencher. Contours, reflets et brume en dépendent. Ce qui ne doit pas la changer a sa matière à part (`Atelier`, dans `mod.rs`) : `fumee`, `ombre`, et `air` pour ce qui vole.

**On ne perd jamais de vue celui qu'on mène.** `Masque`, dans `mod.rs`, sait d'après les volumes eux-mêmes où l'on est caché ; là, `matiere.wesl` déchire ce qui le couvre, et ne mêle rien. Les troncs restent debout : ce qui les couvre a la peau `Ecorce`.

## L'interface

- Elle est du même dessin que l'image : la police (`police.rs`), les cadres de bronze, les pancartes et la carte sur parchemin sont faits de gros pixels, posés sur la même grille (`poser()`, `vernis.rs`). Les couleurs des panneaux sont opaques, et s'écrivent avec `ton()`, qui refuse de compiler une couleur étrangère à la palette : le vernis en choisirait une à notre place, et le bronze virerait au kaki.
- **Les mots restent ceux du rendu simple.** Ses textes continuent de vivre, cachés, et `interface.rs` en affiche le double. Une phrase ne s'écrit donc jamais ici.
- Les touches sont en or. Une lettre nouvelle s'ajoute dans `LETTRES` : un test vérifie que tout ce que le jeu écrit y est. Un titre prend les mêmes lettres, doublées puis arrondies (`ttf(true)`).
- Deux noms ne se couvrent jamais : celui qui n'a pas la place laisse un petit losange aux couleurs de son camp.
- Rien ne cache celui qu'on mène : au comptoir, la scène remonte au-dessus du panneau.
- L'écran de départ (`frontispice.rs`) ne montre que le jeu : cinq vues prises dedans, où les fumées, les lampes, l'eau et la neige bougent encore, et celui dont on prendrait la vie, peint comme il sera.

## Ce qu'on ne fait pas

- Importer un modèle, une texture ou une image toute faite. Les seules images du dépôt sont des vues du jeu, celles de l'écran de départ.
- Flou, dégradé lisse, tramage, contour noir uniforme, reflet de plastique, néon, couleurs de bonbon.
- Du pixel plus fin ou plus gros à un endroit de l'image, textes compris.
- Une flèche, une icône ou un halo qui guide le joueur. Le jeu est brut, l'image aussi.
- Une règle de jeu. Ce rendu lit l'état et ne décide de rien.

## Ce qui la fait tenir

Une règle tient d'autant mieux qu'on n'a pas à y penser. Du plus sûr au moins sûr :

| Règle | Ce qui la garde |
|---|---|
| Aucune couleur hors de la palette à l'écran | le vernis, par construction ; `le_vernis_ne_se_trompe_pas` ; chaque photo |
| Les encres de l'interface sont choisies, pas corrigées | `ton()`, à la compilation ; `les_encres_sont_de_la_palette` |
| Un gros pixel fait un nombre entier de pixels, à toute taille de fenêtre et à tout zoom | prouvé : `un_gros_pixel_est_un_compte_rond`, `le_zoom_s_arrete_sur_un_compte_rond` |
| La vue, les gens et les panneaux tombent sur la grille | prouvé : `la_vue_tombe_sur_la_grille`, `ce_qui_se_pose_tombe_sur_la_grille` ; `les_panneaux_tombent_sur_la_grille` ; chaque photo, si la vue est à l'arrêt |
| Le mouvement va par à-coups, on se tourne de seize côtés | prouvé : `le_mouvement_va_par_a_coups`, `on_se_tourne_de_seize_cotes` |
| Plus de lumière ne rend jamais les gens plus sombres | prouvé : `plus_de_jour_ne_rend_jamais_plus_sombre` |
| Le hasard de l'image est à elle, et reste dans ses listes | prouvé : `le_sort_reste_dans_sa_liste` ; `les_encres_sont_de_la_palette` |
| Les rampes montent ; les chiffres et les teintes d'ici sont ceux du code | `les_rampes_montent`, `la_charte_dit_vrai` |
| On clique où l'on voit, et l'on sait qui est caché | `on_vise_ce_qu_on_voit`, `on_vise_une_tete`, `on_sait_qui_est_cache` |
| **Tout le reste** : les formes, la lumière, le calme des aplats, la beauté | l'œil, sur les photos |

Une preuve vaut pour toutes les valeurs à la fois, un essai pour celles qu'il essaie, une photo pour elle-même. Les preuves portent sur les calculs de `mesure.rs`, pas sur la carte graphique : c'est la photo qui dit si l'écran les suit. [Kani](https://model-checking.github.io/kani/) les refait en moins d'une minute ; les relancer après avoir touché à `mesure.rs` :

```sh
cargo install --locked kani-verifier && cargo kani setup   # une seule fois
cd jeu
kani src/pixel/mesure.rs --output-format terse -j --target-dir /tmp/kani
```

Une règle nouvelle qui se mesure prend sa ligne ici ; on ne remplace pas l'œil par une moyenne.

## Ajouter quelque chose

**Toute chose visible se dessine dans les deux rendus.** Le rendu simple est la référence : il décide de ce qui est là, où, et de ce que cela fait. Le rendu pixel le double. Seul ce qui n'a aucun effet, fumées ou petites vies, peut n'être que dans le second.

1. Dessiner la chose dans le rendu simple, avec son composant.
2. La doubler ici, là où elle a sa place :

| Ce que c'est | Fichier |
|---|---|
| le sol peint, les rives | `terre.rs`, `decor.rs` |
| une maison, ce qui s'entasse contre ses murs | `batiments.rs` |
| une pièce, un meuble | `interieurs.rs` |
| ce qui entoure une maison : potager, bois, linge, étals | `cour.rs`, d'après `src/basse_cour.rs` |
| une ruine, ce qui reste d'un incendie | `interieurs.rs`, le sol dans `terre.rs` |
| un rempart, des pieux, un pont, un ponton, un chantier | `ouvrages.rs` |
| ce qui pousse, les pierres | `flore.rs`, avec le mois dans `saison.rs` |
| un endroit perdu, hors des routes | `merveilles.rs` |
| ce qui s'installe pour un temps : bateau, siège, foire, tente | `passages.rs` |
| quelqu'un | `corps.rs` pour l'habit et la pose, `visages.rs` pour la tête ; `gens.rs` dit qui montre quoi |
| une bête | `betail.rs` |
| ce qui arrive et repart : flèche, sang, feu | `effets.rs` |
| une lampe fixe | `lueurs.rs` |
| un écran | `interface.rs`, `parchemin.rs` pour la carte, `frontispice.rs` pour l'écran de départ |

3. Si elle dépasse du sol et se clique, vérifier qu'on la vise à l'endroit où on la voit (`Relief`, dans `src/commandes.rs`, et `dimensions()`, dans `batiments.rs`, pour ce qui a une emprise).
4. La photographier, de jour, de nuit et par mauvais temps, puis **regarder** les images. La photo contrôle elle-même sa palette et sa grille, et échoue si la charte est enfreinte ; elle ne sait pas si c'est beau :

```sh
cd jeu
cargo run -- --rendu pixel --photo /tmp/jour.png --heure 15 --mois 7
cargo run -- --rendu pixel --photo /tmp/nuit.png --heure 22 --mois 7
cargo run -- --rendu pixel --photo /tmp/hiver.png --heure 17 --mois 1
cargo run -- --rendu simple --photo /tmp/simple.png --heure 15 --mois 7
cargo test planche -- --ignored
```

`--cadre 60,60,2` regarde la case 60,60 deux fois plus près, `--nu` enlève les panneaux, `--page sac` ouvre une page (`--page accueil`, l'écran de départ), `--apres 15` attend quinze secondes après le lever du rideau, `--reprendre` part d'une partie sans rien y écrire. La dernière commande peint toutes les poses et toutes les bêtes côte à côte, dans le dossier temporaire.

On reconnaît la chose en une seconde, sans son nom ? Elle a l'air du même pays que les maisons d'à côté ? On la voit encore la nuit ? Le rendu simple n'a pas bougé ? Alors elle est finie.

## Refaire les vues de l'écran de départ

Quand le rendu change assez pour qu'elles ne lui ressemblent plus. ImageMagick les range dans leur propre palette, sans y toucher. Si les mondes ont changé, choisir d'autres lieux, et reprendre leurs légendes dans `frontispice.rs`.

```sh
cd jeu
vue() { cargo run -- --fond --photo "/tmp/$1.png" "${@:2}" && convert "/tmp/$1.png" "PNG8:assets/accueil/$1.png"; }
vue soir --graine 1 --annees 50 --lieu Vieux-Moulin --heure 18 --mois 9 --cadre 50,50,0.5
vue nuit --graine 1 --annees 50 --lieu Mirecendre --heure 21 --mois 6 --cadre 52,54.0625,0.5
vue neige --graine 1 --annees 50 --lieu Noirmont --heure 20 --mois 1 --cadre 46,57.916667,0.5
vue aube --graine 2 --annees 50 --lieu Grandlande --heure 6 --mois 5 --cadre 50,47.916667,0.5
vue jour --graine 1 --annees 50 --lieu Hautecombe --heure 11 --mois 6 --cadre 50,75.9375,0.5
```
