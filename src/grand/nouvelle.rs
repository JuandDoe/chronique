//! Ils ne le savent pas encore. Une nouvelle part d'un endroit au pas d'un cavalier, et partout ailleurs des gens vivent encore dans un monde qui n'existe plus.
//!
//! Repères : `Loupe::courir()` dit quel jour chaque lieu l'apprend, et de qui il la tient ; `en_attendant()` cherche ceux que cela regarde et qui ne savent pas : veuves, mères, enfants qu'on baptise du nom d'un mort. `la_nouvelle()` en fait une page et des sous-titres.
//! Tout vient du registre : personne ici n'est inventé, et rien ne change l'histoire.

use super::ames::*;
use super::des::brasser;
use super::dits::*;
use super::evts::{Eid, NULLE_PART};
use super::fiches::{ans, combien, Bloc, Fiche};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::loupe::Loupe;
use super::noms;
use super::registre::{Fin, Vie};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// Quel jour chaque lieu l'apprend, et de quel lieu il la tient. `None` : il ne l'apprendra pas.
pub struct Course { pub jours: Vec<Option<f32>>, pub par: Vec<u16> }

/// Ce qu'on montre pendant qu'elle court. `poids` : ce qui reste quand il n'y a pas la place pour tout. `sorte` : la même phrase ne sert pas trois fois.
pub struct Instant { pub jour: f32, pub lieu: u16, pub dit: String, poids: i32, sorte: u8 }

/// Au plus tant de sous-titres pour une nouvelle.
const INSTANTS: f32 = 20.0;

pub(super) fn prenom(p: Aid, v: &Vie) -> String { format!("⟦p{p}|{}⟧", noms::prenom(v.prenom)) }
/// « de Raoul », « d'Aude », avec le jeton au bon endroit.
pub(super) fn de_(s: &str) -> String { if noms::de(&clair(s)).starts_with("d'") { format!("d'{s}") } else { format!("de {s}") } }
/// « hier », « il y a six jours » : la même durée, vue de celui qui ne sait pas.
fn depuis(n: f32) -> String { if n < 2.0 { "depuis hier".into() } else { format!("depuis {}", jours_de(n)) } }
fn jours_de(n: f32) -> String { let n = n as i32; if n <= 1 { "un jour".into() } else { format!("{} jours", lettres(n)) } }

