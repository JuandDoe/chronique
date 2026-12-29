//! Des preuves, et non des essais : Kani les vérifie pour toutes les valeurs à la fois. Voir [la page sur l'or](crate::wiki::or).
//!
//! Repères : Les preuves de `payer()` et des index, vérifiées par Kani.

use super::*;

/// Deux lieux, deux maisons, deux personnes, et n'importe quel or dans chaque bourse.
fn royaume() -> Monde {
    let mut w = crate::sim::vide(Config { graine: 1, annees: 1, population: 1 });
    let or = || kani::any_where(|n: &i64| (0..=1_000_000_000_000).contains(n));
    let lieu = || { let mut l = Lieu::neuf(String::new(), Terrain::Plaine, (0, 0), 40, 1, 0); l.or = or(); l };
    let maison = || { let mut m = Maison::neuve(0, 0, "", Blason::default(), 0); m.or = or(); m };
    let gens = || {
        let traits = Traits { ambition: 50, honneur: 50, courage: 50, ruse: 50, compassion: 50, avidite: 50, piete: 50, armes: 50 };
        let mut p = Personne::nouvelle(String::new(), 0, Sexe::F, 0, 0, traits, 0);
        (p.or, p.cache) = (or(), or());
        p
    };
    w.lieux = vec![lieu(), lieu()];
    w.maisons = vec![maison(), maison()];
    w.personnes = vec![gens(), gens()];
    w
}

/// L'une perd ce que l'autre gagne, et aucune autre ne bouge : la somme de toutes les bourses reste donc la même.
fn verser(w: &mut Monde, de: Bourse, a: Bourse) {
    let toutes = |w: &Monde| [w.lieux[0].or, w.lieux[1].or, w.maisons[0].or, w.maisons[1].or, w.personnes[0].or, w.personnes[1].or, w.personnes[0].cache, w.personnes[1].cache];
    let rang = |b: Bourse| match b { Bourse::Lieu(i) => i, Bourse::Maison(i) => 2 + i, Bourse::Personne(i) => 4 + i, Bourse::Cache(i) => 6 + i };
    let (montant, avant, x, y): (i64, _, _, _) = (kani::any(), toutes(w), rang(de), rang(a));
    let n = w.payer(de, a, montant);
    let apres = toutes(w);
    assert!(n >= 0 && n <= montant.max(0) && n <= avant[x]);
    for k in 0..8 {
        let attendu = if x == y { avant[k] } else if k == x { avant[k] - n } else if k == y { avant[k] + n } else { avant[k] };
        assert!(apres[k] == attendu && apres[k] >= 0);
    }
}

/// Une preuve par sorte de bourse : d'un seul bloc, Kani n'en vient pas à bout. Les deux exemplaires de chaque sorte se valent, partir du premier suffit.
macro_rules! payer_depuis { ($nom:ident, $de:expr) => {
    #[kani::proof]
    #[kani::unwind(9)]
    fn $nom() {
        let mut w = royaume();
        match kani::any::<u8>() {
            0 => verser(&mut w, $de, Bourse::Lieu(0)), 1 => verser(&mut w, $de, Bourse::Lieu(1)),
            2 => verser(&mut w, $de, Bourse::Maison(0)), 3 => verser(&mut w, $de, Bourse::Maison(1)),
            4 => verser(&mut w, $de, Bourse::Personne(0)), 5 => verser(&mut w, $de, Bourse::Personne(1)),
            6 => verser(&mut w, $de, Bourse::Cache(0)), _ => verser(&mut w, $de, Bourse::Cache(1)),
        }
        std::mem::forget(w); // Défaire tout un monde n'apprend rien, et coûte cher à vérifier.
    }
} }
payer_depuis!(payer_depuis_un_lieu, Bourse::Lieu(0));
payer_depuis!(payer_depuis_une_maison, Bourse::Maison(0));
payer_depuis!(payer_depuis_quelqu_un, Bourse::Personne(0));
payer_depuis!(payer_depuis_une_cache, Bourse::Cache(0));

/// Un index reste trié et sans doublon, et n'y change que celui qu'on y met ou qu'on en ôte. `placer()` et `affilier()` ne font rien d'autre.
fn un_index(plein: &[Pid], entre: bool) {
    let trie = |v: &[Pid]| (1..v.len()).all(|i| v[i - 1] < v[i]);
    kani::assume(trie(plein));
    let (p, autre): (Pid, Pid) = (kani::any(), kani::any());
    let mut v = Vec::with_capacity(4);
    for &x in plein { v.push(x); }
    if entre { mettre(&mut v, p) } else { oter(&mut v, p) }
    let la = |v: &[Pid], q: Pid| (0..v.len()).any(|i| v[i] == q);
    assert!(trie(&v) && la(&v, p) == entre);
    assert!(autre == p || la(&v, autre) == la(plein, autre));
    std::mem::forget(v);
}
macro_rules! index { ($nom:ident, $n:expr, $entre:expr) => {
    #[kani::proof]
    #[kani::unwind(6)]
    fn $nom() { un_index(&kani::any::<[Pid; $n]>(), $entre); }
} }
index!(mettre_dans_un_index, 3, true);
index!(oter_d_un_index, 3, false);
