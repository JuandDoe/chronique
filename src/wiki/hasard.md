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

## Ce qui casse tout

- **Parcourir une `HashMap`** pour décider quelque chose : son ordre change à chaque lancement. On prend une `BTreeMap` ; `cargo clippy` refuse l'autre.
- **Ajouter, enlever ou déplacer un tirage**, même inutile : tous les suivants changent.
- **L'heure, les nombres à virgule de l'écran, les fils d'exécution** : rien de tout cela n'entre dans le moteur. La bulle compte en nombres entiers.

Le ciel ne tire rien du tout : il se calcule à partir de la graine, du lieu et de la date. On peut donc demander le temps qu'il fait sans déranger l'histoire.

## Les empreintes

Un test compare le résumé de quelques mondes à des valeurs notées. S'il échoue, l'histoire a changé.

- C'était voulu : recopier les nouvelles empreintes, puis augmenter le deuxième chiffre de la version dans `Cargo.toml` : les mondes d'avant ne se reprennent plus. Pour une règle de la bulle, augmenter aussi [`REGLES`](crate::bulle::partie::REGLES).
- Ce n'était pas voulu : c'est un défaut.
