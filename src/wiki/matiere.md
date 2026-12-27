# La matière

Le sel vient des côtes, le fer des montagnes, le drap des vallées, les fourrures des bois. Rien n'apparaît sur un étal sans avoir fait la route.

- **Chaque village a ses remises.** Il en use un peu chaque mois ; la guerre mange du fer, la peste du sel. [`avance()`](crate::modele::Monde::avance) dit combien de temps il tiendrait.
- **Les charrettes vont de voisin en voisin**, de ceux qui en ont vers ceux qui en manquent. La neige, une barrière de peste, une guerre entre les deux ou quelqu'un derrière un tronc les arrêtent : voir [`route_coupee()`](crate::modele::Monde::route_coupee). Des brigands en laissent passer un tiers, et parfois plus rien du tout.
- **Le prix vient de ce qui reste.** Une remise vide fait plus que doubler un prix. Les marchands déplacent de vrais ballots, et celui qui en apporte là où il n'y avait plus rien s'y fait des amis.
- **Un pays peut se taire** : un puits s'effondre, la mer reprend des salines, les moutons meurent. Un an passe avant qu'on y retourne.

# Quand il n'y en a plus

Au bout de quelques mois à vide, la chronique écrit la pénurie. Sa cause est ce qui a coupé la route, même trois villages plus loin.

| Il manque | Ce qui arrive |
|---|---|
| du fer | les outils s'usent et la moisson baisse ; la maison se bat avec des fourches ; la forge n'a plus rien à vendre |
| du sel | la viande tourne à l'automne, et l'on mange le grain à la place |
| du drap, des fourrures | plus de manteaux, et le froid tue bien plus de monde |

Ces malheurs citent la pénurie à leur tour. On peut donc lire une défaite, et remonter jusqu'à un col enneigé.

```
use chronique::{modele::*, sim};

let monde = || { let mut w = sim::creer(Config { graine: 1, annees: 40, population: 300 }); w.avancer(120); w };
let (mut libre, mut coupe) = (monde(), monde());
// Un village qui ne tire pas de fer, et le même, dont plus personne ne passe les routes.
let l = (0..libre.lieux.len()).find(|&l| libre.lieux[l].terrain == Terrain::Cote).unwrap();
let e = coupe.evts.len() - 1;
coupe.lieux[l].neige = Some((coupe.date + 24, e));
libre.avancer(12);
coupe.avancer(12);
assert!(coupe.avance(l, Denree::Fer) < libre.avance(l, Denree::Fer));
assert!(coupe.cours(l, Denree::Fer) > libre.cours(l, Denree::Fer));
```
