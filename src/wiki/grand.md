# Les grands mondes

Dans un royaume de mille personnes, on suit chacun. Ici, on en suit des millions. Personne n'est une moyenne : chaque mort d'une bataille avait un nom, un métier, une mère, et tous descendent des quelques centaines de gens qui ont débarqué un matin.
Le grand monde suit [les règles organiques](crate::wiki::organique) du petit : un village ne se soulève que si un voisin a faim (« se taire »), un village qui doute de l'impôt cesse de payer et garde son grain, le refus gagnant de proche en proche par les chemins (« obéir »), et à chaque famine, peste ou crue on cherche quelqu'un à pendre — le mage, le riche, celui qu'on n'aimait déjà pas, parfois le seigneur (« un coupable »). On juge une maison d'après celles qui lui sont attachées (« par les siens »), celui qui a fait du mal finit par en vouloir à sa victime (« se donner raison »), et deux voisins qui convoitent la même terre cessent d'être amis — une ville libre prend exemple sur une voisine qui prospère (« vouloir pareil »).
Ils ne sont pas arrivés sur une terre vide : avant eux, un autre peuple y a marché, son monde s'est éteint des années ou des siècles avant le débarquement, et il en reste des ruines.
La page à part « La terre d'avant » raconte ce que la chronique sait de ce peuple et de sa chute, sans prétendre restituer toute sa civilisation ; les noms qu'elle prête aux ruines ne sont pas un savoir retrouvé chez les arrivants.

```sh
cargo run --release -- creer --graine 1
```

Le terminal donne une adresse. En l'ouvrant tout de suite, on voit le monde naître : la terre sort de l'eau, l'eau la creuse, l'herbe pousse, puis la nuit tombe et chaque ville est une lumière. Rien n'est joué d'avance, la page montre ce que la machine vient de calculer.

| `--taille` | Étendue | Au bout de mille ans | Temps | Mémoire | Disque |
|---|---|---|---|---|---|
| `royaume` (par défaut) | 768 km sur 512 | 1,1 million de vivants, 15 millions de vies | 3 min 11 | 1,3 Go | 0,37 Go |
| `continent` | 2 048 km sur 1 280 | 3,6 millions de vivants, 31 millions de vies | 10 min 47 | 3,3 Go | 0,74 Go |
| `monde` | 4 096 km sur 2 304 | 5,4 millions de vivants, 37 millions de vies | 20 min 29 | 5,8 Go | 0,96 Go |
| `auto` | la plus grande que la machine porte, lue dans /proc/meminfo et df | | | | |
| `LARGEURxHAUTEUR` | des kilomètres, sans plafond (ex. `16384x9216`) | | | | |
| `village` | | l'autre moteur : mille personnes, dans une page à garder | 10 s | | |

