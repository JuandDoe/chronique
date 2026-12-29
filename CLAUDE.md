# Chronique

Un monde médiéval avec magie qui vit tout seul, en Rust, et se raconte dans un dossier markdown ouvert avec Obsidian. Le [README](README.md) dit comment lancer, le wiki (`cargo wiki`) comment jouer et comment ça marche ; ce fichier dit comment travailler sur le code.

Parle français avec l'utilisateur. Donne des commandes complètes à copier (Linux) et explique Git et GitHub simplement.

**Chantier en cours** : [CHANTIER.md](CHANTIER.md) dit ce qui reste à faire, point par point, et comment le reprendre. Le lire d'abord.

## Décisions prises

- L'état vit en mémoire. Le markdown est une sortie, SQLite une copie optionnelle.
- La magie est rare, héréditaire et coûteuse.
- Pas de LLM dans le moteur. Ne pas le reproposer.

## Règles à ne pas casser

1. **Même graine, même monde.** Tout hasard passe par `alea` (l'histoire) ou `verbe` (les tournures). Pas de `HashMap` dans le moteur : son ordre change à chaque lancement, et clippy la refuse.
2. **L'or ne circule que par `payer()`.** Seules les mines en créent, comptées dans `or_frappe`. L'or enterré est `Bourse::Cache`. Les champs sont privés : on lit par `or()` et `cache()`. Kani prouve `payer()` et les index, et GitHub refait la preuve dès que `src/modele*` change.
3. **Un mort n'agit pas**, et une cause précède toujours son effet. Chaque événement cite ses causes : c'est le cœur du projet.
4. **Index justes** : déplacer par `placer()`, changer de maison par `affilier()`.
5. **Mariages, amours et liaisons à partir de 18 ans.** Dans la bulle, personne ne frappe un enfant.
6. **Le moteur (`modele`, `sim`, `bulle`, `textes`, `alea`, `noms`) n'utilise que la bibliothèque standard.** Bevy reste dans `jeu/`, qui n'affiche que l'image et transmet les ordres : aucune règle n'y entre.
7. Les textes d'événements désignent les entités par jetons : `{p:3}` personne, `{f:3}` prénom, `{dp:3}` « de + nom », `{l:}` `{al:}` `{dl:}` lieu, `{m:}` maison.
8. **Le mode vivant n'efface que ce qu'il a écrit**, et ne touche plus à `.obsidian/` après la création.
9. **La bulle compte en nombres entiers**, et tout ce que fait le joueur passe par `Bulle::ordonner()` : mêmes ordres aux mêmes tics, même partie. La chronique ne choisit jamais à la place de `joueur`, et ne règle rien avec lui dans son dos : elle envoie quelqu'un (`aller_trouver()`), et la bulle joue la scène.
10. **Le texte égale le jeu.** Tout ce que le jeu permet au joueur, les habitants le font aussi sans lui, dans `sim/`. Un test vérifie que cela arrive.
11. **L'image suit la charte.** Lire [jeu/CHARTE_GRAPHIQUE.md](jeu/CHARTE_GRAPHIQUE.md) avant de toucher à ce qui se voit. Toute chose visible se dessine dans les deux rendus, le simple d'abord, puis le pixel.

## Où est quoi

| Fichier | Rôle |
|---|---|
| `src/modele.rs` | les données, `opinion()`, `payer()`, les index |
| `src/modele/lois.rs` | les lois du monde (`lois()`), vérifiées chaque mois par les essais et après chaque partie de robot |
| `src/modele/preuves.rs` | les preuves de `payer()` et des index, vérifiées par Kani |
| `src/sim/mod.rs` | la boucle : `avancer()`, `mois()`, `evt()`, `dire()` |
| `src/sim/genese.rs` | la création du monde |
| `src/sim/vie.rs` | naissances, mariages, amours, successions |
| `src/sim/departs.rs` | mariages d'un village à l'autre, départs vers les villages clairsemés |
| `src/sim/metiers.rs` | qui fait quoi (`voulus()`, `metier_pour()`), qui prend la suite, les cadets sans terre, les noms de famille qui naissent (`nom_du_foyer()`) |
| `src/sim/fiancailles.rs` | promesses de mariage, dots, ruptures |
| `src/sim/renom.rs` | la réputation : actes publics et surnoms |
| `src/sim/liens.rs` | amitiés et rivalités ; `vecu()` dit ce que deux personnes ont en commun (`Vecu` : service, épreuve, enfance, noces), et sert aussi aux amours et aux mariages. Entre gens du commun, un lien ne s'écrit que s'il sort de l'ordinaire |
| `src/sim/projets.rs` | les projets de plusieurs années et leurs étapes |
| `src/sim/buts.rs` | ce que le but de chacun (`But`) lui fait faire dans l'année : racheter un champ, relever un voisin, prendre un orphelin, plaider au manoir ; la date du dernier est dans `Personne.geste`, et seul ce qui sort de l'ordinaire s'écrit |
| `src/sim/caractere.rs` | ce que la vie change à un caractère (`Trempe`, `Personne.epreuves`, `change()`) : chaque mois, `epreuve()` relit les événements et déplace un trait, avec sa cause ; `inne()` dit ce qu'on était en naissant, et c'est cela dont on hérite. Jamais le joueur |
| `src/bulle/serments.rs`, `src/sim/serments.rs` | le but qu'on se donne et qu'on jure (`Envie`, `Jure`, `avancee()`), tenu, abandonné ou repris après une mort. Celui du joueur ne se règle que dans la bulle |
| `src/sim/intrigue.rs` | rumeurs, vengeances, meurtres, chantages |
| `src/sim/pouvoir.rs` | récoltes, impôts, révoltes, pactes, guerres |
| `src/sim/haut_siege.rs` | charges, arbitrages, otages |
| `src/sim/magie.rs` | le don et son prix |
| `src/bulle/mod.rs` | un lieu vu de près, en temps réel : journées (`emploi()`, `corvee()`, `jour_de_marche()`), déplacements, paroles |
| `src/sim/pays.rs` | ce qui change pour de bon (`Visage`, `Travaux`) : champs défrichés, ronces, bourgs, murs (`emmure()`), ponts, bois restants (`bois()`). `Plan::agrandir()` ajoute à la fin, dans l'ordre des années : rien de ce qui était là ne bouge |
| `src/bulle/sauvage.rs`, `src/sim/sauvage.rs`, `jeu/src/lointain.rs` | hors des routes : le pays découpé en carrés (`Pan`, `nature()`, `merveille()`, calculés sans tirage), les endroits qu'on y trouve (`Trouvaille`), ceux qui s'y perdent (`Perdu`). Dans la bulle, `Bulle.hors` dit où l'on est ; `route` reste remplie avec les deux villages les plus proches, et `en_chemin()` dit si l'on est vraiment sur une route |
| `src/bulle/destins.rs`, `src/sim/destins.rs` | reprendre la vie d'un habitant (`Destin`, `Sort`, `vie_libre()`), au départ (`Depart.qui`) ou à la mort (`Ordre::Incarner`) ; la page Destins |
| `src/bulle/affaires.rs`, `src/sim/affaires.rs` | lettres, vengeances confiées, secrets, serments : la scène, et ce que la chronique en retient |
| `src/bulle/bande.rs` | ceux qui nous suivent : recruter, équiper, disputes, vieux comptes, escortes |
| `src/bulle/taches.rs`, `src/sim/compagnies.rs` | la tâche de chacun (`Emploi`) : nos compagnons, ceux qui tiennent la maison, les vivres ; les compagnies d'habitants sur les routes |
| `src/bulle/mercenaires.rs`, `src/sim/mercenaires.rs` | les compagnies à la solde d'une maison en guerre (`Contrat`, `employeur()`), nous compris : butin, surenchères, villages mis à sac |
| `src/bulle/chansons.rs`, `src/sim/chansons.rs` | les ménestrels et leurs chansons (`Chanson`, `Ton`, `Ecart`) : un fait vrai, déformé, qui court les villages ; la page Chansons |
| `src/bulle/age.rs`, `src/sim/age.rs` | vieillir : `declin()`, `tremblement()`, les cicatrices (`marquer()`), maîtres et élèves (`Ecole`, `Matiere`). `savoir()` compte la main qui tremble, `su()` non |
| `src/bulle/fleuve.rs`, `src/sim/fleuve.rs` | le fleuve (`Monde.fleuve`, d'amont en aval) : passeurs, chaînes (`Peage`), crues (`Crue`), pirates, noyés. Son tracé a son propre hasard ; l'eau du plan est dans `plan.rs` (`Sol::Eau`, `quai`) |
| `src/bulle/guilde.rs`, `src/sim/guilde.rs`, `jeu/src/guilde.rs` | la guilde (`Guilde`, `Casse`, `Projete`, `Commande`, `Besogne`) : recel, contrats, coups à plusieurs, traîtres ; la charrette de l'impôt (`Motif::Convoi`) |
| `src/bulle/murs.rs`, `src/sim/murs.rs`, `jeu/src/murs.rs` | les sièges de manoir pendant une guerre (`Siege`, `Voie`) : échelles, bélier, galerie, poterne, faim ; les pieux sont dans `plan.rs` (`Enceinte`). `siege.rs` reste l'assaut d'un seigneur contre un hameau |
| `src/bulle/assemblees.rs` | ce qui rassemble le village dans la journée (`Assemblee`, `Rite`) : noces, adieux, berceau, dispute, veillée. `convoquer()` les tire au matin de ce que le mois vient d'écrire, `attendu()` y envoie chacun, `y_etre()` retient que le joueur est venu |
| `src/bulle/journees.rs` | ce qui change la journée de chacun (`Humeur`, relue chaque matin) : avec qui l'on aime être (`compagnie()`), le deuil, le travail du mois. `emploi()` les consulte avant la corvée |
| `src/bulle/causeries.rs` | ce que les habitants se disent près du joueur (`Causerie`, `de_quoi_parler()`) : tout vient d'un fait du monde, `public()` dit lesquels ne trahissent personne ; un bruit s'y apprend par `apprendre()`, comme ailleurs |
| `src/bulle/foires.rs`, `src/sim/foires.rs`, `jeu/src/foire.rs` | la foire de l'année (`Foire`, `foire_ici()`) : lutte, course, bourses coupées, cadeaux, ennemis qui se croisent ; les gens venus d'ailleurs pour la journée (`Cohue`) |
| `src/bulle/regards.rs` | ce que les gens pensent de nous et pourquoi (`regard()`, `raison()`), ce qu'on retrouve en revenant (`retrouver_le_lieu()`). On ne montre une raison que si le personnage peut la savoir |
| `src/bulle/enfants.rs`, `src/sim/enfants.rs` | élever les siens (`Jour`, `montrer()`), les fugues (`Fugue`), à qui l'on a tout promis (`testaments`, `prefere()`), les héritages disputés ; l'héritier qui refuse la clé (`renier()`) |
| `src/bulle/friches.rs`, `src/sim/friches.rs`, `jeu/src/verre.rs` | les terres mortes (`Friche`, `friche_sur()`, `Sol::Verre`), leurs bêtes (`Espece::Bleme`), les éclats (`eclats_de()`) que `payer_le_prix()` consomme, la raison qui s'use, ce qu'on oublie |
| `src/bulle/maisons.rs`, `src/sim/maisons.rs`, `jeu/src/bannieres.rs` | fonder sa maison (`peut_fonder()`, `Blason`), les pactes, les appels d'alliés (`Appel`), les guerres que déclare le joueur, l'héritier d'une maison. Un manoir bâti après coup est dans `Monde.manoirs` : le plan du village n'en bouge pas |
| `src/bulle/mer.rs`, `src/sim/mer.rs`, `jeu/src/mer.rs` | les gens de la mer (`Voile`, `Prise`, `Motif::Voiles`) : raids, tributs, captifs, rameurs. Au large, ils sont rangés à l'embouchure, et `en_mer()` les cache |
| `src/bulle/jeux.rs`, `src/sim/jeux.rs` | les dés et les bras de fer : tricheurs, mordus (`Mordu`), ce qu'on mise quand on n'a plus d'or |
| `src/bulle/mine.rs`, `src/sim/mine.rs` | la mine et le bagne (`Galerie`, `Captif.mine`, `Geole::Mine`) : éboulements, pépites, soulèvements ; y descendre libre. Le bâtiment est `Usage::Mine` |
| `src/bulle/ennemis.rs`, `src/sim/ennemis.rs` | l'ennemi juré (`Ennemi`) : il s'entraîne, revient (`Affaire::Retour`), renonce ou s'estime (`s_estimer()`). Les chutes du jour attendent la nuit dans `Bulle.chutes` |
| `src/bulle/ecrans.rs`, `jeu/src/ecrans.rs` | ce que montrent le sac, les tiens et l'étal (`Article`, `Rayon`), et ce qu'on y fait (`Mettre`, `Jeter`, `Confier`, `Troquer`) ; l'image les dit en lignes de cases (`Vue`), comme toutes les listes d'un comptoir |
| `src/bulle/besoins.rs` | manger, dormir, travailler, acheter : les comptoirs et leurs choix, les primes |
| `src/bulle/commerce.rs` | les denrées, leurs prix, la charge et la mule |
| `src/sim/matiere.rs`, `src/bulle/matiere.rs` | les réserves de chaque lieu (`Remise`, `besoin()`, `avance()`), les routes coupées (`route_coupee()`), les pénuries et leurs suites ; barrer une route. Tout ce qui se fabrique passe par `puiser()` |
| `src/bulle/metiers.rs` | forge, soins, champs, discrétion : ce qui s'apprend en le faisant |
| `src/bulle/voisinage.rs`, `src/sim/voisinage.rs` | ce qu'un village fait d'un inconnu : quelqu'un vient à lui une fois par jour (`Solliciteur`, `qui_a_a_dire()`) avec un paquet, une brouille, un soupçon, un enrôlement ; la journée de travail qui nourrit et loge (`Journee`) ; où l'on arrive (`lieu_d_arrivee()`) |
| `src/sim/commerce.rs` | les denrées, les cours, les marchands, les lettres |
| `src/sim/moeurs.rs` | les usages d'un village (`Usance`, `Pli`, `coutume()`) : héritage, duel, mages, étrangers, sang ; ce qui les fait pencher (`lecon()`), ce qu'ils changent |
| `src/sim/petites_gens.rs` | métiers, champs, crimes, bagarres, prothèses, serments, harangues des habitants |
| `src/bulle/coups_bas.rs`, `src/sim/coups_bas.rs` | poison, corps maquillés, innocents accusés, mensonges (`Mystere`, `Rumeur.eventee`) ; la vérité qui ressort |
| `src/bulle/cartes.rs`, `src/sim/cartes.rs`, `jeu/src/carte.rs` | ce que chacun sait du pays (`Repere`, `de_memoire()`), les cartes qu'on dessine, vend et fausse (`Carte`, `suivre_la_carte()`). `Bulle.carte` est la nôtre : l'image ne montre qu'elle |
| `src/bulle/ailleurs.rs`, `src/sim/suites.rs`, `jeu/src/ombres.rs` | le monde sans le joueur : la même graine revécue (`sans_moi()`), comparée (`Ecarts`), et ce qui descend de ses actes (`suites_de()`) |
| `src/bulle/nouvelles.rs`, `src/sim/nouvelles.rs` | ce qu'un village sait des autres (`Nouvelle`, `Recue`), ce qui s'y déforme (`Dite`), ce que cela fait faire (`Monde.echos`). Hors de chez soi, on ne montre au joueur que ce qui est arrivé jusqu'à lui |
| `src/bulle/enquetes.rs`, `src/sim/enquetes.rs`, `jeu/src/enquete.rs` | qui a tué (`Enquete`, `Indice`, `Dit`) : témoins qui voient, confondent, couvrent ou mentent ; la trace sur place, le carnet (`I`). Le jeu ne dit jamais si le nom était le bon |
| `src/bulle/hors_la_loi.rs`, `src/sim/hors_la_loi.rs` | détrousser, forcer une porte, le camp ; têtes à prix, geôles, bandes, chasseurs de primes |
| `src/bulle/combat.rs` | les coups, les blessures, le sang, les secours |
| `jeu/src/poids.rs` | le poids des coups à l'écran : élan, recul, chute, arrêt bref ; lu par les deux rendus (`Coup.par` dit d'où vient le coup) |
| `src/bulle/mains.rs` | ce qui décide d'un coup en plus du hasard (`Main`) : souffle, côté, parade, coup appuyé, membre visé (`ou_frapper()`, commun avec la chronique), bousculer, porter |
| `src/bulle/duels.rs`, `src/sim/duels.rs` | le gant, le premier sang, la mort dans les règles ; les tournois (`Tournoi`), la triche, les paris |
| `src/bulle/defaites.rs` | être recueilli, jeté au cachot, enlevé ; en sortir |
| `src/bulle/rescapes.rs`, `src/sim/rescapes.rs` | laissé pour mort (`en_rechapper()`) : la chance (`chance_d_en_rechapper()`), et ce qu'elle coûte (`revenir_de_loin()`) : un membre, une dette, un compagnon |
| `src/bulle/bataille.rs`, `src/sim/bataille.rs` | les batailles où se tient le joueur : la mêlée, et ce que la guerre en retient |
| `src/bulle/commandement.rs`, `src/sim/tactique.rs`, `jeu/src/fanions.rs` | les ordres : aux siens (`Consigne`), à une ligne (`Tactique`, `Rangs`) ; ce que choisit un meneur (`Plans`) et la défaite dont il se souvient (`Monde.revers`). À l'étroit (`a_l_etroit()`), on ne vient qu'un par un |
| `src/bulle/animaux.rs`, `src/sim/animaux.rs`, `jeu/src/animaux.rs` | chevaux et chiens (`Animal`, `Bestiau`) : acheter, monter, charger, voler, veiller, suivre une piste |
| `src/bulle/masques.rs`, `src/sim/masques.rs` | faux noms et couleurs d'emprunt (`Masque`, `dupe()`) : ce qu'on fait sous un masque reste au masque, tant que personne ne nous reconnaît |
| `src/bulle/dettes.rs`, `src/sim/dettes.rs` | prêts, gages, recouvreurs, héritages (`Dette`, entre deux `Compte` : quelqu'un, ou une maison et celui qui la mène). Ce que doit le joueur se règle toujours dans une scène |
| `src/bulle/foi.rs`, `src/sim/foi.rs` | l'asile (`Asile`), les tombes et leurs pèlerins (`Saint`, `Pelerin`), les prêches (`Heresie`, `Credo`), les torches contre les mages. Qui a l'asile n'est pas arrêté : `arreter()` le refuse, seul `violer_l_asile()` passe outre |
| `src/bulle/feu.rs`, `src/sim/feu.rs`, `jeu/src/feu.rs` | les incendies (`Brasier`, `Brulis`, `Etincelle`) : torches, seaux, sauvetages, toits à relever. Si le joueur est là, la chronique n'allume qu'une étincelle, et la bulle joue le feu |
| `src/bulle/betes.rs`, `src/sim/betes.rs`, `jeu/src/betes.rs` | loups et ours : les mêmes meutes dans la chronique, dans la bulle et à l'écran |
| `src/bulle/ciel.rs`, `src/sim/hiver.rs`, `jeu/src/ciel.rs` | pluie, neige, brouillard, froid : le même ciel partout, calculé sans tirage (`Monde::ciel()`) |
| `src/bulle/peste.rs`, `src/sim/peste.rs` | la peste, malade par malade (`Malade`, `Fleau`) : contagion, veilles, fuites, routes barrées, la fièvre du joueur |
| `src/sim/malheurs.rs` | ce que les malheurs laissent : ce qui pèse sur quelqu'un et peut l'emporter (`Peine`, `peine_de()`), la famine en cours (`famine_ici()`), l'exode, et `monde_attendu()` : la chronique suit moins de gens quand le pays se vide |
| `src/bulle/tir.rs`, `src/sim/chasse.rs`, `jeu/src/tir.rs` | arcs, arbalètes, flèches ; le gibier, les braconniers, les chasses des nobles |
| `src/bulle/ruines.rs`, `src/sim/ruines.rs` | forts, tertres et tombeaux à l'écart des routes (`ruine_sur()`), hameaux déserts ; les reliques : qui les porte et qui les a portées |
| `src/sim/reliques.rs` | les lames qui ont un nom et les anneaux : forger, prendre, réclamer, vendre. La bulle en parle dans `src/bulle/ruines.rs` |
| `src/bulle/harnois.rs`, `src/sim/forge.rs` | ce qu'on porte : dans la bulle, quatre pièces (`Harnois`, `Morceau`) et le fil de l'arme, qui s'usent (`encaisser()`, `emousser()`) et se réparent ; dans la chronique, une `Cotte` par combattant et les commandes en cours (`Facon`). Minerai et charbon du joueur : `Commerce` |
| `src/bulle/don.rs` | le don vu de près : feu, soins, malédiction, leçons, folie |
| `src/bulle/foyer.rs` | la maison, les champs, le mariage, les héritiers, le récit des vies jouées |
| `src/bulle/hameau.rs`, `src/sim/hameau.rs` | fonder et bâtir un hameau, avec ou sans joueur ; ses habitants, ses récoltes, ses ennuis. Il coupe une route en deux (`etape()`) sans figurer parmi les `voisins` des villages |
| `src/bulle/siege.rs`, `src/sim/siege.rs` | refuser l'impôt, les gardes, l'assaut : une bataille sans guerre (`Champ.guerre` vide) |
| `src/bulle/seigneurie.rs`, `src/sim/seigneurie.rs` | tenir un village (`Tenure`, `Lieu::fief()`) : le recevoir, l'acheter, le prendre ; impôt, litiges, émeutes. Un hameau a aussi sa `Tenure` ; `Motif` dit pourquoi l'on se bat |
| `src/bulle/partie.rs` | les sauvegardes : les ordres du joueur, rejoués à la reprise ; `regles_de()` dit quelle version sait les rouvrir, et `jeu/src/sauvegarde.rs` en garde une copie (`se_garder()`) |
| `.github/workflows/versions.yml` | à chaque tag, les archives Linux et Windows jointes à la release |
| `src/bulle/visites.rs` | brigands, vengeurs, justice ; laisser passer le temps |
| `src/bulle/proces.rs`, `src/sim/proces.rs` | les audiences (`Audience`) : témoins, faux témoins, plaidoiries, sentences ; l'exil et l'échafaud du joueur |
| `src/sim/rixe.rs` | ce que la chronique retient des coups, et qui elle envoie au joueur |
| `src/bulle/route.rs` | changer d'endroit : prendre la route, y faire des rencontres, arriver |
| `src/bulle/pieces.rs` | l'intérieur des bâtiments : murs, meubles, coffres, lits, cage |
| `src/bulle/interieur.rs` | qui est dedans et ce qu'on en voit, les portes fermées, les coffres, les dormeurs, l'évasion |
| `src/bulle/plan.rs` | le plan d'un village ou d'une route, et la recherche de chemin. `Allure` dit comment les maisons se rangent, sans rien tirer dans l'histoire |
| `jeu/` | le jeu, un programme à part : `main.rs` (Bevy, le décor), `silhouettes.rs` (les gens), `panneaux.rs` (les textes), `commandes.rs` (souris, clavier, vue), `manette.rs` (la manette : elle appuie sur les touches du clavier, sans règle à elle), `gestes.rs` (la liste `F1` de ce qu'on peut faire, commune au clavier et à la manette : un nouvel ordre y prend sa ligne), `peinture.rs` (le sol), `carte.rs` (la carte du royaume), `sauvegarde.rs` (menu et sauvegarde auto), `accueil.rs` (l'écran de départ, les réglages, le repli sur le rendu simple). Ce qui se prépare au début va dans `Lever`, pas dans `Startup` : la partie n'est pas encore là |
| `jeu/src/basse_cour.rs`, `jeu/src/pixel/cour.rs` | ce qui entoure les maisons, dans les deux rendus : potagers, bois, linge, bancs, poules et cochons, étals du marché. Du décor : rien n'y barre le passage, un test le vérifie |
| `jeu/CHARTE_GRAPHIQUE.md` | le style du rendu pixel : palette, proportions, lumière, interdits, marche à suivre |
| `jeu/src/pixel/` | le rendu pixel, celui par défaut, qui double les silhouettes du rendu simple et n'invente rien : `mod.rs` (lumière, caméra, fumées ; `Masque` dit qui est caché), `glaise.rs` (la pâte à modeler et ses peaux), `palette.rs` (les teintes, en rampes), `rideau.rs` (rien ne se montre à moitié bâti), `mesure.rs` (la grille et les à-coups, prouvés par Kani), `vernis.rs` (la dernière passe : palette et grille des panneaux), `controle.rs` (`--photo` juge son image). Le lieu : `terre.rs` (le sol peint, `Eaux`), `decor.rs` (relief et eau), `batiments.rs`, `interieurs.rs` (les pièces, les ruines, ce qui reste d'un incendie), `ouvrages.rs` (murs, pieux, ponts, pontons, chantiers), `flore.rs`, `saison.rs` (ce que le mois change), `cour.rs` (potagers, linge, volaille), `merveilles.rs` (hors des routes), `passages.rs` (bateau, attelage, siège, foire, tentes), `lueurs.rs` (les lampes, cuites d'avance), `volee.rs` (papillons, oiseaux : rien que du décor). Ceux qui y vivent, peints et non modelés : `toile.rs` (les pinceaux), `corps.rs`, `visages.rs`, `betail.rs`, et `gens.rs` qui choisit l'image ; `effets.rs` (flèches, sang, feux). L'écran : `interface.rs`, `police.rs` (dessinée lettre par lettre), `parchemin.rs` (la carte), `frontispice.rs` (l'écran de départ : des vues du jeu, dans `jeu/assets/accueil/`). `matiere.wesl` peint les surfaces, `ecran.wesl` fait contours, reflets, brume et palette |
| `src/sim/retombees.rs` | ce qu'un domaine fait à un autre (`vie_des_retombees()`) : foire et peste, crue et moisson, paix et brigands, surnom et duels. Chaque retombée change quelque chose et cite sa cause |
| `src/textes.rs`, `src/noms.rs` | les tournures (`dementi()` écarte celles que la date ou le lieu dément), les noms |
| `src/sim/precisions.rs` | la phrase vraie de plus à la fin d'un récit (`preciser()`, `faits()`) : une nouvelle sorte se range dans `SORTES` et dans `textes.rs` |
| `src/alea.rs` | le hasard, reproductible |
| `src/export.rs` | les pages markdown, la recherche des récits |
| `src/vivant.rs` | le mode vivant : tenir le dossier à jour, reprendre |
| `src/observatoire.rs`, `.html` | la carte : `.rs` note ce qui change chaque mois, `.html` l'affiche, en direct ou dans un fichier |
| `src/serveur.rs` | le serveur local de la carte en direct ; `Jeu`, dans `main.rs`, lui répond |
| `src/terminal.rs` | couleurs, cadres, graphiques et repli du texte dans le terminal. `Niveau` et `Signes` disent ce qu'il sait montrer : tout ornement a sa version pauvre ; rien que la bibliothèque standard |
| `src/base.rs` | l'export SQLite |
| `tests/bulle/` | les essais de la bulle, un fichier par thème, un seul programme : ils partagent leurs mondes |
| `tests/commun/mod.rs` | `ensemble()` : une graine par fil, jamais plus de fils que de cœurs. Dans `tests/bulle/main.rs`, `monde()` ne joue un monde qu'une fois et le recopie. `GRAINES=100 cargo test --release` joue les mêmes essais sur d'autres mondes |
| `examples/equilibre.rs` | des centaines de vies jouées par des robots : de quoi l'on tombe, ce qu'on gagne, les choix que personne ne prend. Trois vies longues (bâtisseur, capitaine, seigneur) essaient la suite du jeu. Avec `verifier`, échoue si une façon de vivre sort de ses `bornes()`, si une journée de prime ne rapporte plus davantage qu'une journée aux champs, ou si un ordre n'est essayé par aucun robot |
| `examples/sante.rs` | huit mondes de mille ans, sans joueur : métiers, noms, naissances et morts, or, liens, causes, variété des récits. `MESURES` dit ce que chaque chiffre doit `tenir`, et où l'on veut l'amener (`viser`). Avec `verifier`, échoue si l'un sort de ce qu'il doit tenir |
| `src/wiki/` | les pages du wiki, incluses dans la documentation par `src/lib.rs` |

## Travailler

- Une branche par sujet. Commits au format Conventional Commits, en français : `feat: ajoute les amitiés`.
- **Chaque fusion dans `main` donne une version** : un tag annoté `vX.Y.Z`, celui de `Cargo.toml`, et une release GitHub aux notes écrites sur le modèle [.github/patchnote.md](.github/patchnote.md). La fusion n'est finie qu'une fois la release en ligne, avec ses deux archives. Le dernier chiffre augmente à chaque fusion ; le deuxième, si les mondes ou les parties d'avant ne se reprennent plus.
- Avant chaque commit : `cargo test --release`, et `cargo build` dans `jeu/` si la bulle ou le jeu a changé.
- **Une règle qui se vérifie s'écrit pour la machine**, pas ici : d'abord le compilateur (champ privé), sinon `Monde::lois()`, sinon une mesure de `sante`. Kani seulement pour une petite fonction pure dont tout dépend. Voir [src/wiki/lois.md](src/wiki/lois.md).
- **Un essai pose sa scène, il ne l'attend pas** : donner l'or, l'arme, le caractère qu'il faut, plutôt que d'ajouter des graines jusqu'à ce que cela arrive. Avant une version, lancer deux ou trois autres séries de mondes avec `GRAINES` : ce qui tombe est un essai fragile, ou un vrai bug.
- **Toute nouveauté du jeu passe par les robots** : leur apprendre à s'en servir dans `vouloir()`, lancer `cargo run --release --no-default-features --example equilibre -- verifier` (trois minutes) avant et après, et dire dans les notes de version ce qui a bougé. Une borne ne s'élargit que si c'est voulu. GitHub refait ce contrôle à chaque envoi.
- **Toute règle du monde passe par mille ans** : `cargo run --release --no-default-features --example sante -- verifier` (moins d'une minute) avant et après, et dire dans les notes de version ce qui a bougé. Quand une mesure progresse, resserrer ce qu'elle doit `tenir`. GitHub refait aussi ce contrôle.
- Une fonctionnalité et sa documentation vont dans le même commit : `src/wiki/jouer.md` pour le joueur, `src/wiki/histoires.md` pour les habitants. Le README ne change que si la façon de lancer change. Partout, on remplace plutôt qu'on n'ajoute.
- Une règle qui surprend s'explique dans une page de `src/wiki/`, avec un exemple que `cargo test` exécute. `cargo wiki` ouvre le tout.
- Supprimer ce qui ne sert plus. Demander à l'utilisateur avant d'ajouter une dépendance.
- Ne pas lancer `cargo fmt` : le code a un style compact, qu'il réécrirait en grande partie.
- Pas de ligne de plus de 300 caractères, sauf dans `textes.rs`. `cargo clippy` ne doit rien signaler de nouveau.

**Changer l'histoire est permis, jamais par accident.** Si le test des empreintes échoue après un changement voulu : recopier les nouvelles empreintes, augmenter le deuxième chiffre de la version dans `Cargo.toml` et prévenir l'utilisateur. L'augmenter aussi si le nom ou le dossier des pages change, car les mondes vivants en cours en dépendent. Pour la bulle, augmenter en plus `REGLES`, dans `src/bulle/partie.rs` : un test le rappelle, et les parties sauvegardées en dépendent.
