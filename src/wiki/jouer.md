# Jouer


```sh
cd jeu
cargo run --release
```

Des villages vus de dessus, où tu es un inconnu parmi de vrais habitants. La première compilation prend quelques minutes, à cause du moteur graphique Bevy. Sous Debian ou Ubuntu, il lui faut `libudev-dev`, `libwayland-dev` et `libxkbcommon-dev`.

L'écran de départ propose de reprendre, de commencer dans un monde au choix (son numéro, son âge, la vie qu'on y prend, et son visage), et de régler l'image, le plein écran et la sauvegarde. `cargo run --release -- --graine 10` y va tout droit.

Le jeu se montre en volume et en gros pixels : vue de biais, ombres qui tournent avec l'heure, torches, brume et reflets. Derrière un toit ou sous les arbres, ce qui te cache s'ouvre devant toi. Sans vraie carte graphique, ou si cette image n'a pas pu s'afficher, il passe seul au rendu simple, vu d'aplomb. `F10` change de l'un à l'autre en pleine partie.

## Les touches

| Commande | Effet |
|---|---|
| clic droit | aller, ou parler à quelqu'un |
| clic gauche | regarder quelqu'un |
| `ZQSD` ou flèches, molette | déplacer la vue, zoomer par crans ; `C` revient sur toi |
| `F` | attaquer la personne visée, ou l'achever si elle est à terre |
| `K` | détrousser la personne visée |
| `R` | proposer à quelqu'un de te suivre ; `Tab` dirige chacun des tiens tour à tour |
| `H` | crier un ordre aux tiens, ou à la ligne que tu mènes ; si tu en diriges un, à lui seul |
| `P` | payer ce qu'on exige de toi, ou te rendre si tu n'as pas la somme |
| clic droit sur un bâtiment | y entrer, et voir ce qui s'y propose ; un clic ou les chiffres choisissent. Dedans, sur un coffre : l'ouvrir |
| `V` | louer tes bras au champ le plus proche |
| `T` | laisser passer une année ; elle s'arrête si quelqu'un vient te trouver |
| `B`, `E` | panser (toi, si tu ne vises personne), fouiller quelqu'un à terre ; `E` sur l'un des tiens l'équipe avec ton butin |
| `J` | appeler le don, si tu le portes |
| `O` | changer d'habit et de nom, ou reprendre les tiens |
| `U` | monter à cheval ou en descendre ; de loin, siffler le tien ; près de celui d'un autre, le voler |
| `N` | bâtir là où tu te tiens : un hameau ou un camp au bord d'une route, puis tout le reste |
| `G`, `Y`, `X` | se mettre en garde, garder l'arc au dos, tout arrêter |
| `Q`, `Z`, Maj, Ctrl | choisir où frapper, appuyer le prochain coup, un pas en arrière, bousculer |
| `I` | charger sur ton dos quelqu'un qui est à terre, ou le poser ; sinon, ce que tu as entendu sur les morts |
| `F2`, `F3` | ton sac, et ce que chacun porte ; les tiens, comment ils vont et ce qu'ils font |
| `F4` | te demander ce que tu veux, et le jurer |
| `M`, `L` | ta carte, le récit de ta vie |
| Espace, `1` `2` `3` | pause, vitesse |

Personne n'a à retenir ce tableau : **`F1` montre ce que tu peux faire, là, maintenant**, avec celui que tu regardes ou sans lui, et le monde attend. Un clic, ou les flèches et Entrée, choisit. Ce qui n'aurait aucun effet ne s'y trouve pas : le cheval n'y est que s'il y en a un, le don que si tu le portes, la garde que si l'on te menace. Sur un clavier français, `Q` et `Z` du tableau sont `A` et `W` ; la liste, elle, nomme les touches de ton clavier.

À un comptoir, ce qui va ensemble tient sur une ligne : la table où l'on joue, les bêtes au bout du champ, le fond de l'échoppe. S'il y a plus de neuf choses à dire, la dernière ligne tourne la page.

### Le sac, les tiens, l'étal

Trois écrans se tiennent à la souris, aux flèches avec Entrée, ou à la manette. **Le sac** (`F2`) met côte à côte ce que tu portes et ce que tu as ramassé, avec ce que vaut chaque chose : tu mets ce que tu veux, même si c'est moins bon, et l'ancien prend sa place dans le sac. Les noms en haut passent à chacun des tiens présents. **Les tiens** (`F3`) dit comment va chacun et lui confie une tâche sans aller le trouver. Ces deux-là arrêtent le monde. **L'étal** s'ouvre au marché : une ligne par denrée, ce qu'elle coûte, ce qu'on t'en donne, ce que tu en portes. Lui n'arrête rien. Jeter et laisser partir se demandent deux fois.

### À la manette

Une manette Xbox, ou une autre du même genre, se branche quand on veut. Dès qu'on y touche, l'écran nomme ses boutons ; dès qu'on revient au clavier ou à la souris, il redit les touches.

| Bouton | Effet |
|---|---|
| stick gauche | marcher |
| stick droit | montrer quelque chose de loin ; sans lui, un anneau se pose sur ce que tu as devant toi |
| `A` | parler, entrer, ouvrir ; dans une liste, choisir |
| `B` | s'arrêter, fermer |
| `X` | attaquer, achever, dépecer : d'abord celui qui te menace, sinon celui que montre l'anneau |
| `Y` | ce que tu peux faire, avec celui que montre l'anneau ou sans lui ; le monde attend |
| `LT` tenu, `RT`, `LB`, `RB` | se garder, bousculer, un pas en arrière, appuyer le prochain coup |
| croix | crier un ordre, panser, choisir où frapper, diriger chacun des tiens ; dans une liste, monter et descendre ; sur l'étal, dans le sac, aller d'une case à l'autre |
| Start, Select | pause, carte |
| sticks enfoncés | à gauche la vitesse, à droite le zoom |

## Reprendre la vie d'un autre

Au lieu d'arriver en inconnu, tu peux te réveiller dans la peau de quelqu'un qui vit déjà là, avec son toit, ses proches, ses dettes et ses ennemis. Ce n'est pas un rôle écrit d'avance : tout ce qui pèse sur lui est vraiment arrivé, et le journal dit d'où cela vient.

```sh
cargo run -- --graine 10 --destin mage
cargo run -- --graine 10 --qui "Oriane Gaudry"
```

Les destins sont `forcat`, `ruine`, `veuf`, `mage`, `deserteur`, `orphelin` et `traque`. Un monde ne les offre pas tous : s'il en manque un, le jeu dit lesquels il a. `F9` puis `V` montre ceux du monde où tu joues, et quand tu meurs, un chiffre reprend l'une de ces vies là où en est le monde.

## Regarder sans être personne

Le monde n'a pas besoin de toi, et tu peux te contenter de le regarder : la dernière ligne d'une nouvelle partie, `--regarder`, ou `N` quand tu viens de mourir.

```sh
cargo run --release -- --graine 10 --regarder
```

