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
| `--sortie CHEMIN` | où écrire ; le programme refuse d'écraser un dossier existant |
| `--recits N` | affiche N récits dans le terminal |
| `--sans-fichiers` | simule sans rien écrire |

## Faire vivre le monde en direct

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
- **Changer de version** : un monde vivant ne se reprend qu'avec la version du programme qui l'a créé, car d'autres règles donneraient une autre histoire. Le programme refuse alors sans rien toucher.

## Entrer dans le monde (prototype)

```sh
cd jeu
cargo run -- --graine 10
```

Des villages vus de dessus, où tu es un inconnu parmi de vrais habitants. La première compilation prend quelques minutes, à cause du moteur graphique Bevy. Sous Debian ou Ubuntu, il lui faut `libudev-dev`, `libwayland-dev` et `libxkbcommon-dev`.

| Commande | Effet |
|---|---|
| clic droit | aller, ou parler à quelqu'un |
| clic gauche | regarder quelqu'un |
| `ZQSD` ou flèches, molette | déplacer la vue, zoomer ; `C` revient sur toi |
| `F` | attaquer la personne visée, ou l'achever si elle est à terre |
| `K` | détrousser la personne visée |
| `R` | proposer à quelqu'un de te suivre ; `Tab` dirige chacun des tiens tour à tour, `H` leur dit d'attendre ou de suivre |
| `P` | payer ce qu'on exige de toi |
| clic droit sur un bâtiment | y entrer, et voir ce qui s'y propose ; les chiffres choisissent. Dedans, sur un coffre : l'ouvrir |
| `V` | louer tes bras au champ le plus proche |
| `T` | laisser passer une année ; elle s'arrête si quelqu'un vient te trouver |
| `B`, `E` | panser (toi, si tu ne vises personne), fouiller quelqu'un à terre ; `E` sur l'un des tiens l'équipe avec ton butin |
| `J` | appeler le don, si tu le portes |
| `N` | bâtir là où tu te tiens : un hameau ou un camp au bord d'une route, puis tout le reste |
| `G`, `Y`, `X` | se mettre en garde, garder l'arc au dos, tout arrêter |
| `M`, `L`, `F1` | la carte du royaume, le récit de ta vie, toutes les touches |
| Espace, `1` `2` `3` | pause, vitesse |

**Survivre.** Il faut manger chaque jour, sinon tes forces s'en vont et tu finis par terre. La taverne nourrit et loge, la forge et l'atelier vendent armes et protections et rachètent ton butin, la chapelle soigne et donne du pain à qui n'a rien. Les champs paient selon la saison : de quoi vivre, pas de quoi s'équiper. Pour cela, il y a les primes de la taverne contre les brigands des routes.

**Apprendre.** Forge, soins, champs, discrétion : on progresse en le faisant, ou en payant une journée auprès de quelqu'un qui sait. Un bon forgeron tire une épée de deux ballots de fer, un bon soigneur remet la bande sur pied plus vite, un bon paysan gagne mieux et fait mieux rendre son hameau, et une porte cède sans bruit à qui a l'habitude. Tes compagnons ont leurs savoirs, et les mettent à ton service.

**Se battre.** Chaque membre se blesse à part : on lâche prise, on boite, on rampe, on perd son sang. S'effondrer n'est pas mourir, sauf si personne n'arrête le sang ou si quelqu'un te hait assez pour finir. Tu arrives sans arme et sans savoir te battre ; tu progresses en prenant des coups. La famille, les amis et les chevaliers viennent en aide à ceux que tu frappes, et la chronique s'en souvient. Un membre frappé une fois de trop est perdu pour de bon, à moins de t'en faire tailler un de bois ou de fer. Après ta mort, `R` te fait reprendre la vie d'un compagnon présent, d'un héritier, ou d'un autre inconnu dans le même monde.

**Perdre.** Celui qui te met à terre décide de la suite. Le seigneur te jette au cachot, des brigands t'emmènent, ou quelqu'un de bon te porte chez lui. Paie, purge ta peine, évade-toi, ou défie leur chef.

**Ce qui revient te chercher.** Un parent de ta victime peut mettre des années à se préparer, puis se présenter devant toi. Quelqu'un que tu as sauvé peut refaire la route pour te remercier. Des brigands, de vrais habitants des villages voisins, viennent prendre des bourses, la tienne ou celle des autres : paie, bats-toi, ou défends quelqu'un qui s'en souviendra.

