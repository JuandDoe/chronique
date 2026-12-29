# L'or

L'or est compté pièce par pièce. Il ne naît que dans les mines, et il ne disparaît jamais.

- **Il ne circule que par [`payer()`](crate::modele::Monde::payer)**, d'une [`Bourse`](crate::modele::Bourse) à une autre : un lieu, une maison, une personne, ou un trou dans la terre.
- **Le compilateur y veille** : l'or est un champ privé. `or()` et `cache()` le lisent, et rien hors de `src/modele.rs` ne peut l'écrire.
- `payer()` ne donne que ce que la bourse contient, et rend la somme vraiment versée. Personne n'a de dette en négatif.
- **Seules les mines en créent**, par `frapper()`, et `or_frappe` le compte. Le trésor de départ vient de `doter()`, qui refuse de servir une fois le monde en marche.
- L'or enterré reste dans `Bourse::Cache`. Si son propriétaire meurt, il y reste aussi, jusqu'à ce que quelqu'un le trouve.

D'où une égalité, vraie à tout instant et vérifiée par les tests :

```
use chronique::{modele::*, sim};

let mut w = sim::creer(Config { graine: 3, annees: 40, population: 200 });
w.simuler();
assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
```

C'est ce qui rend l'or intéressant : une bourse volée manque à quelqu'un, un impôt vide un village, et une guerre ruine celui qui la gagne.

## La preuve

Les essais regardent des mondes ; [Kani](https://model-checking.github.io/kani/) regarde toutes les valeurs à la fois. `src/modele/preuves.rs` démontre que `payer()` prend à une bourse exactement ce qu'il donne à l'autre, sans toucher au reste, pour tout montant et des bourses jusqu'à mille milliards de pièces. GitHub la refait dès que `src/modele.rs` change, et le jeu n'en dépend pas. Ce que Kani sait prouver, et ce qu'il ne sait pas : [les lois](crate::wiki::lois). Pour la refaire chez soi :

```text
cargo install --locked kani-verifier && cargo kani setup
cargo kani --no-default-features
```
