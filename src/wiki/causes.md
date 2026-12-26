# Les causes

Le cœur du projet : **chaque événement cite ce qui l'a provoqué**, et une cause précède toujours son effet. Les récits ne sont pas écrits d'avance. On les retrouve après coup, en remontant ces liens.

## De l'événement au souvenir

1. Une règle de [`sim`](crate::sim) décide que quelque chose arrive.
2. `evt()` l'inscrit dans [`Monde::evts`](crate::modele::Monde::evts), avec ses acteurs et ses causes.
3. `retenir()` en laisse un [`Souvenir`](crate::modele::Souvenir) à ceux que cela touche.
4. Des années plus tard, [`opinion()`](crate::modele::Monde::opinion) relit ces souvenirs. S'ils pèsent assez, une autre règle agit, et cite l'événement d'origine.

Un souvenir s'use de moitié en quarante ans. Les enfants héritent des rancunes de leurs parents.

## Croire n'est pas savoir

Personne n'agit d'après la vérité, seulement d'après ce qu'il croit. Une [`Rumeur`](crate::modele::Rumeur) dit si elle est vraie, mais seul le lecteur le sait. Une vengeance peut donc tomber sur un innocent, et sa cause reste juste : c'est la rumeur.

## Remonter une histoire

```
use chronique::{export::Plume, modele::*, sim};

let mut w = sim::creer(Config { graine: 10, annees: 60, population: 200 });
w.simuler();

// L'événement le plus marquant, puis ce qui l'a provoqué, de cause en cause.
let mut e = (0..w.evts.len()).max_by_key(|&e| w.evts[e].poids).unwrap();
let plume = Plume::new(&w);
println!("{}", plume.titre(e));
while let Some(&cause) = w.evts[e].causes.first() {
    assert!(cause < e);
    println!("  à cause de : {}", plume.titre(cause));
    e = cause;
}
```

## Ce que dit un texte

Les tournures sont dans [`textes`](crate::textes). Un texte ne contient pas de noms mais des jetons, que [`Plume`](crate::export::Plume) remplace par un nom ou par un lien Obsidian.

| Jeton | Devient |
|---|---|
| `{p:3}` | Aldric Garde |
| `{f:3}` | Aldric |
| `{dp:3}` | d'Aldric Garde |
| `{l:2}`, `{al:2}`, `{dl:2}` | Orval, à Orval, d'Orval |
| `{m:1}` | le nom d'une maison |
