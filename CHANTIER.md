# Le chantier gigantesque

Demande du 29/12/2026 : « Tu vas tout implémenter. À fond. » Deux règles : des commits réguliers, et ce fichier tenu à jour pour pouvoir reprendre.

**Pour reprendre** : lire « Où j'en suis », puis « Comment c'est fait ». Tout se passe sur la branche `gigantesque`, dans la copie de travail `../chronique-gigantesque`. Rien n'entre dans `main` et rien ne part sur GitHub sans l'accord de l'utilisateur. La branche `organique` est à une autre session : ne pas y toucher. Fusionnée dans `main` le 30/12/2026 (v0.43.2) puis le 31/12/2026 (v0.44.0) avec l'accord de l'utilisateur : `main` a maintenant les grands mondes, les 93 idées et la section « Dedans » complète.

**Réconciliation** : `origin/main` est fusionné dans `gigantesque` pour récupérer le petit moteur organique et la version 0.43.2.
Son apport porte `REGLES` de 46 à 47 ; ce n'est pas un changement du futur format de session.
Les personnes importées reçoivent leur `sceau` de leur `Etoile` du grand monde, jamais de leur numéro d'inscription.

## Chantier « Full world organic — scalable selon le matériel » (1er janvier 2027)

Suite du chantier gigantesque, dans un autre arbre de travail. La demande du 1er janvier : un monde entier organique, qui grossit avec la machine sans plafond, sans jamais que le matériel change l'histoire.

Ce que l'utilisateur a arrêté (sept questions, sept réponses) :

- **Base** : étendre le grand monde (`src/grand`) en y portant les règles organiques du petit (`src/sim`, `wiki/organique.md`) ; le petit moteur reste tel quel.
- **Échelle** : la taille du monde suit la machine (`--taille auto`, lue dans `/proc/meminfo` et `df`, paliers sans plafond : `32768x18432` et plus). La durée d'une partie, elle, ne change pas avec la machine : c'est l'utilisateur qui dit, au départ, combien une seconde réelle vaut d'années du monde (`--rythme R`).
- **Déterminisme** : même graine et même taille donnent le même monde, quel que soit le nombre de cœurs. Le matériel choisit la taille, jamais l'histoire.
- **Technologies** : tout est autorisé, mais tout reste en Rust ; la bibliothèque standard suffit pour la simulation.
- **Surface** : la CLI et la simulation, la page web, les essais, les lois, `./verifier` et ce fichier.
- **Livraison** : commits réguliers sur la branche, puis envoi et fusion dans `main` à la fin. Faite le 1er janvier 2027 : `./verifier` vert sur 22ac88c, envoyé et fusionné dans `origin/main`.

Fait dans ce chantier :

- [x] `Taille` n'est plus une liste de trois tailles mais un couple largeur×hauteur en km : les trois noms restent (`royaume` 768×512, `continent` 2 048×1 280, `monde` 4 096×2 304), au-delà `LARGEURxHAUTEUR` (ex. `16384x9216`), et `auto` prend la plus grande que la machine porte. Les sites qui dépendaient des tailles fixes (relief, climat, eaux, lacs, sites, failles, volcans) suivent.
- [x] Le rythme est choisi à la naissance (`--rythme`, en années du monde par seconde réelle), se garde avec le monde, et la page web s'ouvre à ce pas (`Temps.vitesse`).
- [x] Format de garde 7 (taille en deux `u32` et rythme) ; les formes 4, 5 et 6 se relisent encore.
- [x] `examples/mesures.rs` : ce que pèse un grand monde gardé (vivants, vies, temps, mémoire, disque).

- [x] Les règles organiques portées dans le grand monde : **se taire** (une émeute attend qu'un voisin affamé soit déjà debout, `villes.rs`) et **obéir** (un village qui doute de l'impôt, ou qui voit son voisin refuser, cesse de payer et garde son grain, `fiefs.rs`). Mesuré sur le royaume 1, mille ans : 11 émeutes avant, 4 après, 1 166 796 vivants avant, 1 072 662 après, les lois tiennent (`lois : tout tient`).
- [x] Les tailles libres n'usent ni de `powf` ni de `log2` (refusés par clippy, ils dépendent de la machine) : `racine_puissance` et `log2_approche` dans `mod.rs`, par racines carrées et bits.
- [x] `--taille auto` recalibré sur trois mesures réelles de mille ans, graine 1 : royaume (768 × 512) 1 315 Mo et 366 Mo sur disque (3 min 11), continent (2 048 × 1 280) 3 280 Mo et 744 Mo (10 min 47), monde (4 096 × 2 304) 5 823 Mo et 959 Mo (20 min 29). Le besoin suit la racine de la surface, moins vite que les points : la droite au plus près donne 216 Mo + 1 837 kilooctets par racine de point en mémoire (majorée de 40 % : 1,9 / 4,5 / 8,2 Go), 120 Mo + 330 000 octets par racine en disque (majorée de 15 % : 0,55 / 1,05 / 1,8 Go). `auto` prend 60 % de `MemAvailable` et 80 % du disque libre ; sur cette machine il choisit le monde 4 096 × 2 304. Essai `une_taille_s_ecrit_et_se_relit` refait (8 Go → continent, 16 Go → monde, 128 Go → 32768×18432, 1 Go de disque → continent).
- [x] Un monde `auto` mené au bout : `creer --graine 1 --taille auto --annees 1000` choisit le monde 4 096 × 2 304 et finit en 20 min 29 : 37 439 419 vies, 5 445 910 vivants, 28 178 villes et villages, pic 5,8 Go, 917 Mo sur disque (état 639 Mo, vies 320 Mo).
- [x] **Un coupable** (`malheurs.rs`, `pestes.rs`) : à chaque famine (60 %), peste (60 %) ou crue (45 %), on montre quelqu'un du doigt dans le lieu touché — le mage, l'artisan, le marchand, l'orgueilleux, celui qu'on n'aimait déjà pas — et on le pend (`Genre::Coupable`, cause le malheur), parfois le seigneur en famine. Les dits disent pour quoi (« pour la faim », « pour la peste », « pour l'eau »), le pendu peut entrer en légende, et `mesures.rs` compte les pendus. Royaume 1, mille ans, `LOIS=1` : 1 360 pendus, 1 077 178 vivants au bout, 14,9 M de vies, 3 min 08, 1,26 Go, `lois : tout tient`.
- [x] **Par les siens**, **Se donner raison**, **Vouloir pareil** : les griefs sont directionnels (une maison en veut à une autre ; `en_vouloir` va des deux côtés, `se_donner_raison` n'ajoute que du fautif vers la victime, et seulement au-dessus de 20), `grief(a, b)` + `grief(b, a)` se lit dans les jugements, `par_les_siens` ajoute ce que valent les maisons alliées (conseils, `ouvrir_les_portes`, `liguer`) ; deux voisins qui convoitent la même terre cessent d'être amis ; une ville libre prend exemple sur une voisine libre et prospère (2000 âmes, à moins de 180 km : 7 % au lieu de 2 %, `villes.rs`). Format 8 ; la forme 7 se relit en donnant aux deux maisons la même rancune. Essais `se_donner_raison_n_a_qu_un_sens`, `on_juge_une_maison_par_les_siennes`.
- [x] Mesuré avec toutes les règles organiques, `LOIS=1`, mille ans, graine 1 : royaume 4 min 21, pic 1,28 Go, 1 280 189 vivants au bout, 15,9 M de vies ; continent 14 min 54, pic 3,0 Go, 3 526 481 vivants, 30,6 M de vies, 18 031 lieux ; monde 17 min 09, pic 3,80 Go, 4 331 705 vivants, 31,5 M de vies, 27 106 lieux (5 233 morts) ; `lois : tout tient` partout. Coupables : 1 376 au royaume, 2 601 au monde ; chartes : 5 au royaume, 29 au monde ; titres : 351 au royaume.
- [x] L'essai des étoiles (`etoiles.rs`) comparait à l'an 330, où le dernier meurtre effaçable avait vingt-cinq ans ; il compare maintenant l'an qui suit le meurtre effacé (un lieu changé sur 118) : c'est l'âge de l'écart qui compte, pas la fin du monde choisie d'avance.
- [x] Incarnation : `devenir` (chef d'un fief vacant ou d'une terre libre), `fonder` mène à un fief dont on est chef, `regarder` dit le titre, ses gens, l'impôt et les murs du siège, à la mort `heriter` nomme le successeur ; `impot N` fixe l'impôt de sa terre (borné 4 à 24 parts sur cent), `nommer #Aid` donne le plus gros village hors du siège en fief à quelqu'un du lieu (`Hommage`, il s'y installe et tient sous votre main), `batir` lève un pan de muraille du siège sur l'or du fief (`Rempart` au premier mur de 40, cinq cents âmes au moins) ; `image F` écrit le lieu où l'on vit en instantané `.chr` que `jeu --instantane` rouvre ; `temps_reel(secondes)` traduit le temps réel en mois du monde, garde le reste entre deux tics (vingt tics de 50 ms font un an à un an par seconde réelle) ; la boucle du jeu l'appelle en `--grand` (`Coffre::grand_temps_reel(1/20)` au tic fixe de 20 Hz, `avancer`). Essais `devenir_chef_donne_un_fief_et_un_titre`, `impot_se_fixe_et_se_borne`, `nommer_donne_un_village_en_fief`, `batir_leve_les_murs_du_siege`, `une_session_avec_impot_se_rejoue_pareille`, `image_ecrit_un_instantane_que_le_jeu_sait_relire`, `temps_reel_avance_par_sous_pas`.

## Où j'en suis