Personne ne te voit et tu ne touches à rien. Un clic droit suit quelqu'un des yeux : tu entres chez lui, tu entends ce qu'on lui dit, et tu changes de village quand il en change. `N` montre ce qui vient d'arriver de grave ailleurs, et y mène ; de là, on choisit aussi un village. `T` laisse passer une année, et le journal en dit le plus important.

`R` entre dans la vie de celui que tu regardes. Ne se prennent pas les enfants, les malades, ceux qui sont en route ou qu'un autre tient. C'est alors une partie comme les autres, jusqu'à sa mort.

### Traduire un instantané du grand monde

`cargo run --release -- traduire /tmp/montfaucon.chr --maximum 40` construit et vérifie un petit `Monde` depuis un fichier produit par `chronique descendre`, sans écrire de partie.
Pour le regarder dans Bevy :

```sh
cd jeu
cargo run --release -- --instantane /tmp/montfaucon.chr --rendu pixel
```

Sans `--qui`, `--instantane` implique le mode spectateur ; `--regarder` peut aussi être écrit explicitement. Pour jouer une personne du fichier :

```sh
cd jeu
cargo run --release -- --instantane /tmp/montfaucon.chr --qui "Nom Entier" --rendu pixel
cargo run --release -- --instantane /tmp/montfaucon.chr --qui '#14884' --rendu pixel
```

Le nom entier ne dépend pas de la casse. `#Aid` désigne l'identifiant du registre du grand monde et lève les homonymes ; des guillemets protègent le `#` dans le shell.
La recherche parcourt tous les foyers, pas seulement ceux qui rentrent dans la traduction par défaut.
Le foyer entier de la personne, morts comprises, est imposé, puis les autres foyers complètent `--maximum N` (120 par défaut, 500 au maximum).
Une homonymie, une personne morte, un enfant ou une vie non libre sont refusés avec un message explicite.
Le fichier est relu et traduit à chaque ouverture. `--rendu simple` montre le même monde à plat ; `--photo`, `--heure` et `--mois` permettent d'en prendre une image. Après le réglage du mois, `vie_libre` est revérifié avant `Bulle::dans_la_peau`.
Le monde d'accueil est technique et borné : le plan affiché est dérivé du petit `Monde`, pas copié depuis la rue du grand monde. Le plan physique, l'or et les maisons nobles du grand monde ne sont pas traduits.
Aucun fichier `.partie` n'est créé, en spectateur comme dans une vie choisie. `R` peut aussi entrer dans une vie depuis le mode spectateur, sans sauvegarde.
Le format de partie actuel ne contient pas la traduction : fermer cette session importée la perd, et la rouvrir durablement reste un travail à part.

## Survivre

Il faut manger chaque jour, sinon tes forces s'en vont et tu finis par terre. La taverne nourrit et loge, la forge et l'atelier vendent armes et protections et rachètent ton butin, la chapelle soigne et donne du pain à qui n'a rien. Qui travaille mange à la marmite de midi et dort dans la paille sans payer. Les champs paient selon la saison, la forge toute l'année, et des mains habiles valent deux pièces, puis trois. En quelques jours, de quoi s'acheter un couteau ; en trois semaines, une épée. Il y a plus court : porter un paquet au village d'à côté, chasser les brigands d'une route contre une prime, ou ouvrir le paquet et vendre ce qu'il y a dedans. Qui apporte quelque chose au village, un ballot, un paquet, une route libre, y mange et y dort ce jour-là sans payer, lui et les siens.

Une prime vaut plusieurs journées de champs, et tu gardes ce que les brigands avaient enterré. N'y va pas seul : tant qu'elle est promise, ceux qui te suivent le font pour une part, sans avance, et rentrent chez eux une fois payés. Si tu traînes huit mois, le village cherche quelqu'un d'autre et tes associés s'en vont. Si la route est déjà vide, personne ne paie.

## On vient te trouver

Tu es sans attache, donc utile. Presque chaque jour, quelqu'un quitte ce qu'il fait et marche vers toi : il a un paquet ou une lettre à faire porter, une brouille à te faire juger, une bourse disparue le jour de ton arrivée, ou une guerre et pas assez de bras. Rien n'est monté pour toi : la brouille est ancienne, le vol a eu lieu. Tu peux répondre que ce n'est pas ton affaire, et l'un d'eux ira peut-être la régler devant toi. Si tu ne dis pas où commencer, tu arrives dans le village où l'air est le plus lourd.

## Apprendre

Forge, soins, champs, discrétion : on progresse en le faisant, ou en payant une journée auprès de quelqu'un qui sait. Un bon forgeron tire une épée de deux ballots de fer, un bon soigneur remet la bande sur pied plus vite, un bon paysan gagne mieux et fait mieux rendre son hameau, et une porte cède sans bruit à qui a l'habitude. Tes compagnons ont leurs savoirs, et les mettent à ton service.

## Se battre

Chaque membre se blesse à part : on lâche prise, on boite, on rampe, on perd son sang. S'effondrer n'est pas mourir, sauf si personne n'arrête le sang ou si quelqu'un te hait assez pour finir. Tu arrives sans arme et sans savoir te battre ; tu progresses en prenant des coups. La famille, les amis et les chevaliers viennent en aide à ceux que tu frappes, et la chronique s'en souvient. Un membre frappé une fois de trop est perdu pour de bon, à moins de t'en faire tailler un de bois ou de fer. Après ta mort, `R` te fait reprendre la vie d'un compagnon présent, d'un héritier, ou d'un autre inconnu dans le même monde.

Le reste est dans ta main :

- **Le souffle.** Chaque coup en coûte, plus encore avec une arme lourde, des mailles ou des années. À bout, on frappe mollement et de travers. Se tenir en garde le rend deux fois plus vite.
- **La garde.** Tenue, elle amortit. Levée juste quand le bras d'en face part, elle arrête le coup, et l'autre reste un instant sans défense.
- **Lire les corps.** Qui va frapper se ramasse d'abord, le buste en arrière, puis part avec son bras. Qui prend un coup recule d'autant plus que le coup est fort. Un vrai choc, donné ou reçu, arrête tout un instant, à la vitesse 1.
- **Le coup appuyé.** Il part lentement, frappe presque deux fois plus fort et enfonce une garde tenue. Manqué, il t'emporte. Celui d'en face, tu le vois venir : recule.
- **Le côté.** De flanc on touche mieux, de dos bien mieux encore, et la garde n'y sert à rien. Pendant qu'il arme son coup ou cherche son équilibre, il ne se tourne pas : un clic droit à deux pas te change de place sans rompre. À plusieurs, eux aussi se répartissent autour de toi.
- **Où frapper.** La tête est difficile, les jambes empêchent de fuir, le bras droit tient l'arme. La haine vise la tête, les gardes visent les jambes.
- **L'épaule.** Contre un mur, il met deux fois plus de temps à se reprendre. Au bord du fleuve, il tombe dedans. S'il se noie, c'est un meurtre.
- **Le dos.** Un blessé se porte, lentement, loin de ceux qui voudraient finir. Les gens d'ici ramènent les leurs chez eux.

## Dans les règles

