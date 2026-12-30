# Les lois

Une consigne se relit, s'oublie, se contourne. Une loi écrite pour la machine fait échouer l'essai. Chaque règle du projet se garde donc au plus haut de cette échelle qu'elle peut atteindre :

| Garde | Ce qu'elle voit | Ce qu'on y met |
|---|---|---|
| le compilateur | tout, avant de lancer | l'or est un champ privé, seul `payer()` le bouge |
| | | l'image ne tient la bulle que derrière une [`Vitre`](crate::bulle::Vitre) ; une liste neuve dans le monde ne se compile pas sans dire si l'on peut y être mort |
| `cargo clippy` | tout, avant de lancer | pas de `HashMap` dans le moteur, ni de sinus : leur résultat change d'une machine à l'autre |
| [Kani](https://model-checking.github.io/kani/) | toutes les valeurs d'une petite fonction | `payer()`, les index |
| [`lois()`](crate::modele::Monde::lois) | chaque mois de quelques mondes, la fin de chaque partie de robot | un mort n'agit pas et ne reste dans aucune liste, une cause précède son effet |
| `examples/sante.rs` | mille ans de huit mondes | assez de paysans, assez de noms |
| `examples/organique.rs` | trois cents ans de seize mondes | des maisons qui montent et qui tombent, des attaquants qui perdent |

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

## Qui garde les gardes

Celui qui écrit le code écrit aussi ce qui le juge. Rien ne l'empêcherait d'élargir une borne pour que tout passe, et personne ne le verrait. Trois choses y veillent :

- `examples/garde.rs` compare la branche à `main`. Une borne élargie, une empreinte changée, un essai supprimé, un avertissement éteint : refusé, sauf si un commit porte la ligne `Garde-fou : lequel, pourquoi`. Ces lignes vont dans les notes de version. Resserrer ne demande rien.
- `sante`, `organique` et `equilibre` jouent aussi, avec `-- neuves`, des mondes tirés du numéro de version. Un écart y avertit seulement : si une mesure ne tient que sur les graines connues, on le sait.
- `./verifier` lance tout, et Git refuse d'envoyer `main` tant que ce contenu-là n'y est pas passé.

Pour savoir si un essai voit vraiment quelque chose, [cargo-mutants](https://mutants.rs) casse le code exprès, un endroit à la fois. Il recompile à chaque fois : on le vise sur une fonction et sur l'essai qui la garde, jamais sur tout le projet.

```sh
cargo install --locked cargo-mutants
mkdir -p target/mut && TMPDIR=$PWD/target/mut cargo mutants -f src/bulle/plan.rs -F heure_du_cadran -j 4 -o target/mut --no-default-features --profile dev -- --lib l_eau_reste
```

Ce jour-là : trente-deux sabotages, trois minutes, aucun passé inaperçu.

## Pourquoi pas Kani partout

Kani essaie toutes les valeurs possibles à la fois. Pour deux bourses et un montant, c'est une demi-minute. Pour un monde de cinq cents personnes et un mois de règles, c'est hors de portée : listes, textes et tirages font exploser le nombre de cas. Et une preuve ne dit rien de ce qui compte ici : un monde peut respecter toutes ses lois et finir avec neuf prêtres sur dix habitants. Cela, seules des mesures le voient.

Il sert donc là où une petite fonction pure porte tout le reste. Ses preuves sont dans `src/modele/preuves.rs`, et `./verifier` les refait dès que `src/modele.rs` change.