Mesuré sur 24 cœurs (la boucle d'un an n'en occupe qu'un et un quart ; le reste aide à dresser la carte). Avec moins, c'est plus long, mais c'est le même monde : la taille change avec la machine, jamais l'histoire.

- **Ce que `auto` demande** : 60 % de la mémoire libre (`MemAvailable`) et 80 % du disque libre. Ce qu'il faut prévoir suit la racine de la surface : 216 Mo + 1 837 kilooctets par racine de point en mémoire (majorés de 40 %), 120 Mo + 330 000 octets par racine de point sur le disque (majorés de 15 %) — la droite qui passe au plus près des trois mesures du tableau (royaume 1 315 Mo et 366 Mo, continent 3 280 Mo et 744 Mo, monde 5 823 Mo et 959 Mo).

- **Le rythme** : `--rythme R` dit combien d'années du monde passent par seconde réelle quand on ouvre le monde (défaut : 1). Il se garde avec le monde et la page le suit.

- **Arrêter et reprendre** : le monde se garde en chemin, dans `monde-1-royaume`. La même commande reprend où il en était, et `--annees 2000` prolonge un monde déjà fini.
- **Revenir plus tard** : `cargo run --release -- explorer monde-1-royaume`.

# Regarder

La carte va du continent jusqu'à la rue : molette pour s'approcher, glisser pour bouger. Dans une ville, chaque maison abrite une vraie famille de l'année affichée ; on clique sur une porte, ou sur quelqu'un qui passe.

- **Le film** : « Regarder les mille ans », sur la page d'accueil. Quinze minutes, vues par une seule famille, de mère en fils, depuis le bateau. Prendre la carte en main l'arrête.
- **Le feuilleton** raconte une génération à la fois, depuis le débarquement. Chaque épisode montre sur la carte une journée, ce qui l'a provoquée et ce qui en a découlé. « Tous les épisodes » ouvre le sommaire. Si tu reviens avec le même navigateur à la même adresse, l'accueil te propose de reprendre au dernier épisode lu.
- **La frise**, en bas : les vivants au fil du temps, et les malheurs. Espace lit et met en pause, `+` et `-` changent la vitesse, les flèches avancent d'un an (de dix avec Maj), `/` cherche un nom, `0` montre tout.
- **La page de n'importe qui** : ses parents, ses enfants, ce qui lui est arrivé, de quoi on est mort. La recherche lit le registre entier.
- **La terre d'avant** : une page à part, au sommaire de l'accueil. Elle donne le nom que la chronique prête au peuple d'avant le débarquement,
  date la chute de son monde en années avant l'arrivée des bateaux, et liste les sites qu'on voit encore — ruines, enceintes, tombeaux, voies.
  Elle ne prétend pas connaître toute cette civilisation. Ni âme ni événement n'y naît : les arrivants découvrent des ruines dont ils ne connaissent pas les noms.
- **Rejouer une bataille** : dans le vrai pré, homme par homme. On peut en suivre un.
- **Marcher avec l'armée** : la fiche d'un soldat ou d'un membre de la suite propose son voyage.
  La scène suit son `Aid` sur les vraies routes, avec toutes les entrées, les sorties et les armes enregistrées — jamais un échantillon.
  La place dans la colonne est reconstituée pour le dessin, et le texte le dit. Les mondes écrits avant la forme 6 n'ont pas ce journal ; on ne leur invente pas un passé.
- **Vivre la catastrophe** : la fiche de quiconque vivait là quand le feu, l'eau ou la terre ont frappé propose de revivre ce jour-là.
  La page pose la rue à cette date et le malheur se déchaîne autour de ceux qui y étaient — le feu gagne de toit en toit, l'eau monte, la terre tremble.
- **La nouvelle qui court** : après une bataille, qui le sait déjà, et qui met encore une assiette de trop.
- **Effacer un jour** : « Et si ce n'était pas arrivé ? » Le monde entier se refait sans lui, et se pose à côté du premier.
- **Les mondes empilés** : sur l'accueil, ce bouton liste les mondes autour de celui-ci — ceux qu'on a refaits sans un jour, rangés dans `.monde/sans-NUMÉRO`, et les autres dossiers de mondes gardés à côté. Chacun y dit sa graine, ses ans, ses vivants et ce qu'il pèse ; un monde refait se rouvre d'un clic, en quelques secondes. Le serveur les ouvre un par un, et n'en garde qu'un en mémoire à la fois.
- **Le concours des mondes** : le bouton d'à côté classe ces mondes sur les mêmes chiffres — vivants, nés, batailles, guerres, plus grande ville — et dit qui gagne chaque ligne, et le concours.
- **Ce qu'on en croit** : la carte telle qu'on se la raconte dans un village, sur un parchemin posé sur la vraie.
- **Ce qui couve** : les frontières où l'on s'en veut, bien avant que cela brûle.
- **Descendre, traduire puis regarder** : `cargo run --release -- descendre monde-1-royaume Montfaucon --an 500 --sortie /tmp/montfaucon.chr` exporte un lieu réel — sa rue, ses familles, leurs vies.
  `cargo run --release -- traduire /tmp/montfaucon.chr --maximum 40` le transforme en un petit `Monde` valide, sans écrire de partie.
  C'est un monde d'accueil borné : seuls des foyers entiers sont injectés, et le plan physique, l'or et les maisons nobles du grand monde ne sont pas copiés.
  Dans `jeu/`, `cargo run --release -- --instantane /tmp/montfaucon.chr --rendu pixel` relit le fichier et l'ouvre en spectateur, sans écrire de partie. Le plan affiché reste celui, technique, dérivé du petit `Monde`.

# Emporter la chronique

```sh
cargo run --release -- raconter monde-1-royaume
```

Dans Obsidian, ouvre le dossier `monde-1-royaume-chronique`, puis **Accueil.md**. Le coffre contient le feuilleton entier, les personnes, lieux et journées qui y sont cités, les tables et une sélection de leurs fiches. Les noms sans fiche restent en texte. La recherche de la carte donne accès au registre entier.

Le coffre se lit même après l'arrêt de Chronique. Tu peux y écrire. Pour garder aussi une édition plus tardive du même monde, donne un autre nom avec `--sortie chronique-prolongee`. La commande refuse de remplacer un dossier existant.

L'affiche se tire aussi seule, pour imprimer ou pour garder :

```sh
cargo run --release -- affiche monde-1-royaume
```

Cela écrit `monde-1-royaume-affiche.svg`, une feuille A2 qui se suffit à elle-même : la carte y est une image, tout le reste est du texte.
On y trouve le titre et les comptes du monde, la carte de la fin avec les noms des villes et une croix pour chaque site de la terre d'avant,
la courbe des habitants, quelques épisodes du feuilleton, et ceux qui vivent encore.
Le bouton « Ouvrir l'affiche à imprimer » de l'accueil la sert pareil dans le navigateur, et le coffre Obsidian l'emporte avec lui (`Affiche.svg`).

# Incarner : jouer dans le grand monde

Depuis la version 0.45, on peut posséder une âme du grand monde et y agir directement — sans export, sans traduction, sans monde d'accueil appauvri.

```sh
cargo run --release -- incarner --graine 1 --taille royaume --annees 50
```

Le terminal vous demande qui vous êtes. Vous possédez une âme adulte du monde, avec son nom, son métier, sa famille, ses liens. Chaque ordre que vous donnez modifie le `Terre` réel et s'inscrit dans son registre comme un événement, avec ses causes.

## Les commandes

| Commande | Effet | Événement inscrit |
|---|---|---|
| `regarder` | Voir qui partage le lieu | — |
| `parler #Aid` | Parler à quelqu'un | `Querelle` |
| `aller N` | Prendre le N-ième chemin voisin | `Fondation` |
| `attendre` | Laisser passer un an | — (le monde avance) |
| `travailler` | Exercer son métier | `Chantier` |
| `manger` | Prendre sa ration au grenier | — |
| `epouser #Aid` | Prendre pour conjoint | `Noces` |
| `fonder` | Quitter avec des siens et bâtir un hameau, dont on devient chef | `Fondation` |
| `devenir` | Se faire chef du lieu où l'on vit (fief vacant ou terre libre) | `Titre` |
| `impot N` | Fixer l'impôt de sa terre (4 à 24 parts sur cent) | — (le monde l'ajuste ensuite chaque an) |
| `nommer #Aid` | Donner un village de sa terre en fief à quelqu'un du lieu | `Hommage` |
| `batir` | Lever un pan de muraille autour du siège, payé sur l'or du fief | `Rempart` (au premier mur de 40) |
| `combattre #Aid` | En venir aux mains | `Querelle` |
| `enfanter` | Mettre au monde un enfant avec son conjoint | — (une vie au registre) |
| `sauvegarde F` | Garder la session dans le fichier F | — |
| `image F` | Écrire le lieu où l'on vit dans un instantané que le jeu ouvre | — |
| `aide` | Rappeler les commandes | — |
| `quitter` | Sortir (le monde continue sans vous) | — |