**La route.** Marche jusqu'au bout d'un chemin pour partir vers le village voisin. Entre les deux, il y a une route à traverser à pied : des voyageurs, des brigands en embuscade, parfois un blessé que tu peux sauver ou laisser. Fuir ne suffit pas toujours, car celui qui te court après te suit. Un compagnon à terre que tu abandonnes s'en souvient, s'il survit.

**Sous les toits.** Le toit se lève sur la pièce où tu entres. À la taverne, on s'attable, on boit, et parfois on se bat. La nuit, les portes se ferment et les gens dorment : force-en une, va jusqu'au coffre, et prie pour que personne ne se réveille. Au cachot, il y a une grille, un geôlier, et une porte au bout de la salle.

**Le commerce.** Les marchands et les ateliers achètent et vendent grain, sel, fer, drap et fourrures. Le prix dépend du pays, de la distance, des guerres, des pestes et de ce qui reste vraiment dans les greniers ; trop vendre au même endroit le fait tomber. On porte peu sur le dos, une mule porte douze ballots, mais elle ralentit et se voit de loin. Battu, tu perds tout. Du grain vendu à un village affamé le nourrit pour de bon, et il s'en souvient.

**Hors la loi.** `K` exige la bourse de quelqu'un : il paie, ou il se bat. Chaque crime dont on t'accuse fait monter le prix de ta tête. Dès lors, des gardes te reconnaissent, et de vrais habitants prennent la route pour toucher la somme. Au bord d'une route, `N` plante un camp à couvert : tu y enterres ton or, tu y fais venir des brigands, tu t'y terres le temps qu'on t'oublie. Pour en finir, paie au manoir ou purge ta peine.

**Les affaires des autres.** Parle aux gens. Ils te confient des lettres, des vengeances et des noms de meurtriers, et tout cela est vrai dans la chronique. Tu peux tenir parole, prévenir l'autre camp, vendre ton silence ou dénoncer au manoir. Là, tu peux aussi servir une maison et finir chevalier. Ou souffler sur la colère d'un village, jusqu'à la révolte.

**Le don.** Quelques habitants du royaume le portent, et le cachent. Il brûle, referme les plaies, rend un bras perdu ou tue une terre, et chaque fois il prend des années de vie et un peu de raison. À bout, une nuit de folie peut emporter quelqu'un. Qui te voit faire le dira : on te craindra, et un dévot finira par te dénoncer. Tu peux chercher un mage pour qu'il te soigne ou t'apprenne à te tenir, le livrer au seigneur, ou naître avec le don en reprenant la vie d'un héritier.

**La guerre.** Au service d'une maison en guerre, tu peux rejoindre sa ligne avec ta bande. En face, ce sont de vrais nobles, de vrais chevaliers et des paysans levés dans les villages. Rien n'est joué d'avance : la ligne qui casse perd, les morts sont morts, et la guerre suit. Vaincu, tu risques le cachot ennemi ; parti avant la fin, tu es un déserteur.

**Le ciel.** Il pleut, le brouillard cache les brigands autant que toi, et l'hiver la neige ferme des villages entiers. Dehors sans manteau, le froid te prend les jambes, puis la vie : marche, trouve un toit ou reste près des tiens. Un manteau s'achète à l'atelier, ou se coud avec une fourrure.

**La peste.** Des croix à la chaux sur les portes, des rues vides, parfois une charrette en travers de la route. Tu peux veiller les malades, laisser du pain sur le seuil, payer pour sortir ou attendre la nuit. Tu peux aussi l'attraper : un lit et du pain te sauvent souvent, marcher te tue, et le prochain village saura qui l'a amenée.

**Les bêtes.** Loups et ours rôdent autour des bois ; l'hiver, les loups viennent gratter aux portes. Clic droit ou `F` pour marcher dessus, puis encore pour dépecer : de quoi manger, et une peau à vendre. Celles qui ont trop tué portent un nom, et leur tête vaut de l'or.

**Tirer de loin.** L'arc se vend à l'atelier, l'arbalète à la forge ; on y revient aussi remplir le carquois. Un mur arrête une flèche, un arbre la gêne, et à trois pas il faut se battre autrement. Un cerf ne se rattrape pas à pied : blesse-le, puis suis le sang. Les bois sont au seigneur, et ses gardes ont des yeux.

**Les lieux perdus.** À l'écart de certaines routes, des murs : le fort d'une maison qui a perdu sa terre, le tertre d'un tué à la guerre, la tombe d'un mage. On y lit une vie, on y prend une lame qui a un nom ou un anneau qui coûte des années, et l'on n'y est pas toujours seul.