Parle à quelqu'un qui a une arme et défie-le devant tous : au premier sang, pour dix pièces, ou à mort si l'un de vous en veut assez à l'autre. Il peut refuser, et on en rira. Dans le cercle, personne ne s'en mêle, et tuer n'est pas un meurtre. Celui que tu tiens à tes pieds, tu peux le laisser vivre. Si c'est toi qu'on défie, ramasse le gant ou porte ta honte.

Si l'on te dit brave, attends-toi à en voir venir : des jeunes qui n'ont rien contre toi, et qui veulent ton nom.

Le Haut-Siège annonce ses tournois trois mois à l'avance, et toutes les tavernes en parlent. Le mois venu, inscris-toi au manoir : trois adversaires, trois touches chacun. On parie à la taverne, on paie l'écuyer d'en face si l'on n'a pas peur d'être chassé, et l'on tend la main au vaincu, ou pas. Un héritier couché dans la boue ne l'oubliera jamais.

## Pourquoi

Regarde quelqu'un : sa fiche dit l'air qu'il te fait. Il t'aime bien, se méfie, te hait. Elle dit aussi pourquoi, mais seulement si tu peux le savoir : tu y étais avec lui, ou vous vous êtes parlé. Sinon, un visage fermé reste un visage fermé, et il faut aller demander. On te parle de ce que tu as fait, en bien comme en mal.

Aucun village n'est bâti comme le voisin. Ici les maisons se serrent autour du puits, là elles suivent une seule rue, ailleurs elles font un rond ou se tiennent loin les unes des autres. La montagne nourrit dix toits et deux champs, la vallée le double. Le journal te le dit la première fois que tu arrives.

Quand tu reviens dans un village, le journal dit ce qui s'y est passé sans toi. D'abord ce qui vient de tes actes, avec l'acte : tu avais donné raison à l'un, et l'autre l'a frappé ; tu avais volé, et un innocent est accusé.

Les grandes affaires mettent des mois à passer d'un village à l'autre, et moins l'hiver que l'été. En arrivant, on te raconte ce qu'on sait ici, parfois avec le mauvais prénom. Si tu sais ce que les autres ignorent encore, va à la taverne et dis-le : on te nourrit pour cela. Tu peux en rajouter, on te paiera même un peu ; le jour où la vraie histoire arrive, on se souvient de qui racontait l'autre.

## Les usages

Tous les villages ne jugent pas pareil, et la taverne te le dira. Ici, refuser un gant te suit toute ta vie ; là, tuer en duel mène devant le juge. Ici, un mort se rachète en or ; là, la corde vient vite. L'étranger mange à table, ou paie plus cher tant qu'il n'a pas de toit. À ta mort, tes enfants partagent, ou l'aîné prend tout.

Ce que tu fais compte : un mage qui soigne ou qui brûle, un duel de trop, une charrette quand on n'y croyait plus. Un seigneur peut changer un usage d'un mot, et on le lui fera sentir. [Le détail](crate::wiki::usages).

## Perdre

Celui qui te met à terre décide de la suite. Le seigneur te jette au cachot, des brigands t'emmènent, ou quelqu'un de bon te porte chez lui. Paie, purge ta peine, évade-toi, ou défie leur chef.

Tu n'as pas de quoi payer ? `P` quand même. Aux gardes et aux chasseurs de primes, tu tends les poignets : le cachot, mais avec tes deux bras. À qui vient se venger, tu donnes ce que tu as, et tu dois le reste dans l'année. Si tu te bats, le premier membre qu'on te tranche te met à terre.

La mort aussi rate son coup. Laissé pour mort, tu rouvres parfois les yeux chez quelqu'un qui t'a veillé un mois : sans ta bourse, avec une dette envers lui, un bras ou une jambe en moins, ou un compagnon qui n'a pas voulu voir ça deux fois. Tombé sur une route, on te porte au village le plus proche. Mais la chance s'use : chaque membre perdu, chaque balafre en enlève. Du bois ou du fer en rendent la moitié.

Rien ne te rattrape là où tu as choisi de risquer ta vie : une bataille, un duel à mort, l'échafaud. En duel, tout de même, celui qui te tient à sa merci se contente parfois de ta main, ou de ton visage.

## Le procès

Quand on t'accuse, on te convoque : un mois ou deux pour te présenter au manoir. D'ici là, trouve ceux qui parleront contre toi. On achète un silence, on fait peur, on demande à un ami de venir. Devant le juge, nie, avoue, paie, accuse quelqu'un d'autre, ou demande que le fer décide. Au bout, la porte, trois ans d'exil, ou une nuit au cachot avant l'échafaud. Si tu ne viens pas, on te juge sans toi, et ta tête a un prix. Du fond d'un cachot, tu peux aussi exiger d'être jugé.

Les procès des autres se jouent au même endroit : parle pour quelqu'un, ou contre lui, même si tu n'as rien vu.

## Ce qui revient te chercher

Un parent de ta victime peut mettre des années à se préparer, puis se présenter devant toi. Quelqu'un que tu as sauvé peut refaire la route pour te remercier. Des brigands, de vrais habitants des villages voisins, viennent prendre des bourses, la tienne ou celle des autres : paie, bats-toi, ou défends quelqu'un qui s'en souviendra.

## L'ennemi juré

Celui que tu couches dans la boue se relève parfois en jurant quelque chose. Il s'entraîne, et un an ou deux plus tard il revient, mieux armé, avec du monde. À terre, il te prend ta lame et ta bourse ; à terre, c'est lui qui recommencera. `P` te fait plier le genou : il prend tout, on te dira lâche, et cela suffit parfois.

On peut le tuer. On peut aussi le panser après l'avoir battu, ou aller lui tendre la main chez lui, une fois par mois. Plus vous vous êtes battus, plus il hésite à la refuser, et celui qui la prend te suivra pour rien.

## La route

Marche jusqu'au bout d'un chemin pour partir vers le village voisin. Entre les deux, il y a une route à traverser à pied : des voyageurs, des brigands en embuscade, parfois un blessé que tu peux sauver ou laisser. Fuir ne suffit pas toujours, car celui qui te court après te suit. Un compagnon à terre que tu abandonnes s'en souvient, s'il survit.

## Le fleuve

Il descend des montagnes à la mer, de village en village. Entre chez le passeur, près des planches : il t'emmène, toi et les tiens, contre quelques pièces. On va plus vite que par la route, surtout en descendant. Avec ta propre barque, tu voyages sans rien payer au passeur, et tu peux gagner ta journée en menant les gens d'une rive à l'autre.

Des seigneurs tendent une chaîne en travers de l'eau et font payer. De nuit, on peut se glisser dessous, mieux à deux qu'à six ; pris, tu paies quatre fois, ou ta tête est mise à prix. Là où des brigands tiennent la route, ils tirent aussi les barques vers la berge. Si tu tiens un village au bord de l'eau, tends ta propre chaîne : elle rapporte, et tes voisins t'en voudront.

À la fonte et aux pluies d'automne, le fleuve peut monter dans les rues. Une barque se retourne alors facilement, et tes ballots coulent. Quand quelqu'un crie du côté des planches, tu as quelques heures pour plonger. Personne ne t'y oblige.

