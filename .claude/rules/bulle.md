---
paths:
  - "src/bulle/**"
  - "tests/bulle/**"
---

# La bulle

- **Elle compte en nombres entiers.** Le sinus et ses cousins dépendent de la machine : clippy les refuse. Pour une courbe, voir `onde()` dans `plan.rs`.
- **Tout ce que fait le joueur passe par `Bulle::ordonner()`** : mêmes ordres aux mêmes tics, même partie. Une règle qui change augmente `REGLES`, dans `partie.rs`.
- **Dans la bulle, personne ne frappe un enfant.**
- Ce que le joueur gagne à faire, les habitants le font aussi, dans `src/sim/`.
- Un nouvel ordre s'apprend aux robots, dans `vouloir()` (`examples/equilibre.rs`).
- On ne montre au joueur que ce que son personnage peut savoir.