**Les lames qui ont un nom.** On en trouve dans les ruines, un maître forgeron en fait sur commande, et l'on peut finir par forger la sienne. Elle frappe plus fort, garde le compte de ses morts et de ses maîtres, et les tiens en héritent. Mais une famille s'en souvient aussi : on viendra peut-être te la réclamer. Rends-la, vends-la, ou bats-toi.

**Une bande.** Jusqu'à quatre compagnons te suivent, par dette ou contre de l'or. Ils se battent avec toi et vous pansent, mais il faut les nourrir. Chacun a ses amis, ses rancunes et une famille qui t'en voudra s'il meurt : à toi de trancher leurs disputes et de décider si leurs vieux comptes sont les tiens. Parle à l'un d'eux pour lui confier une tâche, une fois pour toutes : monter la garde et siffler quand on vient, chasser de quoi nourrir tout le monde, forger avec ton fer, soigner, louer ses bras. Si tu as une maison, il peut aussi la tenir pendant que tu voyages. À plusieurs, on peut escorter un marchand.

**Un chez-toi.** Une maison à vendre s'achète, puis des champs qui paient à la moisson. Tu peux plaire à quelqu'un, l'épouser, avoir des enfants. La vieillesse finit par venir ; ton héritier garde le toit et les terres, et on attend ses dix-huit ans s'il le faut. `L` raconte chaque vie jouée : ses faits marquants, ce qui l'a finie, et ce qui en est né.

**Un hameau.** Au bord d'une route entre deux villages, soixante pièces suffisent pour planter un piquet. Tu poses chaque bâtiment où tu veux, tu y travailles avec `V`, et tes habitants avancent sans toi. Offre un toit à ceux que tu croises, ils viendront avec les leurs. Un champ demande deux paires de bras ; le grain en trop, la taverne et les ateliers remplissent la caisse, dont une part te revient à la moisson. Le hameau est un vrai lieu de la chronique : le seigneur voisin y prend l'impôt, la famine et les guerres y passent, on s'y marie, et sans palissade on le pille. Il reste à ton héritier.

**Tenir tête.** Chez toi, tu peux cesser de payer l'impôt. Le seigneur prévient, puis envoie des hommes avec des torches. Confie la garde de la route à tes habitants : la forge les arme, l'atelier les protège. Si l'assaut passe, on te pille, des toits brûlent et tu plies. Repousse-le deux fois, et le hameau ne doit plus rien à personne.

Une journée dure dix minutes et vaut un mois : chaque nuit, la chronique avance partout ailleurs. `--annees` règle l'âge du monde à ton arrivée, `--lieu Orval` choisit le village.

**Sauvegardes.** La partie s'enregistre toutes les dix secondes et en quittant, sans rien faire. `cargo run` reprend la dernière partie ; `F9` ouvre la liste.

| Pour | Touche | Ou au lancement |
|---|---|---|
| recommencer, sans perdre l'ancienne partie | `F9` puis `N` | `--nouvelle` |
| sauver tout de suite | `F5` | |
| couper ou remettre la sauvegarde automatique | `F8` | `--sans-auto`, pour une fois |
| exporter | `F6`, dans le sous-dossier `exports` | `--exporter ma-vie.partie` |
| importer | déposer le fichier dans le dossier que montre `F9` | `--importer ma-vie.partie` |

Pour lire une partie dans Obsidian, avec sa carte et le récit de tes vies, depuis la racine du projet : `cargo run --release -- raconter ma-vie.partie`. La partie n'est que lue.

Le fichier ne contient que tes ordres : le jeu rejoue tout à la reprise, soit une dizaine de secondes pour cent journées. Une partie ne se reprend donc qu'avec les règles qui l'ont vue naître ; sinon, le jeu la refuse sans y toucher.

## Voir la carte

- **En direct** : la carte animée du mode vivant, ci-dessus.
- **Une histoire entière, dans un seul fichier** : l'observatoire, ci-dessous.
- **Dans Obsidian** : une carte simple en haut de `Accueil.md`.

Chaque maison porte la même couleur partout.

### L'observatoire

```sh
cargo run --release -- observer --graine 10
xdg-open observatoire-10.html
```

La même carte, dans une page à garder ou à partager. Les territoires changent de couleur, les batailles s'allument, et le temps défile dans les deux sens.

- **Suivre quelqu'un** : clique sur un point de la carte ou sur un nom, ou cherche-le. Le panneau raconte sa vie jusqu'à la date affichée.
- **Comprendre** : clique sur un événement pour le lire et remonter à ses causes.
- **Se déplacer** : molette pour zoomer, glisser pour bouger. Espace met en pause, `N` et `P` sautent au grand événement suivant ou précédent.