## Les chandelles

Dans un ou deux villages du royaume, quelqu'un vend des chandelles et s'en sort trop bien. Si tu as volé, si l'on cherche ta tête ou si l'on t'aime bien, on te montre la seconde porte.

- **Racheter** : une lame volée s'y vend, moins cher, mais sans question.
- **Une besogne** : une bourse à vider, quelqu'un à coucher. On te paie quand c'est fait.
- **Un nom** : tu paies, et quelqu'un d'autre se salit les mains. Il dit parfois de la part de qui.
- **Un coup à plusieurs** : le coffre d'un manoir, la charrette de l'impôt, ou un ami à sortir du cachot.

Quelqu'un peut vous avoir vendus à l'intendant. Toi aussi, tu peux le faire : au manoir, on paie pour savoir quelle nuit. La guilde recompte toujours ceux qui savaient.

## Les sièges

Une guerre qui tourne mal finit devant une porte : des pieux autour du manoir, des tentes dans le pré. Le siège dure des mois, jusqu'à ce que quelqu'un entre, se rende ou gèle.

- **Dans les tentes**, on propose ses bras : des échelles à l'aube, un bélier à bâtir en une journée, une galerie à creuser sous le mur au risque d'y rester, ou siffler la nuit sous la petite porte des cuisines, au cas où quelqu'un dedans aurait un compte à régler. On peut aussi attendre qu'ils aient faim.
- **Au manoir**, « monter sur les murs » : tenir avec eux, vider un ballot de grain dans leur cuisine, sortir de nuit brûler le bélier. Ou tirer soi-même le verrou, contre de l'or, et passer pour un parjure le reste de sa vie.
- **L'assaut** se joue : tant que le mur tient, ce sont des pierres et des flèches ; ensuite, il y a un trou, et tout le monde y court. Deux assauts repoussés, et l'on plie les tentes.

## Ce qui rassemble un village

Un jour vaut un mois : ce que la chronique vient d'écrire se joue le jour même, et tu peux y être.

- **Le matin**, la cloche : on enterre quelqu'un, devant la chapelle. Le soir, les siens veillent.
- **À midi**, on se presse à la porte d'un nouveau-né.
- **L'après-midi**, deux voisins qui s'en veulent se le disent sur la place, et l'on fait cercle.
- **Dès deux heures**, des noces, jusqu'à la nuit. Dehors s'il fait beau, à la taverne sinon.
- **Un soir sur trois**, le plus vieux du village raconte ce qu'il a vu de plus grave. C'est arrivé, et il y était.

Rien à faire de particulier : reste là un moment, l'arme au fourreau. Ceux dont c'est le jour s'en souviendront.

Le reste de la journée dit aussi des choses, si tu regardes. Deux qui s'aiment sortent le même soir et se tiennent l'un près de l'autre ; deux qui ne peuvent plus se voir s'évitent sur la place. Qui vient d'enterrer un proche ne met plus les pieds à la taverne pendant trois mois, et on le trouve à midi devant la chapelle. À la moisson, par beau temps, le village se vide dans les champs jusqu'au soir ; l'hiver, on fend du bois devant sa porte.

Le reste du temps, chaque heure a son endroit. Le puits le matin et en fin d'après-midi, où l'on apprend tout ; la place à midi ; par beau temps, le pas de l'atelier dans la journée, les bancs devant la taverne et le pas des portes le soir.

### Tendre l'oreille

Les gens se parlent, et pas de toi le plus souvent. Arrête-toi à quelques pas de deux personnes : un mort qu'on pleure, un frère à la guerre, ce qui manque dans les remises, une vieille rancune. Rien n'est inventé, tout est arrivé, et la chronique le sait. Les plus vieux ont connu un autre temps, et le disent à ceux qui ne l'ont pas vu.

- **Un bruit qui court** passe d'une bouche à l'autre sous tes yeux, et tu l'apprends en même temps. Il peut être faux.
- **S'ils parlent de toi**, ils le font de loin. Approche, et ils se taisent.
- Celui qui vient te poser une question attend un moment, puis s'en va.

## Les foires

Une fois l'an, à l'automne, un village tient sa foire. Elle dure une journée. On la crie le mois d'avant, et tout le monde vient : ceux qui t'aiment, et ceux qui t'ont juré quelque chose, même de très loin.

- **La sciure** : trois adversaires, du moins fort au plus fort, deux chutes chacun. Regarde comment il se tient avant de bouger ; les malins mentent aussi avec les épaules.
- **La course**, si tu as un cheval : quatre morceaux de piste, un souffle à ménager, et une botte à placer si personne ne regarde.
- **Les étals** : une thériaque qui guérit, une cotte à moitié prix, quelque chose de joli à offrir. Pas tout, pas tous les ans.
- **Les bourses** : la leur, avec un couteau dans la manche. La tienne, quand on te bouscule.

## Les voiles

Certains étés, une corne sonne au bord du fleuve. Le bateau met moins d'une minute à toucher le quai. Tu peux rassembler ceux qui tiennent debout, dire au village de payer, filer dans les bois ou leur faire signe. Une chaîne en travers du fleuve les arrête une fois sur deux, pour toi et pour tous ceux d'amont.

Si tu tombes sur les planches, ils t'emmèneront peut-être. Si tu te bats avec eux, il y a un banc de nage pour toi, et une corde pour toi partout ailleurs.

## Sous les toits

Le toit se lève sur la pièce où tu entres. À la taverne, on s'attable, on boit, et parfois on se bat. La nuit, les portes se ferment et les gens dorment : force-en une, va jusqu'au coffre, et prie pour que personne ne se réveille. Au cachot, il y a une grille, un geôlier, et une porte au bout de la salle.

## Le commerce

Les marchands et les ateliers achètent et vendent grain, sel, fer, drap et fourrures. Chaque ballot est venu de quelque part par la route : le prix dépend de ce qui reste dans les greniers et les remises, et trop vendre au même endroit le fait tomber. Un village coupé du monde finit par ne plus rien avoir, et la forge par ne plus vendre d'épées. On te dira pourquoi, et celui qui en rapporte s'y fait des amis. On porte peu sur le dos, une mule porte douze ballots, mais elle ralentit et se voit de loin. Battu, tu perds tout. Du grain vendu à un village affamé le nourrit pour de bon, et il s'en souvient. Un champ et une mule n'ont pas de prix fixe non plus : c'est ce qu'on en a donné ici la dernière fois, et ce que tu paies compte pour le suivant. Après une famine, la terre ne vaut presque rien.

## Devoir et prêter

Parle à quelqu'un qui a de quoi : il te prête une petite somme sur ta parole, une grosse si ta maison sert de gage. Un an plus tard, on vient. Tu paies, tu donnes ce que tu as, ou tu te bats, et l'on reviendra. Au bout de quelques visites, la maison en gage est perdue.