`enfanter` réplique pour une action individuelle la règle de `Lieu::passer_l_an()` : le ventre selon l'âge de la mère,
multiplié par ce que l'assiette du lieu permet, le risque du berceau, et les couches (neuf fois sur mille). Les dés sont
ceux du monde, à la date courante, sur l'étoile de la mère : à date égale le même tirage, une année de plus un autre.
La mère est l'âme possédée si c'est une femme, sinon sa conjointe, et le conjoint doit être dans le lieu. Comme dans le
grand monde, une naissance ne fait pas d'événement : elle inscrit une vie au registre, et les parents comptent l'enfant.

`devenir` installe chef sur le lieu où l'on vit : un fief vacant attend quelqu'un, ou la terre est libre et le fief naît avec vous.
`regarder` dit ensuite ce que vous tenez (titre, gens sur ses terres, impôt et murs du siège). Le titre suit la fortune du lieu (`couronnes`) ; à votre
mort, le message nomme qui vous succède à sa tête (`heriter`).

Gouverner depuis l'incarnation : `impot N` fixe l'impôt de votre terre entre 4 et 24 parts sur cent (la demande est bornée, le message
dit ce qui a été demandé) ; au-dessus de douze, les villages doutent et gardent leur grain. Le monde continue ensuite chaque année :
l'impôt dérive vers ce que vaut le maître (`fixer_l_impot`) et les murs du siège montent (`batir_les_murs`). `nommer #Aid` donne le
plus gros village de votre terre hors du siège à quelqu'un du même lieu, adulte et sans terre : il vous jure foi (`Hommage`), s'installe
au village avec les siens et le tient sous votre main. `batir` lève un pan de muraille autour de votre siège, payé sur l'or de la bourse
du fief (douze pièces, plus cher à mesure que le mur monte) : il faut cinq cents âmes au siège, et que les murs n'aient pas déjà atteint
la hauteur que le titre et les gens demandent.

`image F` écrit le lieu où vous vivez, au dernier jour complet, dans l'instantané `.chr` que `jeu --instantane F --rendu pixel`
ouvre (et où `--qui '#Aid'` vous fait jouer) : mêmes maisons, rues, foyers, âges et morts de l'année que `chronique descendre`.

## Sauvegarder et reprendre

```sh
# En cours de partie :
> sauvegarde ma-partie.sav

# Plus tard, pour reprendre :
cargo run --release -- incarner --reprendre ma-partie.sav
```