- [x] Copie de travail, branche, ce fichier
- [x] **1. La terre** : relief, eaux, climat, cartes
- [x] **2. Les âmes** : tout le monde existe, des premiers débarqués aux millions
- [x] **3. Les lieux** : villages, villes, vivres, routes
- [x] **4. Les trônes** : seigneurs, royaumes, empires, successions
- [x] **5. La guerre** : étincelles, levées, batailles, sièges, sacs, paix, hordes, compagnies sans solde (`bandes.rs`), gueux et croisades
- [x] **6. Les catastrophes** : la terre, le feu, l'eau, le froid, l'or et les maladies (`malheurs.rs`, `pestes.rs`)
- [x] **7. Les civilisations** : foi (`foi.rs`), savoirs (`savoirs.rs`), chantiers, villes libres, émeutes et banques (`villes.rs`)
- [x] **7 bis. Après la guerre** : armes qui changent, trois versions, le lendemain, la pierre, les os, la mémoire, les surnoms (`memoire.rs`)
- [x] **8. La folie** : `folie.rs` (hantise, creux, dragon, années volées, roi de verre, procès du mort, charrette de poisson, celui qui ne meurt pas, oubli) et `verre.rs` (mages, leur ville, dernier sort, Verre, mur)
- [x] **9. Suivre**
  - [x] garder un monde sur le disque, le rouvrir et le continuer (`garder.rs`, `annales.rs`)
  - [x] la loupe et les fiches : la page de n'importe qui, d'un lieu, d'un pays, d'une guerre, d'une bataille, d'un peuple, d'un culte,
    et seize pages à part (`loupe.rs`, `fiches.rs`, `vies.rs`, `cites.rs`, `releve.rs`, `tables.rs`)
  - [x] ce que la page reçoit pour dessiner mille ans (`vue.rs`), et de quoi lui répondre (`serveur::montrer`)
  - [x] vingt genres d'événements s'effacent pour voir le monde sans eux (`Terre::sans`, `interdits`)
  - [x] la page : carte jusqu'au mètre (relief, saisons, pays, champs, routes, armées, Verre), frise, fiches, recherche dans le registre entier (`explorer.rs`, `fond.rs`, `rendre.rs`, `chercher.rs`, `web/`)
  - [x] la rue : le plan de chaque ville, une famille derrière chaque porte, et des gens qui marchent (`traces.rs`, `rue.rs`, `foyers.rs`, `web/rue.js`, `web/gens.js`)
  - [x] la bataille rejouée : jusqu'à 78 000 hommes dans le vrai pré, qu'on suit un par un (`journee.rs`, `web/hommes.js`, `web/bataille.js`)
  - [x] les troupes de près : quatre de front sur la vraie route, leurs chariots, leurs tentes ; la horde avec ses yourtes et ses bêtes (`web/armees.js`)
  - [x] la nouvelle qui court : la nuit recule au pas d'un cavalier, pendant que des veuves mettent encore une assiette de trop (`nouvelle.rs`, `web/nouvelle.js`)
  - [x] les étoiles : un jour effacé change le monde de proche en proche, et non partout à la fois (`etoiles.rs`)
  - [x] « Et si » : l'autre monde refait en entier, posé sur le nôtre derrière un rideau, et le changement qu'on voit gagner la carte (`etsi.rs`, `ecart.rs`, `web/etsi.js`)
  - [x] la carte qu'on croit : le monde tel qu'on se le raconte dans un village, sur un parchemin qu'on déroule par-dessus le vrai (`croire.rs`, `web/parchemin.js`, `web/croire.js`)
  - [x] ce qui couve : les frontières où l'on s'en veut rougeoient, celles où l'on se bat brûlent, et chaque affaire s'écrit là où elle a tué (`couve.rs`, `web/couve.js`)
  - [x] le film : mille ans en quinze minutes, vus par une seule famille, de mère en fils (`film.rs`, `montage.rs`, `web/film.js`)
  - [x] le malheur vu dans la rue : le feu qui gagne, l'eau qui monte, la terre qui tremble (`web/malheur.js`)
  - [x] la ville assiégée : le tour de palissade, les tentes, les trébuchets qui tirent, la sape (`web/armees.js`)
  - [x] la création comme spectacle, la ligne de commande et les tailles (`creer.rs`, `naissance.rs`, `web/naissance.js`)
  - [x] le feuilleton, un épisode par génération et un signet pour y revenir (`feuilleton.rs`, `web/fiches.js`)
  - [x] le dossier Obsidian (`coffre.rs`, `rendre.rs`)
  - [x] l'affiche à imprimer (`affiche.rs`, `chronique affiche`, `/affiche.svg`)
  - [x] les mondes empilés et le concours (`mondes.rs`, `web/mondes.js`, boutons de l'accueil)
- [x] **10. Dedans** : descendre du continent jusqu'à la rue, et y jouer. Jalons, dans l'ordre :
  - [x] **lire** : `chronique descendre DOSSIER LIEU [--an N] [--sortie F]` exporte un vrai lieu — son plan (`rue.rs`), ses foyers et leurs vies (`foyers.rs`, retrouvées dans le registre) — dans un fichier versionné (`descendre.rs`, mécanique `Garde` de `garder.rs`). Rien n'est inventé : l'essai vérifie que chaque vie est celle que la loupe sait, et que le fichier se relit octet par octet.
  - [x] **traduire** : construire un `Monde` du petit moteur valide depuis un instantané, dans un monde d'accueil technique borné (personnes, familles, liens, index) — les invariants de `src/modele.rs` et `src/sim/` sont vérifiés par `lois(0)` et par l'ouverture en spectateur.
  - [x] **regarder** : `cd jeu && cargo run --release -- --instantane FICHIER --rendu pixel` ouvre le fichier en spectateur sans `--qui`, sans écrire de `.partie` ; `--maximum N` borne la traduction (120 par défaut, 500 max).
  - [x] **jouer** (idée D, à l'échelle d'un instantané) : `--instantane FICHIER --qui NOM` ou `--qui '#Aid'` choisit une personne dans tout le fichier, impose son foyer entier et joue sa vie dans le petit monde, sans `.partie`.
  - [x] idée 93 : vivre la catastrophe (90, 91, 92 et 93 sont faites).
- [x] **11. Finir** : essais, lois, wiki, `./verifier`, version

## L'idée

**Tout le monde existe.** Le grand monde ne compte pas une foule : il la vit. Chaque habitant du continent est quelqu'un, avec une mère, un père, un âge, un métier, un conjoint, un village et une mort.
Une âme tient en quelques dizaines d'octets ; on en fait vivre des millions à la fois. L'histoire commence avec quelques centaines de gens qui débarquent sur une terre où d'autres ont laissé des ruines, et tous les habitants qui suivent en descendent.
Quand une armée de vingt mille hommes se met en ligne, ce sont vingt mille personnes : celui qui tombe a une femme qui l'attend dans un village qui l'a compté au départ.

Les hécatombes, la génération creuse, les listes fausses, les villages morts n'ont alors pas besoin d'être écrits : ils arrivent.

## Comment c'est fait

Le grand monde vit dans `src/grand/`, à côté du petit (`src/sim/`), qui reste le monde qu'on joue. Bibliothèque standard seulement.

| Décision | Pourquoi |
|---|---|
| Un module à part, pas le moteur du village poussé à fond | les règles du village sont réglées pour un seul trône et mille personnes ; `organique` les change en ce moment |
| Chaque âme tire ses propres dés : graine, règle, date, **étoile** (`des.rs`, `etoiles.rs`) | plusieurs unités de calcul travaillent sans changer l'histoire, et « Et si » ne change que ce qui devait changer |
| Une passe par an et par lieu, en parallèle ; les mois et les jours seulement là où il se passe quelque chose | des millions d'âmes sur des milliers d'années en minutes |
| Les morts vont dans un registre sur disque, dans l'ordre des naissances | on peut ouvrir la vie de n'importe qui, des siècles après |
| Nombres entiers, ou opérations simples sur les flottants (`+ - * /`, racine) | même graine, même monde, sur toute machine |
| Les textes se font à la lecture : un événement garde des nombres et ses causes | des millions d'événements tiennent en mémoire |

## Les 93 idées

Les numéros sont ceux de la liste donnée à l'utilisateur. `[x]` : fait, essayé, visible.

**Un monde immense** : [x] 1 tout le monde existe (mieux que « la foule comptée ») · [x] 2 un nom pour chacun · [x] 3 vrai continent · [x] 4 dix trônes · [x] 5 vraies villes ·
[x] 6 le monde d'avant · [x] 7 les mondes s'empilent · [x] 8 climat qui bouge · [x] 9 grandes routes · [x] 10 quatre tailles · [x] 11 la création comme spectacle

**La guerre** : [x] 12 levées village par village · [x] 13 bataille homme par homme · [x] 14 gens connus dans les rangs · [x] 15 l'ordre qui n'arrive pas · [x] 16 armées qui se ratent · [x] 17 campagnes · [x] 18 sièges de deux ans · [x] 19 guerre générale · [x] 20 guerre civile · [x] 21 la horde · [x] 22 trois cents voiles · [x] 23 croisade · [x] 24 soldats sans solde · [x] 25 roi des gueux · [x] 26 les armes changent · [x] 27 le génie du siècle

**Après** : [x] 28 trois versions · [x] 29 génération creuse · [x] 30 le lendemain · [x] 31 la liste · [x] 32 prisonniers · [x] 33 villages morts · [x] 34 la pierre aux noms · [x] 35 les os parlent · [x] 36 mémoire des peuples

**Catastrophes** : [x] 37 volcan · [x] 38 tremblement de terre · [x] 39 la vague · [x] 40 grande sécheresse · [x] 41 sauterelles · [x] 42 peste par les routes · [x] 43 mort des bœufs · [x] 44 la danse · [x] 45 le lac qui souffle · [x] 46 le feu sous la ville · [x] 47 la ville de bois · [x] 48 grand hiver · [x] 49 la digue · [x] 50 le fleuve change de lit · [x] 51 l'éclipse · [x] 52 l'île · [x] 53 crise de l'or · [x] 54 dominos

**Folie** : [x] 55 la bataille qui recommence · [x] 56 le creux · [x] 57 le mage et les années des autres · [x] 58 le dragon · [x] 59 le Verre avance · [x] 60 la peste de l'oubli · [x] 61 la ville des mages · [x] 62 un dieu naît · [x] 63 la fin du monde pour mars · [x] 64 le roi de verre · [x] 65 le procès du mort · [x] 66 l'empereur au poisson · [x] 67 celui qui ne meurt pas · [x] 68 un monde peut finir

**Civilisations** : [x] 69 une ville comme une personne · [x] 70 le grand chantier · [x] 71 savoirs perdus · [x] 72 le schisme · [x] 73 la ville sans roi · [x] 74 la banque

**Suivre** : [x] 75 l'étincelle · [x] 76 et si · [x] 77 ils ne le savent pas encore · [x] 78 la carte qu'on croit · [x] 79 poudrières · [x] 80 le temps qui ralentit · [x] 81 la main cachée · [x] 82 celle qui a tout vu · [x] 83 bataille rejouée · [x] 84 carte vivante, jusqu'à la rue et aux gens · [x] 85 affiche des mille ans · [x] 86 feuilleton · [x] 87 records · [x] 88 concours des mondes · [x] 89 générique de fin

**Dedans** : [x] 90 un homme dans la ligne · [x] 91 marcher avec l'armée · [x] 92 chercher les siens · [x] 93 vivre la catastrophe

**Venues en route** : [x] A les premiers : tout le monde descend des mêmes débarqués, et on peut trouver l'ancêtre commun d'un roi et du mendiant qui l'a tué ·
[x] B les prénoms à la mode : après une victoire, un garçon sur trois porte le nom du vainqueur ·
[x] C les noms de lieux disent vrai : Champ-Rouge est là où l'on s'est battu, Montdor là où l'on a creusé ·
[x] D descendre : choisir une personne parmi des millions, et jouer sa vie dans le petit monde (preuve sur 8,2 millions de vies ; le petit monde d'accueil reste borné par `--maximum`) ·
[x] E le tas de sable : les tensions s'accumulent, et une querelle de borne peut s'arrêter au village ou prendre tout le continent

## L'année, dans l'ordre

`Terre::passer_un_an()` : en janvier on compte ce qui s'est effacé, puis chaque mois les affaires de la frontière (`etincelles.rs`) et les malheurs (`malheurs.rs`, `pestes.rs`), les hordes et les troupes sans solde (`bandes.rs`), les cultes (`foi.rs`), les folies (`folie.rs`), en février les conseils et les révoltes, de mars à novembre les campagnes (`guerre.rs`, `bataille.rs`, `melee.rs`, `siege.rs`), en septembre la moisson, les morts et les berceaux (`lieux.rs`, en parallèle), en décembre l'impôt, les serments, les titres, les noces des grands, les marchés (`fiefs.rs`, `routes.rs`), les villes (`villes.rs`), ce que la terre rend (`memoire.rs`) et les idées qui passent (`savoirs.rs`). Le Verre avance juste avant l'impôt : les terres qu'il prend retrouvent un siège le même mois. Une terre sans maître est pourvue à la fin de chaque mois.

Un pays est un arbre de fiefs : `suzerain` vers le haut, `branches` vers le bas, `tete` en cache. Les guerres opposent des têtes.

**Des batailles immenses.** `enjeu()` dit ce qui se joue : une affaire de voisins, une guerre, ou tout, et alors on lève le ban et l'arrière-ban. Les armées d'un même camp se rassemblent (`donner_rendez_vous()`, `se_joindre()`) et n'en font plus qu'une, sous plusieurs `bannieres`. Deux grandes armées se cherchent (`proie()`, `Ordre::Chercher`) au lieu de passer chacune à côté. Celui qui gagne trois guerres voit ses voisins lui apporter les clés (`ouvrir_les_portes()`) ; quand il fait peur à tout le monde, les autres se liguent (`liguer()`, `But::Abaisser`) ; quand il meurt, ses généraux se partagent la carte.
 
Une armée contient les vraies âmes, retirées de leur village ; leurs femmes portent `ATTEND`. Une bataille garde la liste de ses hommes au-delà de 1 500 : `rejouer()` la refait à l'identique.

## L'atelier

Compiler toute la bibliothèque prend une minute. Pour essayer `src/grand/` en quelques secondes, un paquet à part, jetable, qui n'inclut que `noms.rs` et `grand/` :

```toml
[package]
name = "chronique"
version = "0.0.0"
edition = "2021"
[lib]
path = "src/lib.rs"   # #[path = "…/src/noms.rs"] pub mod noms; #[path = "…/src/grand/mod.rs"] pub mod grand;
[profile.release]
incremental = true
codegen-units = 64
[[example]]
name = "terre"
path = "…/examples/terre.rs"
```

Puis `cargo run --release --example terre -- 1 royaume 1000 60`. `LOIS=1` vérifie les lois tous les cinq ans et s'arrête à la première faute ; `DITS=1` raconte les pires journées et une phrase de chaque genre ; `SONDE=1` montre l'or, les savoirs et les six plus grandes villes.

`cargo test --lib grand` (dans l'atelier, avec le même `[profile.test]` que le projet : les nombres qui débordent s'y voient). `terre` garde son monde dans `monde-GRAINE-TAILLE/` ; un exemple `vue` y lit une fiche (`vue DOSSIER p123 l4 x0`, `p?7` : quelqu'un au hasard, mais toujours le même).

## Mesures

| Monde | Années | Vies | Au bout | Temps |
|---|---|---|---|---|
| **Depuis les étoiles** | | | | |
| royaume 1 | 1 000 | 16,0 M | 1,10 M de gens, registre 201 Mo | 45 s |
| continent 1 | 1 000 | 39,5 M | 4,6 M de gens, 18 084 lieux, 8 peuples, gardé en 605 Mo | 105 s |
| **Depuis `SERRE = 2,5`** | | | | |
| royaume 1 | 1 000 | 14,8 M | 1,05 M de gens, 2 453 batailles dont 53 au-dessus de 8 000 hommes de chaque côté | 42 s |
| continent 1 | 1 000 | 36,7 M | 3,3 M de gens, état 430 Mo, registre 123 Mo | 63 s, gardé en 5,9 s, rouvert en 9 s |
| royaume 2 | 1 000 | 19,3 M | 1,33 M de gens ; an 864, la grande ligue : 36 557 contre 53 398 | 57 s |
| **monde 1 (taille maximale, après correctifs)** | 1 000 | 23,8 M | 3,80 M de gens, 24 447 lieux, 22 peuples, 111 genres, lois tenues ; plus grande bataille 29 211 contre 31 287 | 516 s (machine partagée) |
| **Avant** | | | | |
| royaume 2 | 1 000 | 11,1 M | 755 000 gens, 52 États, 1 458 batailles | 27 s (machine chargée) |
| royaume 1 | 900 | 8,3 M | 485 000 gens, 4 pestes (618 000 morts), 7 peuples | 21 s |
| royaume 6 | 1 200 | 6,7 M | 31 767 gens : le Verre a passé le mur | 16 s |
| continent 1 | 1 200 | 41,5 M | 1,9 M de gens, 8 133 lieux, 15 peuples | 102 s |
| continent 1, gardé | 1 000 | 18,7 M | 2,08 M de gens, 8 126 lieux, état 165 Mo | 38 s, gardé en 2,2 s, rouvert en 6 s |
| royaume 1, gardé | 1 000 | 11,1 M | 661 000 gens, 2 062 lieux, état 54 Mo | 22 s, gardé en 0,7 s, rouvert en 1,3 s |

Deux inconnus du continent sont cousins à treize ou vingt-trois générations (0,8 s pour le trouver) ; trente-six femmes, de mère en fille, jusqu'au bateau.

## La page

`Explorateur` (`explorer.rs`) sert `web/` et répond : `/monde` et `/fond` (colonnes serrées), `/fiche/p12`, `/cherche?q=`, `/registre?q=`, `/cousins/A/B`, `/premiers/P`, `/nouvelle/E`. Les fichiers de `web/` sont inclus à la compilation ; un fichier de plus s'ajoute à `SCRIPTS`. Le serveur ne donne qu'un point par kilomètre : la carte graphique invente le reste, toujours pareil. L'adresse retient l'année, l'endroit et la page (`#d=846.6&x=262&y=186&e=12&j=p12`). Prête quand `document.body.dataset.pret === "1"`.

Pour retoucher sans recompiler : un petit relais (Node) qui lit `web/` sur le disque et passe le reste au serveur Rust. Pour voir : Chromium sans fenêtre, piloté par son port de débogage.

## La bataille rejouée

`Loupe::journee(e)` refait la bataille (0,15 s pour soixante mille hommes) et envoie la place de chaque compagnie toutes les deux minutes, et le sort de chacun : la minute, la façon, et de quelle main. `Loupe::pre()` choisit le pré sur la vraie carte, avec la rivière derrière celui qui s'y noiera. La page en déduit où est chaque homme à la seconde près, en avant comme en arrière :

- tant qu'il tient son rang, `dansLeRang()` : vingt de front ; quand un homme tombe, le dernier prend sa place et on le voit y aller ;
- quand sa compagnie lâche, `fuir()` puis `chemin()` : au plus huit étapes. Le vaincu court, s'arrête à la rive, se noie ; `rattraper()` raccourcit la course de celui qu'on a tué jusqu'à ce que son meurtrier ait pu y être ;
- après, les vainqueurs cherchent les leurs parmi les morts de leur compagnie, et les prisonniers rentrent avec celui qui les a pris.

`Scene` est ce qui prend la main sur le temps et la carte (`horloge()` rend `Scene` ou `Temps`) : elle a `jouer, arreter, regler, aller, avancer`, et si elle veut `peindre, ecrire, survoler, cliquer, frise, titre, viser`. L'adresse garde la bataille : `#b=44457&t=30`.

La terre ne se repeint que si la vue ou la date change (`Peintre.garder()`) : sans cela, chaque pas d'un homme refaisait le relief. Soixante images par seconde avec cinquante mille hommes sur une RTX 4070 de portable.

## Les troupes en marche

`annales.marches` garde chaque halte de chaque troupe : le pas (six par mois), le lieu, les hommes ; zéro homme, c'est fini (`congedier()`). La page la fait marcher sur la route que `frayer()` a trouvée, à vingt kilomètres par jour. Au-dessus de 70 points par kilomètre, la flèche cède la place aux gens : `ordre()` dit qui marche devant et combien de front. Quarante-six mille hommes tiennent trente-cinq kilomètres de route ; la horde de 959 (189 000 personnes, clan par clan) en tient quatre-vingt-sept, et son camp, 177 000 tentes, chariots, bêtes et gens, entoure Pierrepie. Un camp ne se verse qu'une fois sur la carte graphique.

Le temps va maintenant d'une heure par seconde à cinquante ans par seconde.

## Ce qui prend la main

`Scene` (`web/scene.js`) est ce qui tient le temps et la carte à la place des années : `Tableau` porte les commandes, `Journee` la bataille, `Nouvelle` la nouvelle qui court. Une scène de plus n'écrit que ce qu'elle montre. Son adresse : `#b=44457&t=30` (une bataille, trentième minute), `#n=44457&t=3.2` (une nouvelle, quatrième jour).

`Loupe::courir()` donne le jour où chaque lieu l'apprend et de qui il la tient : 55 km par jour à cheval, 95 sous voile, et une voile reste sur l'eau (`par_mer()`). `en_attendant()` cherche dans le registre ceux que cela regarde : la veuve et combien d'assiettes elle met, celle qui attend un enfant du mort, la mère qui avait quatre fils là-bas, l'enfant qu'on baptise du nom d'un roi mort depuis six jours. Personne n'est inventé.

## Les étoiles

Un numéro (`Aid`, `Eid`, `Fid`, un lieu) ne dit que l'ordre des inscriptions : une naissance de plus, et tous les suivants glissent. Tant qu'il décidait des dés, effacer un meurtre refaisait la moitié du royaume en deux ans, sans aucune cause. **Un numéro ne va donc jamais dans `Cle::pour()`** (et le compilateur aide : un nombre nu n'y entre plus).

- Chacun naît sous une `Etoile`, tirée de sa mère, de son père et de l'année : elle fait ses dés, son caractère et son génie. Deux mondes voisins ont donc de vraies personnes en commun, longtemps après l'écart.
- Un lieu tire avec sa case, une terre avec son siège et le mois où on l'a faite, un événement avec ce qu'il est (`cle_lieu`, `cle_fief`, `cle_evt`).
- Pour choisir dans une liste du monde entier, chacun lance son dé et le plus haut gagne (`au_sort`, `tirer`) : un de plus à l'autre bout n'y change presque rien.
- Dans une boucle sur des lieux ou des gens, un dé chacun, jamais le même dé à la suite.

| Royaume 1, effacer… | avant | maintenant |
|---|---|---|
| un meurtre, 29 mois après | 363 villages sur 697, jusqu'à 223 km | 2 sur 473, à 23 km |
| le même, 50 mois après | tout, ou presque | 23 sur 528, à 28 km |
| une guerre, 23 mois après | 482 sur 663 | 32 sur 535, à 40 km |

`atelier/onde.rs` le mesure, et `un_meurtre_de_moins_ne_change_d_abord_que_les_environs` le garde.

## Et si

« Et si la digue avait tenu ? » Le bouton d'une page refait le monde entier sans ce jour-là, jusqu'à la même année (48 s au royaume), dans un fil à part. Pendant ce temps la page raconte : ce qui n'arrive plus est barré, ce qui arrive à la place s'écrit en bleu, et la courbe de l'autre monde se dessine sur la frise.

- `Autre::lancer()` refait et range dans `.monde/sans-NUMÉRO/` ; on le rouvre ensuite en cinq secondes. On ne garde que les deux derniers (`elaguer()`).
- `Ecart::faire()` relit les deux registres en entier. **Deux personnes sont la même** quand elles ont la même étoile, le même mois de naissance, la même famille et le même sexe. Il dit lieu par lieu la première chose qui diffère, qui a été sauvé, qui ne l'a été que pour un mois, et ce que chacun laisse derrière lui.
- `fiche()` est la page de l'écart ; `croiser()` ajoute à **n'importe quelle** page ce qu'elle devient dans l'autre monde ; `onde()` donne le changement qui court de village en village, par une naissance, un mariage qui ne s'est pas fait.
- L'autre monde est servi par le même code à `/2/…` : la page le pose dans un cadre par-dessus la carte, coupé au rideau (`web/etsi.js`). La nôtre conduit (`window.Monde.suivre()`), l'autre suit. `⟦*p12|Raoul⟧` désigne quelqu'un de l'autre monde.
- On peut y passer pour de bon, et y effacer un autre jour : `/2/2/`, trois jours au plus, car chaque monde tient tout entier en mémoire.

| Royaume 1, sans… | refait et comparé | rouvert | la page | l'onde |
|---|---|---|---|---|
| la digue de 407 (3 086 morts) | 47,6 s | 5,4 s | 0,5 s | 6 ms |
| la peste de 552 | 48 s | 4,9 s | 2,0 s | 0,2 s |

De 1 096 003 vivants, pas un ne serait né. Sans la digue rompue, tout a changé en 21 ans ; sans la peste, en 16.

## La carte qu'on croit

Personne ne voit la carte. Un village ne connaît que le marché d'à côté, et ce que lui a dit quelqu'un : un berger né ailleurs et venu se marier, un soldat rentré à pied. `Loupe::croire()` retrouve ces gens-là dans le registre (1,3 s pour une capitale), et note lieu par lieu les jours où l'on en a eu des nouvelles, par quel chemin et de qui. **Tout est vrai, sauf la date** : chaque lieu est montré tel qu'il était le jour de la dernière nouvelle. On y craint un royaume disparu, on y croit vivante une reine morte depuis vingt-huit ans. Au bout d'un siècle, plus personne ne s'en souvient, et le papier redevient blanc.

- `/croire/LIEU` (les colonnes), `/croit/LIEU/DATE` (la page : ce qu'on y croit encore, ce dont on n'a jamais entendu parler, ceux qui l'ont raconté, ceux qu'on attend), `/temoin/P/SORTE/DATE` (la phrase).
- La page compte comme le serveur (`Croyance.savoir()` et `Loupe::vu()`) : les deux donnent les mêmes nombres.
- Le parchemin est peint par un shader à part, dans la même toile, à droite du rideau. Il se trompe d'endroit, d'autant plus qu'on est loin de chez soi : `Feuille.vrai()` et `FAUX` font le même calcul des deux côtés, avec le même bruit. L'encre d'une vieille nouvelle pâlit. De près, il n'y a que des fibres.
- Dans le blanc, le nom de ceux qui sont partis par là, écrit où ils sont vraiment allés. Les serpents sont là où il y a la mer.
- La courbe dorée de la frise : la part du monde qu'on y connaît. L'adresse : `#d=700.0&c=40&r=0.36`.

| | villages connus | par | |
|---|---|---|---|
| Clos-Jehanne, 115 habitants, an 700 | 86 sur 4 352 | 9 personnes | un couloir de 240 km |
| Montfaucon, capitale, an 500 | 633 sur 1 820 | 52 personnes | |
| Grandaulne-la-Forêt, continent, an 900 | 6 971 sur 17 987 | 1 472 personnes | 27 ms par image quand le temps passe |

## Ce qui couve

Une guerre ne commence pas en février : elle commence par une vache, onze ans plus tôt. Les annales notent en décembre chaque frontière où l'on a plus de `COUVE` sur le cœur ; `couve.rs` en fait des accès de rancune (3 500 en mille ans sur le royaume 1, dont 2 017 finissent en guerre), une page par date (`/couve/DATE`), une par paire de voisins (jeton `k` : les deux numéros l'un derrière l'autre), et la liste des pires. Nous savons la suite, eux non : la page le dit (« Dans 2 ans : la vengeance des Montfauconois, 8 821 morts »).

- `partage()` connaît le pays d'en face (`face_`) ; `rancune()` lit une petite table à adresse calculée, refaite chaque mois par `Braises.relever()`. Sans le calque, seuls les fronts des guerres brûlent, plus fins. Coût : rien de mesurable (8 ms par image).
- La souris retrouve la frontière avec le même bruit que la carte graphique (`Braises.sous()`).
- L'adresse : `#d=760.5&poudre=1`.

## La rue

Un seul plan par lieu vaut à toutes les dates : la maison `k` est debout quand il y a plus de `k` foyers (`ceil(gens / 4,6)`, la même formule des deux côtés). Au-delà, il n'en reste que les murs : une ville qui a perdu la moitié de ses gens a la moitié de ses maisons en ruine, à leur place. Les grandes rues sont les routes du monde ; `Chantier` ouvre des ruelles de part et d'autre et pose les maisons sans jamais en mettre une dans l'autre (un essai le vérifie). Un plan prend de 2 à 7 ms.

Qui habitait là en 412 ? Personne ne l'a noté. `residents()` le retrouve dans le registre : là où naît ton dernier enfant, c'est chez toi. Sur douze villes, vingt ans après, plus de neuf habitants sur dix sont à leur place. `foyers()` les range par famille et leur donne une porte. Une croix rouge : la peste ; une croix blanche : une mort violente, dans l'année. Chaque point qui marche dans la rue est quelqu'un : on clique, et l'on a sa page.

## Le film

« Regarder les mille ans », sur la page d'accueil. Un monde entier ne se raconte pas : **une seule famille**, si. On cherche dans le registre une lignée du bateau à un enfant qui vit encore, un aïeul par génération, choisie pour les jours qu'elle a traversés. Le film s'arrête treize fois ; entre deux, les siècles filent et ralentissent en arrivant. À la fin, l'enfant, et ceux qui ne descendent pas de la même femme (87 sur 1,1 million).

- **Rien n'est inventé.** Une phrase ne dit que ce que le registre sait (âge, métier, enfants, mort), et une tournure ne sert qu'une fois (`une_fois()`). `film.rs` choisit la famille et les jours, `montage.rs` écrit les plans : durée, dates, caméra, phrases. L'essai `le_film_ne_montre_que_des_gens_qui_ont_vecu` le garde.
- `Cible` est ce que la caméra regarde : un point, un lieu, une maison, quelqu'un dans sa rue, un homme de la ligne, une troupe. La page (`Piste`) en fait une seule date et une seule caméra d'un bout à l'autre de plusieurs plans ; on glisse d'autant plus vite qu'on est haut, et à l'écran la vitesse est la même.
- Les phrases donnent leur durée aux plans, jamais l'inverse : on a toujours le temps de lire.
- Une bataille et une nouvelle y sont les vraies (`Journee`, `Nouvelle`), préparées une minute avant.
- Prendre la carte en main arrête le film ; le relancer la lui rend en douceur. Un nom cliqué ouvre sa page. L'adresse : `#f=520` (la seconde).

| | famille | durée | calculé en |
|---|---|---|---|
| royaume 1 | Mirabelle à Berke, 38 personnes | 15 min 48 | 9 s |
| continent 1 | Aliénor à Bohémond, 38 personnes | 13 min 11 | 18 s |

Soixante images par seconde, même à quatre fois la vitesse.

## Le malheur vu dans la rue

`Malheur.suivre()` prend ce que le film annonce, ou ce qui tombe ce mois-là sur la ville qu'on regarde de près. Le registre dit combien sont morts et de quoi ; il ne dit pas par quelle maison le feu a commencé. Cela, la page l'invente, toujours pareil (`des(numéro de l'événement)`) :

- `ranger()` donne à chaque maison son rang et son moment, et les envoie à la carte graphique. Le feu passe de toit en toit, plus vite sous le vent (`gagner()`) ; l'eau vient de la rivière, la vague de la mer. Six ans durant, il en reste des poutres noires, des pierres ou de la boue, et l'on rebâtit le quartier qui a brûlé, pas des toits au hasard (`Villes.plaie()`).
- `chauffer()` verse les toits en feu dans une image de 128 points : la lueur et la fumée en sortent, et les gens la fuient (`pousser()`).

**Les sièges.** `Terre::sieges()` dit de quel mois à quel mois chaque ville a été fermée (2 535 fois sur le royaume 1), et l'armée se note dès qu'elle s'installe, même à trente. `cerner()` suit la forme de la ville (`Villes.tour()`) : fossé, palissade, tentes en rangs, chevaux à la corde, compagnies face au mur, machines derrière leurs abris, et une sape en zigzag qui avance chaque mois. Les pierres volent pour de vrai (`Machines`), et les habitants ne vont plus aux champs. À voir : 78 000 hommes devant Montfaucon, `#d=838.7&x=253.4&y=126.2&e=1300`.

Soixante images par seconde pendant un sac.

## La naissance

`cargo run --release -- creer --graine 1 --taille royaume` donne tout de suite une adresse. Les 61 ébauches viennent des tours d'érosion. Le terminal et le navigateur regardent les mêmes années, chacun à son rythme. Une fois la terre faite, la même adresse ouvre la carte, et `explorer monde-1-royaume` la rouvre plus tard.

`--annees` fixe la dernière année. On peut continuer ce qui a été gardé dans le même dossier. Le verrou du carnet se libère même quand on tue le programme. L'essai `regarder_et_reprendre_ne_changent_rien` compare l'état et le registre octet par octet. Le nombre de règnes par prénom se déduit des figures à la réouverture et se vérifie dans les lois.

## Le feuilleton

Sur l'accueil, « Lire le feuilleton » ouvre le débarquement. `h0` donne la table, `h1` le premier épisode. Chaque tranche de vingt-cinq ans où il se passe quelque chose donne une page. Les causes peuvent venir de loin, les conséquences s'arrêtent à la fin de la tranche. Deux échos d'autres genres complètent la page quand les annales le permettent.

`Loupe::episodes()` fait le choix une seule fois. La carte va au lieu et au mois du récit. Le navigateur garde le dernier épisode lu pour cette taille, cette graine et ces jours effacés, à la même adresse. Une disette peut durer trois ans mot pour mot. On ne la raconte qu'une fois.

Essai dans Chromium sur le royaume 28 de 360 ans, du premier au deuxième épisode, puis par la table au quinzième, retrouvé après rechargement.

## Le coffre

`cargo run --release -- raconter monde-1-royaume` donne un dossier indépendant. Un fichier reste une partie du jeu, un dossier désigne un grand monde. On écrit toutes les fiches liées depuis le feuilleton, puis les vingt-quatre plus citées par genre dans les tables. Les autres noms se lisent sans lien. Chaque chemin porte un numéro pour distinguer les homonymes.

`Releve` range les figures par lieu de naissance pendant la lecture du registre. On remonte les mères de toute une édition en une seule passe, et l'on cherche ensemble les enfants. Le royaume 1 sur mille ans donne 40 épisodes et 610 notes. L'essai vérifie les liens et le refus d'écraser les notes du lecteur.

## L'affiche

`cargo run --release -- affiche monde-1-royaume` écrit `monde-1-royaume-affiche.svg`, une feuille A2 à imprimer ; le bouton « Ouvrir l'affiche à imprimer » de l'accueil sert la même (`/affiche.svg`), et le coffre Obsidian l'emporte (`Affiche.svg`, lié depuis Accueil.md). Le fichier se suffit à lui-même : la carte y est une image PNG, tout le reste est du texte qui se lit à n'importe quelle échelle.

`Loupe::affiche()` compose la feuille : le titre et les comptes (vies, lieux fondés, guerres), la carte de fin — `carte_de_fin()` pose les noms des villes habitées sans les superposer, et la première ville garde son losange même s'il n'en reste plus une pierre —, la courbe des habitants relevés (`peuplement()`), jusqu'à six épisodes du feuilleton (`dates()`), et ceux qui vivent encore. L'essai `une_affiche_tient_sur_une_feuille_des_la_premiere_annee` la vérifie dès le premier an, sans « NaN » hors de l'image encodée.

## Les mondes empilés et le concours

Deux boutons de l'accueil, « Les mondes empilés » et « Le concours des mondes », regardent autour du monde qu'on ouvre : ceux qu'on a refaits sans un jour, rangés dans `.monde/sans-NUMÉRO` (`etsi.rs`), et les autres dossiers de mondes gardés à côté du nôtre. `Pile::trouver()` les trouve sans rien ouvrir (nom, jour effacé, poids sur le disque) ; `Pile::faire()` les ouvre ensuite un par un dans un fil à part, et chacun est lâché aussitôt — un seul monde en mémoire de plus que le nôtre. La page dit où il en est (`/mondes`), puis sert la liste (`/empiles`) ou le classement (`/concours`) ; `web/mondes.js` attend et montre.

- **La pile** dit de chaque monde sa graine, ses ans, ses vivants, ce qu'il pèse. Un monde refait a son bouton « Rouvrir ce monde », qui repasse par `/etsi/NUMÉRO` : `refaire()` le rouvre depuis le disque en quelques secondes au lieu de le refaire. Un dossier voisin donne la commande `chronique explorer NOM`. Les limites d'« Et si » n'ont pas bougé (`PROFOND`, `GARDES`) : chaque monde tient tout entier en mémoire, et le disque n'est pas infini.
- **Le concours** classe jusqu'à huit mondes (le nôtre toujours, puis les plus peuplés) sur neuf chiffres — vivants, nés en tout, lieux debout, batailles, plus grande bataille, guerres, peuples, maîtres, plus grande ville — dans un tableau (`Bloc::Table`, nouveau) qui dit qui gagne chaque ligne, compte les lignes gagnées, et nomme le vainqueur. À égalité, il le dit.

L'essai `les_mondes_autour_se_trouvent_s_ouvrent_et_se_classent` monte trois mondes dans un dossier temporaire (le nôtre, un voisin, un refait, plus un dossier qui n'est pas un monde) et vérifie la trouvaille, l'ouverture, les chiffres et les deux pages. Essai dans Chromium sur deux royaumes de cinquante ans : clic sur le bouton, fiche de la pile, puis tableau du concours rendu avec son verdict.

## Descendre (jalon « lire » de la section 10)

`chronique descendre DOSSIER LIEU [--an N] [--sortie F]` exporte un vrai lieu du grand monde : `Loupe::instantane()` (`descendre.rs`) rassemble son plan (`Loupe::plan()`, maisons, rues, enceintes), ses foyers (`Loupe::foyers()` : chaque famille, sa porte, les morts de l'année) et la vie entière de chacun (`Vie` du registre, superposée de l'état actuel par `Loupe::vie()`), avec son nom et son âge (`vecu()`, le brouillard n'a pas duré pour lui). Le fichier (en-tête `CHRONIQUE-LIEU`, version, puis le format `Garde`) se relit avec `Instantane::lire_fichier()` ; on refuse d'écraser. `LIEU` est un numéro ou un nom ; sans `--an`, c'est le dernier jour complet. Sur `monde-1-monde` : Aiguelouve, an 1053 — 35 444 personnes derrière 14 326 portes, 14 840 maisons au plan, 2,6 Mo. C'est la fondation de « regarder » puis « jouer » : le jeu lira ces fichiers.

## Traduire (jalon « traduire » de la section 10)

Le petit `Monde` (`src/modele.rs`) n'a rien à voir avec le modèle du grand : sa `Maison` est une famille noble qui tient un `Lieu`, pas un bâtiment ; les bâtiments physiques vivent dans `src/bulle/plan.rs`.
Plutôt que de reconstruire à la main tous les invariants (`lois_des_vivants`, index `par_lieu`/`par_maison`), `src/traduire.rs` part d'un **monde d'accueil technique** créé par `sim::creer`, avancé de vingt ans, puis y injecte des foyers entiers réels.
Le socle, le village d'accueil et son rattachement sont inventés pour rendre le petit moteur utilisable ; les personnes importées, elles, viennent du fichier.

La traduction est bornée : 120 personnes par défaut, 500 au maximum, sans couper un foyer. Elle conserve les identités, les âges vécus, les morts de l'année, les parents et les couples internes compatibles avec les lois, puis reconstruit les index et les listes d'enfants.
Les liens vers des personnes non sélectionnées sont comptés et écartés. Le plan physique, l'or, les maisons nobles, les dettes et les autres états absents du fichier ne sont **pas** traduits ; le plan de la bulle reste dérivé du petit `Monde`.
Les dates importées sont bornées entre zéro et la date d'accueil : un fichier forgé ne peut pas créer de naissance négative qui déborderait pendant les mois suivants.
Les noms titrés restent dans la table `Aid -> Pid`, les familles sont distinguées par `(code, sexe)`, les seize métiers sont rabattus sur les six du petit moteur, les mages reçoivent `Don::Cache`, l'avidité reste neutre à 50 et `raison` est déduite de la folie.
`cfg.population` reste le paramètre de création du socle technique : il ne faut pas le modifier pour gonfler artificiellement le monde importé.
Aucune partie `.partie` n'est écrite ; le jeu relit le `.chr` à chaque ouverture pour reconstruire le monde. Après la réconciliation, `REGLES = 47` vient de `main`.

Preuve exécutée sur un fichier neuf :
```sh
cargo run --quiet -- descendre monde-1-royaume 0 --sortie /tmp/chronique-traduire-final2.chr
cargo run --quiet -- traduire /tmp/chronique-traduire-final2.chr --maximum 40
```
L'export annonce Montfaucon, an 200, 3 007 personnes derrière 737 portes et 62 morts, dans un fichier de 184 384 octets. La traduction répond :
```text
Montfaucon — an 200 du grand monde : 40 personnes traduites (39 vivantes, 1 morte) dans 9 foyers ; 3 029 personnes laissées de côté et 728 foyers laissés de côté.
Monde d'accueil : graine 11400714819323198486, an 320, lieu 24 « Montfaucon », 39 vivants indexés. Liens repris : 52, non repris : 36.
Lois du petit monde : aucune faute
Limites : plan physique, or, maisons nobles et états absents du fichier non traduits.
Premiers noms : Bertrand Delesnay (vivant), Robin Faroux (vivant), Edwige Closillon (vivant), Gauvain Fonault (vivant).
Aucun fichier écrit. Pour le regarder : `cd jeu && cargo run --release -- --instantane /tmp/chronique-traduire-final2.chr --rendu pixel`.
```

## Regarder (jalon « regarder » de la section 10)

Sans `--qui`, `cargo run --release -- --instantane FICHIER --rendu pixel` relit le `.chr`, le traduit puis appelle `Bulle::regarder` dans `jeu/`.
`--instantane` implique alors le spectateur ; `--regarder` peut être ajouté explicitement. Les options qui désignent une autre source de partie sont refusées au lieu d'être ignorées.
La limite est de 120 personnes par défaut ; `--maximum N` la règle entre 1 et 500. Le coffre reste sans partie : aucune sauvegarde `.partie` n'est créée. `REGLES = 47` est l'apport de la réconciliation avec `main`.
Le village affiché est le monde d'accueil technique dont le plan est dérivé du petit `Monde`, pas le `grand::rue::Plan` exporté. Seules les personnes, leurs foyers et les liens traduits viennent du fichier.
`--rendu simple` montre le même monde. `--heure` et `--mois` règlent l'ouverture ou la photo ; les mois franchis en attendant une heure matinale sont compensés, et `lois(0)` est revérifié après l'attente.
Comme pour tout témoin, `R` peut entrer dans une vie, mais cette session reste sans sauvegarde. Le choix direct d'une personne est documenté au jalon « jouer » ci-dessous.

Depuis la racine du dépôt, preuves exécutées avec le binaire release sur le Montfaucon du jalon précédent :
```sh
J=jeu/target/release/jeu
$J --instantane /tmp/chronique-traduire-final2.chr --regarder --rendu pixel \
  --parties /tmp/chronique-final3-parties-jour --photo /tmp/chronique-regarder-pixel-final3.png --heure 15 --mois 7 --apres 3
$J --instantane /tmp/chronique-traduire-final2.chr --regarder --rendu pixel --maximum 40 \
  --parties /tmp/chronique-final3-parties-nuit --photo /tmp/chronique-regarder-nuit-final3.png --heure 5 --mois 1 --apres 2
$J --instantane /tmp/chronique-traduire-final2.chr --regarder --rendu simple \
  --parties /tmp/chronique-final3-parties-simple --photo /tmp/chronique-regarder-simple-final3.png --heure 15 --mois 7 --apres 3
```
Les trois commandes sortent avec zéro. La première traduit 120 personnes (118 vivantes, 2 mortes) dans 23 foyers, la deuxième 40 personnes dans 9 foyers ; les lois ne signalent aucune faute.
Les images ont été regardées : place et habitants en juillet à 15 h dans les deux rendus, neige, brouillard et lampes lisibles en janvier à 5 h. Les deux photos pixel disent `Charte : palette tenue, grille de 2 tenue`.
Aucun `.partie` n'apparaît dans les trois dossiers isolés. Les essais du jeu donnent 32 réussites et 2 planches manuelles ignorées ; les cinq cibles du moteur donnent 243 réussites. Clippy `--all-targets -- -D warnings` passe dans les deux workspaces.

## Jouer (jalon « jouer » de la section 10)

Dans `jeu/`, la vie se choisit par son nom entier ou par son identifiant du grand monde :
```sh
cargo run --release -- --instantane FICHIER --qui "Nom Entier" --rendu pixel
cargo run --release -- --instantane FICHIER --qui '#14884' --rendu pixel
```
`traduire_pour_jouer()` dans `src/traduire.rs` recherche dans tous les foyers, pas seulement dans les 120 personnes traduites par défaut.
Le nom ignore la casse ; `#Aid` lève une homonymie, qui sinon est refusée avec les identifiants et les portes.
Les morts, les moins de 18 ans et les vies non libres sont refusés explicitement.
Le foyer entier de la personne, morts comprises, est imposé dans le budget, puis les autres foyers le complètent dans le même ordre déterministe.
Sans personne imposée, `traduire()` garde sa sélection d'avant.
`vie_libre` est vérifié avant `Bulle::dans_la_peau`, puis une seconde fois après le réglage de `--mois`.
Limite constatée à ce jalon : la session importée n'est pas encore durable.
`Depart` ne contient que graine, années, lieu, personne et témoin, et régénère un monde ordinaire ; il ne sait pas rouvrir une traduction.
Le format `.partie` reste séparé ; `REGLES = 47` vient de la réconciliation avec `main`.

Depuis la racine du dépôt, preuves exécutées avec le binaire release sur le Montfaucon du jalon précédent.
La personne choisie est Josselin Maureron (`#14884`), absente des 120 personnes de la sélection par défaut :
```sh
J=jeu/target/release/jeu
$J --instantane /tmp/chronique-traduire-final2.chr --qui '#14884' --rendu pixel \
  --parties /tmp/chronique-jouer-parties-pixel --photo /tmp/chronique-jouer-pixel.png --heure 15 --mois 7 --apres 2
$J --instantane /tmp/chronique-traduire-final2.chr --qui '#14884' --rendu simple \
  --parties /tmp/chronique-jouer-parties-simple --photo /tmp/chronique-jouer-simple.png --heure 15 --mois 7 --apres 2
```
Les deux commandes sortent avec zéro. Elles traduisent 120 personnes (117 vivantes, 3 mortes) dans 24 foyers, contre 23 sans choix, et le journal dit `Vie choisie : Josselin Maureron (#14884), 47 ans, porte 330. Session sans sauvegarde.` Les lois ne signalent aucune faute.
Les images ont été regardées : dans les deux rendus, Josselin est nommé dans la même maison ouverte et au même endroit du village, avec son journal « Tu es Josselin Maureron » et sa fiche d'artisan.
La photo pixel dit `Charte : palette tenue, grille de 2 tenue`. Aucun `.partie` n'apparaît dans les dossiers isolés.
Les cinq cibles du moteur donnent 246 réussites ; le jeu donne 33 réussites et 2 planches manuelles ignorées. Clippy `--all-targets -- -D warnings` passe dans les deux workspaces.

## Incarner en graphique (chantier G, jalon 1)

Brancher les deux rendus de `jeu/` (pixel et simple) sur le grand monde, avec tout le gameplay temps réel — pas une simple vue. Architecture retenue : la **bulle vivante reliée au Terre**. Le grand monde reste authoritative et à l'année ; le lieu de l'âme possédée est instancié en `Bulle` (temps réel), que les deux rendus lisent tels quels. Descende : posseder → `Loupe::instantane` → `Source` en mémoire → `bulle_initiale`. La remontée des actes (`retour.rs`, construit mais jamais appelé) et la resynchronisation annuelle sont les jalons suivants.

Jalon 1 — `jeu/ --grand` : possède une âme du grand monde et ouvre son lieu en bulle jouable, sans fichier intermédiaire.
- `src/incarnation.rs` : `ouvrir_le_lieu(graine, taille, annees, qui, maximum, mois, heure) -> Result<Initiale, String>`. Crée le `Terre`, le vieillit, possède une âme (celle de `--qui #Aid`, ou la première adulte d'un lieu peuplé), exporte son lieu courant par `Loupe::instantane` au dernier jour complet, construit un `Source` en mémoire (`chr = x.octets()`) et appelle `bulle_initiale`. Fenêtre éphémère : le monde n'est pas gardé.
- `jeu/src/main.rs` : options `--grand` et `--taille` (royaume/continent/monde) ; `--grand` refuse les autres sources (`--instantane`, `--session`, `--reprendre`, `--nouvelle`, `--regarder`…) ; garde-fou du post-traitement pour que `--grand --qui` ne bascule pas en monde neuf.
- `jeu/src/sauvegarde.rs` : branche `o.grand` dans `ouvrir`, avant le cas `--instantane`.

Preuves exécutées (binaire debug, `DISPLAY=:0`, GPU RTX 4070) :
```sh
J=jeu/target/debug/jeu
$J --grand --graine 4 --annees 30 --rendu pixel  --photo /tmp/grand-pixel.png
$J --grand --graine 4 --annees 30 --rendu simple --photo /tmp/grand-simple.png
```
Les deux sortent avec zéro. Le terminal dit `Vous êtes Baudouin Reneron (#3), 36 ans`. Les deux images ont été regardées : elles montrent le même lieu du grand monde (Clairefontaine, an 320) ; dans les deux rendus, Baudouin est nommé dans sa maison ouverte, avec sa fiche de paysan et ses jauges de membres. La photo pixel dit `Charte : palette tenue, grille de 2 tenue`.
Essais : `ouvrir_le_lieu` donne une bulle dont les lois tiennent et refuse une âme inconnue (lib) ; `ouvrir(--grand)` possède une âme jouée, vivante, adulte, dotée d'un corps, sans écrire de partie (jeu) ; le parsing `--grand` accepte les trois tailles et refuse les autres sources. Clippy `--all-targets -- -D warnings` passe dans les deux workspaces.

Limites de ce jalon : la mise en page est celle de `traduire` (re-dérivée par `Plan::new`), pas le plan réel de `rue.rs` ; le monde n'est pas gardé (éphémère) ; rien ne remonte encore au registre. Jalons suivants : projeter le plan réel de `rue.rs`, câbler la remontée (`retour.rs`), resynchroniser la bulle à chaque année écoulée, rendre la session durable.

## Incarner en graphique (chantier G, jalon 2) — la remontée

Ce que l'on vit dans la bulle remonte au grand registre resté ouvert à côté d'elle.
- `src/retour.rs` : `Pont` tient le `Terre`, la `Correspondance` et la mémoire des événements déjà traduits (`evenements: BTreeMap<usize, Eid>`, gardée d'un appel à l'autre pour que les causes suivent). `Pont::nouveau(terre, correspondance)` l'ouvre ; `Pont::remonter(&[Evenement])` inscrit ce qui est arrivé depuis le dernier passage, avance le curseur `depuis`, et rend une `Remontee { inscrits, refuses, sans_acteur }` (les genres sans équivalent sont refusés, les événements sans acteur connu comptés, jamais devinés). `total` cumule.
- `src/bulle/session.rs` : `Initiale` porte la `correspondance` de la traduction (`t.correspondance`), de quoi relier chaque personne de la bulle à son `Aid` du grand monde.
- `src/incarnation.rs` : `ouvrir_le_lieu` rend maintenant `(Initiale, Pont)` — le grand monde reste ouvert à côté de la bulle ; le monde reste éphémère (rien sur disque).
- `jeu/src/sauvegarde.rs` : `Coffre.pont: Option<Pont>` (posé par la branche `--grand` seulement), `Coffre::remonter(&Bulle)` appelé par `tenir_a_jour` à chaque tour, et le total est écrit à la fermeture.

Essais : `retour::essais::le_pont_remonte_seulement_ce_qui_est_nouveau`, `retour::essais::les_causes_suivent_d_une_remontee_a_l_autre`, `incarnation::essais::ouvrir_le_lieu_donne_une_bulle_jouable` (le pont tient le grand monde vieilli et la correspondance), `jeu` : `le_grand_monde_remonte_les_actes_joues_au_registre`.

Limites : la correspondance des événements n'est pas gardée sur disque (elle vit en mémoire dans le `Pont`), et la bulle n'est pas encore resynchronisée quand le grand monde fait une année de plus.

## Incarner en graphique (chantier G, jalon 3) — gouverner depuis l'incarnation

Le joueur ne laisse plus le monde seul gouverner sa terre : trois ordres nouveaux dans `OrdreGrand` (codes 11 à 13 dans le `Garde`, la session les rejoue).
- `Impot(i32)` : fixe `Fief.impot` entre 4 et 24 parts sur cent (la demande est bornée, le message dit ce qui a été demandé) ; le monde garde `fixer_l_impot` (dérive annuelle vers le maître) et `lever_l_impot` (refus au-dessus de douze).
- `Nommer(Aid)` : il faut tenir une terre et parler à quelqu'un du même lieu, adulte et sans terre ; le plus gros village non-siège du fief lui est donné : `Hommage` au registre, `fonder_un_fief` sous le suzerain, déplacement de l'élu et des siens au village.
- `Batir` : lève un pan de muraille au siège selon la règle du monde (`vise = 4 + titre*13 + gens/700`, minimum 500 âmes), payé sur la bourse du fief (`12 + murs/2` pièces passée à la bourse du lieu) ; `Rempart` s'inscrit quand les murs franchissent 40.
- `regarder` dit l'impôt du fief et les murs du siège ; `jouer_cli` connaît `impot N`, `nommer #Aid`, `batir` et son `aide` les liste.

Essais : `impot_se_fixe_et_se_borne`, `nommer_donne_un_village_en_fief`, `batir_leve_les_murs_du_siege`, `une_session_avec_impot_se_rejoue_pareille` ; la session relit les trois ordres (`session_incarnation_se_relit_pareille`).

## Incarner en graphique (chantier G, jalon 4) — le temps réel dans la boucle du jeu

Le grand monde vit maintenant pendant qu'on joue la bulle : c'est la boucle du jeu qui l'avance.
- `src/retour.rs` : `Pont` ne possède plus le `Terre` ; il ne garde que la `Correspondance`, la mémoire des événements remontés (`evenements`) et le curseur `depuis`. `Pont::nouveau(correspondance)` l'ouvre, `Pont::remonter(&mut Terre, &[Evenement])` inscrit dans le monde qu'on lui passe.
- `src/incarnation.rs` : `ouvrir_le_lieu` rend `(Initiale, Incarnation, Pont)` — l'`Incarnation` possède le `Terre` vieilli et l'âme possédée, c'est elle que la boucle fait avancer.
- `jeu/src/sauvegarde.rs` : `Coffre.incarnation: Option<Incarnation>` (posé par `--grand`, avec `pont`) ; `Coffre::remonter` passe `&mut inc.terre` au pont ; `Coffre::grand_temps_reel(secondes) -> Option<String>` appelle `Incarnation::temps_reel` et rend le mot de l'année écoulée — ou de la mort de l'âme, après quoi il ne dit plus rien (elle n'est plus dans le `Terre`).
- `jeu/src/main.rs` : `avancer` (FixedUpdate, `Time::<Fixed>::from_hz(20)`) appelle `coffre.grand_temps_reel(1/20)` à chaque tic quand rien n'est figé (ni pause, ni menu, ni page, ni rideau, ni coup reçu) ; le mot s'affiche en avis (`Coffre::dire`). À un an par seconde réelle (`RYTHME_DEFAUT`), vingt tics font l'année ; la vitesse de la bulle ne change pas le pas du grand monde.

Essai : `jeu` — `le_grand_monde_avance_au_temps_reel_de_la_boucle` (dix-neuf tics sans rien, le vingtième achève l'an, la date avance de 12 mois, l'année s'inscrit en `Attendre`, la remontée continue). Clippy `--all-targets -- -D warnings` passe dans les deux workspaces ; essais lib `incarnation` et `retour` verts.

Limites : la bulle n'est pas encore resynchronisée quand le grand monde fait une année ; les ordres du terminal (gouverner) ne sont pas encore jouables dans le jeu.

## La terre d'avant (idée 6)

`src/grand/avant.rs` dresse un peuple ancien, une chute antérieure au débarquement et des sites sur de vraies cases de terre, avec la règle de dés séparée `"avant"`.
Le décor est persisté dans `Terre` depuis la forme 5, après le registre ; la forme 4 reste lisible en le reconstruisant. La forme 6 ajoute les appels des armées après `avant` ; les formes 4 et 5 restent lisibles et les octets surnuméraires sont refusés.
La page à part `x15` et les croix de l'affiche le rendent visible. Les noms sont prêtés par la chronique : les arrivants ne connaissent ni ce peuple ni les noms des ruines. Aucune âme ni aucun événement antérieur n'est injecté dans la simulation.
Preuves exécutées : les essais `grand::avant`, `grand::garder`, `grand::tables`, `grand::coffre` et `grand::affiche` passent, ainsi que les 46 essais `grand::` du jalon.
`cargo run --quiet --locked -- affiche monde-1-royaume --sortie /tmp/chronique-avant-preuve.svg` a écrit 739 346 octets ; le groupe SVG `sites-d-avant` contient 15 croix et la légende est lisible.

## Chercher les siens et descendre par personne (idées D et 92)

`chronique siens DOSSIER QUI [--an N]` résout un nom entier ou `#Aid` dans tout le registre, puis affiche père, mère, conjoint, enfants et fratrie avec leur âge, leur état et leur vrai lieu ou état.
À une date passée, le lieu est retrouvé par `residents()` quand le registre permet de le faire ; personne n'est déplacé artificiellement dans le village de la personne cherchée.
Les liens sont ceux que le registre connaît à la fin du monde ; seuls l'état et le lieu sont datés. Le conjoint n'est pas présenté comme une reconstitution des noces, que le registre ne date pas.
`chronique descendre DOSSIER --qui QUI [--an N] [--sortie F]` exporte le lieu réel de cette personne ; l'ancienne forme avec `LIEU` est conservée et les deux formes sont mutuellement exclusives.
Preuve sur `monde-1-royaume` : `siens ... '#14884' --an 200` a trouvé Josselin Maureron, ses parents, son conjoint, cinq enfants et onze frères et sœurs, avec Montfaucon comme lieu réel lorsque le registre le permet.
`descendre monde-1-royaume --qui '#14884' --an 200 --sortie /tmp/chronique-personne-14884.chr` a exporté Montfaucon, an 200, 2 959 personnes derrière 1 030 portes, dans 181 453 octets, et a donné la commande de jeu avec `#14884`.
Les trois essais de `grand::siens` passent, y compris la parenté et le refus des morts, des absents et des soldats pour l'export de rue.
La preuve de jeu sur ce fichier est aboutie : Josselin est choisi, sa maison et son journal sont visibles, la photo pixel respecte la charte et aucun `.partie` n'est créé.

Preuve à l'échelle demandée par D sur `/tmp/chronique-monde-90` (8 247 153 vies) : `siens ... '#6600000'` trouve Raoul Gareau et ses proches ;
`descendre ... --qui '#6600000'` exporte son vrai lieu, Noirepie-le-Haut, an 800, 191 personnes derrière 60 portes, dans 18 154 octets.
Le jeu release ouvre ce fichier avec `--qui '#6600000'`, affiche « Tu es Raoul Gareau », 46 ans, porte 18, et produit une photo pixel conforme ; aucun `.partie` n'apparaît.
Le choix parcourt bien tout le registre ; seule la traduction dans le petit monde d'accueil reste bornée par `--maximum`, comme documenté.

## Un homme dans la ligne (idée 90)

La fiche de tout participant réel, vivant ou mort, porte le geste « Vivre … dans la ligne ». `Gestes.ligne` ouvre la vraie bataille puis retrouve la personne par son `Aid` ;
`l'adresse` conserve `h=Aid`, et l'ancien paramètre de position `q` reste lisible. Suivre quelqu'un ne change ni les dés, ni l'issue, ni la simulation.
Preuve navigateur sur `/tmp/chronique-monde-90`, bataille 45088 des Quatre-Vents-le-Lac (72 358 hommes) : depuis `p6614558`, le geste sélectionne `choisi = 0`,
`aid = 6614558`, `suit = true`, nomme Cédric Maresnay et écrit `h=6614558` dans l'adresse. Une seconde ouverture directe de cette adresse montre l'homme entouré et son destin à l'image.
L'essai `grand::vies::essais::vivre_sa_bataille_depuis_la_fiche` passe, et `node --check` valide les deux scripts modifiés.

## Marcher avec l'armée (idée 91)

`annales.appels` note chaque halte de chaque armée, y compris les petites : lieu, effectif, entrées avec leur vraie arme et sorties par `Aid`. Les fusions sortent d'un événement et entrent dans l'autre ; aucun dé n'est tiré et la carte garde son ancien filtrage.
La forme 6 écrit ces appels après la terre d'avant. Les formes 4 et 5 restent lisibles avec un journal vide, sans inventer les membres du passé ; le cache des membres est reconstruit des appels à la réouverture.
La fiche d'un membre porte « Marcher avec l'armée ». `/marche/Aid` ne sert que les armées de cette personne, en colonnes compressées ; `web/marche.js` rejoue les effectifs et suit l'Aid sur `Chemins.aller`, avec `#a=PAS&h=Aid`.
La route, les membres et les armes sont enregistrés. La place dans la colonne est explicitement reconstituée à l'écran ; si la route connue est trop courte, seule la formation est prolongée, jamais la route dessinée.
Preuves sur `/tmp/chronique-monde-91` : les 8 247 153 vies et 1 029 474 vivants sont identiques au monde sans journal, et la bataille 45088 est identique octet par octet.
Pour Cédric Maresnay (`#6614558`), l'endpoint donne 5 armées, 48 haltes et 151 711 entrées. Chromium dessine 38 431 membres à la halte choisie, nomme et entoure Cédric, puis rouvre `a=63528.0&h=6614558` avec les mêmes 38 431 membres et aucune erreur JavaScript.
Les essais `grand::annales`, `grand::marche` et `grand::garder` comparent les effectifs reconstitués, les armes, le cache et la continuation après réouverture. Un vrai monde en forme 5 a aussi été rouvert par `chronique affiche`.

## Vivre la catastrophe (idée 93)

La fiche de quiconque vivait là quand un malheur est tombé porte le geste « Vivre … ». `Loupe::catastrophes_de()` (`vies.rs`) retrouve ces jours-là : les genres que `malheur.js` sait dessiner dans la rue (feu, sac, raid, digue rompue, vague, tremblement, éruption, souffle du lac, dernier sort), sur le lieu de naissance ou de mort de la personne, dans les années où elle y était, et qui passent le filtre « gros » de `vue.rs` (poids ≥ 20 ou 40 morts).
`Gestes.catastrophe` (`malheur.js`) retrouve l'événement dans les colonnes de la page, oublie ce qu'on a déjà montré, pose la date et vole jusqu'au lieu à une échelle où `Malheur.suivre()` prend le relais : le feu gagne, l'eau monte, la terre tremble, autour de ceux qui y étaient. Personne n'est inventé : le registre dit qui vivait là, et le malheur est celui que le moteur a fait tomber.
L'essai `grand::vies::essais::vivre_sa_catastrophe_depuis_la_fiche` le garde : le geste est sur la fiche de celui qui était là, pas sur celle de qui est né après.

## Mise à l'échelle de la colonisation

La taille `monde` (4096×2304) n'avait jamais été mesurée : après 50 ans, elle ne comptait que 6 lieux et 1 412 gens — quasi vide. Trois constantes calibrées pour `royaume` n'étaient jamais mises à l'échelle :

- **Débarquement initial** (`debarquer()`, `mod.rs`) : 190 couples fixes → `(taille.mesure() / 95).max(190)` couples. Royaume 190 (inchangé), continent 336, monde 473.
- **Rayon de recherche de terre** (`chercher_une_terre()`, `mod.rs`) : 12 cases fixes → `(12 * carte.l / 768).max(12)`. Royaume 12 (inchangé), continent 32, monde 64.
- **Portée des sauts lointains** (`partir_loin()`, `mod.rs`) : 80 cases fixes → `(80 * carte.l / 768).max(80)`. Royaume 80 (inchangé), continent 213, monde 426.

Résultats mesurés sur `monde`, graine 1 :
- 50 ans : 6 → 13 lieux, 1 412 → 2 211 gens (débarquement 561 → 1 362 personnes)
- 200 ans : 82 lieux, 14 593 gens
- 300 ans : **377 lieux, 53 579 gens** — croissance exponentielle qui accélère (le cap des 200 lieux est franchi entre les ans 242 et 257)

Le seuil d'essaimage (110 personnes, `lieux.rs`) a été évalué et **conservé tel quel** : l'expansion ne plafonne pas, elle accélère. Les villages atteignent la masse critique puis essaiment en chaîne.

La taille `royaume` est strictement inchangée (déterminisme préservé, vérifié par les 51 essais `grand::` et clippy `-D warnings`).

## Mise à l'échelle de l'émergence politique et culturelle

Après le chantier de colonisation, la taille `monde` se remplissait de villages mais restait **sans politique** : à 200 ans, 0 fief, 1 seul peuple. Deux seuils calibrés pour `royaume` n'étaient jamais mis à l'échelle :

- **Seuil d'émergence d'un chef** (`chefs_nouveaux()`, `fiefs.rs`) : 200 personnes fixes → `(200 * 18000 / mesure()).max(50)`. Royaume 200 (inchangé), continent 112, monde 80. Sur `monde`, la taille moyenne d'un lieu est de 142 personnes : avec le seuil à 200, presque aucun village n'y accédait.
- **Écart linguistique** (`se_separer()`, `peuples.rs`) : `ECART = 2.1` fixe → `ECART * sqrt(18000 / mesure())`. Royaume 2.1 (inchangé), continent 1.58, monde 1.33. La dérive des accents est un marche aléatoire : plus le monde est grand, plus il faut de temps pour atteindre l'écart de rupture.

Résultats mesurés sur `monde`, graine 1, 200 ans (avant : 0 fief, 1 peuple) :
- **8 fiefs, 4 pays** formés (plus grand : pays d'Aiguelouve, 11 194 gens, 33 lieux)
- **8 chefs, 8 guerres, 8 batailles, 7 sièges, 42 soumissions**, 9 héritages, 7 paix
- Batailles nommées avec héros et tactiques : « bataille de Neuve-Aiguelouve en 184 : 71 contre 168, 21 morts en 83 min, héros 2 coups »

La diversification culturelle (peuples) n'a pas encore éclos à 200 ans — l'écart linguistique scaled aide mais la dérive reste lente. À surveiller sur des tests plus longs.

La taille `royaume` est strictement inchangée (déterminisme préservé, 51 essais `grand::`, clippy `-D warnings`).

## Mise à l'échelle du monde (taille maximale, 4096×2304)

Méthode : mesurer 1000 ans sur les trois tailles avec `LOIS=1 SONDE=1 DITS=1` (l'exemple `terre`), et comparer les recensements — genres d'événements, savoirs, or, peuples, plus grand arbre. Ce que la mesure a trouvé sur `monde`, graine 1, avant correctifs :

- **La mesure s'arrêtait en l'an 642 sur une faute de loi** : « a un conjoint qui n'est pas là ». Les chemins de retour (`rentrer`, `revenir`, `vider_les_prisons`) coupaient le lien du rentrant sans réparer celui du conjoint resté dans son propre lieu ; les captures ne faisaient pas attendre le conjoint resté derrière. Après correctifs chemin par chemin, une dernière faute en l'an 912 (un chemin de plus, `deplacer` entre autres).
- **74 genres d'événements sur 120 au royaume** : l'or ne frappait jamais (0 pièce), les savoirs ne diffusent pas (77 bits contre 331 au royaume), la foi, les folies et le Verre n'émergeaient pas, pas de Ligue ni de Couronne.
- Seuils fixes calibrés pour le royaume : diffusion des savoirs à `km < 320`, compagnies à `km < 380`, taux d'idées multiplié par 1/4/9 selon la taille au lieu de suivre la population.

Correctifs :
- **Liens conjugaux** : `couper_le_lien_restant()` coupe des deux côtés où que soit l'autre (recherche **linéaire** — en plein passage, avant `ranger()`, la recherche binaire de `Lieu::trouver` échoue en silence) ; `faire_attendre()` aux captures ; et surtout **`recoudre_les_liens()`, une passe de fin d'année** qui coupe des deux côtés tout lien pendant — l'analogue de `pourvoir()` pour les terres sans maître. ATTEND et captifs restent exemptés, comme la loi.
- **`portee(km)`** : une distance pensée pour le royaume mise à l'échelle de la carte (identique à largeur 768). Savoirs (320 km) et compagnies (380 km) l'utilisent.
- **Taux d'idées** proportionnel à la population (`720 000 * mesure / 18 000`) au lieu des multiplicateurs 1/4/9.

Résultats sur `monde`, graine 1, 1000 ans, après correctifs — **la mesure va au bout pour la première fois** (« lois : tout tient ») :

| | avant | après |
|---|---|---|
| lois | faute an 642, puis an 912 | tout tient, 1000 ans |
| genres d'événements | 74 (arrêt an 642) | **111** (royaume : 120) |
| peuples | 5 | **22** |
| savoirs (villes qui savent, sommé) | 69 | **205** (royaume : 286) |
| or frappé | 0 | **27,8 M** (cours 6 370) |
| plus grand arbre | 156 728 gens (duc) | **480 829 gens (roi)**, 2 248 lieux |
| plus grande bataille | ~5 300 contre 2 855 | **29 211 contre 31 287**, 18 350 morts |
| gens au bout | — (arrêt) | **3 799 803**, 24 447 lieux, 23,8 M de vies |

Toujours rare ou absent à 1000 ans, et pourquoi : le **dragon** (1/2600 par an après l'an 260 — rare partout, le royaume a eu de la chance), la **Banque** (exige le savoir CHANGE n° 13 dans un lieu de 5 200 âmes — les savoirs n'y sont pas encore rendus), l'**Empire** (il faut un arbre de ~1 M de gens ; le plus grand atteint 480 829), la **Tempête** (guerres navales). L'essai `les_lois_tiennent_sur_le_grand_monde` garde 700 ans de lois sur cette taille.

La taille `royaume` est inchangée **par la passe annuelle** (elle ne coupe que ce que la loi aurait fauté, et il n'y en a pas aux fins d'année du royaume : mesure identique au près près). Les correctifs de chemins, eux, changent l'histoire partout — c'est le but : le royaume de la graine 1 donne 1 166 796 gens au lieu de 1 096 003.

## Pièges rencontrés

- **Le registre brut n'est pas la vie vécue** : pour qui vit encore, `registre.vie()` rend l'état à la naissance (métier, enfants, maison) ; c'est `Loupe::vie()` qui y superpose l'état actuel. Tout ce qui exporte des vies passe par la loupe — l'essai de `descendre.rs` l'a trouvé en comparant au mauvais endroit.
- **Les macros `macro_rules!` ne se ré-exportent pas par `use`** : pour les partager entre modules, `#[macro_use] pub mod garder;` dans `mod.rs`, et les modules utilisateurs se déclarent après. C'est ce que fait `descendre.rs` pour le format de l'instantané.
- **Rien ne brûlait** : dans la page, l'indice d'un événement n'est pas son numéro. Elle ne reçoit que ceux qui comptent ; `M.e_id[i]` donne le numéro.
- **Ni lueur ni fumée** : `generateMipmap` refuse les images à virgule (`RGBA16F`) sans une extension, et ne le dit pas. Les réductions se font à la main (`verser()`).
- **Tous les scripts de la page partagent leurs noms** : deux `LUEUR_F`, et rien ne s'affiche. `atelier/lire_js.sh` lit la page d'un bloc.
- **L'eau avançait par taches** : un front se dessine avec un bruit large, sinon il se détache en îles.
- **Personne devant un siège sur deux** : on ne suivait une armée qu'à partir de trois cents hommes. Et une fois vue, on ne la quitte plus : elle sautait d'un bout du pays à l'autre le jour où elle se dispersait.
- **Le camp était à un kilomètre des murs** : les six moulins à vent comptaient pour la ville.

- **Une reine suivait son mari.** Marier ou déplacer quelqu'un emmène son conjoint : si ce conjoint règne, sa terre n'a plus personne. `deplacer()` ne prend jamais celle qui règne.
- **Un enfant roi suivait sa mère remariée.** Les enfants d'une maison restent dans la maison.
- **Quelqu'un héritait deux fois.** Une `Figure` ne tient qu'une terre : `regne()` écarte ceux qui en ont déjà une.
- **Une ville était prise six fois par mois**, par la même armée. `prises` s'en souvient.
- **`conjoint - mere` valait zéro**, comme « personne ». Dans le registre, les écarts sautent le zéro.
- **Toute la frontière se battait en janvier.** Chaque bord a son mois, et deux pays n'ont que deux affaires par an.
- **L'impôt valait zéro partout** : le champ existait, personne ne le remplissait. Les villes ne vivaient que du marché. Un champ neuf se lit au moins une fois dans une mesure avant qu'on y croie.
- **Deux seigneurs mariés, chacun sa terre** : celui qui partait hériter laissait l'autre marié à personne. `deplacer()` défait alors le mariage.
- **La liste d'un lieu doit être en ordre** avant `trouver()` : `ranger()` après chaque arrivée.
- **La plus grande ville du monde était la plus pauvre** : elle vidait sa bourse pour payer le grain, et rien ne lui revenait. Aucune banque, aucune charte, aucun mercenaire payé n'arrivait, sans qu'une seule loi soit en faute. Un marché ne met plus qu'un tiers de sa bourse par an, les villages y achètent leurs outils, et de petites mines d'argent frappent chaque année. Quand quelque chose n'arrive **jamais**, regarder d'abord ce dont cela dépend (`SONDE=1`).
- **Un prisonnier rentrait dans une ville morte** : vérifier que le lieu vit avant d'y ramener quelqu'un.
- **Une terre morte recevait encore de l'or**, et quelqu'un tenait deux terres à la fois. Corrigé à la racine : `payer()` ne verse rien à un fief disparu, `investir()` fait lâcher l'ancienne terre.
- **Un siège meurt en septembre, et l'on n'en choisit un autre qu'en décembre** : entre les deux, passer par `habitable()` avant d'y loger quelqu'un.
- **Le don s'emballe** : cinq porteurs de plus au débarquement, et il y a neuf cents mages mille ans après. Mesurer sur quatre graines avant de toucher à la fréquence.
- **L'armée n'entrait jamais dans le creux** : la règle demandait une armée en route au dernier jour du mois, et presque aucune ne l'est. Avant de toucher à une probabilité, compter combien de cas y ont droit.
- **Un interdit se demande juste avant l'événement**, avec le lieu et la personne que l'événement portera : demandé avant le tirage de la victime, il n'effaçait rien.
- **Un parent a toujours un plus petit numéro que son enfant** : pour remonter les ancêtres, on descend les numéros, et chaque seau du registre ne s'ouvre qu'une fois.
- **Un champ neuf dans `Terre`** doit entrer dans `tasser()` et `detasser()` (`garder.rs`), et `FORME` augmente : sinon un monde rouvert n'est plus le même. Un essai le voit.
- **Un nom de pays change avec sa fortune** : dire « le royaume d'Orval » d'un comté de l'époque est faux. Toujours `jf_en(pays, date)`.
- **Un point tordu par le bruit cherchait ses voisins dans la case d'à côté** : la frontière était coupée au carré. On prend la case du point tordu, et une case vote par son milieu et ses quatre coins.
- **L'érosion suit la grille**, et les montagnes avaient des vallées en arête de poisson. La grille est tordue, puis redressée au dernier tour (`tordre()` dans `relief.rs`).
- **Un accent grave dans un commentaire de shader** ferme la chaîne JavaScript qui le contient.
- **Les rangées de maisons fermaient les ruelles** : la ville ne poussait que d'un côté. On garde des `bouches` libres dans chaque rangée.
- **Le même dé servait deux fois** (le moment de la journée et la place dans la foule) : le marché dessinait un anneau. Un tirage, un usage.
- **Aucune bataille ne dépassait 5 000 contre 5 000** alors que tout le reste était grand : les royaumes étaient trop petits et chaque allié marchait seul. Ce n'était pas la bataille qu'il fallait changer, mais la densité des villages (`SERRE`), le rendez-vous et la ligue.
- **Quelqu'un héritait d'un siège mort en septembre** : l'héritier était logé ailleurs, personne ne le marquait `CONNU`, et sa mort ne libérait jamais la terre. On change de siège avant d'hériter, et une loi le vérifie. Vu seulement sur les plus grands mondes : essayer chaque règle sur les trois tailles.
- **Le pré est un miroir de la carte** : `x` va le long de la ligne et `y` vers l'autre camp, mais sur la carte `y` descend. Un angle s'y retourne (`tour - angle`) ; au premier essai, tout le monde tournait le dos à l'ennemi.
- **La rive donnée est le milieu de la rivière** : le bord est une demi-largeur plus près, sinon les fuyards attendent dans l'eau.
- **Un arbre coupé net** : la densité se lisait au point peint, pas au pied de l'arbre. La deviner par la pente (`dFdx`) ne suffit pas : on calcule le climat, le défriché et la haie au pied même (`climat()`, `couvert()`, `lisere()`), pour le seul arbre que l'on survole.
- **Une troupe de 189 000 hommes** semblait une faute : c'était la horde, avec ses vieux et ses enfants. La page demande maintenant ce qui a mis chaque troupe en route (`m_sorte`).
- **Des bateaux traversaient les montagnes** : une voile allait tout droit d'un port à l'autre, et les nouvelles arrivaient trop vite. Personne ne l'aurait vu dans une liste ; l'image l'a montré au premier regard. Dessiner ce qu'on calcule, même quand on ne compte pas le garder.
- **Un essai jouait un vieux binaire** : cargo range ailleurs ses essais depuis peu, et le script prenait le plus récent de l'ancien dossier. Tout « passait ». Un script d'essais prend le nom que cargo vient de donner, et montre son heure.
- **Un essai jouait le binaire d'une autre copie de travail** : compiler un worktree dans le même `target/` y laisse un binaire que cargo croit frais, les sources de l'arbre principal étant plus vieilles. Tout « passait », sans une ligne du code qu'on vient d'écrire. Ne pas partager `target/` entre copies ; en doutant, toucher les sources, et vérifier l'heure du binaire et le nombre d'essais.
- **L'instrument mentait** : on comptait les villages changés parmi ceux de la fin du monde, pas ceux de l'année regardée. Le royaume entier avait changé, et la mesure disait 11 %.
- **« Tous nés avant le débarquement »** : vrai de tout le monde, sauf de celle qui ne meurt pas et revient sous un autre nom, sans dire de qui elle est. L'essai se trompait, pas le monde.
- **La page de l'écart mettait dix secondes** : elle rouvrait tout le registre pour savoir de qui chaque village tenait le changement, même ceux qu'on a fondés dans un monde déjà changé. On s'arrête au jour où tout a changé.
- **« Emporté par une fièvre à 201 ans »** : pas une faute, mais un homme de l'armée perdue, ressorti du brouillard un siècle après sans avoir vieilli. Le registre garde sa vraie naissance ; tout ce qui dit un âge passe donc par `vecu()`, et la page raconte le brouillard (`brume()`).
- **Un voile coupé au carré** : une case ne connaît que ses huit villages les plus proches. Ce qu'on dessine autour d'un lieu s'efface avant le bord de ces cases.
- **Des traits filaient vers le coin de l'écran** : écarter un sommet d'un ruban (`gl_Position = vec4(9.)`) laisse des triangles qui y mènent. Dans un ruban, on garde le sommet à sa place, sans largeur.
- **Un soldat de passage passait pour un immigré** : « Cédric est venu de Clos-Jehanne » alors qu'il en était. Il y a quatre façons de savoir (`Sorte`), et la page dit laquelle.
- **Le film tournait en rond sur le continent**, et là seulement : une horde sert de repère à la caméra, elle bouge, et demander « où est-elle ? » renvoyait à « là où l'on en est », c'est-à-dire elle. Ce n'était pas la lenteur que je croyais : un coup d'œil au programme arrêté (`gdb -p`) l'a dit en dix secondes. Mesurer avant de deviner.
- **On filmait un mort dans sa rue** : le siège dure vingt mois, et l'on entrait chez lui au onzième. L'essai du film l'a trouvé.
- **Trois nombres de vivants pour le même jour** : le relevé des dix ans, le registre (qui comptait la case zéro, « personne ») et ceux qui marchent avec une armée. La loupe compte maintenant le premier et le dernier jour, et un essai compare.
- **Rouvrir le registre pour un nom** coûte trente millisecondes au-delà de soixante seaux. Quand on a déjà la vie de quelqu'un en main : `nom_su()`.
- **Dix routes partaient de Montfaucon en l'an 1**, vers des villages qui n'existaient pas : le plan d'une ville sert à toutes les dates, et ses grandes rues sont les futures routes. Une rue va maintenant jusqu'à sa dernière porte (`Villes.rues()`), et au-delà c'est la vraie route.
- **La machine est partagée** avec d'autres sessions : une mesure de temps ne vaut que comparée à une autre, au même moment.
- **La recherche binaire sur une liste pas encore rangée échoue en silence** : `Lieu::trouver` suppose la liste triée ; en plein passage annuel (avant `ranger()`), elle ne trouve pas et le lien pendant reste. Les passes et helpers qui tournent en plein passage cherchent linéairement (`iter().position`).
- **Un binaire release périmé fait « passer » une mesure avec l'ancien code** : un build lancé dans une chaîne tuée laisse l'ancien binaire en place, et la mesure suivante reproduit à l'identique l'ancienne faute. Après tout build, vérifier l'horodatage de `target/release/examples/terre` contre celui des sources.
