# Les grands mondes

Dans un royaume de mille personnes, on suit chacun. Ici, on en suit des millions. Personne n'est une moyenne : chaque mort d'une bataille avait un nom, un métier, une mère, et tous descendent des quelques centaines de gens qui ont débarqué un matin.
Ils ne sont pas arrivés sur une terre vide : avant eux, un autre peuple y a marché, son monde s'est éteint des années ou des siècles avant le débarquement, et il en reste des ruines.
La page à part « La terre d'avant » raconte ce que la chronique sait de ce peuple et de sa chute, sans prétendre restituer toute sa civilisation ; les noms qu'elle prête aux ruines ne sont pas un savoir retrouvé chez les arrivants.

```sh
cargo run --release -- creer --graine 1
```

Le terminal donne une adresse. En l'ouvrant tout de suite, on voit le monde naître : la terre sort de l'eau, l'eau la creuse, l'herbe pousse, puis la nuit tombe et chaque ville est une lumière. Rien n'est joué d'avance, la page montre ce que la machine vient de calculer.

| `--taille` | Étendue | Au bout de mille ans | Temps | Mémoire | Disque |
|---|---|---|---|---|---|
| `royaume` (par défaut) | 768 km sur 512 | 1,1 million de vivants, 16 millions de vies | 50 s | 1,2 Go | 0,3 Go |
| `continent` | 2 048 km sur 1 280 | 4,6 millions de vivants, 40 millions de vies | 2 min 15 | 3 Go | 0,8 Go |
| `monde` | 4 096 km sur 2 304 | selon la graine | | | |
| `village` | | l'autre moteur : mille personnes, dans une page à garder | 10 s | | |

Mesuré sur 24 cœurs. Avec moins, c'est plus long, mais c'est le même monde.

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

# Ce qui n'est pas là

On ne joue pas dans un grand monde : pour cela, il y a [le jeu](crate::wiki::jouer). Et la page ne vit que tant que le programme tourne : rien ne quitte ta machine.
