# Les usages

À dix lieues l'un de l'autre, deux villages ne pendent pas les mêmes gens. Chacun tient cinq choses pour justes, ou ne s'accorde pas dessus.

| | D'un côté | De l'autre | Ce qui fait pencher |
|---|---|---|---|
| L'héritage | les enfants partagent tout, les champs aussi | l'aîné prend tout, et l'on se tait | les disputes devant un coffre ; les champs coupés trop petits |
| Le duel | qui refuse le gant est fini, et un mort dans les règles se pardonne mieux | tuer en duel, c'est tuer : on passe devant le juge | les beaux combats ; les enterrements |
| Les mages | on les laisse en paix | on vient avec des torches, trois fois plus souvent | ceux qu'un mage a soignés ; ceux qu'il a brûlés |
| Les étrangers | on les aime mieux, on leur vend moins cher | on s'en méfie, et ils paient | les charrettes attendues ; la peste, les pillards, les voiles |
| Le sang | un mort se rachète, en or, à sa famille | la corde vient plus vite | trop d'exécutions ; trop de meurtres |

Rien de cela n'est décidé d'avance. Chaque chose qui arrive fait pencher un peu, et un jour on ne fait plus comme avant : c'est un événement, et il cite ce qui l'a amené. Les usages déteignent aussi sur les voisins, et ceux dont plus rien ne parle se perdent. Un seigneur peut imposer les siens : le village obéit, et sa colère monte. Un hameau suit le village d'où part sa route.

[`coutume()`](crate::modele::Monde::coutume) dit de quel côté un village penche ; `sim/moeurs.rs` dit ce que chaque événement lui apprend.

```
use chronique::{modele::*, sim};

let mut w = sim::creer(Config { graine: 1, annees: 60, population: 400 });
w.avancer(60 * 12);
let changes: Vec<_> = w.evts.iter().filter(|e| e.genre == Genre::Coutume).collect();
assert!(!changes.is_empty());
// La raison est toujours plus vieille que l'usage.
for e in changes { for &c in &e.causes { assert!(w.evts[c].date <= e.date); } }
```
