# L'or

L'or est compté pièce par pièce. Il ne naît que dans les mines, et il ne disparaît jamais.

- **Il ne circule que par [`payer()`](crate::modele::Monde::payer)**, d'une [`Bourse`](crate::modele::Bourse) à une autre : un lieu, une maison, une personne, ou un trou dans la terre.
- `payer()` ne donne que ce que la bourse contient, et rend la somme vraiment versée. Personne n'a de dette en négatif.
- **Seules les mines en créent**, et `or_frappe` le compte.
- L'or enterré reste dans `Bourse::Cache`. Si son propriétaire meurt, il y reste aussi, jusqu'à ce que quelqu'un le trouve.

D'où une égalité, vraie à tout instant et vérifiée par les tests :

```
use chronique::{modele::*, sim};

let mut w = sim::creer(Config { graine: 3, annees: 40, population: 200 });
w.simuler();
assert_eq!(w.or_total(), w.or_initial + w.or_frappe);
```

C'est ce qui rend l'or intéressant : une bourse volée manque à quelqu'un, un impôt vide un village, et une guerre ruine celui qui la gagne.