impl Loupe {
    /// Elle court de proche en proche, au pas d'un cavalier ou sous la première voile.
    pub fn courir(&self, l: usize, d: Date) -> Course {
        let t = &self.t;
        let c = &t.carte;
        let la = |k: usize| t.lieux[k].fonde <= d && t.lieux[k].mort.is_none_or(|m| m > d);
        // Qui vivait là, case par case : les voisins d'alors, pas ceux d'aujourd'hui.
        let mut ici: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, lieu) in t.lieux.iter().enumerate() { if la(k) { ici.entry(lieu.case as usize).or_default().push(k); } }
        let ports: Vec<usize> = (0..t.lieux.len()).filter(|&k| la(k) && t.lieux[k].port && c.cases[t.lieux[k].case as usize].cote).collect();
        let mut r = Course { jours: vec![None; t.lieux.len()], par: vec![NULLE_PART; t.lieux.len()] };
        let mut file = BinaryHeap::from([Reverse((0u32, l, l))]);
        // En millièmes de jour. Un cheval change au relais ; une charrette n'est pas pressée ; une voile attend le vent.
        while let Some(Reverse((q, k, de))) = file.pop() {
            if r.jours[k].is_some() { continue; }
            (r.jours[k], r.par[k]) = (Some(q as f32 / 1000.0), de as u16);
            let case = t.lieux[k].case as usize;
            for i in t.alentour(case, 9) {
                for &j in ici.get(&i).into_iter().flatten() {
                    if r.jours[j].is_some() || c.ile[i] != c.ile[case] { continue; }
                    let (km, peine) = (c.distance(case, i), (c.cases[i].marche.max(80) as i32 + c.cases[case].marche.max(80) as i32) / 2);
                    file.push(Reverse((q + (km * peine / 100 * 1000 / 55) as u32 + 60, j, k)));
                }
            }
            if t.lieux[k].port {
                for &j in &ports {
                    let la = t.lieux[j].case as usize;
                    let km = c.distance(case, la);
                    if r.jours[j].is_none() && km < 420 && self.par_mer(case, la) { file.push(Reverse((q + km as u32 * 1000 / 95 + 2500, j, k))); }
                }
            }
        }
        r
    }

    /// Peut-on y aller d'un seul bord ? Une voile ne passe pas les collines ; une pointe de terre près du port, si.
    fn par_mer(&self, a: usize, b: usize) -> bool {
        let c = &self.t.carte;
        let ((x, y), (u, v)) = (c.ou(a), c.ou(b));
        let n = (u - x).abs().max((v - y).abs());
        (1..n).all(|i| { let (p, q) = (x + (u - x) * i / n, y + (v - y) * i / n); i < 3 || i > n - 3 || !c.cases[q as usize * c.l + p as usize].terre() })
    }

    /// Ceux que cela regarde, et qui ne savent pas.
    fn en_attendant(&self, e: Eid, c: &Course) -> Vec<Instant> {
        let t = &self.t;
        let d = t.evts[e as usize].date;
        let sel = t.cle_evt(e);
        let de = |x: super::ames::Etoile| brasser(u64::from(x) ^ sel);
        let loin = |l: u16| c.jours.get(l as usize).copied().flatten().filter(|&j| j >= 1.5);
        let vivait = |v: &Vie| v.vit() || v.mort as Date > d;
        let mut r = vec![];
        let mut morts: Vec<(u64, Aid, Vie)> = self.relire(t.seaux_nes_entre(d - 96 * 12, d), |p, v, r| if v.evt == e + 1 && !v.vit() && v.mort as Date <= d + 1 { r.push((de(v.etoile), p, *v)); });
        morts.sort_unstable_by_key(|x| x.0);

        // Celle ou celui qui l'attend à la maison, et leurs enfants.
        let seuls: BTreeMap<Aid, usize> = morts.iter().take(6000).enumerate().filter(|(_, m)| m.2.conjoint != 0).map(|(k, m)| (m.2.conjoint, k)).collect();
        let mut petits: BTreeMap<Aid, Vec<(Aid, Vie)>> = BTreeMap::new();
        for (q, p, v) in self.relire(t.seaux_nes_entre(d - 15 * 12, d + 9), |p, v, r| if (d - 15 * 12..=d + 9).contains(&(v.ne as Date)) { for q in [v.mere, v.pere] { if q != 0 && seuls.contains_key(&q) { r.push((q, p, *v)); } } }) { petits.entry(q).or_default().push((p, v)); }
        for (&q, &k) in &seuls {
            let (_, m, mort) = &morts[k];
            let (Some(v), Some(petits)) = (self.vie(q), petits.get(&q)) else { continue };
            // Là où est né le dernier, c'est chez eux.
            let Some(ici) = petits.iter().filter(|x| x.1.ne as Date <= d).map(|x| (x.1.ne, x.1.lieu_ne)).max() else { continue };
            let Some(j) = loin(ici.1) else { continue };
            let a_table = petits.iter().filter(|x| x.1.ne as Date <= d && vivait(&x.1)).count() as i32;
            let a_naitre = petits.iter().find(|x| x.1.ne as Date > d && (x.1.pere == *m || x.1.mere == *m));
            let (h, al, elle, lui) = (de(t.etoile(q)), t.a_l(ici.1), t.jp(q), prenom(*m, mort));
            let quand = j * (0.35 + (h % 1000) as f32 / 1900.0);
            if !vivait(&v) {
                if v.mort as Date == d && v.evt != e + 1 && v.fin != Fin::Vivant { r.push(Instant { jour: quand, lieu: ici.1, poids: 120, sorte: 10, dit: format!("{elle} meurt {al}. {} croyait que {lui} allait rentrer.", if v.femme() { "Elle" } else { "Il" }) }); }
                continue;
            }
            let il = if v.femme() { "Elle" } else { "Il" };
            if let Some((b, bebe)) = a_naitre.filter(|_| v.femme()) {
                let nom = if bebe.prenom == mort.prenom { format!(" On l'appellera {}, comme lui.", prenom(*b, bebe)) } else { format!(" Ce sera {}.", prenom(*b, bebe)) };
                r.push(Instant { jour: quand, lieu: ici.1, poids: if bebe.prenom == mort.prenom { 130 } else { 90 }, sorte: 11, dit: format!("{}, {elle} attend un enfant pour {}. Le père est mort {}, et elle ne le sait pas.{nom}", majuscule(&al), MOIS[bebe.ne as usize % 12], depuis(quand)) });
                continue;
            }
            if a_table == 0 { continue; }
            let soldat = matches!(mort.fin, Fin::Guerre | Fin::Fuite | Fin::Noye);
            let sorte = (h / 1000 % 8) as u8;
            let dit = match sorte {
                0 => format!("{}, {elle} met {} assiettes. Il y en a une de trop {}.", majuscule(&al), lettres(a_table + 2), depuis(quand)),
                1 => format!("{}, on demande à {elle} des nouvelles {}. {il} dit que tout va bien.", majuscule(&al), de_(&lui)),
                2 if soldat => format!("{}, {elle} calcule ce qu'on fera de la solde {}. {il} pense à une vache.", majuscule(&al), de_(&lui)),
                3 if a_table > 1 => format!("{}, {elle} dit aux {} enfants que {lui} rentre avant {}.", majuscule(&al), lettres(a_table), match d % 12 { 0..=2 => "le printemps", 3..=5 => "la moisson", 6..=8 => "les vendanges", _ => "la neige" }),
                4 => format!("{}, {elle} garde sa part de lard à {lui}. {}, on frappera à la porte.", majuscule(&al), if j - quand < 2.0 { "Demain".into() } else { format!("Dans {}", jours_de(j - quand)) }),
                5 => format!("{}, le plus petit {} appelle {lui} dans son sommeil. {elle} lui dit que c'est pour bientôt.", majuscule(&al), de_(&elle)),
                6 => format!("{}, {elle} a rêvé {}. Il était assis au bord du puits, et ne disait rien.", majuscule(&al), de_(&lui)),
                _ => format!("{}, {elle} lave la chemise {} et la met à sécher.", majuscule(&al), de_(&lui)),
            };
            r.push(Instant { jour: quand, lieu: ici.1, poids: 40 + a_table * 4 + (h % 7) as i32, sorte, dit });
        }

        // Une mère qui en avait plusieurs là-bas, ou une fille mariée en ville.
        let mut meres: BTreeMap<Aid, Vec<&Vie>> = BTreeMap::new();
        for (_, _, v) in &morts { if v.mere != 0 && v.age(d) >= 14 && v.lieu_ne != t.evts[e as usize].lieu { meres.entry(v.mere).or_default().push(v); } }
        let mut meres: Vec<(Aid, Vec<&Vie>)> = meres.into_iter().collect();
        meres.sort_by_key(|x| (Reverse(x.1.len()), de(t.etoile(x.0))));
        for (q, eux) in meres.into_iter().take(40) {
            let Some(v) = self.vie(q).filter(vivait) else { continue };
            let ici = eux.iter().max_by_key(|v| v.ne).unwrap().lieu_ne;
            let Some(j) = loin(ici) else { continue };
            let (n, soldats) = (eux.len() as i32, eux.iter().all(|v| matches!(v.fin, Fin::Guerre | Fin::Fuite | Fin::Noye)));
            let qui = format!("{}, {}, {}", majuscule(&t.a_l(ici)), t.jp(q), ans(v.age(d)));
            let garcons = eux.iter().all(|v| !v.femme());
            let (sorte, dit) = match (n, de(t.etoile(q)) % 2) {
                (1, _) if soldats => (15, format!("{qui}, demande à chaque passant s'il a vu l'armée. Son fils avait de bonnes chaussures.")),
                (1, _) => (12, format!("{qui}, a {} {}. Elle dit aux voisins que c'est une belle vie.", if garcons { "un fils" } else { "une fille" }, t.a_l(t.evts[e as usize].lieu))),
                (_, 0) => (13, format!("{qui}, avait {} {} là-bas. Elle croit les avoir encore.", lettres(n), if garcons { "fils" } else { "enfants" })),
                _ => (14, format!("{qui}, compte {} {} dans sa prière du soir. Elle ne devrait plus.", lettres(n), if garcons { "fils" } else { "enfants" })),
            };
            r.push(Instant { jour: j * 0.72, lieu: ici, poids: if n > 1 { 80 + n * 20 } else { 58 }, sorte, dit });
        }

        // On donne à un enfant le nom d'un roi, et le roi est mort.
        for q in self.tetes_tombees(e) {
            let Some(roi) = t.registre.vie(q) else { continue };
            let mut v: Vec<(u64, Aid, Vie, f32)> = self.relire(t.seaux_nes_entre(d, d), |p, v, r| if v.ne as Date == d && v.prenom == roi.prenom { if let Some(j) = loin(v.lieu_ne).filter(|&j| j > 2.5) { r.push((de(v.etoile), p, *v, j)); } });
            v.sort_unstable_by_key(|x| x.0);
            for (h, p, v, j) in v.into_iter().take(2) {
                let quand = j * (0.4 + (h % 1000) as f32 / 2200.0);
                r.push(Instant { jour: quand, lieu: v.lieu_ne, poids: 125, sorte: 20, dit: format!("{}, on baptise {}, comme {}, mort{} {}.", majuscule(&t.a_l(v.lieu_ne)), prenom(p, &v), t.titre_et_nom(q), if roi.femme() { "e" } else { "" }, depuis(quand)) });
            }
        }
        r
    }

    /// Ceux qui portaient une couronne, et qui en sont morts.
    fn tetes_tombees(&self, e: Eid) -> Vec<Aid> {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let mut v: Vec<Aid> = x.qui.into_iter().chain(self.bataille(e).into_iter().flat_map(|b| b.camps.iter().map(|c| c.chef))).filter(|&p| p != 0 && t.figures.get(&p).is_some_and(|q| q.fief != PERSONNE && q.titre >= Titre::Comte && q.mort == Some(x.date))).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Les villes et les capitales, le milieu et la fin.
    fn en_ville(&self, e: Eid, c: &Course) -> Vec<Instant> {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let gens = |l: usize| t.gens_en(l, x.date) as i64;
        let mut r = vec![];
        let mut dites = vec![x.lieu];
        let gagnant = self.bataille(e).map(|b| b.camps[b.gagnant as usize & 1].tete);
        for &f in x.trones.iter().filter(|&&f| f != PERSONNE) {
            let l = t.fiefs[f as Fid].siege;
            let Some(j) = c.jours[l as usize].filter(|&j| j >= 1.0) else { continue };
            if dites.contains(&l) { continue; }
            dites.push(l);
            let suite = match gagnant { Some(g) if g == f => "On sonne, et l'on ne demande pas encore combien ne rentrent pas.", Some(_) => "On ferme les portes.", None => "On n'y parle plus d'autre chose." };
            r.push(Instant { jour: j, lieu: l, poids: 100, sorte: 21, dit: format!("{} l'apprend le {} jour. {suite}", majuscule(&t.jl(l)), ordinal(j as i32 + 1)) });
        }
        let mut v: Vec<usize> = (0..t.lieux.len()).filter(|&l| c.jours[l].is_some_and(|j| j > 2.5) && !dites.contains(&(l as u16)) && gens(l) > 600).collect();
        v.sort_by_key(|&l| (Reverse(gens(l)), l));
        for (k, l) in v.into_iter().take(3).enumerate() {
            let j = c.jours[l].unwrap();
            let al = majuscule(&t.a_l(l as u16));
            let dit = match (k + e as usize) % 3 {
                0 => format!("{al}, {} personnes, c'est jour de marché. On y parle du prix du blé.", milliers(gens(l))),
                1 => format!("{al}, on danse : quelqu'un se marie. Personne ne regarde la route."),
                _ => format!("{al}, des enfants jouent au roi, une marmite sur la tête. {} personnes n'en savent pas plus qu'eux.", milliers(gens(l))),
            };
            r.push(Instant { jour: j * 0.62, lieu: l as u16, poids: 60 - k as i32, sorte: 30 + k as u8, dit });
        }
        // La moitié des gens, puis le dernier village.
        let mut v: Vec<(f32, usize)> = c.jours.iter().enumerate().filter_map(|(l, j)| j.map(|j| (j, l))).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let tous: i64 = v.iter().map(|x| gens(x.1)).sum();
        let mut su = 0;
        for &(j, l) in &v { su += gens(l); if su * 2 >= tous { r.push(Instant { jour: j, lieu: NULLE_PART, poids: 110, sorte: 40, dit: format!("La moitié des gens le savent. L'autre moitié {}.", match x.date % 12 { 11 | 0 | 1 => "se chauffe", 2..=4 => "laboure", 5..=8 => "moissonne", _ => "sème" }) }); break; } }
        if let Some(&(j, l)) = v.last().filter(|x| x.0 > 2.0) {
            let jamais = (0..t.lieux.len()).filter(|&k| c.jours[k].is_none() && t.lieux[k].fonde <= x.date && t.lieux[k].mort.is_none_or(|m| m > x.date)).count();
            let reste = if jamais > 0 { format!(" {} ne l'{} jamais.", majuscule(&combien(jamais as i64, "village", "villages")), if jamais > 1 { "apprendront" } else { "apprendra" }) } else { String::new() };
            r.push(Instant { jour: j, lieu: l as u16, poids: 200, sorte: 41, dit: format!("{} est le dernier à l'apprendre, {} après. Jusque-là, {} personnes y vivaient encore dans le monde d'avant.{reste}", majuscule(&t.jl(l as u16)), jours_de(j), milliers(gens(l).max(5))) });
        }
        r
    }

    /// La page de la nouvelle, et ce qu'on lit pendant qu'elle court.
    pub fn la_nouvelle(&self, e: Eid) -> Option<(Course, Vec<Instant>, Fiche)> {
        let t = &self.t;
        let x = t.evts.get(e as usize).filter(|x| (x.lieu as usize) < t.lieux.len())?;
        let c = self.courir(x.lieu as usize, x.date);
        let fin = c.jours.iter().flatten().fold(1.0f32, |a, &b| a.max(b));
        let mut v = self.en_attendant(e, &c);
        v.extend(self.en_ville(e, &c));
        // Le plus fort d'abord ; chacun prend sa place, et ce qui tombe au même moment se tait.
        v.sort_by(|a, b| b.poids.cmp(&a.poids).then(a.jour.total_cmp(&b.jour)));
        let mut pris: Vec<Instant> = vec![Instant { jour: 0.0, lieu: x.lieu, poids: 0, sorte: 42, dit: format!("{}, on sait. À deux jours de marche, personne.", majuscule(&t.a_l(x.lieu))) }];
        for i in v {
            let deja = pris.iter().filter(|p| p.sorte == i.sorte).count();
            if deja < if i.sorte >= 20 { 2 } else { 1 } && pris.iter().all(|p| (p.jour - i.jour).abs() >= fin / INSTANTS && (p.lieu != i.lieu || i.lieu == NULLE_PART)) { pris.push(i); }
        }
        pris.sort_by(|a, b| a.jour.total_cmp(&b.jour));
        let mut f = Fiche::new("Ils ne le savent pas encore", format!("⟦e{e}|{}⟧, {}", self.titre_de(e), en_toutes_lettres(x.date)));
        (f.lieu, f.date) = (Some(x.lieu), Some(x.date));
        f.fort(format!("La nouvelle met {} à faire le tour. En attendant, on vit encore dans un monde qui n'existe plus.", jours_de(fin)));
        f.blocs.push(Bloc::Faits(pris.iter().map(|i| (format!("⟦j{}|{}⟧", (i.jour * 10.0).ceil() as i32, if i.jour < 1.0 { "Le jour même".into() } else { format!("{} jour", majuscule(&ordinal(i.jour as i32 + 1))) }), i.dit.clone())).collect()));
        Some((c, pris, f))
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn personne_n_apprend_rien_avant_son_messager() {
        let mut t = Terre::creer(3, Taille::Royaume, None).unwrap();
        for _ in 0..180 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let e = (0..w.evts.len() as Eid).filter(|&e| w.evts[e as usize].lieu != NULLE_PART).max_by_key(|&e| (w.evts[e as usize].poids, e)).unwrap();
        let (c, v, f) = w.la_nouvelle(e).unwrap();
        let depart = w.evts[e as usize].lieu as usize;
        for (l, j) in c.jours.iter().enumerate() {
            let Some(j) = j else { continue };
            if l == depart { assert_eq!(*j, 0.0); continue; }
            let p = c.par[l] as usize;
            assert!(c.jours[p].unwrap() < *j, "{l} l'apprend avant {p}, qui le lui dit");
            // Une voile ne passe pas les collines ; un cheval ne passe pas la mer.
            let (a, b) = (w.lieux[p].case as usize, w.lieux[l].case as usize);
            assert!(w.carte.distance(a, b) <= 60 || w.par_mer(a, b), "{p} et {l} sont trop loin l'un de l'autre");
        }
        assert!(v.windows(2).all(|x| x[0].jour <= x[1].jour), "les sous-titres viennent dans l'ordre");
        assert!(v[0].jour == 0.0 && v[0].lieu as usize == depart, "elle part de là où c'est arrivé");
        let fin = c.jours.iter().flatten().fold(0.0f32, |a, &b| a.max(b));
        assert!(fin <= 2.0 || v[v.len() - 1].jour == fin, "et l'on dit qui l'apprend le dernier");
        assert!(f.titre.starts_with("Ils ne le savent"));
    }
}