Tu peux aussi prêter, à un voisin sans le sou ou à une maison ruinée. Réclame ton dû, prends des champs, ou dis que c'est oublié : chacun s'en souviendra. Une maison qui ne peut pas payer cède un village, ou oublie tes crimes. Les dettes passent aux enfants, les tiennes aussi.

## Hors la loi

`K` exige la bourse de quelqu'un : il paie, ou il se bat. Chaque crime dont on t'accuse fait monter le prix de ta tête. Dès lors, des gardes te reconnaissent, et de vrais habitants prennent la route pour toucher la somme. Au bord d'une route, `N` plante un camp à couvert : tu y enterres ton or, tu y fais venir des brigands, tu t'y terres le temps qu'on t'oublie. Avec un compagnon, tu peux y arrêter toutes les charrettes : ce qu'elles portaient est à toi, et finit par manquer aux deux bouts de la route. Pour en finir, paie au manoir ou purge ta peine.

## La mine

Un long crime ne se purge pas au cachot. On te rive un fer à la cheville, et tu creuses l'or d'un autre, un mois par jour. Étaye la galerie, ou elle finira par tomber : quand quelqu'un frappe sous les pierres, tu creuses avec les mains ou tu recules, et on s'en souviendra. Ce qui brille peut finir dans ta botte.

Parle bas aux autres, un par un. Certains te vendront pour une double ration. Quand vous êtes assez, donne le signal, et montez.

On descend aussi de son plein gré, pour la paye, ou pour glisser une lime à quelqu'un.

## Les dés

À la taverne, on joue ce qu'on a : des pièces, puis un cheval, puis une maison. Les autres aussi. L'atelier vend sous le comptoir des dés qui tombent bien ; chaque coup de plus, on te regarde un peu mieux les mains. Certains trichent aussi. Écoute rouler leurs dés, et ouvre-les au couteau si tu es sûr de toi.

Au bras de fer, regarde son visage plutôt que son bras.

## La foi

Ta tête a un prix ? À la chapelle, demande asile. Tant que tu restes près de l'autel, les gardes, les chasseurs de primes et les vengeurs s'arrêtent au seuil, puis s'en vont. Les brigands, eux, entrent. Le prêtre peut aussi plaider ta grâce, avec ce que tu as : une bourse pleine aide, des mains vides ne se tendent qu'une fois par mois, et il faut un seigneur qui veuille bien l'entendre.

Certaines chapelles portent le nom d'un mort devant qui l'on s'agenouille. Une fois l'an, tu peux y apaiser ceux à qui tu as fait du tort, tes propres haines, ou une tête abîmée par le don.

Après un malheur, quelqu'un explique pourquoi, et d'autres le croient. Parle à l'un d'eux : suis-les, prêche à ton tour, ou montre-les du doigt. On finit devant un juge pour cela, et renier sauve souvent la vie. Si l'on sait que tu es mage, ceux qui aiment les flammes viendront avec des torches : jure à genoux, ou bats-toi.

## Le feu

La nuit, devant une porte close, tu peux glisser une torche sous le chaume. Le feu prend lentement, puis d'un coup, et saute parfois au toit voisin ; la pluie et la neige le freinent, la tempête l'emporte. Si l'on t'a vu, ta tête est mise à prix. Sinon, on cherche un coupable, et ce n'est pas toujours toi.

Clic droit sur une maison qui brûle : passer des seaux, entrer chercher ceux qui manquent, sortir le coffre pour le rendre ou pour toi. Plus tu attends, plus tu risques de ne pas ressortir. On n'oublie ni celui qui est entré, ni celui qui est reparti par-derrière. Ta propre maison peut brûler : il en reste les murs, et des poutres à racheter.

## Se faire passer pour un autre

L'artisan vend un habit de pèlerin et coud des manteaux aux couleurs de la maison du lieu ; ceux qu'on fouille à terre laissent parfois les leurs. `O` te donne une autre allure et un autre nom. Change-toi sans témoin : qui te regarde faire saura. Tes amis et ta famille ne s'y trompent jamais.

Tant que le masque tient, tes crimes et les rancunes vont au faux nom, et les vengeurs repartent souvent bredouilles. Les couleurs du maître des lieux éloignent les gardes, ouvrent la barrière d'une peste et aident à entrer au manoir la nuit. Tuer devant témoins sous les couleurs d'une maison, c'est faire accuser celui qui la mène.

Mais ceux qui t'ont connu te dévisagent, surtout si tu leur parles, et les gens d'une maison connaissent leurs gens. L'un se taira ; l'autre criera ton nom, et tout ce qu'a fait le faux sera à toi d'un coup. Ôté à l'écart, le masque emporte ses crimes avec lui. D'autres que toi vivent sous un faux nom : si tu les reconnais, tu peux le crier, ou leur promettre le silence.

## Les chansons

À la taverne, on chante ce qui est arrivé, en plus grand, ailleurs, ou à la gloire du mauvais homme. Quelques-uns vont de village en village avec une vielle dans le dos : pour douze pièces, l'un d'eux chante ton plus haut fait, ou fait rire de quelqu'un qui te hait. L'air voyage sans toi. Là où on le connaît, des gens que tu n'as jamais vus ont déjà un avis sur ton compte, et celui dont on rit finit par demander qui a payé.

## Tuer sans se battre

Une fiole s'achète le soir, à quelqu'un de louche, ou se tire de la belladone quand on sait soigner : au bord d'une route, `N`. Elle se vide dans un verre à la taverne, ou dans la cruche d'une maison forcée la nuit, et met des heures à agir. Le premier coup porté dans le dos, ou dans le noir, vaut trois coups. Fouille celui que tu as tué sans témoin : tu peux arranger une mauvaise chute, ou laisser de quoi accuser un autre, une seule fois. Et à celui qui pleure un mort, tu peux dire un nom, n'importe lequel. Un mensonge peut faire s'entretuer deux familles. Il peut aussi éclater, des années après.

## Les affaires des autres

Parle aux gens. Ils te confient des lettres, des vengeances et des noms de meurtriers, et tout cela est vrai dans la chronique. Tu peux tenir parole, prévenir l'autre camp, vendre ton silence ou dénoncer au manoir. Là, tu peux aussi servir une maison et finir chevalier. Ou souffler sur la colère d'un village, jusqu'à la révolte.

## Le don

Quelques habitants du royaume le portent, et le cachent. Il brûle, referme les plaies, rend un bras perdu ou tue une terre, et chaque fois il prend des années de vie et un peu de raison. À bout, une nuit de folie peut emporter quelqu'un. Qui te voit faire le dira : on te craindra, et un dévot finira par te dénoncer. Tu peux chercher un mage pour qu'il te soigne ou t'apprenne à te tenir, le livrer au seigneur, ou naître avec le don en reprenant la vie d'un héritier.

## Le verre

Là où un mage a trop brûlé, l'herbe s'arrête et la route traverse un rond de verre noir. Tu peux le contourner.

