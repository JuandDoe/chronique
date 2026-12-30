Un monde médiéval avec magie qui vit tout seul, et se raconte.

Cette page est l'entrée du wiki. Il vient du code et se reconstruit avec `cargo wiki`.

# Découvrir

- [Jouer](crate::wiki::jouer) : les touches, et ce qu'on peut faire de sa vie.
- [Regarder](crate::wiki::regarder) : la carte en direct, Obsidian, l'observatoire.
- [Les grands mondes](crate::wiki::grand) : des millions de gens, mille ans, et une page pour chacun.
- [Ce qui produit les histoires](crate::wiki::histoires) : de quoi ce monde est fait.

# Comprendre

- [Les causes](crate::wiki::causes) : pourquoi les choses arrivent, et comment on le retrouve.
- [Ce qui tient le monde](crate::wiki::organique) : le temps, les routes, l'obéissance, la mémoire.
- [La matière](crate::wiki::matiere) : sel, fer, drap, fourrures, et ce qui arrive quand une route se ferme.
- [Les usages](crate::wiki::usages) : ce que chaque village tient pour juste, et pourquoi il change d'avis.
- [L'or](crate::wiki::or) : d'où il vient, par où il passe.
- [Le hasard](crate::wiki::hasard) : même graine, même monde.
- [De la chronique au jeu](crate::wiki::passage) : un seul monde, deux échelles.

# Où est quoi

```text
        modele    les données, sans aucune règle
       /      \
     sim ---- bulle      les règles : tout le royaume, ou un seul lieu
      |         |
   export      jeu/      ce qu'on lit, ce qu'on voit
```

| Module | Rôle |
|---|---|
| [`modele`] | les gens, les lieux, les maisons, les événements |
| [`sim`] | les règles du monde, mois après mois |
| [`bulle`] | un lieu vu de près, en temps réel |
| [`alea`], [`noms`], [`textes`] | le hasard, les noms, les tournures |
| [`export`], [`vivant`] | le dossier Obsidian, écrit d'un coup ou tenu à jour |
| [`observatoire`], [`serveur`] | la carte animée, en direct ou dans un fichier |
| [`grand`] | les mondes de millions d'habitants : un moteur et une page à part |
| [`terminal`] | couleurs, cadres et ornements du terminal |
| `base` | l'export SQLite, en option |

# En quatre lignes

```
use chronique::{modele::Config, sim};

let mut monde = sim::creer(Config { graine: 10, annees: 20, population: 200 });
monde.simuler();
assert!(!monde.evts.is_empty());
```

Les règles à respecter pour modifier le code sont dans `CLAUDE.md`, à la racine du projet.