La session garde la graine du monde, l'âme possédée, les ordres donnés et la date. À la reprise, le monde est reconstruit
à l'identique depuis la graine, avancé jusqu'à la date où l'âme a été possédée, puis les ordres sont rejoués **dans
l'ordre** : chaque `attendre` y fait passer un an, comme à l'original. Si le rejeu n'arrive pas à la date sauvée, la
session est refusée au lieu de rendre un monde faux. `--graine`, `--taille`, `--annees` et `--qui` n'ont pas de sens
avec `--reprendre` : c'est la session qui les porte.

## Ce qui est fait, et ce qui reste

- **Rendu graphique** : `image F` écrit le lieu où l'on vit dans un instantané que `jeu --instantane F --rendu pixel` ouvre déjà ; essayé par `image_ecrit_un_instantane_que_le_jeu_sait_relire`. Et `jeu --grand --graine 4 --annees 30` possède une âme du grand monde et ouvre son lieu dans les deux rendus, sans fichier intermédiaire (essai `ouvrir_le_lieu_donne_une_bulle_jouable`). Ce qui reste : jouer les ordres du terminal dans le jeu lui-même, et dessiner la carte continue du grand monde (le rendu attend encore un `Monde` à grille 120×120).
- **Direction** : `devenir` s'installe chef d'un fief vacant ou d'une terre libre, `fonder` crée un hameau dont on est chef ; le titre suit les gens (`couronnes`), `regarder` dit ce que l'on tient (titre, gens, impôt, murs), et à la mort succède `heriter`. Gouverner depuis l'incarnation : `impot N` fixe l'impôt entre 4 et 24 parts sur cent, `nommer #Aid` donne le plus gros village hors du siège en fief à quelqu'un du lieu (`Hommage`, souveraineté du suzerain), `batir` lève un pan de muraille du siège sur l'or du fief (`Rempart` au premier mur de 40). Essais `devenir_chef_donne_un_fief_et_un_titre`, `impot_se_fixe_et_se_borne`, `nommer_donne_un_village_en_fief`, `batir_leve_les_murs_du_siege`, `une_session_avec_impot_se_rejoue_pareille`. Ce qui reste : que le jeu propose aussi ces ordres (le terminal les connaît, la boucle du jeu pas encore).
- **Temps réel** : `Incarnation::temps_reel(secondes)` traduit le temps réel en mois du monde selon `Terre.rythme`, garde le reste (`reste_mois`) et fait passer l'année quand le compte y est — vingt tics de 50 ms font un an à un an par seconde réelle. Essai `temps_reel_avance_par_sous_pas`. La boucle du jeu l'appelle : en `--grand`, le tic fixe de `jeu/` (vingt par seconde) fait vivre le grand monde par `Coffre::grand_temps_reel(1/20)` — rien en pause, au menu, sur une page ou derrière le rideau ; le mot de l'année s'affiche en avis, et si l'âme possédée n'a pas survécu à l'an, le mot le dit et le grand monde cesse de vivre. Essai dans `jeu/` : `le_grand_monde_avance_au_temps_reel_de_la_boucle`. Ce qui reste : resynchroniser la bulle à chaque année écoulée du grand monde.
- **La remontée** : `jeu --grand` garde le grand monde ouvert à côté de la bulle — l'[`Incarnation`](crate::incarnation::Incarnation) le possède et le fait vivre en temps réel, le [`Pont`](crate::retour::Pont) en fait remonter les actes ; ce qui arrive dans la bulle entre au registre (`Pont::remonter(&mut Terre, &[Evenement])`) d'un passage à l'autre, cause comprise, et le curseur `depuis` évite de compter deux fois. Chaque événement est inscrit, refusé (genre sans équivalent) ou dit sans acteur — jamais deviné. Essais `le_pont_remonte_seulement_ce_qui_est_nouveau`, `les_causes_suivent_d_une_remontee_a_l_autre` et, dans `jeu/`, `le_grand_monde_remonte_les_actes_joues_au_registre`. Ce qui reste : resynchroniser la bulle à chaque année écoulée du grand monde.

Le code est dans [`src/incarnation.rs`](crate::incarnation). Les fondations du pont bidirectionnel sont dans [`src/correspondance.rs`](crate::correspondance) (table `Aid ↔ Pid` persistante) et [`src/retour.rs`](crate::retour) (événements du petit monde vers le grand registre).

# Ce qui n'est pas là

On entre dans le jeu pour y vivre un lieu du grand monde par `jeu --grand` (fenêtre éphémère : le grand monde n'est pas gardé sur disque), ou par une image (`image F`) que [le jeu](crate::wiki::jouer) ouvre dans le petit monde. Et la page web ne vit que tant que le programme tourne : rien ne quitte ta machine.
