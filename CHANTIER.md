# Le chantier gigantesque

Demande du 29/12/2026 : « Tu vas tout implémenter. À fond. » Deux règles : des commits réguliers, et ce fichier tenu à jour pour pouvoir reprendre.

**Pour reprendre** : lire « Où j'en suis », puis « Comment c'est fait ». Tout se passe sur la branche `gigantesque`, dans la copie de travail `../chronique-gigantesque`. Rien n'entre dans `main` et rien ne part sur GitHub sans l'accord de l'utilisateur. La branche `organique` est à une autre session : ne pas y toucher.

## Où j'en suis

- [x] Copie de travail, branche, ce fichier
- [ ] **1. La terre** : relief, eaux, climat, cartes
- [ ] **2. Les âmes** : tout le monde existe, des premiers débarqués aux millions
- [ ] **3. Les lieux** : villages, villes, vivres, routes
- [ ] **4. Les trônes** : seigneurs, royaumes, empires, successions
- [ ] **5. La guerre** : étincelles, armées, batailles homme par homme, sièges, et l'après
- [ ] **6. Les catastrophes**
- [ ] **7. Les civilisations** : foi, savoirs, chantiers, banques
- [ ] **8. La folie**
- [ ] **9. Suivre** : atlas, pages, affiche, étincelle, et si
- [ ] **10. Dedans** : descendre du continent jusqu'à la rue, et y jouer
- [ ] **11. Finir** : essais, lois, wiki, `./verifier`, version

## L'idée

**Tout le monde existe.** Le grand monde ne compte pas une foule : il la vit. Chaque habitant du continent est quelqu'un, avec une mère, un père, un âge, un métier, un conjoint, un village et une mort. Une âme tient en quelques dizaines d'octets ; on en fait vivre des millions à la fois. L'histoire commence avec quelques centaines de gens qui débarquent sur une terre vide, et tous les autres en descendent. Quand une armée de vingt mille hommes se met en ligne, ce sont vingt mille personnes : celui qui tombe a une femme qui l'attend dans un village qui l'a compté au départ.

Les hécatombes, la génération creuse, les listes fausses, les villages morts n'ont alors pas besoin d'être écrits : ils arrivent.

## Comment c'est fait

Le grand monde vit dans `src/grand/`, à côté du petit (`src/sim/`), qui reste le monde qu'on joue. Bibliothèque standard seulement.

| Décision | Pourquoi |
|---|---|
| Un module à part, pas le moteur du village poussé à fond | les règles du village sont réglées pour un seul trône et mille personnes ; `organique` les change en ce moment |
| Chaque âme tire ses propres dés : graine, règle, date, personne (`des.rs`) | plusieurs unités de calcul travaillent sans changer l'histoire, et « Et si » ne change que ce qui devait changer |
| Une passe par an et par lieu, en parallèle ; les mois et les jours seulement là où il se passe quelque chose | des millions d'âmes sur des milliers d'années en minutes |
| Les morts vont dans un registre sur disque, dans l'ordre des naissances | on peut ouvrir la vie de n'importe qui, des siècles après |
| Nombres entiers, ou opérations simples sur les flottants (`+ - * /`, racine) | même graine, même monde, sur toute machine |
| Les textes se font à la lecture : un événement garde des nombres et ses causes | des millions d'événements tiennent en mémoire |

## Les 93 idées

Les numéros sont ceux de la liste donnée à l'utilisateur. `[x]` : fait, essayé, visible.

**Un monde immense** : [ ] 1 tout le monde existe (mieux que « la foule comptée ») · [ ] 2 un nom pour chacun · [ ] 3 vrai continent · [ ] 4 dix trônes · [ ] 5 vraies villes · [ ] 6 le monde d'avant · [ ] 7 les mondes s'empilent · [ ] 8 climat qui bouge · [ ] 9 grandes routes · [ ] 10 quatre tailles · [ ] 11 la création comme spectacle

**La guerre** : [ ] 12 levées village par village · [ ] 13 bataille homme par homme · [ ] 14 gens connus dans les rangs · [ ] 15 l'ordre qui n'arrive pas · [ ] 16 armées qui se ratent · [ ] 17 campagnes · [ ] 18 sièges de deux ans · [ ] 19 guerre générale · [ ] 20 guerre civile · [ ] 21 la horde · [ ] 22 trois cents voiles · [ ] 23 croisade · [ ] 24 soldats sans solde · [ ] 25 roi des gueux · [ ] 26 les armes changent · [ ] 27 le génie du siècle

**Après** : [ ] 28 trois versions · [ ] 29 génération creuse · [ ] 30 le lendemain · [ ] 31 la liste · [ ] 32 prisonniers · [ ] 33 villages morts · [ ] 34 la pierre aux noms · [ ] 35 les os parlent · [ ] 36 mémoire des peuples

**Catastrophes** : [ ] 37 volcan · [ ] 38 tremblement de terre · [ ] 39 la vague · [ ] 40 grande sécheresse · [ ] 41 sauterelles · [ ] 42 peste par les routes · [ ] 43 mort des bœufs · [ ] 44 la danse · [ ] 45 le lac qui souffle · [ ] 46 le feu sous la ville · [ ] 47 la ville de bois · [ ] 48 grand hiver · [ ] 49 la digue · [ ] 50 le fleuve change de lit · [ ] 51 l'éclipse · [ ] 52 l'île · [ ] 53 crise de l'or · [ ] 54 dominos

**Folie** : [ ] 55 la bataille qui recommence · [ ] 56 le creux · [ ] 57 le mage et les années des autres · [ ] 58 le dragon · [ ] 59 le Verre avance · [ ] 60 la peste de l'oubli · [ ] 61 la ville des mages · [ ] 62 un dieu naît · [ ] 63 la fin du monde pour mars · [ ] 64 le roi de verre · [ ] 65 le procès du mort · [ ] 66 l'empereur au poisson · [ ] 67 celui qui ne meurt pas · [ ] 68 un monde peut finir

**Civilisations** : [ ] 69 une ville comme une personne · [ ] 70 le grand chantier · [ ] 71 savoirs perdus · [ ] 72 le schisme · [ ] 73 la ville sans roi · [ ] 74 la banque

**Suivre** : [ ] 75 l'étincelle · [ ] 76 et si · [ ] 77 ils ne le savent pas encore · [ ] 78 la carte qu'on croit · [ ] 79 poudrières · [ ] 80 le temps qui ralentit · [ ] 81 la main cachée · [ ] 82 celle qui a tout vu · [ ] 83 bataille rejouée · [ ] 84 carte vivante · [ ] 85 affiche des mille ans · [ ] 86 feuilleton · [ ] 87 records · [ ] 88 concours des mondes · [ ] 89 générique de fin

**Dedans** : [ ] 90 un homme dans la ligne · [ ] 91 marcher avec l'armée · [ ] 92 chercher les siens · [ ] 93 vivre la catastrophe

**Venues en route** : [ ] A les premiers : tout le monde descend des mêmes débarqués, et on peut trouver l'ancêtre commun d'un roi et du mendiant qui l'a tué · [ ] B les prénoms à la mode : après une victoire, un garçon sur trois porte le nom du vainqueur · [ ] C les noms de lieux disent vrai : Saint-Aubin est là où un Aubin est mort · [ ] D descendre : choisir une personne parmi des millions, et jouer sa vie dans le petit monde · [ ] E le tas de sable : les tensions s'accumulent, et une querelle de borne peut s'arrêter au village ou prendre tout le continent

## Pièges rencontrés

Rien encore.