`--annees`, `--population` et `--sortie` fonctionnent aussi. Relancer la commande remplace la page.

## Ce qui produit les histoires

- **Croyances.** Chacun agit selon ce qu'il croit. Un deuil cherche un coupable et se trompe parfois ; les rumeurs passent de bouche à oreille et se déforment.
- **Mémoire.** Un affront pèse des décennies, et les enfants héritent des rancunes de leurs parents.
- **Causes.** Chaque événement garde ce qui l'a provoqué. Les récits sont retrouvés après coup en remontant ces liens.
- **Rareté.** Le blé, l'or et les terres sont limités. Une mauvaise récolte peut finir en guerre.
- **Politique.** Le Haut-Siège nomme, taxe et tranche les disputes, et chaque décision fait un déçu. La vengeance passe d'abord par la justice, l'or ou l'humiliation ; le meurtre demande beaucoup de haine et peu de scrupules.
- **Réputation.** À force d'actes publics, on devient le Juste, la Parjure, le Lâche… Ce nom suit quelqu'un toute sa vie et change la façon dont les autres le traitent. Seuls des actes contraires l'effacent.
- **Amitiés et rivalités.** Un ami apaise une rancune, plaide au procès ou sent venir le piège. Des rivaux s'affrontent sans se tuer, et finissent par s'estimer ou par s'en vouloir.
- **Projets.** Reprendre une terre perdue, marier son enfant au Haut-Siège, venger un parent, bâtir un pont : trois étapes, des années, des échecs. Un ami aide, un rival sabote, et un héritier peut reprendre.
- **Petites gens.** Ils apprennent un métier, achètent un champ, vendent là où le prix est haut, se battent et volent. Leur tête est mise à prix, on les jette au cachot ou ils prennent le maquis. D'autres fondent un hameau, le bâtissent et refusent un jour l'impôt. Tout ce que le jeu te permet, ils peuvent le faire sans toi.
- **Compagnies.** Des gens sans terre partent ensemble sur les routes : l'un chasse, l'autre soigne ou monte la garde. Ils nourrissent un village affamé, entrent là où l'on meurt de la peste, délogent des brigands, se fâchent, et posent un jour leurs sacs.
- **Bêtes.** Une meute tue, se fait un nom, et finit au bout d'une battue, souvent menée par quelqu'un qu'elle a endeuillé.
- **Chasse.** Ceux des bois se taillent un arc, braconnent et nourrissent leurs voisins les années maigres. Un seigneur pardonne, un autre fait un exemple. Et l'automne, d'une chasse entre nobles, quelqu'un ne revient pas toujours par accident.
- **Lieux perdus.** Guerres et deuils laissent des ruines au bord des routes. Des audacieux y cherchent de l'or, certains y restent, et les lames qu'on en rapporte passent de père en fille. Un hameau que tous ont quitté perd ses toits.
- **Reliques.** Une lame est forgée, héritée, volée, réclamée, vendue, perdue sous un champ, retrouvée. La page Reliques raconte chacune, maître par maître.
- **Peste.** Elle dure des mois et prend les gens un par un. On veille les siens ou on les laisse, on fuit et on l'emporte avec soi, le seigneur barre les routes ou ouvre ses coffres. Personne n'oublie ce que chacun a fait cette année-là.
- **Hiver.** Des villages restent coupés du monde jusqu'au dégel, le grain y monte, on meurt de froid sur les cols ou on ouvre sa porte à un inconnu.
- **Départs.** Faute de conjoint chez soi, on épouse quelqu'un du village voisin. Les jeunes sans attache gagnent les villages qui se vident, et les familles séparées s'écrivent.
- **Fiançailles arrangées.** Deux maisons promettent leurs héritiers encore enfants, contre une dot. Les noces n'ont lieu qu'à l'âge adulte : d'ici là, une mort, une guerre, une meilleure offre ou un refus peut tout défaire.
- **Otages.** Après une défaite, un enfant grandit chez le vainqueur. Il en revient attaché, ou plein de haine.
- **Magie.** Il faut deux allèles pour que le don s'éveille : il saute donc des générations. Chaque sort coûte des années de vie ou de la raison.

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

## Modifier le programme

`cargo test --release` vérifie les lois du monde : aucun mort n'agit, l'or ne vient que des mines, aucun lien n'est cassé, une même graine redonne le même monde. L'architecture et les règles à respecter sont dans [CLAUDE.md](CLAUDE.md).
