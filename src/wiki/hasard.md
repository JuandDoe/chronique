# Le hasard

**Même graine, même monde**, sur toute machine, tant que les règles ne changent pas. C'est ce qui permet de partager une histoire par un seul nombre, et de sauvegarder une partie en ne gardant que les ordres du joueur.

```
use chronique::{modele::*, sim, vivant::empreinte};

let monde = || { let mut w = sim::creer(Config { graine: 7, annees: 20, population: 200 }); w.simuler(); empreinte(&w) };
assert_eq!(monde(), monde());
```

## Trois sources, trois usages

| Source | Pour |
|---|---|
| `Monde::alea` | ce qui arrive |
| `Monde::verbe` | la façon de le dire |
| `Bulle::alea` | ce qui se passe autour du joueur |

Séparer l'histoire des tournures permet de retoucher un texte sans changer le destin de personne.

## Chacun ses dés

Avant de tirer, une règle dit pour qui : `des_de("prendre_la_route", p)`. Le tirage se calcule alors à partir de la graine, de la règle, du mois et de la personne, et de rien d'autre. Un paysan qui meurt au bout du pays ne change donc que ce qu'il touchait :

```
use chronique::{modele::*, sim};

let mut a = sim::creer(Config { graine: 12, annees: 0, population: 300 });
a.avancer(30 * 12);
let mut b = a.clone();
let p = b.vivants.iter().copied().find(|&p| b.personnes[p].metier == Metier::Paysan && b.age(p) > 30).unwrap();
b.mourir(p, "essai".into(), b.evts.len() - 1);
let suite = |w: &mut Monde| { let n = w.evts.len(); w.avancer(3); w.evts[n..].iter().map(|e| (e.date, e.lieu, e.genre as u8)).collect::<Vec<_>>() };
let (x, y) = (suite(&mut a), suite(&mut b));
// Trois mois plus tard, presque tout est resté pareil.
assert!(x.iter().filter(|e| y.contains(e)).count() * 10 >= x.len() * 8);
```

Avec un seul dé pour tout le pays, tout aurait changé le mois d'après, et une cause n'aurait rien voulu dire. Au bout de dix ans, il reste la moitié d'événements communs : le mort a manqué à quelqu'un, qui a manqué à d'autres.

Pour choisir dans une liste de gens, `tirer()`, et `elire()` pour le reste : en ajouter un ne change le choix que s'il est choisi. `choix()` ne va qu'aux listes toujours pareilles.

## Ce qui casse tout

- **Parcourir une `HashMap`** pour décider quelque chose : son ordre change à chaque lancement. On prend une `BTreeMap` ; `cargo clippy` refuse l'autre.
- **Ajouter, enlever ou déplacer un tirage**, même inutile : tous ceux qui le suivent dans la même règle changent.
- **Tirer dans une boucle sans dire pour qui** : le premier de la liste décide du sort de tous les autres.
- **L'heure, les nombres à virgule de l'écran, les fils d'exécution** : rien de tout cela n'entre dans le moteur. La bulle compte en nombres entiers.

Le ciel ne tire rien du tout : il se calcule à partir de la graine, du lieu et de la date. On peut donc demander le temps qu'il fait sans déranger l'histoire.

## Les empreintes

Un test compare le résumé de quelques mondes à des valeurs notées. S'il échoue, l'histoire a changé.

- C'était voulu : recopier les nouvelles empreintes, puis augmenter le deuxième chiffre de la version dans `Cargo.toml` : les mondes d'avant ne se reprennent plus. Pour une règle de la bulle, augmenter aussi [`REGLES`](crate::bulle::partie::REGLES).
- Ce n'était pas voulu : c'est un défaut.
