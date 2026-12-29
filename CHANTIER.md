# Chantier : un monde qui vit

Le 28 décembre 2026, un examen sans concession de la v0.25.1 a donné dix-huit points à reprendre. Ce fichier dit où en est le travail et comment le continuer, depuis n'importe quelle machine. Il disparaît quand tout est fini ; les pièges et les décisions, eux, vont au fur et à mesure dans [src/wiki/decisions.md](src/wiki/decisions.md).

## Reprendre

```sh
git clone https://github.com/JuandDoe/chronique.git && cd chronique   # ou : git fetch --all --prune
git branch -a --sort=-committerdate | head                            # la branche la plus récente est celle en cours
git checkout NOM_DE_LA_BRANCHE && cat CHANTIER.md
```

Puis dire à Claude : « Lis CHANTIER.md et continue le chantier. »

## Règles du chantier

- Une branche par point, partie de `main`. On y envoie le travail au fur et à mesure, même inachevé : un commit `wip:` dit que ce n'est pas fini.
- Un point est fini quand il est essayé, documenté dans le wiki, connu des robots s'il change le jeu, et que `sante` et `equilibre` passent. Alors seulement : commits remis au propre, fusion dans `main`, version, release, branche supprimée.
- Chaque point a une mesure dans `examples/sante.rs`. On note la valeur d'avant et celle d'après.
- La branche `sublime` (rendu pixel) appartient à un autre travail en cours : ne pas y toucher. Tant qu'elle n'est pas fusionnée : rien dans `jeu/src/pixel/`, le strict nécessaire dans le reste de `jeu/src/`. Une nouvelle sorte de sol (`Sol`) ou de bâtiment (`Usage`) doit être dessinée dans les deux rendus : la signaler. Prévenir avant de toucher à `Relief`, dans `commandes.rs`.

## Où on en est

| Point | Sujet | État |
|---|---|---|
| 4 | un contrôle de santé du monde | **fait**, v0.26.0 |
| – | les lois du monde, gardées par la machine (`lois()`, clippy, Kani) | **fait** |
| 1 | les métiers répondent à un besoin | **fait** |
| 2 | les noms de famille naissent aussi | **fait** |
| 3 | les catastrophes laissent des traces | **fait** |
| 5 | les buts font agir | **fait** |
| 6 | le caractère change | **fait** |
| 7 | l'amitié et l'amour pour tous, nés de ce qu'on a vécu | **fait** |
| 8 | noces, veillées, naissances, disputes en plein jour | **fait** |
| 9 | la journée suit les liens, le deuil et la saison | **fait** |
| 10 | les habitants se parlent | **fait** |
| 11 | des villages deux fois plus peuplés, et des lieux qui rassemblent | **fait** |
| 12 | des villages qui ne se ressemblent pas | **fait** |
| 13 | des nouvelles qui voyagent | **fait** |
| 14 | des textes qui ne se répètent pas, et ne mentent pas | **fait** |
| 15 | des effets d'un domaine à l'autre | **fait** |
| 16 | des époques | **fait** |
| 17 | la curiosité n'est plus punie | **fait** |
| 18 | regarder le monde sans personnage | à faire |
| – | petits défauts : question qui reste à l'écran, « à les Tourbières » | **fait** |

## Ce qu'on a mesuré au départ (v0.25.1)

`cargo run --release --no-default-features --example sante`, huit mondes de mille ans, graines 10 à 17 :

