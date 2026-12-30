# Les décisions

Ce qui a été décidé, pourquoi, et ce qu'on a écarté. Le code dit ce qui est ; cette page dit ce qu'il ne peut pas dire. Une décision neuve prend une ligne, celle qu'elle remplace s'en va.

| Décision | Pourquoi | Écarté |
|---|---|---|
| L'état vit en mémoire ; le markdown est une sortie, SQLite une copie | un monde se rejoue depuis sa graine en quelques secondes | une base de données au centre |
| Pas d'IA dans le moteur | même graine, même monde ; tout doit avoir une cause qu'on peut lire | des dialogues ou des choix écrits par un modèle |
| La magie est rare, héréditaire et coûteuse | elle doit rester un événement | des mages dans chaque village |
| Ni tutoriel ni guidage | on se sent étranger, on apprend en se trompant | flèches, quêtes, aide à l'écran |
| Le joueur n'a rien que les habitants n'aient pas | le monde vit sans lui | des actions réservées au joueur |
| Une époque pèse sur des chances, elle ne décide de rien | on doit la sentir passer sans que personne la commande | des événements écrits d'avance pour chaque siècle |
| Un témoin n'est personne : `moi` est alors un mort d'autrefois, sans corps | tout ce qui cherche le joueur ne trouve rien, et se tait de lui-même | un habitant invisible, que chaque règle aurait dû éviter |
| Un instantané entre dans un monde d'accueil technique borné | les modèles diffèrent ; injecter des foyers entiers préserve les lois sans copier le continent | reconstruire tous les invariants, ou annoncer traduits le plan, l'or et les maisons nobles |
| Le jeu relit l'instantané dans un coffre sans partie | le `.chr` reste la source, et aucune sauvegarde ne fige le monde technique | convertir le `.chr` en `.partie` ou changer `REGLES` |
| Une règle se confie à la machine avant de s'écrire | une consigne s'oublie quand la conversation est résumée ; un contrôle, non. Voir [les lois](crate::wiki::lois) | des consignes de plus en plus longues |
| `examples/garde.rs` refuse qu'une borne s'élargisse sans explication | en deux jours, dix bornes des robots s'étaient élargies, aucune resserrée | des bornes interdites d'y toucher : un monde qui change en a besoin |
| `./verifier`, sur la machine de celui qui code, garde la porte de `main` | le dépôt est privé : GitHub n'y bloque rien, et chaque contrôle s'y paie | rendre le dépôt public |
| `CLAUDE.md` ne dit pas où est quoi | chaque fichier s'ouvre sur ce qu'il fait ; la table disait la même chose deux fois | une carte du code tenue à la main |

## Les pièges

Ce qui a déjà trompé quelqu'un.

- **Une mesure qui s'améliore toute seule.** Six mille « relève un voisin » par monde faisaient tomber les événements isolés à 13 %, par simple dilution. Compter d'abord combien d'événements on a ajoutés.
- **Un réglage qui use tout le monde.** Chaque deuil baissait l'ambition : sept points de moins en moyenne. Regarder la moyenne, pas seulement la part de ceux qui ont changé.
- **Ce qui se nourrit de soi-même.** Chaque révolte fâchait tout le pays, qui se révoltait : 3 000 en quatre siècles au lieu de 126. Ce qui se propage doit avoir un frein.
- **Une preuve sans plafond.** Une preuve Kani mal posée mange toute la mémoire et fait tomber la session. `./verifier` lui donne six gigaoctets.
- **Un essai qui attend le hasard.** Il tombe un jour, sur d'autres graines. Poser la scène.
- **Un mort dans une liste.** Soigneur, arbitre, marin, ravisseur, geôlier, compagnon de route : le même bug, corrigé une liste à la fois. Une loi relit maintenant toutes les listes, et une nouvelle ne se compile pas sans elle.
- **Un but que la mesure ne peut pas atteindre.** Ce qui change d'un siècle à l'autre plafonne à 26 % pour 35 visés, époques comprises : elle compte aussi les naissances et les noces, qui varient de 3 à 7 % quoi qu'il arrive. Avant de régler encore, regarder de quoi la mesure est faite.
- **`parente()` ne rend que les vivants.** On ne peut pas y chercher ses morts.
- **`cargo-mutants` recopie le projet dans `/tmp`**, qui est parfois de la mémoire vive : lui donner un autre `TMPDIR`.
- **Un âge vécu ne doit pas devenir une naissance arbitraire.** Le brouillard retranche du vécu, jamais l'ajoute : un instantané dont `age` dépasse l'âge brut est refusé, et les décalages de dates sont vérifiés contre les débordements.
  Une naissance ou une mort traduite négative est également refusée, afin que les mois simulés ensuite ne puissent pas déborder.
- **Une injection ne change pas l'identité de création.** `cfg.population` reste celui du socle technique ; le gonfler casserait les reconstructions qui s'appuient sur `cfg`. La table de traduction et le `.chr` portent ce qui a été ajouté.
