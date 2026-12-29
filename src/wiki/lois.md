# Les lois

Une consigne se relit, s'oublie, se contourne. Une loi écrite pour la machine fait échouer l'essai. Chaque règle du projet se garde donc au plus haut de cette échelle qu'elle peut atteindre :

| Garde | Ce qu'elle voit | Ce qu'on y met |
|---|---|---|
| le compilateur | tout, avant de lancer | l'or est un champ privé, seul `payer()` le bouge |
| `cargo clippy` | tout, avant de lancer | pas de `HashMap` dans le moteur |
| [Kani](https://model-checking.github.io/kani/) | toutes les valeurs d'une petite fonction | `payer()`, les index |
| [`lois()`](crate::modele::Monde::lois) | chaque mois de quelques mondes, la fin de chaque partie de robot | un mort n'agit pas, une cause précède son effet |
| `examples/sante.rs` | mille ans de huit mondes | assez de paysans, assez de noms |

Un monde sans faute rend une liste vide :

```
use chronique::{modele::*, sim};

let mut w = sim::creer(Config { graine: 3, annees: 40, population: 200 });
for _ in 0..40 * 12 {
    let deja = w.evts.len();
    w.avancer(1);
    assert_eq!(w.lois(deja), Vec::<String>::new());
}
```

On regarde chaque mois, et pas seulement la fin : une faute de l'an 20 peut s'être effacée en l'an 200.

## Pourquoi pas Kani partout

Kani essaie toutes les valeurs possibles à la fois. Pour deux bourses et un montant, c'est une demi-minute. Pour un monde de cinq cents personnes et un mois de règles, c'est hors de portée : listes, textes et tirages font exploser le nombre de cas. Et une preuve ne dit rien de ce qui compte ici : un monde peut respecter toutes ses lois et finir avec neuf prêtres sur dix habitants. Cela, seules des mesures le voient.

Il sert donc là où une petite fonction pure porte tout le reste. Ses preuves sont dans `src/modele/preuves.rs`, et GitHub les refait dès que `src/modele.rs` change.