- **Ce qui s'y lève** : des bêtes blêmes, plus lentes que toi. Elles ne se fatiguent pas, et ne prennent pas peur.
- **Ce qui brille** : des éclats, qu'on ramasse en passant dessus. Les marchands en donnent quatorze pièces, les mages ne discutent pas. Si tu as le don, un éclat dans ta poche paie à ta place, une fois.
- **Ce que tu y laisses** : ta raison, une seconde après l'autre. D'abord on t'appelle, ensuite quelqu'un marche à côté de toi. Ensuite tu te réveilles ailleurs, et il te manque quelqu'un. Tes compagnons tiennent moins longtemps que toi.
- **La refermer** : un mage debout sur le verre, dix ans de sa vie. Aucun éclat ne paie cela.

## La guerre

Au service d'une maison en guerre, tu peux rejoindre sa ligne avec ta bande. En face, ce sont de vrais nobles, de vrais chevaliers et des paysans levés dans les villages. Rien n'est joué d'avance : la ligne qui casse perd, les morts sont morts, et la guerre suit. Vaincu, tu risques le cachot ennemi ; parti avant la fin, tu es un déserteur.

Si c'est ta guerre, ton village ou ta solde, la ligne attend que tu cries, avant et pendant :

- **Foncer** passe au milieu de ceux qui se sont coupés en deux.
- **Serrer les rangs** casse une charge : épaule contre épaule, on n'est pas pris de côté.
- **Par le côté** tourne une ligne qui ne bouge pas.
- **Reculer, puis se retourner** prend ceux qui ont couru derrière. S'ils n'ont pas bougé, tu as reculé pour rien.

Celui d'en face choisit aussi, et se souvient de ce qui l'a battu.

## Commander les siens

`H` ouvre les ordres, même au milieu des coups. Tes compagnons **tiennent** la porte, le pont ou la ruelle la plus proche, le plus solide devant : là, on ne vient qu'un par un, et un fuyard ne les fait pas sortir. L'un d'eux peut prendre quelqu'un **par-derrière** pendant que tu l'occupes. Et quand c'est perdu, ils se **replient** sur toi et ne frappent plus que ce qui vous suit. Un fanion marque l'endroit à tenir.

## Louer sa bande

Avec deux compagnons ou plus, le manoir d'une maison en guerre te prend à la solde : tant par tête et par mois, et une écharpe à ses couleurs. En échange, va te battre ; six mois sans te voir sur un champ, et l'on cesse de payer. Après une victoire, laisse les tiens vider le village d'à côté, ou tiens-les.

L'autre camp paie parfois mieux, et t'envoie quelqu'un de discret. Changer d'écharpe rapporte quatre mois de solde, et un nom qui te suivra. Si c'est ta maison qui ne paie plus, sers-toi sur son village. Le grenier d'un village sans défense s'ouvre à toute bande armée, guerre ou pas, et ta tête prend de la valeur. D'autres compagnies font la même chose, et passeront un jour par chez toi.

## Le ciel

Il pleut, le brouillard cache les brigands autant que toi, et l'hiver la neige ferme des villages entiers. Dehors sans manteau, le froid te prend les jambes, puis la vie : marche, trouve un toit ou reste près des tiens. Un manteau s'achète à l'atelier, ou se coud avec une fourrure.

## La peste

Des croix à la chaux sur les portes, des rues vides, parfois une charrette en travers de la route. Tu peux veiller les malades, laisser du pain sur le seuil, payer pour sortir ou attendre la nuit. Tu peux aussi l'attraper : un lit et du pain te sauvent souvent, marcher te tue, et le prochain village saura qui l'a amenée.

## Les bêtes

Loups et ours rôdent autour des bois ; l'hiver, les loups viennent gratter aux portes. Clic droit ou `F` pour marcher dessus, puis encore pour dépecer : de quoi manger, et une peau à vendre. Celles qui ont trop tué portent un nom, et leur tête vaut de l'or.

## Chevaux et chiens

Les marchands vendent des chevaux et des chiens. Chacun a un nom, vieillit et meurt pour de bon. En selle, tu vas presque deux fois plus vite, tes jambes blessées ne comptent plus, les trajets sont deux fois plus courts et seul un autre cavalier te rattrape. Un coup porté au galop fait presque le double de dégâts. Mais un coup sur trois tombe sur le cheval, et s'il meurt tu restes un moment à terre. Il t'attend devant les portes, et des brigands qui t'enlèvent le gardent.

Le chien se jette sur ce qui t'attaque, homme ou loup, et grogne avant que des visiteurs n'arrivent, comme une sentinelle. Quand un proche pleure quelqu'un qu'on a tué sans témoin, propose-lui de faire sentir une affaire du mort : dans les six mois, si le tueur vit encore au village, le chien te mène à sa porte. Les habitants ont les leurs, qui les défendent aussi ; tuer la bête de quelqu'un, il ne te le pardonnera pas de sitôt.

## Tirer de loin

L'arc se vend à l'atelier, l'arbalète à la forge ; on y revient aussi remplir le carquois. Un mur arrête une flèche, un arbre la gêne, et à trois pas il faut se battre autrement. Un cerf ne se rattrape pas à pied : blesse-le, puis suis le sang. Les bois sont au seigneur, et ses gardes ont des yeux.

## Les lieux perdus

À l'écart de certaines routes, des murs : le fort d'une maison qui a perdu sa terre, le tertre d'un tué à la guerre, la tombe d'un mage. On y lit une vie, on y prend une lame qui a un nom ou un anneau qui coûte des années, et l'on n'y est pas toujours seul.

## Les lames qui ont un nom

On en trouve dans les ruines, un maître forgeron en fait sur commande, et l'on peut finir par forger la sienne. Elle frappe plus fort, garde le compte de ses morts et de ses maîtres, et les tiens en héritent. Mais une famille s'en souvient aussi : on viendra peut-être te la réclamer. Rends-la, vends-la, ou bats-toi.

## Ce que tu portes

Une armure se porte pièce par pièce : le torse, la tête, les bras, les jambes, en cuir ou en fer. Chaque coup tombe quelque part : un casque n'aide pas un genou. Le cuir arrête un cinquième d'un coup, le fer deux cinquièmes, mais il pèse sur ton souffle. Un carreau d'arbalète en traverse la moitié.

- **L'usure.** Ce qui prend un coup s'abîme, protège moins, puis tombe. Une lame perd son fil à chaque touche, deux fois plus vite sur du fer, et finit par casser. Ta fiche dit ce qui reste de chaque pièce, sur cent.
- **Réparer.** La forge refait le fer et le fil des lames, l'atelier le cuir, pour toute ta bande, s'il y a de quoi. Au camp, deux heures de couture et de pierre à aiguiser remontent le tout à la moitié, et plus haut si l'un de vous connaît la forge.
- **Acheter.** Le fer se vend à la forge, le cuir à l'atelier. `E` sur quelqu'un à terre lui prend tout ce qui rentre dans ton sac, dans l'état où c'est.
- **Du minerai à la lame.** Hors des routes, un col a des veines de fer et un bois donne du charbon. Deux ballots de l'un et un de l'autre font un ballot de fer à la forge, si tu sais t'y prendre. Le reste est affaire de marteau.