| Mesure | Au départ | Visé |
|---|---|---|
| paysans, au plus bas (% des adultes) | 0 | 30 à 80 |
| prêtres, au plus haut (%) | 87 | 2 à 15 |
| nobles, au plus haut (%) | 42 | 5 à 30 |
| le métier le plus rare, en moyenne (%) | 1,4 | 1 ou plus |
| noms de famille portés, au plus bas | 10 | 40 ou plus |
| le nom le plus porté, au plus haut (% des vivants) | 67 | 20 au plus |
| ceux qui ont un homonyme, au plus haut (%) | 72 | 15 au plus |
| population, de la plus basse à la plus haute (% de la moyenne) | 19 | 35 ou plus |
| morts dans l'année d'une famine (fois l'ordinaire) | 1,2 | 1,5 ou plus |
| naissances dans l'année d'une famine (fois l'ordinaire) | 0,9 | 0,8 au plus |
| morts entre 12 et 59 ans sans la moindre raison (%) | 69 | 35 au plus |
| or d'un adulte du commun, en médiane | 8,7 | 4 à 40 |
| or que plus personne ne touche (%) | 22 | 15 au plus |
| adultes qui ont agi en cinq ans, noces à part (%) | 48 | 45 ou plus |
| gens du commun qui ont un ami (%) | 0,7 | 30 à 90 |
| conjoints : l'écart entre un couple tiède et un couple uni | 5 | 25 ou plus |
| amours qui ont une cause (%) | 0 | 60 ou plus |
| événements sans cause ni suite (%) | 24 | 15 au plus |
| causes qui passent d'un domaine à l'autre (%) | 61 | 65 ou plus |
| récits jamais lus, en l'an 50 / après un siècle / à la fin (%) | 14 / 9 / 3 | 30 / 20 / 8 |
| d'un siècle à l'autre, ce qui change (%) | 33 | 35 ou plus |
| sortes d'histoires qui s'éteignent | 1,8 | 1 au plus |
| gens suivis dans le village médian | 18 | 30 ou plus |
| de jour, gens dehors à moins d'un écran | 3,5 | 8 ou plus |

Ce que `sante` ne mesure pas encore :

- **Buts.** 78 à 81 % des adultes affichent un but que rien ne lit (devoir, richesse, pouvoir). 2 à 6 % ont un serment en cours.
- **Villages.** 20 bâtiments partout, sur le même plan. 
- **Robots.** En 20 jours, le Curieux meurt dans 45 % des parties et perd un membre dans 77 % ; 1 à 4 % des adultes du monde sont dans ce cas.

## Journal

- **28 décembre 2026.** Ouverture du chantier. Copie de travail à part, à partir de `main` (v0.25.1).
- **Point 4.** `examples/sante.rs`, 26 mesures, branché sur la vérification automatique. L'histoire ne change pas.
- **29 décembre 2026.** Les lois sortent des consignes : `Monde::lois()`, vérifiées chaque mois et après chaque partie de robot ; `HashMap` refusée par clippy ; Kani prouve `payer()` et les index, et GitHub la relance. Kani ne peut rien dire d'un monde entier : c'est écrit dans [src/wiki/lois.md](src/wiki/lois.md). **Le lancer dans une enceinte** (`systemd-run --user --scope -p MemoryMax=6G`) : une preuve mal posée mange toute la mémoire et fait tomber la session.
- **Points 1 et 2.** Un enfant héritait toujours du métier et du nom de son père : une loterie, qui finit forcément sur un seul gagnant. `src/sim/metiers.rs` y met un besoin. Avant, après, sur huit mondes de mille ans : paysans au plus bas 0 → 34 % ; prêtres au plus haut 87 → 15 % ; nobles au plus haut 42 → 22 % ; noms au plus bas 10 → 101 ; nom le plus porté 67 → 7 % ; homonymes 72 → 0,6 % ; or endormi 22 → 2 %. Onze mesures sur 26 au but, au lieu de trois.
- **Ce que ça a coûté.** Village médian 17,8 → 14,4 : les hameaux refusaient les prêtres, ils se remplissent maintenant (à reprendre au point 11). Ce qui change d'un siècle à l'autre 33 → 22 % : la dérive comptait pour du changement (à reprendre au point 16) ; sa borne a été élargie, de 22 à 17.
- **Trouvé en chemin.** On tranchait une querelle pour un mort ; un assiégeant plantait son camp de l'autre côté du fleuve, sans pont. Les deux dataient d'avant.
- **Point 3.** Une catastrophe s'effaçait dans l'année : la foule se regarnissait d'un coup, et l'on mourait d'une « mauvaise fièvre » sans raison. `src/sim/malheurs.rs` dit ce qui pèse sur chacun (faim, rechute, couches, plaie, chagrin, puits gâté) et le cite ; la chronique suit moins de gens quand le pays se vide. Avant, après : population de la plus basse à la plus haute 15 → 45 % ; morts dans l'année d'une famine 1,3 → 2 fois l'ordinaire ; naissances 0,9 → 0,7 ; morts sans raison 70 → 34 %. Quatorze mesures sur 26 au but.
- **Ce que ça a coûté.** Village médian 14,4 → 12 : il y a eu des morts, et personne pour les remplacer d'un coup (point 11). Après une grande peste, les nobles pèsent plus lourd et des noms s'éteignent : bornes élargies à 38 % et à 40 noms.
- **Robots.** Sur 300 parties par vie, avant et après, rien ne sort du bruit. Le Marchand mourait déjà dans 5 % des parties, pile sur sa borne : elle descend à 1, comme celle du Marcheur.
- **Trouvé en chemin.** Un mort était soigneur (il gisait à côté de nous), arbitre d'une brouille, dans une troupe de visiteurs et dans un équipage de la mer.
- **Point 5.** Le but s'affichait sur la page et presque rien ne le lisait. `src/sim/buts.rs` en tire onze gestes, chez les voisins ; ils ont toujours un effet, et ne s'écrivent que s'ils sortent de l'ordinaire. On jure trois fois plus souvent, et le serment dit d'où il vient. Avant, après : adultes qui ont tenté quelque chose pour leur but en cinq ans 0 → 44 % ; serment en cours, à 9 % ; couples, du tiède à l'uni 5,7 → 19. Seize mesures sur 28 au but.
- **Piège.** Un premier essai écrivait tout : 6 000 « relève un voisin » par monde. Les événements isolés tombaient à 13 % et les causes croisées montaient à 71 %, par simple dilution. Avant de croire une mesure qui s'améliore, compter combien d'événements on a ajoutés.
- **Ce que ça a coûté.** Récits jamais lus, en l'an 50 : 14 → 11 % (point 14).
- **Essais au bord.** Avec `GRAINES`, `on_passe_la_seconde_porte` (la charrette) et `le_don_se_paie` (l'accusation de sorcellerie) tombent parfois : trois à cinq cas par série, donc zéro de temps en temps. Comparés avant et après sur cinq séries : ce n'est pas une régression.
- **Point 6.** Les traits étaient fixés à la naissance. `src/sim/caractere.rs` relit les événements du mois et déplace un trait, avec sa cause. Passé quarante ans, 64 % des gens ont un trait qui a bougé de dix points ou plus, dans les deux sens : la moyenne de chaque trait reste à deux points au plus de celle de la naissance. Avant, après : serments 9 → 10 % ; ce qui change d'un siècle à l'autre 25 %, inchangé.
- **Piège.** Le premier réglage usait l'ambition de tout le monde, sept points en moyenne, parce que chaque deuil la baissait. Après un réglage de ce genre, regarder la moyenne, pas seulement la part de ceux qui ont changé.
- **Trouvé en chemin.** Le garde debout dans l'ouverture restait pris dans la grille quand on refermait la cage ; une enquêtrice posait une question à une seule réponse. Les deux dataient d'avant. L'essai `on_doit_et_on_nous_doit` posait mal sa scène (une seule maison payait tout, et l'on mourait avant la moitié) : au moins huit cas par ligne, contre zéro à quatre. Une maison qui paie sa dette d'un serment ne se voit que trois fois en trente-six mondes : à reprendre au point 15.
- **Point 7.** L'amitié était réservée aux nobles et l'amour se tirait au sort. `vecu()`, dans `src/sim/liens.rs`, cherche ce que deux personnes ont en commun, et c'est de là que naissent l'une et l'autre. Avant, après : gens du commun qui ont un ami 1,4 → 39 % ; amours qui ont une cause 0 → 95 % ; écart entre couples 21 → 26 ; événements isolés 17 → 15 % ; causes croisées 60 → 63 %. Bornes resserrées en conséquence.
- **Point 8.** La chronique mariait et enterrait, et rien ne se voyait au village. `src/bulle/assemblees.rs` joue le jour même ce que le mois vient d'écrire : noces, enterrements, berceaux, disputes, et une veillée un soir sur trois, où l'on raconte un vrai fait du lieu. Mesure ajoutée : jours où cinq personnes se retrouvent pour la même chose, 0 → 48 %. Le sage et le paysan des robots y vont.
- **Essais.** Quatre essais de la bulle attendaient encore le hasard (prime, masque, sorcellerie, commerce) : ils posent leur scène, ou regardent plus de mondes.
- **Point 9.** Une journée ne dépendait que du métier. `src/bulle/journees.rs` relit chaque matin qui l'on aime, qui l'on pleure et le mois où l'on est. Mesure ajoutée : ceux qui s'aiment sont côte à côte dehors 1,3 → 2,8 fois plus que deux voisins quelconques. L'essai du deuil a trouvé que `parente()` ne rend que les vivants : on ne peut pas y chercher ses morts. Les robots ont trouvé un mort qui enlevait le joueur : le ravisseur perdait tout son sang en chemin.
- **Point 10.** On ne se parlait jamais devant le joueur. `src/bulle/causeries.rs` tire chaque échange d'un fait du monde (deuil, bruit, rancune, nouvelle, manque) et fait s'approcher deux personnes quand personne n'est face à face. Mesure ajoutée : phrases surprises en une journée sans bouger, 0,9 → 1,8 au village médian, une vingtaine dans un gros village : le point 11 doit la relever. Une question laissée sans réponse restait à l'écran les trois quarts du temps et faisait taire tout le monde ; elle s'en va.
- **Point 11.** Le jeu suit mille personnes au lieu de cinq cents, dans les mêmes 24 villages, et `corvee()` et `sortir_sa_chaise()` donnent un endroit à chaque heure : le puits, la place, la terrasse, le pas des portes. Avant, après, sur trois villages ordinaires : gens suivis 12 → 30, gens dehors à moins d'un écran 2,4 → 6,8 (visé : 8), phrases près du puits environ 10 par jour. Il a fallu suivre : l'or de départ (`aisance()`), les chances d'acheter une terre, et la part des brigands qui visent le joueur. Les essais de la bulle restent à cinq cents personnes (au-delà, leurs mondes dépassent 10 Go) ; `equilibre` et `sante` jouent à l'échelle réelle.
- **Point 12.** Tous les villages avaient quatorze maisons jetées au hasard autour de la même place, et quatre champs. `Allure`, dans `src/bulle/plan.rs`, en fait quatre sortes (serré, en rue, en rond, éparpillé) selon le terrain, qui règle aussi les toits (9 à 21) et les champs (2 à 5). L'histoire n'en sait rien : ses empreintes n'ont pas bougé. Mesure ajoutée : ce qui distingue deux villages, vus d'en haut, 29 → 44 %.
- **Point 13.** Un événement grave se savait partout le jour même. `src/sim/nouvelles.rs` le fait marcher de village en village (5,5 mois pour la moitié du pays), trois arrivées sur dix sont fausses, et ceux qui l'apprennent agissent : 65 fois par siècle, contre jamais avant. Trois mesures ajoutées.
- **Piège.** Au premier réglage, chaque révolte fâchait tout le pays, qui se révoltait : 3 000 en quatre siècles au lieu de 126. Ce qui se propage de village en village doit avoir un frein ; compter le genre d'événement qui se nourrit de lui-même.
- **Bornes changées.** Élargies : bagarreur à terre 85 → 95 %, voleur et cambrioleur à terre le premier jour 85 → 92 et 50 → 60 % (deux fois plus de témoins), récits jamais lus 10 → 7 et 6 → 4,5 % (deux fois plus d'événements, à reprendre au point 14). Resserrées : population, morts sans raison, événements isolés, gens suivis, gens dehors.
- **Point 14.** « donne à … une fille » revenait 2 428 fois en deux siècles. Trois remèdes : environ 350 tournures de plus pour les situations les plus fréquentes ; `dementi()`, qui écarte une tournure que la date ou le lieu contredit ; `src/sim/precisions.rs`, qui ajoute à la plupart des récits un fait vrai tiré du monde. Récits jamais lus, en l'an 50, après un siècle, à la fin : 9 / 6 / 2 → 52 / 42 / 18 %. La phrase de naissance la plus fréquente : 76 fois. Mesure ajoutée : récits démentis par la saison ou le lieu, 0 %.
- **Ce que la mesure ne dit pas.** Un récit compte comme neuf dès qu'une de ses phrases change. À l'oreille, on reconnaît toujours les morceaux.
- **Point 15.** Une carte de qui entraîne quoi a montré les impasses : un surnom ne provoquait rien, une foire ne transmettait rien, une crue ne nourrissait rien. `src/sim/retombees.rs` ajoute onze effets d'un domaine à l'autre, qui changent tous quelque chose et citent leur cause. Causes croisées 64,8 → 65,2 %, au but. Une maison qui paie sa dette d'un serment, notée au point 6 : elle n'arrivait presque jamais ; six fois maintenant, en trois mondes de trois cents ans et mille personnes.
- **Piège.** Une part se dilue : onze effets nouveaux ne la font monter que de 0,4 point sur 160 000 liens. Pour savoir s'ils arrivent, l'essai `un_domaine_en_touche_un_autre` les compte un par un.
- **Point 16.** Rien ne distinguait le troisième siècle du huitième. `src/sim/epoques.rs` fait naître des époques de 45 à 105 ans (froid, guerres, prêches, voiles, belles années) de ce qui vient d'arriver, et leur donne un nom. `au_temps()` change une vingtaine de chances tant qu'elles durent. Dedans et dehors, par siècle, sur quarante mondes de deux cents ans : villages coupés par la neige 263 et 138, guerres 19 et 11, pèlerins et prêches 416 et 117, raids de la mer 40 et 13, foires 200 et 77.
- **But non atteint.** Ce qui change d'un siècle à l'autre : 22 → 26 %, pour 35 visés. Neuf chances de plus réglées sur l'époque n'y ont rien changé : la mesure compte aussi les naissances, les noces et les vieux jours, qui varient de 3 à 7 % quoi qu'il arrive. Borne resserrée à 22.
- **Bornes changées.** Élargie : chasseur de primes à terre 80 → 90 % (on arrive parfois dans une mauvaise époque). Au premier réglage, le froid doublait les famines (78 par monde, 55 au plus) et les rancunes faisaient trop de duels : l'un et l'autre ont été ramenés sous leur borne, inchangée.
- **Point 17.** Le Curieux, un robot qui essaie tout, mourait dans la moitié des parties. Presque toujours de la même façon : quelqu'un réclame vingt pièces à qui en a deux, et le bat jusqu'à lui prendre trois ou quatre membres. Trois règles : `P` sans la somme, c'est se rendre (le cachot) ou devoir le reste (une dette comme les autres) ; un membre tranché met à terre ; on ne se bat à mort que s'il y a un compte à régler. Les habitants aussi doivent maintenant le prix du sang. Avant, après : morts 52 → 19 %, un membre en moins 77 → 55 %. Bornes du Curieux et du Riche abaissées, et une borne de plus sur les membres.
- **Ce qui reste.** Voler sous le nez des gens ou aller chercher quelqu'un qui nous hait coûte encore un bras. C'est voulu : cela se voit venir.