Une lame qui a un nom s'use comme les autres. Si elle se brise, elle garde son nom, et un maître peut la reforger.

## Une bande

Jusqu'à quatre compagnons te suivent, par dette ou contre de l'or. Ils se battent avec toi et vous pansent, mais il faut les nourrir. Chacun a ses amis, ses rancunes et une famille qui t'en voudra s'il meurt : à toi de trancher leurs disputes et de décider si leurs vieux comptes sont les tiens. Parle à l'un d'eux pour lui confier une tâche, une fois pour toutes : monter la garde et siffler quand on vient, chasser de quoi nourrir tout le monde, forger avec ton fer, soigner, louer ses bras. Si tu as une maison, il peut aussi la tenir pendant que tu voyages. À plusieurs, on peut escorter un marchand.

## Ce que tu veux

Le jeu ne te donne pas de but. Toi, si tu veux : `F4`, et tu le jures tout haut. Mettre de l'or de côté, voir tous les villages, passer maître dans un métier, posséder quatre champs, fonder un hameau, tenir un village, donner ton nom à une maison, te faire un nom, ou faire payer un mort des tiens à celui que tu crois coupable.

Un seul serment à la fois. Il reste écrit en haut à gauche, avec ce qu'il en manque. Le tenir te fait passer pour quelqu'un de juste ; y renoncer, pour quelqu'un dont la parole ne vaut rien. Et si tu meurs avant, celui dont tu prends la suite peut le reprendre : `F4` le lui propose. Personne ne le fera à sa place, sauf peut-être un de tes enfants.

## Un chez-toi

Une maison à vendre s'achète, puis des champs qui paient à la moisson. Tu peux plaire à quelqu'un, l'épouser, avoir des enfants. La vieillesse finit par venir ; ton héritier garde le toit et les terres, et on attend ses dix-huit ans s'il le faut. `L` raconte chaque vie jouée : ses faits marquants, ce qui l'a finie, et ce qui en est né.

## Tes enfants

À partir de six ans, un enfant à toi se parle comme les autres. Une journée par mois et par enfant : lui montrer ton métier, lui donner un bâton et un poteau, lui raconter ce que tu as fait, l'envoyer aux champs des autres pour deux pièces, lui parler durement. Tout s'apprend, et tout se retient. Ton absence aussi.

- **Le lit vide** : passé douze ans, celui qui t'en veut trop part une nuit. Il est dans un village voisin. Va t'asseoir à côté de lui ; ou prends-lui le bras, il s'en souviendra.
- **Tout à un seul** : tu peux promettre ce que tu as à celui que tu préfères. C'est lui que tu joueras ensuite. Les autres étaient dans la pièce.
- **La clé** : un héritier qui ne t'a rien pardonné la jette dans le puits, et la maison avec.
- **Le coffre** : si tu hérites, un frère ou une sœur peut avoir compté sur la moitié. Partage, ou attends-toi à en entendre parler.

## Un hameau

Au bord d'une route entre deux villages, soixante pièces suffisent pour planter un piquet. Tu poses chaque bâtiment où tu veux, tu y travailles avec `V`, et tes habitants avancent sans toi. Offre un toit à ceux que tu croises, ils viendront avec les leurs. Un champ demande deux paires de bras ; le grain en trop, la taverne et les ateliers remplissent la caisse, dont une part te revient à la moisson. Le hameau est un vrai lieu de la chronique : le seigneur voisin y prend l'impôt, la famine et les guerres y passent, on s'y marie, et sans palissade on le pille. Il reste à ton héritier.

## Tenir tête

Chez toi, tu peux cesser de payer l'impôt. Le seigneur prévient, puis envoie des hommes avec des torches. Confie la garde de la route à tes habitants : la forge les arme, l'atelier les protège. Si l'assaut passe, on te pille, des toits brûlent et tu plies. Repousse-le deux fois, et le hameau ne doit plus rien à personne.

## Devenir seigneur

Un village, ses gens, son impôt. Une maison en donne un au chevalier qui l'a servie et qu'elle estime, en vend un quand l'or lui manque : demande au manoir de son siège. Ou bien prends-le : avec deux compagnons au moins, appuie sur `N` au milieu d'un village qui n'est pas un siège. Plus il est en colère, plus on te suivra ; la maison enverra du monde pour le reprendre, comme pour un hameau qui ne paie plus.

Chez toi, `N` ouvre tes affaires. Tu fixes l'impôt, et un tiers va à la maison, à moins de refuser. Tu nommes des gardes et tu peux les emmener. Tu juges ceux qu'on accuse, et les petites querelles : on te dit qui s'en souvient encore, ou qu'il y a une feuille dans un coffre. Celui qui a tort a parfois une bourse. Si tu ne juges pas, on s'en passe, et on t'en veut. Quand le village n'en peut plus, quelqu'un vient te le dire. Baisse l'impôt, ou attends les fourches.

## Ta maison

Tu tiens un village et tu as soixante pièces. Dans ta grande salle, tu peux appeler un peintre.

- **Fonder** : tu choisis un blason et une devise. Le village cesse d'appartenir à la maison qui te l'avait laissé, et elle s'en souviendra. Ton conjoint et tes enfants deviennent nobles avec toi. On te laisse un an de répit.
- **Chez toi** : au manoir ou avec `N`, le coffre, l'impôt de tous tes villages, ceux que tu dois juger, tes enfants à marier. Tu peux donner une terre à quelqu'un de ta bande : il te versera une pièce sur trois, et ne sera plus à côté de toi quand on tirera les épées.
- **Les pactes** : parle à un autre chef, ou attends qu'il vienne. Si l'on attaque ton allié, il viendra te le dire en personne. Tu as deux mois pour faire sonner la cloche. Ne rien répondre, c'est répondre non.
- **La guerre** : soixante pièces au coffre, et une maison qui touche la tienne. Tu mènes les batailles si tu y vas, elles se livrent sans toi sinon. Un drap blanc arrête tout, si ceux d'en face en ont assez.
- **Le Haut-Siège** : on peut lui faire la guerre d'où qu'on soit. Celui qui s'y assoit lève un impôt sur toutes les maisons ou annonce un tournoi, une fois par an.
- **Après toi** : la maison va à son héritier, et tu continues avec lui. Si un cousin lui a volé la place, tu continues avec le cousin.

## Ta carte

`M` déroule un parchemin. Le premier jour, il n'y a dessus que le village où tu es, et ce que disent les poteaux à la sortie : un nom, une direction, pas la distance. Ce que tu as vu est à l'encre et au bon endroit. Le reste est au crayon, avec un point d'interrogation.

Demande à quelqu'un ce qu'il y a plus loin. Il te dira où il croit que c'est, et à qui il croit que c'est : plus c'est loin de chez lui, plus il se trompe, et celui qui ne t'aime pas t'enverra de l'autre côté. Un marchand laisse copier sa carte pour huit pièces. Un village que tu n'as pas revu garde la couleur de son ancien maître : la carte ne sait que ce que tu sais.

Quand tu as vu cinq villages, un seigneur paie ta carte au manoir, et ses armées la suivront. Tu peux aussi la lui vendre après avoir déplacé quelques villages. Il finira par savoir qui l'a dessinée.

## Hors des routes

Marche jusqu'au bord de l'herbe, là où il n'y a pas de poteau : tu quittes le chemin. Entre les routes, il y a des bois, des marais, des cols et des landes, une heure de marche après l'autre. Pas de barrière, pas de péage, et peu de gens pour t'y suivre.

On s'y perd. Dans les bois plus que sur la lande, la nuit et dans le brouillard plus qu'en plein jour. Personne ne te prévient : tu marches vers l'est, et tu n'y vas plus. Si l'écran dit « Quelque part », ta carte ne sait plus non plus où te mettre. Grimpe (`N`), attends le soleil, ou continue jusqu'à une route.

`N` sert aussi à tendre une toile et faire un feu : on y dort, et on n'y gèle pas. Chasser et savoir se faire discret aident à garder le nord.

Un coin de pays sur quatre cache quelque chose : une source, une grotte, des pierres debout, un chêne, une charrette couchée. Le premier à le voir lui donne un nom, et ce nom reste. D'autres sont passés là, et n'en sont pas revenus. Tu peux ramener ce qu'il en reste à ceux qui attendent, ou prendre la bourse. Au village, demande des nouvelles des absents : on te dira de quel côté ils sont partis.

## Un village au travail

Tu arrives en avril, quand les routes sont sèches. De jour, il y a du monde dehors : on tire de l'eau, on fend du bois devant sa porte, les enfants jouent sur la place, les vieux regardent passer. Un matin sur trois, chacun apporte au marché ce qu'il a de trop, et presque tout le village y est. La pluie, le gel ou la peste vident les rues.

Pense à qui te voit : une bagarre trouve du monde pour y répondre, et ce qui se fait en plein marché a des témoins. La nuit et le mauvais temps, eux, ne regardent personne.

## Un pays qui change

Le pays où tu reviens n'est pas celui que tu as quitté. Un village qui a trop de bouches abat ses arbres et laboure ; un autre, vidé par la peste, laisse un champ aux ronces. Un marché s'ouvre, et le village devient un bourg, avec des maisons de plus. Là où des voiles ou une armée sont passées, on monte des murs, un pan par an. Quand tu n'es pas venu quelque part depuis deux ans, le journal te dit ce qui n'est plus pareil, et ta carte (`M`) entoure de gris les murs que tu as vus.

Tout cela pèse. Moins de bois, c'est moins de gibier et de fourrures. Un bourg vit de ses voisins, et il n'y en a jamais deux côte à côte. Des murs aident à tenir contre les gens de la mer et à gagner une bataille chez soi. En crue, les planches partent et les charrettes attendent ; un pont de pierre reste.

Seigneur d'un village, tu décides : `N`, puis « changer le pays ». Dans un hameau devenu bourg, tu peux remplacer la palissade par de la pierre.

## Le monde sans toi

Dans le récit de ta vie (`L`), `Tab` montre le même monde, la même graine et les mêmes années, où personne n'est arrivé ce jour-là. Qui y vit encore, qui y est mort, qui règne, à qui sont les villages, qui a épousé quelqu'un d'autre. Tant que tu ne reprends pas une vie, ceux de ce village qui vivraient encore se tiennent autour de toi.

Deux choses ne se confondent pas. Les événements qui descendent de tes actes, de cause en cause, sont ton œuvre, et le jeu les compte. Le reste a changé parce qu'un seul pas décale tous les tirages qui suivent : personne n'y est pour rien. Une partie écrite avec `raconter` garde cette page dans `Le monde sans moi.md`.

## Chercher qui a tué

Quand quelqu'un est tué sans témoin, il reste sur place une herbe brune, un coin de drap et une chandelle. Va te tenir là pour fouiller, une seule fois, ou demande à ceux qui pleurent le mort. `I` garde tout ce que tu as entendu, mot pour mot.

Un village entier peut répondre, et rien ne distingue celui qui a vu de celui qui se trompe, de celui qui en profite, ou de celui qui se tait pour son frère. Insister fait parfois changer une histoire, et fâche les autres. Dire à quelqu'un en face ce qu'on raconte peut le faire avouer ; un coupable qui n'avoue pas sait désormais que tu cherches. Chaque mois qui passe brouille les souvenirs, et au bout de deux ans il n'y a plus rien à trouver.

Le nom que tu donnes aux proches les met en marche, juste ou non. Le jeu ne te dira pas si tu avais raison. Et si c'est toi le tueur, on viendra te poser les mêmes questions.

## Vieillir

Passé trente ans, chaque année te prend un peu de force et de vitesse ; passé cinquante-cinq, elle en prend beaucoup. Une lame qui t'ouvre le visage ou le torse laisse une cicatrice pour toujours : elle compte deux ans, et une balafre se reconnaît sous n'importe quel faux nom. Vers soixante ans la main tremble, à la forge, au chevet et à l'arc, mais ce que tu sais, tu le sais encore.

Tant qu'il est temps, prends quelqu'un de jeune pour élève et fais-le travailler, un matin par jour. Donne-lui ta lame, si elle a un nom. Si tu meurs sans famille, c'est lui qui continue. Et quand tu es jeune, paie un vieux bras pour qu'il te mette par terre : il sait ce que tu ne sais pas.

## Le temps

Une journée dure dix minutes et vaut un mois : chaque nuit, la chronique avance partout ailleurs. `--annees` règle l'âge du monde à ton arrivée, `--lieu Orval` choisit le village.

## Sauvegardes

La partie s'enregistre toutes les dix secondes et en quittant, sans rien faire. L'écran de départ propose la dernière ; `F9` ouvre la liste sans quitter le jeu, et `F9` puis `F7` ramène à l'écran de départ.

| Pour | Touche | Ou au lancement |
|---|---|---|
| recommencer, sans perdre l'ancienne partie | `F9` puis `N` | `--nouvelle` |
| sauver tout de suite | `F5` | |
| couper ou remettre la sauvegarde automatique | `F8` | `--sans-auto`, pour une fois |
| exporter | `F6`, dans le sous-dossier `exports` | `--exporter ma-vie.partie` |
| importer | déposer le fichier dans le dossier que montre `F9` | `--importer ma-vie.partie` |

Pour lire une partie dans Obsidian, avec sa carte et le récit de tes vies, depuis la racine du projet : `cargo run --release -- raconter ma-vie.partie`. La partie n'est que lue.

Le fichier ne contient que tes ordres : le jeu rejoue tout à la reprise, soit une dizaine de secondes pour cent journées. Une partie ne se reprend donc qu'avec les règles qui l'ont vue naître. Pour cela, chaque version compilée avec `--release` se copie dans le sous-dossier `versions` des parties ; après une mise à jour, `F9` montre aussi les parties d'avant, avec leur version, et les rouvre avec elle. Elles gardent leurs règles, et ne gagnent pas les nouveautés. Une copie s'efface quand plus aucune partie n'en a besoin. S'il n'y a pas de copie, le jeu laisse la partie de côté sans y toucher.

