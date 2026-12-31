//! Le montage : ce qu'on voit, combien de temps, et ce qu'on lit. Tout se décide ici ; la page n'a plus qu'à montrer.
//!
//! Repères : un `Plan` compte ses propres secondes. `temps` dit quelle date il est à chaque seconde (quelle minute, dans une bataille ; quel jour, quand une nouvelle court), `vues` où regarde la caméra et sur combien de kilomètres, `dits` ce qu'on lit. `Loupe::film()` monte le tout : `passer()` fait filer les années d'une scène à l'autre, et elles ralentissent en arrivant ; `le_siege()`, `la_peste()`, `en_ville()`, `la_bataille()` et `de_haut()` montrent chacun une sorte de jour. Un demi-siècle passe en dix secondes, et la minute où quelqu'un tombe en prend autant.
//! Une phrase n'affirme que ce que le registre sait ; et la même tournure ne sert pas deux fois (`une_fois()`).

use super::ames::*;
use super::des::brasser;
use super::dits::*;
use super::evts::{Eid, Genre, NULLE_PART};
use super::fiches::{ans, enumerer};
use super::film::{Famille, Scene};
use super::loupe::Loupe;
use super::melee::{Fort, Moment, Sort};
use super::nouvelle::{de_, prenom};
use super::registre::{Fin, Vie, SEAU};
use super::vies::arme;
use super::vue::{js, liste};
use super::{noms, PAS};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quoi { Carton, Carte, Bataille, Nouvelle, Generique }

/// Où l'on regarde.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cible {
    /// En kilomètres.
    Point(f32, f32),
    Lieu(u16),
    /// La porte de quelqu'un, dans sa ville.
    Maison(u16, Aid),
    /// Quelqu'un qui marche dans sa rue.
    Suivre(u16, Aid),
    /// Dans le pré, en mètres.
    Pre(f32, f32),
    /// Un homme dans la ligne.
    Homme(Aid),
    /// Nulle part en particulier : on est en chemin, et l'on ne dit que la hauteur.
    Haut,
    /// Une troupe en marche.
    Troupe(Eid),
    /// Le pré où l'on s'est battu, près de ce lieu.
    Champ(u16, Eid),
}

/// Une phrase, de quelle seconde à quelle seconde. `ton` : 0 ce qui arrive, 1 la famille.
#[derive(Clone, Debug)]
pub struct Dit { pub de: f32, pub a: f32, pub texte: String, pub ton: u8 }

#[derive(Clone, Debug)]
pub struct Plan {
    pub quoi: Quoi,
    pub evt: Option<Eid>,
    /// Le nom du chapitre qui commence là. Vide : le même continue.
    pub titre: String,
    pub dure: f32,
    pub temps: Vec<(f32, f32)>,
    pub vues: Vec<(f32, Cible, f32)>,
    pub dits: Vec<Dit>,
    /// Celui de la famille dont on parle.
    pub qui: Aid,
    /// La minute où il tombe, dans une bataille. La page sait à quelle seconde, et cale le film dessus.
    pub minute: f32,
    /// Ce que la ville subit : de quelle seconde à quelle seconde, quoi, et où.
    pub effets: Vec<(f32, f32, &'static str, u16)>,
}

pub struct Film { pub titre: String, pub famille: Famille, pub plans: Vec<Plan>, pub generique: Vec<(String, String)> }

/// Le temps qu'il faut pour lire une phrase.
fn lire(s: &str) -> f32 { 1.5 + 0.054 * clair(s).chars().count() as f32 }
/// Un court silence entre deux phrases.
const SILENCE: f32 = 0.45;

/// Coupe un texte en phrases, sans couper un nom ; les très courtes restent avec leur voisine.
fn phrases(s: &str) -> Vec<String> {
    let v: Vec<char> = s.chars().collect();
    let (mut r, mut debut, mut dedans): (Vec<String>, usize, bool) = (vec![], 0, false);
    for i in 0..v.len() {
        match v[i] { '⟦' => dedans = true, '⟧' => dedans = false, _ => {} }
        let fin = i + 1 == v.len() || !dedans && matches!(v[i], '.' | '?' | '!') && v[i + 1] == ' ' && v.get(i + 2).is_some_and(|c| c.is_uppercase() || *c == '⟦');
        if fin { let p: String = v[debut..=i].iter().collect(); if !p.trim().is_empty() { r.push(p.trim().to_string()); } debut = i + 1; }
    }
    let long = |s: &str| clair(s).chars().count();
    let mut o: Vec<String> = vec![];
    for p in r { match o.last_mut() { Some(d) if (long(d) < 30 || long(&p) < 26) && long(d) + long(&p) < 92 => { d.push(' '); d.push_str(&p); } _ => o.push(p) } }
    o
}
/// « sept ans » → « de sept ans », « un an » → « d'un an », et « de onze ans ».
fn d_age(s: &str) -> String { if s.starts_with("onze") { format!("de {s}") } else { de(s) } }
/// « trois mois », « un an », « 31 ans ».
fn age_de(mois: Date) -> String { match mois { ..=0 => "quelques jours".into(), 1..=23 if mois != 12 => format!("{} mois", lettres(mois)), _ => if mois / 12 < 21 { format!("{} an{}", lettres(mois / 12), if mois >= 24 { "s" } else { "" }) } else { ans(mois / 12) } } }

/// Ce qu'on a sous les yeux en montant : où l'on en est, qui l'on a déjà vu, ce qu'on a déjà dit.
struct Table<'a> {
    w: &'a Loupe,
    f: &'a Famille,
    plans: Vec<Plan>,
    /// La date et la vue où le dernier plan s'est arrêté, et l'endroit, en kilomètres.
    d: f32,
    vue: (Cible, f32),
    ici: (f32, f32),
    /// Le dernier de la famille qu'on a montré.
    dernier: usize,
    dites: BTreeSet<&'static str>,
    /// Combien de vivants descendent de la première, année par année, et combien il y a de vivants.
    part: Vec<(i64, i64)>,
}

impl Loupe {
    pub fn film(&self) -> Film {
        let t = &self.t;
        let f = self.lignee_du_film();
        let premier = &f.0[0];
        let nom = noms::prenom(premier.v.prenom);
        let titre = format!("Les enfants {}", noms::de(nom));
        let part = self.descendance(premier.qui);
        let l = t.evts[0].lieu;
        let mut m = Table { w: self, f: &f, plans: vec![], d: t.evts[0].date as f32, vue: (Cible::Lieu(l), 30.0), ici: { let (x, y) = t.point(l as usize); (x as f32, y as f32) }, dernier: 0, dites: BTreeSet::new(), part };
        m.ouvrir(&titre);
        for s in self.scenes(&f) {
            match t.evts[s.e as usize].genre {
                Genre::Bataille => m.la_bataille(&s),
                Genre::Peste => m.la_peste(&s),
                Genre::Siege => m.le_siege(&s),
                Genre::Sac | Genre::Tremblement | Genre::DigueRompue | Genre::Incendie | Genre::Vague | Genre::LacSouffle | Genre::Raid | Genre::Eruption | Genre::DernierSort => m.en_ville(&s),
                _ => m.de_haut(&s),
            }
        }
        m.finir();
        let plans = m.plans;
        let generique = self.generique_du_film(&f);
        Film { titre, famille: f, plans, generique }
    }

    /// Pour chaque année, combien de vivants descendent de quelqu'un, et combien il y a de vivants.
    fn descendance(&self, p: Aid) -> Vec<(i64, i64)> {
        let t = &self.t;
        let n = ((t.date - DEBARQUEMENT) / 12 + 2) as usize;
        let (mut tous, mut siens) = (vec![0i64; n + 1], vec![0i64; n + 1]);
        let mut de = vec![false; t.registre.suivant() as usize];
        de[p as usize] = true;
        let an_de = |d: Date| ((d - DEBARQUEMENT).max(0) / 12) as usize;
        let mut bas = p as usize / SEAU;
        while bas < t.registre.seaux() {
            let haut = (bas + 24).min(t.registre.seaux());
            let mut v: Vec<usize> = (bas..haut).collect();
            let seaux = super::des::ensemble(1 << 30, &mut v, |_, &mut k| t.registre.seau(k));
            for (k, s) in (bas..haut).zip(seaux) {
                for (i, v) in s.iter().flat_map(|s| s.iter()).enumerate() {
                    let q = k * SEAU + i;
                    if q == 0 { continue; }
                    if q != p as usize { de[q] = de[v.mere as usize] || de[v.pere as usize]; }
                    let (a, b) = (an_de(v.ne as Date), if v.vit() { n } else { an_de(v.mort as Date).min(n) });
                    tous[a] += 1; tous[b] -= 1;
                    if de[q] { siens[a] += 1; siens[b] -= 1; }
                }
            }
            bas = haut;
        }
        let (mut a, mut b) = (0, 0);
        (0..n).map(|k| { a += tous[k]; b += siens[k]; (b, a) }).collect()
    }

    /// Tous ceux de la famille, dans l'ordre d'apparition, puis les autres.
    fn generique_du_film(&self, f: &Famille) -> Vec<(String, String)> {
        let t = &self.t;
        let mut v: Vec<(String, String)> = f.0.iter().map(|x| {
            let q = &x.v;
            (t.jp(x.qui), if q.vit() { format!("{}, et vit encore", ans(self.vecu(x.qui, q, t.date))) } else { format!("{}, {}", ans(self.vecu(x.qui, q, q.mort as Date)), t.finit(q)) })
        }).collect();
        let tous = t.registre.suivant() as i64 - 1;
        let men = t.batailles.iter().map(|b| b.camps[0].hommes as i64 + b.camps[1].hommes as i64).max().unwrap_or(0);
        v.push((format!("Et {} autres", milliers(tous - f.0.len() as i64)), "Aucun n'a été inventé pour le film.".into()));
        v.push((format!("{} morts", milliers(t.registre.morts as i64)), format!("dont {} au berceau", milliers(t.registre.fins[Fin::Berceau as usize] as i64))));
        v.push((format!("{} batailles", milliers(t.batailles.len() as i64)), format!("jusqu'à {} hommes le même jour", milliers(men))));
        v.push((format!("Graine {}", t.graine), "Relancez-la, et ils recommenceront.".into()));
        v
    }
}

impl Table<'_> {
    // ---------- Compter les secondes ----------

    /// Range des phrases l'une après l'autre à partir de `u`, et dit quand on a fini de lire.
    fn ranger(p: &mut Plan, mut u: f32, v: Vec<(String, u8)>) -> f32 {
        for (texte, ton) in v { if texte.is_empty() { continue; } let a = u + lire(&texte); p.dits.push(Dit { de: u, a, texte, ton }); u = a + SILENCE; }
        u
    }
    fn combien_de_temps(v: &[(String, u8)]) -> f32 { v.iter().filter(|x| !x.0.is_empty()).map(|x| lire(&x.0) + SILENCE).sum() }
    fn plan(&self, quoi: Quoi, titre: &str) -> Plan { Plan { quoi, evt: None, titre: majuscule(titre), dure: 0.0, temps: vec![], vues: vec![], dits: vec![], qui: self.f.0[self.dernier].qui, minute: 0.0, effets: vec![] } }
    fn poser(&mut self, p: Plan) {
        if matches!(p.quoi, Quoi::Carte) { if let (Some(t), Some(v)) = (p.temps.last(), p.vues.last()) { self.d = t.1; self.vue = (v.1, v.2); self.ici = self.point(v.1); } }
        self.plans.push(p);
    }
    /// Où est une cible, en kilomètres. Un homme et une troupe bougent : ils comptent pour le dernier endroit où l'on s'est arrêté.
    fn point(&self, c: Cible) -> (f32, f32) {
        match c { Cible::Point(x, y) => (x, y), Cible::Lieu(l) | Cible::Maison(l, _) | Cible::Suivre(l, _) | Cible::Champ(l, _) => { let (x, y) = self.w.t.point(l as usize); (x as f32, y as f32) } _ => self.ici }
    }
    /// Vrai la première fois seulement : une bonne phrase ne sert qu'une fois.
    fn une_fois(&mut self, cle: &'static str) -> bool { self.dites.insert(cle) }

    /// Les années filent, vues de haut, et ralentissent en arrivant.
    fn passer(&mut self, titre: &str, vers: Cible, km: f32, d1: f32, textes: Vec<(String, u8)>) {
        let (d0, (de, km0)) = (self.d, self.vue);
        let (a, b) = (self.point(de), self.point(vers));
        let loin = ((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt();
        let annees = ((d1 - d0) / 12.0).max(0.0);
        let mut p = self.plan(Quoi::Carte, titre);
        p.dure = (5.0 + annees.sqrt() * 0.62).max(Self::combien_de_temps(&textes) + 2.4).min(24.0);
        let t = p.dure;
        Self::ranger(&mut p, 1.2, textes);
        // Partir doucement, courir, et freiner longtemps : c'est en arrivant qu'on veut voir.
        const N: usize = 28;
        let vite = |s: f32| s * (1.0 - s) * (1.0 - s * 0.82);
        let tout: f32 = (0..N).map(|i| vite((i as f32 + 0.5) / N as f32)).sum();
        let mut fait = 0.0;
        p.temps.push((0.0, d0));
        for i in 0..N { fait += vite((i as f32 + 0.5) / N as f32) / tout; p.temps.push((t * (i + 1) as f32 / N as f32, d0 + (d1 - d0) * fait.min(1.0))); }
        p.vues.push((0.0, de, km0));
        if annees > 3.0 {
            let large = (loin * 1.7).max(if self.w.t.carte.l > 200 { 420.0 } else { 300.0 });
            p.vues.push((t * 0.30, Cible::Haut, large));
            p.vues.push((t * 0.68, Cible::Haut, large * 0.92));
        }
        p.vues.push((t, vers, km));
        self.poser(p);
    }

    // ---------- Parler d'eux ----------

    fn vie(&self, k: usize) -> &Vie { &self.f.0[k].v }
    fn prenom(&self, k: usize) -> String { prenom(self.f.0[k].qui, self.vie(k)) }
    fn il(&self, k: usize) -> &'static str { if self.vie(k).femme() { "elle" } else { "il" } }
    /// « le fils de Gauvain », « la petite-fille d'Edwige », ou rien si c'est trop loin.
    fn parent(&self, k: usize, j: usize) -> Option<String> {
        let f = self.vie(k).femme();
        let quoi = match k.checked_sub(j)? { 1 => ["le fils", "la fille"], 2 => ["le petit-fils", "la petite-fille"], 3 => ["l'arrière-petit-fils", "l'arrière-petite-fille"], _ => return None }[f as usize];
        Some(format!("{quoi} {}", de_(&self.prenom(j))))
    }
    /// Qui est-ce, quel âge, quel métier, et où, si l'on n'y est pas déjà.
    fn presenter(&mut self, k: usize, d: Date, ici: u16) -> Vec<(String, u8)> {
        let v = *self.vie(k);
        let j = self.dernier;
        let (p, il) = (self.prenom(k), self.il(k));
        let mois = d - v.ne as Date;
        let (l, sur) = self.f.ou(k, d);
        let ou = if sur && l != ici { format!(" {}", self.w.t.a_l(l)) } else { String::new() };
        let metier = if mois >= 14 * 12 { format!("{il} est {}{ou}", v.metier.nom(v.femme())) } else if ou.is_empty() { String::new() } else { format!("{il} vit{ou}") };
        let suite = if metier.is_empty() { String::new() } else { format!(", {metier}") };
        let a = age_de(mois);
        self.dernier = self.dernier.max(k);
        let s = match (k > j, self.parent(k, j)) {
            (false, _) => format!("{p} a {a}{suite}."),
            (true, Some(q)) => format!("{p} est {q}. {} a {a}{suite}.", majuscule(il)),
            _ => format!("{} générations plus tard, {p} a {a}{}.", majuscule(&lettres((k - j) as i32)), if metier.is_empty() { String::new() } else { format!(". {}", majuscule(&metier)) }),
        };
        vec![(s, 1)]
    }
    /// L'enfant par qui la suite passera, tel qu'il est ce jour-là.
    fn enfant(&mut self, k: usize, d: Date) -> Vec<(String, u8)> {
        let Some(y) = self.f.0.get(k + 1) else { return vec![] };
        let (v, femme) = (y.v, self.vie(k).femme());
        let (il, q, mois) = (majuscule(self.il(k)), self.prenom(k + 1), d - v.ne as Date);
        let autres = self.f.0[k].enfants.iter().filter(|(_, x)| x.ne as Date <= d && (x.vit() || x.mort as Date > d)).count() as i32;
        let (un, son) = if v.femme() { ("une fille", "Sa fille") } else { ("un fils", "Son fils") };
        let s = match mois {
            -8..=-1 => if femme { format!("{il} attend un enfant.") } else { "Sa femme attend un enfant.".to_string() },
            ..=-9 if autres == 0 => {
                // D'un enfant, on ne dit pas qu'il n'en a pas.
                let s = if self.f.0[k].age(d) >= 18 { format!("{il} n'a pas encore d'enfant. ") } else { String::new() };
                if self.une_fois("enjeu") { format!("{s}{} meurt aujourd'hui, le film s'arrête là.", if femme { "Si elle" } else { "S'il" }) } else { s }
            }
            ..=-9 => format!("{il} a {}. Celui qu'on suivra n'est pas né.", if autres == 1 { "un enfant".into() } else { format!("{} enfants", lettres(autres)) }),
            192.. => format!("{son} {q} a {}.", age_de(mois)),
            _ if autres > 2 => format!("{il} a {} enfants. {q} a {}.", lettres(autres), age_de(mois)),
            _ => format!("{il} a {un} {}, {q}.", d_age(&age_de(mois))),
        };
        if mois >= 0 { self.dernier = self.dernier.max(k + 1); }
        vec![(s.trim().into(), 1)]
    }
    /// Ce qu'il advient de chacun : ceux qui en meurent, puis ceux qui restent. `compte` : le nombre des morts, s'il faut le rappeler.
    fn sorts(&mut self, s: &Scene, compte: Option<i64>) -> Vec<(String, u8)> {
        let d = self.w.t.evts[s.e as usize].date;
        let mut r = vec![];
        let noms: Vec<String> = s.morts.iter().map(|&k| self.prenom(k)).collect();
        let toutes = s.morts.iter().all(|&k| self.vie(k).femme());
        match (noms.len(), compte) {
            (0, _) => {}
            (1, Some(n)) => r.push(format!("{} est parmi les {}.", noms[0], milliers(n))),
            (1, None) => r.push(format!("{} en fait partie.", noms[0])),
            (_, Some(n)) => r.push(format!("{} sont parmi les {}.", enumerer(&noms), milliers(n))),
            _ => r.push(format!("{} en font partie, tou{} les deux.", enumerer(&noms), if toutes { "tes" } else { "s" })),
        }
        let mut reste: Vec<usize> = s.qui.iter().copied().filter(|k| !s.morts.contains(k)).collect();
        // L'enfant de celui qui vient de mourir n'est pas toujours né sous ce toit : on dit quand même qu'il vit.
        if let Some(&k) = s.morts.last() { if self.f.0.get(k + 1).is_some_and(|y| y.vivait(d)) && !reste.contains(&(k + 1)) { reste.push(k + 1); } }
        r.extend(self.restent(&reste, &s.morts, d));
        r.into_iter().map(|s| (s, 1)).collect()
    }
    /// Ceux qui sont encore là le lendemain.
    fn restent(&mut self, reste: &[usize], morts: &[usize], d: Date) -> Vec<String> {
        let mut r = vec![];
        let (enfants, grands): (Vec<usize>, Vec<usize>) = reste.iter().partition(|&&k| morts.contains(&(k.wrapping_sub(1))) && self.f.0[k].age(d) < 16);
        if !grands.is_empty() {
            let noms: Vec<String> = grands.iter().map(|&k| self.prenom(k)).collect();
            let v = if noms.len() > 1 { ("en réchappent", "s'en sortent") } else { ("en réchappe", "s'en sort") };
            r.push(if self.dites.contains("enjeu") && self.une_fois("continue") { format!("{} {}. Le film continue.", enumerer(&noms), v.1) }
                else if self.une_fois("reste") { format!("{} {}. On ne sait pas comment : le registre n'écrit que les morts.", enumerer(&noms), v.0) }
                else { format!("{} {}.", enumerer(&noms), v.1) });
        }
        for k in enfants {
            let (p, il, v) = (self.prenom(k), self.il(k), *self.vie(k));
            let mois = (d - v.ne as Date).max(1);
            let vivant = |x: &Vie| x.ne as Date <= d && (x.vit() || x.mort as Date > d);
            let parents = [v.mere, v.pere].iter().filter(|&&q| q != 0 && self.w.t.registre.vie(q).is_some_and(|x| vivant(&x))).count();
            let freres: Vec<Vie> = self.f.0[k - 1].enfants.iter().filter(|(q, x)| *q != self.f.0[k].qui && vivant(x)).map(|x| x.1).collect();
            let soeurs = freres.iter().filter(|x| x.femme()).count();
            // On a peut-être déjà dit son âge.
            let dit = if self.dernier >= k { format!("{p} vit.") } else { format!("{p} a {}, et {il} vit.", age_de(mois)) };
            r.push(if mois < 36 && self.une_fois("bras") { format!("{dit} Personne n'a noté dans quels bras.") }
                else if parents > 0 { dit }
                else if freres.is_empty() { format!("{dit} {} n'a plus personne.", majuscule(il)) }
                else { format!("{dit} Il lui reste {}.", match (freres.len(), soeurs) { (1, 0) => "un frère".into(), (1, _) => "une sœur".into(), (n, 0) => format!("{} frères", lettres(n as i32)), (n, m) if n == m => format!("{} sœurs", lettres(n as i32)), (n, _) => format!("{} frères et sœurs", lettres(n as i32)) }) });
            self.dernier = self.dernier.max(k);
        }
        r
    }
    /// Qui de la famille vivait ce jour-là, et où : un adulte si l'on peut. Faux : on n'est pas sûr de l'endroit.
    fn la_bas(&self, e: Eid) -> Option<(usize, u16, bool)> {
        let d = self.w.t.evts[e as usize].date;
        let v = self.f.vivants(d);
        let k = v.iter().rev().copied().find(|&k| self.f.0[k].age(d) >= 14).or(v.last().copied())?;
        let (l, sur) = self.f.ou(k, d);
        Some((k, l, sur))
    }
    /// Prend de la hauteur, de `u` jusqu'à la fin du plan, jusqu'à voir à la fois ce qui arrive et le village où ils n'en savent rien.
    fn prendre_de_la_hauteur(&self, p: &mut Plan, e: Eid, u: f32, km: f32) {
        let ici = self.w.t.evts[e as usize].lieu;
        let Some((_, l, true)) = self.la_bas(e).filter(|x| x.1 != ici) else { p.vues.push((p.dure, Cible::Lieu(ici), km * 3.0)); return };
        let (a, b) = (self.point(Cible::Lieu(ici)), self.point(Cible::Lieu(l)));
        // L'écran est plus large que haut, et le bas est pris par le texte.
        let large = ((a.0 - b.0).abs() * 1.3).max((a.1 - b.1).abs() * 3.2).max(40.0);
        let milieu = Cible::Point((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 + large * 0.035);
        p.vues.push((u, Cible::Lieu(ici), km));
        p.vues.push(((u + 4.2).min(p.dure - 0.6), milieu, large));
        p.vues.push((p.dure, milieu, large * 1.06));
    }
    /// Où ils sont, eux, quand cela arrive ailleurs, et quel jour ils l'apprendront.
    fn pendant_ce_temps(&mut self, e: Eid) -> Vec<(String, u8)> {
        let t = &self.w.t;
        let x = &t.evts[e as usize];
        let Some((k, l, sur)) = self.la_bas(e) else { return vec![] };
        let mut r = self.presenter(k, x.date, x.lieu);
        if !sur || l == x.lieu { return r; }
        let km = t.carte.distance(t.lieux[l as usize].case as usize, t.lieux[x.lieu as usize].case as usize);
        let il = majuscule(self.il(k));
        let lui = if il == "Il" { "lui" } else { "elle" };
        r.push((match self.w.courir(x.lieu as usize, x.date).jours[l as usize] {
            Some(j) if j >= 1.0 => {
                let j = lettres(j as i32 + 1);
                if self.une_fois("apprendra") { format!("{il} est à {km} kilomètres. {il} ne le sait pas encore : la nouvelle mettra {j} jours.") }
                else if self.une_fois("apprendra2") { format!("La nouvelle met {j} jours pour arriver chez {lui}.") }
                else if self.une_fois("apprendra3") { format!("Chez {lui}, on n'en sait encore rien. {km} kilomètres, {j} jours.") }
                else if self.une_fois("apprendra4") { format!("Ce soir-là, {}, on parle d'autre chose. On saura dans {j} jours.", t.a_l(l)) }
                else { format!("Dans {j} jours, on le saura aussi {}.", t.a_l(l)) }
            }
            Some(_) => format!("{il} est à {km} kilomètres."),
            None => format!("{il} est à {km} kilomètres, et n'en saura jamais rien."),
        }, 1));
        r
    }

    /// Ce qu'on dit pendant que les années filent : quelques vérités, choisies parmi celles qu'on n'a pas encore dites. Jamais deux sur le même sujet à la file.
    fn entre(&mut self, d1: Date, premier: Option<usize>, place: usize) -> Vec<(String, u8)> {
        let t = &self.w.t;
        let d0 = self.d as Date;
        let annees = (d1 - d0) / 12;
        if annees < 8 { return vec![]; }
        let j = self.dernier;
        let k = premier.unwrap_or_else(|| self.f.vivants(d1).first().copied().unwrap_or(j));
        // Le prix, le sujet, la tournure, la phrase, le ton.
        let mut v: Vec<(i32, u8, &'static str, String, u8)> = vec![];
        // Ceux dont on ne montrera rien.
        let passes: Vec<usize> = (j + 1..k).collect();
        if passes.len() > 2 && passes.iter().all(|&q| self.w.traces(self.f.0[q].qui).next().is_none()) {
            let noms: Vec<String> = passes.iter().take(3).map(|&q| self.prenom(q)).collect();
            let reste = passes.len() - noms.len();
            let qui = if reste > 0 { format!("{} et {} autre{}", noms.join(", "), lettres(reste as i32), if reste > 1 { "s" } else { "" }) } else { enumerer(&noms) };
            v.push((50, 0, "livres", format!("{qui} : {} vies, et pas une ligne dans les livres.", lettres(passes.len() as i32)), 1));
        }
        // Un départ : le plus long.
        let ici = |q: usize| self.vie(q).lieu_ne;
        if let Some((q, km)) = (j + 1..=k.min(self.f.0.len() - 1)).map(|q| (q, t.carte.distance(t.lieux[ici(q - 1) as usize].case as usize, t.lieux[ici(q) as usize].case as usize))).max_by_key(|x| x.1).filter(|x| x.1 > 8) {
            let (p, a, b) = (self.prenom(q), ici(q - 1), ici(q));
            let (mere, ne) = (if self.vie(q - 1).femme() { "Sa mère" } else { "Son père" }, if self.vie(q - 1).femme() { "née" } else { "né" });
            v.push((46, 1, "partir", format!("{p} naît {}. {mere} était {ne} {}, à {km} kilomètres. Personne n'a écrit pourquoi on était parti.", t.a_l(b), t.a_l(a)), 1));
            v.push((36, 1, "partir2", format!("{p} naît {}, à {km} kilomètres de l'endroit où {} est {ne}.", t.a_l(b), mere.to_lowercase()), 1));
            v.push((27, 1, "partir3", format!("On quitte {} pour {}.", t.jl(a), t.jl(b)), 1));
        }
        for &q in &passes {
            let x = self.vie(q);
            let (p, elle) = (self.prenom(q), if x.femme() { "elle" } else { "il" });
            let y = &self.f.0[q + 1];
            if x.fin == Fin::Couches { v.push((44, 2, "couches", format!("{p} meurt en couches à {}. {} a {}.", ans(x.age(0)), self.prenom(q + 1), age_de(x.mort as Date - y.v.ne as Date)), 1)); }
            if x.age(0) >= 76 { let n = self.maitres(x.lieu_mort, x.ne as Date, x.mort as Date); if n > 3 { v.push((40, 2, "vieux", format!("{p} vit {}. {} change {} fois de maître, et {elle} y est toujours.", ans(x.age(0)), t.jl(x.lieu_mort), lettres(n)), 1)); } }
            // Ceux qu'on enterre soi-même.
            let (tous, tot) = (self.f.0[q].enfants.len() as i32, self.f.0[q].enfants.iter().filter(|(_, e)| !e.vit() && e.mort <= x.mort).count() as i32);
            if tous >= 5 && tot * 2 >= tous { v.push((34 + tot, 3, "enterre", format!("{p} a {} enfants. {} en enterre {}.", lettres(tous), majuscule(elle), lettres(tot)), 1)); v.push((22 + tot, 3, "enterre2", format!("{} enfants naissent chez {p}. {} survivent.", majuscule(&lettres(tous)), majuscule(&lettres(tous - tot))), 1)); }
            if x.prenom == y.v.prenom { v.push((33, 4, "meme", format!("{p} donne son nom à {}.", if x.femme() { "sa fille" } else { "son fils" }), 1)); }
        }
        // Ce que devient celui qu'on a quitté enfant : un jour, il dépasse l'âge de son père.
        if j > 0 && j <= k { let (x, y) = (self.vie(j - 1), self.vie(j)); if !x.vit() && (d0 - 24..=d0 + 1).contains(&(x.mort as Date)) {
            let quand = y.ne as Date + (x.mort as Date - x.ne as Date) + 1;
            let (p, elle, vieux) = (self.prenom(j), self.il(j), if self.vie(j).femme() { "vieille" } else { "vieux" });
            let (son, sa) = if x.femme() { ("sa mère", "sa mère") } else { ("son père", "son père") };
            if quand > d0 + 60 && quand < d1 && (y.vit() || y.mort as Date > quand) { v.push((43, 11, "plus vieux", format!("{p} grandit. En {}, {elle} est plus {vieux} que {son}.", an(quand)), 1)); v.push((41, 11, "plus vieux2", format!("En {}, {p} dépasse l'âge de {sa}.", an(quand)), 1)); }
        } }
        // Ceux qui finissent mal sans qu'on s'arrête.
        let partis: Vec<usize> = (j..k).filter(|&q| { let x = self.vie(q); !x.vit() && (d0 + 6..d1).contains(&(x.mort as Date)) }).collect();
        if let Some(&q) = partis.iter().find(|&&q| matches!(self.vie(q).fin, Fin::Guerre | Fin::Fuite | Fin::Noye | Fin::Peste | Fin::Siege | Fin::Sac | Fin::Feu | Fin::Eau | Fin::Terre | Fin::Cendre | Fin::Meurtre | Fin::Supplice | Fin::Faim | Fin::Froid | Fin::Mine | Fin::Route)) {
            let x = self.vie(q);
            for (prix, cle) in [(45, "fin1"), (43, "fin2"), (41, "fin3"), (39, "fin4"), (37, "fin5")] { v.push((prix, 2, cle, format!("En {}, {} a {}. {}.", an(x.mort as Date), self.prenom(q), ans(x.age(0)), majuscule(&t.finit(x))), 1)); }
        }
        // Une vie entière, en une ligne : c'est tout ce que le registre en sait.
        if let Some(&q) = passes.iter().chain(&partis).max_by_key(|&&q| (self.f.0[q].enfants.len(), std::cmp::Reverse(q))) {
            let x = self.vie(q);
            let (p, n) = (self.prenom(q), self.f.0[q].enfants.len() as i32);
            let e = format!("{} enfant{}", lettres(n), if n > 1 { "s" } else { "" });
            v.push((32, 2, "tout", format!("{p} est {}, a {e}, et meurt à {}. C'est tout ce qu'on sait {}.", x.metier.nom(x.femme()), ans(x.age(0)), if x.femme() { "d'elle" } else { "de lui" }), 1));
            for (prix, cle) in [(17, "vie1"), (16, "vie2"), (15, "vie3"), (14, "vie4"), (13, "vie5"), (12, "vie6")] { v.push((prix, 2, cle, format!("{p} : {}, {e}, {}.", x.metier.nom(x.femme()), ans(x.age(0))), 1)); }
        }
        // La plus grande ville, alors.
        let grande = |d: Date| t.annales.cliches.iter().min_by_key(|c| (c.date - d).abs()).and_then(|c| (0..c.gens.len()).max_by_key(|&l| (c.gens[l], std::cmp::Reverse(l))).map(|l| (l as u16, c.gens[l] as i64)));
        if let (Some((l0, _)), Some((l1, n))) = (grande(d0), grande(d1)) {
            if l0 != l1 { v.push((37, 10, "grande", format!("La plus grande ville n'est plus {}. C'est {}, {} habitants.", t.jl(l0), t.jl(l1), milliers(n)), 0)); v.push((23, 10, "grande2", format!("{} est maintenant la plus grande ville : {} habitants.", t.jl(l1), milliers(n)), 0)); }
            else { v.push((18, 10, "grande3", format!("{} a {} habitants. C'est toujours la plus grande ville.", t.jl(l1), milliers(n)), 0)); }
        }
        // Le monde.
        let (a, b) = (self.w.gens_du_monde(d0), self.w.gens_du_monde(d1));
        if b > a * 3 / 2 && a > 0 { v.push((38, 5, "plus", format!("Ils étaient {}. Ils sont {}.", milliers(a), milliers(b)), 0)); }
        if b * 5 < a * 4 { v.push((42, 5, "moins", format!("Ils étaient {}. Ils ne sont plus que {}.", milliers(a), milliers(b)), 0)); }
        if b > a * 5 / 4 { v.push((20, 5, "plus2", format!("{} personnes vivent maintenant ici.", milliers(b)), 0)); }
        // Une guerre qui n'en a pris aucun, un malheur qui est passé à côté.
        let guerres = t.guerres.iter().filter(|g| (d0..d1).contains(&g.debut)).count() as i64;
        let soldats = self.f.0.iter().filter(|x| !x.v.vit() && (d0..d1).contains(&(x.v.mort as Date)) && matches!(x.v.fin, Fin::Guerre | Fin::Fuite | Fin::Noye)).count();
        if guerres > 5 { for (prix, cle) in [(28, "guerres"), (15, "guerres3"), (11, "guerres4")] { v.push((prix, 6, cle, format!("{} ans, {} guerres.", annees, milliers(guerres)), 0)); } if soldats == 0 { v.push((26, 6, "guerres2", format!("{} guerres passent. Aucune ne les trouve.", majuscule(&milliers(guerres))), 1)); } }
        let pire = |g: &[Genre]| t.evts.iter().enumerate().filter(|(_, x)| x.date > d0 + 12 && x.date < d1 - 12 && g.contains(&x.genre)).map(|(e, _)| e as Eid).filter(|&e| self.f.0.iter().all(|x| x.v.evt != e + 1)).max_by_key(|&e| (t.morts_de(e), std::cmp::Reverse(e)));
        if let Some(e) = pire(&[Genre::Peste, Genre::Famine, Genre::Danse, Genre::Fievre]) { let n = t.morts_de(e); if n > 3000 && !self.w.titre_de(e).starts_with('à') { v.push((35, 7, "passe", format!("{} : {} morts. Pas un des leurs.", majuscule(&self.w.titre_de(e)), milliers(n)), 0)); v.push((21, 7, "passe2", format!("{}, et {} morts qu'on ne verra pas.", majuscule(&self.w.titre_de(e)), milliers(n)), 0)); } }
        if let Some(e) = pire(&[Genre::Bataille, Genre::Sac, Genre::Incendie, Genre::DigueRompue, Genre::Eruption, Genre::Vague, Genre::Tremblement]) { let n = t.morts_de(e); if n > 1500 && !self.w.titre_de(e).starts_with('à') { v.push((31, 7, "ailleurs", format!("Ailleurs : {}. {} morts.", minuscule(&self.w.titre_de(e)), milliers(n)), 0)); v.push((19, 7, "ailleurs2", format!("{} : {} morts, en {}.", majuscule(&self.w.titre_de(e)), milliers(n), an(t.evts[e as usize].date)), 0)); } }
        let l = self.f.ou(j, d0).0;
        let n = self.maitres(l, d0, d1);
        if n > 4 { v.push((26, 8, "maitres", format!("{} change {} fois de maître.", t.jl(l), lettres(n)), 0)); }
        // Combien descendent déjà d'elle.
        let (siens, tous) = self.part.get((an(d1) - 1).max(0) as usize).copied().unwrap_or((0, 1));
        let elle = self.prenom(0);
        if siens * 12 > tous && siens * 3 < tous * 2 { v.push((48, 9, "part", format!("En {}, un vivant sur {} descend {}.", an(d1), lettres(((tous + siens / 2) / siens.max(1)) as i32), de_(&elle)), 1)); }
        if siens == tous && tous > 0 { v.push((49, 9, "tous", format!("En {}, tout le monde descend {}. Personne ne le sait.", an(d1), de_(&elle)), 1)); }
        v.sort_by_key(|x| std::cmp::Reverse(x.0));
        let place = place.min(1 + annees as usize / 28);
        let (mut r, mut sujets): (Vec<(String, u8)>, BTreeSet<u8>) = (vec![], BTreeSet::new());
        for (_, sujet, cle, s, ton) in v { if r.len() < place && !sujets.contains(&sujet) && self.une_fois(cle) { sujets.insert(sujet); r.push((s, ton)); } }
        r
    }
    /// Combien de fois un lieu change de maître entre deux dates.
    fn maitres(&self, l: u16, a: Date, b: Date) -> i32 { self.w.t.annales.terres.iter().filter(|x| x.1 == l && x.0 > a && x.0 <= b && x.2 != NULLE_PART).count() as i32 }

    // ---------- Montrer ----------

    /// Un écran noir, les ruines d'un monde d'avant, quarante bateaux, et quelqu'un.
    fn ouvrir(&mut self, titre: &str) {
        let t = &self.w.t;
        let x = &t.evts[0];
        let mut p = self.plan(Quoi::Carton, "Le débarquement");
        p.dits.push(Dit { de: 0.8, a: 6.2, texte: titre.into(), ton: 2 });
        p.dits.push(Dit { de: 2.2, a: 6.2, texte: format!("{} ans, et une seule famille", milliers(((t.date - x.date) / 12) as i64)), ton: 3 });
        p.dure = 7.0;
        p.temps = vec![(0.0, x.date as f32 - 0.5), (7.0, x.date as f32 - 0.5)];
        self.poser(p);
        // On descend du ciel.
        let mut p = self.plan(Quoi::Carte, "");
        let bord = Self::ranger(&mut p, 1.0, vec![("Ils ne sont pas les premiers : d'autres sont passés avant eux.".into(), 0)]);
        p.dure = Self::ranger(&mut p, bord, phrases(&t.dire(0)).into_iter().map(|s| (s, 0)).collect()) + 0.6;
        let (l, h) = ((t.carte.l * PAS) as f32, (t.carte.h * PAS) as f32);
        p.temps = vec![(0.0, x.date as f32 - 0.5), (bord, x.date as f32), (p.dure, x.date as f32 + 1.0)];
        p.vues = vec![(0.0, Cible::Point(l / 2.0, h / 2.0), l * 1.05), (p.dure * 0.72, Cible::Lieu(x.lieu), 26.0), (p.dure, Cible::Lieu(x.lieu), 7.0)];
        self.poser(p);
        // Une rue, et quelqu'un dedans.
        let qui = self.f.0[0].qui;
        let mut p = self.plan(Quoi::Carte, "");
        let d = x.date + 1;
        let mut v = self.presenter(0, d, x.lieu);
        let il = majuscule(self.il(0));
        v.push((format!("{il} ne saura rien de ce qui suit."), 1));
        v.push((format!("Le film ne suit qu'{}, puis un seul de ses enfants, puis un seul des siens, jusqu'à aujourd'hui.", self.il(0).replace("il", "lui")), 0));
        p.dure = Self::ranger(&mut p, 2.2, v) + 0.8;
        p.temps = vec![(0.0, self.d), (p.dure, self.d + 0.6)];
        p.vues = vec![(0.0, self.vue.0, self.vue.1), (3.6, Cible::Maison(x.lieu, qui), 0.5), (p.dure, Cible::Suivre(x.lieu, qui), 0.2)];
        self.poser(p);
    }

    /// Quelqu'un dont parler quand personne de la famille n'est là : un de ceux que cela va tuer, ni un nourrisson ni un vieillard si l'on peut.
    fn quelqu_un(&self, e: Eid, l: u16) -> Option<(Aid, Vie)> {
        let t = &self.w.t;
        let (d, sel) = (t.evts[e as usize].date, t.cle_evt(e));
        let mut v: Vec<(u64, Aid, Vie)> = self.w.relire(t.seaux_nes_entre(d - 60 * 12, d - 5 * 12), |p, v, r| if v.evt == e + 1 && !v.vit() && v.lieu_ne == l && v.lieu_mort == l && v.age(0) >= 6 { r.push((brasser(u64::from(v.etoile) ^ sel), p, *v)); });
        v.sort_unstable_by_key(|x| x.0);
        v.first().map(|x| (x.1, x.2))
    }

    /// Un malheur qui tombe sur une ville : on est dans la rue une minute avant.
    fn en_ville(&mut self, s: &Scene) {
        let t = &self.w.t;
        let x = t.evts[s.e as usize];
        let d = x.date;
        // Le tremblement a son milieu ailleurs : on regarde là où ils sont.
        let k = s.morts.last().or(s.qui.last()).copied();
        let l = k.map_or(x.lieu, |k| if s.morts.contains(&k) { self.vie(k).lieu_mort } else { self.f.ou(k, d).0 });
        let inconnu = if k.is_none() { self.quelqu_un(s.e, l) } else { None };
        let qui = k.map(|k| self.f.0[k].qui).or(inconnu.map(|x| x.0)).unwrap_or(0);
        let avant = self.entre(d, s.qui.first().copied(), 3);
        let cible = if qui != 0 { Cible::Maison(l, qui) } else { Cible::Lieu(l) };
        self.passer(&self.w.titre_de(s.e), Cible::Lieu(l), 5.0, d as f32 - 0.8, avant);
        // Avant. Quand l'événement compte lui-même les habitants, on ne les compte pas deux fois.
        let dire = phrases(&t.dire(s.e));
        let mut v = if dire.iter().any(|p| p.contains("qui vivaient")) { vec![(format!("{}.", majuscule(&t.jl(l))), 0)] } else { vec![(format!("{}, {} habitants.", majuscule(&t.jl(l)), milliers((t.gens_en(l as usize, d - 60) as i64).max(1))), 0)] };
        for &q in &s.qui { v.extend(self.presenter(q, d, l)); }
        if let Some(k) = k.filter(|&k| s.qui.last() == Some(&k)) { v.extend(self.enfant(k, d)); }
        if let Some((p, q)) = inconnu {
            let il = if q.femme() { "Elle" } else { "Il" };
            v.push((format!("{} a {}.{}", prenom(p, &q), age_de(d - q.ne as Date), if q.age(0) >= 14 { format!(" {il} est {}.", q.metier.nom(q.femme())) } else { String::new() }), 0));
            if self.une_fois("aujourd'hui") { v.push((format!("{il} n'est pas de la famille. C'est aujourd'hui qu'{} meurt.", il.to_lowercase()), 0)); }
        }
        // Pendant, puis après.
        let mut p = self.plan(Quoi::Carte, "");
        p.evt = Some(s.e);
        if qui != 0 { p.qui = qui; }
        let choc = Self::ranger(&mut p, 0.8, v) + 0.6;
        let dit = Self::ranger(&mut p, choc + 0.8, dire.into_iter().map(|s| (s, 0)).collect());
        let mut apres = vec![];
        if let Some((p, q)) = inconnu { apres.push((if self.w.traces(p).next().is_none() && self.une_fois("aucun livre") { format!("{} en fait partie. Aucun livre n'a gardé son nom.", prenom(p, &q)) } else { format!("{} en fait partie.", prenom(p, &q)) }, 0)); }
        let loin = dit + 0.3 + Self::combien_de_temps(&apres);
        let ailleurs = if s.qui.is_empty() { self.pendant_ce_temps(s.e) } else { self.sorts(s, None) };
        apres.extend(ailleurs);
        let fin = Self::ranger(&mut p, dit + 0.3, apres) + 0.8;
        p.dure = fin;
        p.temps = vec![(0.0, d as f32 - 0.8), (choc - 0.3, d as f32 - 0.02), (choc, d as f32 + 0.01), (choc + (fin - choc) * 0.6, d as f32 + 0.3), (fin, d as f32 + 1.0)];
        let suivre = if qui != 0 { Cible::Suivre(l, qui) } else { cible };
        // Ensuite la ville remplit l'image : 8,6 mètres par racine de maison, comme dans `rue.rs`.
        let ville = ((8.6 * (t.gens_en(l as usize, d - 60) as f32 / 4.6).sqrt() + 26.0) * 0.0046).clamp(0.6, 3.2);
        p.vues = vec![(0.0, Cible::Lieu(l), 5.0), (2.6, cible, 0.5), (choc - 0.2, suivre, 0.22), (choc + 3.0, Cible::Lieu(l), ville)];
        if s.qui.is_empty() { self.prendre_de_la_hauteur(&mut p, s.e, loin, ville * 1.7); } else { p.vues.push((choc + (fin - choc) * 0.74, Cible::Lieu(l), ville * 1.7)); p.vues.push((fin, Cible::Lieu(l), 16.0)); }
        let quoi = match x.genre { Genre::Sac | Genre::Incendie | Genre::Raid => "feu", Genre::DigueRompue => "eau", Genre::Vague => "vague", Genre::Tremblement => "secousse", Genre::Eruption => "cendre", Genre::DernierSort => "sort", _ => "souffle" };
        p.effets.push((choc, fin, quoi, l));
        self.poser(p);
    }

    /// Des mois devant une ville fermée.
    fn le_siege(&mut self, s: &Scene) {
        let t = &self.w.t;
        let x = t.evts[s.e as usize];
        let (d, l) = (x.date, x.lieu);
        let avant = self.entre(d, s.qui.first().copied(), 3);
        self.passer(&self.w.titre_de(s.e), Cible::Lieu(l), 9.0, d as f32 - 0.4, avant);
        // Ce qui a suivi, jusqu'à ce que la porte s'ouvre ou qu'on s'en aille.
        let suite: Vec<Eid> = self.w.ici(l as usize).iter().copied().filter(|&e| e > s.e && t.evts[e as usize].date <= d + 40 && t.evts[e as usize].lieu == l).collect();
        let issue = suite.iter().position(|&e| matches!(t.evts[e as usize].genre, Genre::Chute | Genre::SiegeLeve));
        let bout = issue.map_or(d + 12, |i| t.evts[suite[i] as usize].date);
        let mut v: Vec<(String, u8)> = phrases(&t.dire(s.e)).into_iter().map(|s| (s, 0)).collect();
        for &q in s.qui.iter().take(3) { v.extend(self.presenter(q, d, l)); }
        let mut p = self.plan(Quoi::Carte, "");
        p.evt = Some(s.e);
        let k = s.qui.last().copied();
        if let Some(k) = k { p.qui = self.f.0[k].qui; }
        let dedans = Self::ranger(&mut p, 0.6, v);
        let mut w: Vec<(String, u8)> = vec![];
        if let Some(i) = issue { for &e in &suite[..=i] { if matches!(t.evts[e as usize].genre, Genre::Bouches | Genre::Trahison | Genre::Assaut | Genre::Chute | Genre::SiegeLeve) && w.len() < 4 { w.extend(phrases(&t.dire(e)).into_iter().map(|s| (s, 0))); } } }
        let tombe = Self::ranger(&mut p, dedans + 0.4, w);
        let sorts = if s.qui.is_empty() { self.pendant_ce_temps(s.e) } else { self.sorts(s, Some(x.n[1]).filter(|&n| n > 0).map(i64::from)) };
        p.dure = Self::ranger(&mut p, tombe + 0.3, sorts) + 0.8;
        // On entre chez lui au milieu du siège, ou avant s'il ne va pas jusque-là.
        let moitie = d as f32 + (bout - d) as f32 * 0.55;
        let chez_lui = k.map(|k| self.vie(k)).filter(|v| !v.vit()).map_or(moitie, |v| moitie.min(v.mort as f32 - 1.0)).max(d as f32 + 0.2);
        p.temps = vec![(0.0, d as f32 - 0.4), (1.2, d as f32 + 0.1), (dedans, chez_lui), (tombe, bout as f32 + 0.1), (p.dure, bout as f32 + 1.0)];
        p.vues = vec![(0.0, Cible::Lieu(l), 9.0), (dedans * 0.45, Cible::Lieu(l), 3.2)];
        if let Some(k) = k { p.vues.push((dedans * 0.8, Cible::Maison(l, self.f.0[k].qui), 0.6)); p.vues.push((dedans, Cible::Suivre(l, self.f.0[k].qui), 0.24)); }
        p.vues.push((dedans + (tombe - dedans) * 0.5, Cible::Lieu(l), 4.0));
        if s.qui.is_empty() { self.prendre_de_la_hauteur(&mut p, s.e, tombe + 0.3, 5.0); } else { p.vues.push((p.dure, Cible::Lieu(l), 14.0)); }
        self.poser(p);
    }

    /// Elle entre par un port, elle suit les routes, et un jour elle est chez eux.
    fn la_peste(&mut self, s: &Scene) {
        let t = &self.w.t;
        let x = t.evts[s.e as usize];
        let (d, l) = (x.date, x.lieu);
        let avant = self.entre(d, s.qui.first().copied(), 3);
        self.passer(&self.w.titre_de(s.e), Cible::Lieu(l), 5.0, d as f32 - 0.6, avant);
        let mut v = phrases(&t.dire(s.e));
        // Le compte se dit quand on l'a sous les yeux.
        let compte = v.pop().unwrap_or_default();
        // Chez qui entre-t-elle d'abord ?
        let mort = |k: usize| self.vie(k).mort as Date;
        let k = s.morts.iter().min_by_key(|&&k| mort(k)).or(s.qui.first()).copied();
        let (la, quand) = match k { Some(k) if s.morts.contains(&k) => (self.vie(k).lieu_mort, mort(k)), Some(k) => { let (o, _) = self.f.ou(k, d); (o, self.w.passages(s.e).get(&o).map_or(d + 12, |x| x.0)) } None => (l, d + 14) };
        let mut p = self.plan(Quoi::Carte, "");
        p.evt = Some(s.e);
        let entree = Self::ranger(&mut p, 0.6, v.into_iter().map(|s| (s, 0)).collect());
        let mois = (quand - d).max(4) as f32;
        let court = (4.0 + mois * 0.34).min(11.0);
        let arrive = entree + court;
        let lu = Self::ranger(&mut p, entree + court * 0.35, vec![(compte, 0)]);
        // Ceux qui sont là le jour où elle entre : quelqu'un a pu naître pendant qu'elle courait.
        let mut la_bas = s.qui.clone();
        if let Some(&k) = s.morts.last() { if self.f.0.get(k + 1).is_some_and(|y| y.vivait(quand)) && !la_bas.contains(&(k + 1)) { la_bas.push(k + 1); } }
        let mut w = vec![];
        if let Some(k) = k {
            p.qui = self.f.0[k].qui;
            w.push((format!("{}, {}. Elle entre à son tour.", majuscule(&en_toutes_lettres(quand)), t.a_l(la)), 0));
            for &q in la_bas.iter().take(3).filter(|q| s.qui.contains(q)) { w.extend(self.presenter(q, quand, la)); }
        }
        let vus = Self::ranger(&mut p, lu.max(arrive) + 0.6, w);
        let sorts = if s.qui.is_empty() { self.pendant_ce_temps(s.e) } else { self.sorts_de_la_peste(&la_bas, &s.morts, quand) };
        p.dure = Self::ranger(&mut p, vus, sorts) + 0.9;
        let (a, b) = (self.point(Cible::Lieu(l)), self.point(Cible::Lieu(la)));
        let large = (((a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1)).sqrt() * 1.8).max(260.0);
        p.temps = vec![(0.0, d as f32 - 0.6), (entree, d as f32 + 0.6), (arrive, quand as f32 - 0.3), (vus, quand as f32 + 0.02), (p.dure, quand as f32 + 1.4)];
        p.vues = vec![(0.0, Cible::Lieu(l), 5.0), (entree, Cible::Lieu(l), 26.0), (entree + court * 0.5, Cible::Point((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), large), (arrive + 1.4, Cible::Lieu(la), 2.4)];
        if let Some(k) = k { p.vues.push((vus - 0.4, Cible::Maison(la, self.f.0[k].qui), 0.28)); }
        p.vues.push((p.dure, Cible::Lieu(la), 9.0));
        self.poser(p);
    }
    fn sorts_de_la_peste(&mut self, la: &[usize], morts: &[usize], quand: Date) -> Vec<(String, u8)> {
        let mut r: Vec<(Date, usize)> = morts.iter().map(|&k| (self.vie(k).mort as Date, k)).collect();
        r.sort_unstable();
        let mut o: Vec<(String, u8)> = vec![];
        if r.len() > 1 && r[0].0 == r[1].0 { let noms: Vec<String> = r.iter().map(|x| self.prenom(x.1)).collect(); o.push((format!("{} meurent le même mois.", enumerer(&noms)), 1)); }
        else { for (i, x) in r.iter().enumerate() { o.push((if i == 0 { format!("{} meurt.", self.prenom(x.1)) } else { format!("{}, {} plus tard.", self.prenom(x.1), age_de(x.0 - r[0].0)) }, 1)); } }
        for &k in la.iter().filter(|k| !morts.contains(k)) {
            let (p, il) = (self.prenom(k), self.il(k));
            let age = (quand - self.vie(k).ne as Date).max(1);
            let dit = if self.dernier >= k { format!("{p} vit.") } else { format!("{p} a {}, et {il} vit.", age_de(age)) };
            o.push((if age < 36 && self.une_fois("berceau") { format!("{p} a {}. Elle passe à côté de son berceau.", age_de(age)) } else if morts.is_empty() && self.une_fois("porte") { format!("Elle prend les voisins. {p} vit.") } else { dit }, 1));
            self.dernier = self.dernier.max(k);
        }
        o
    }

    /// Ce qui se voit de haut : une couronne, une horde, une armée qui entre dans le brouillard.
    fn de_haut(&mut self, s: &Scene) {
        let t = &self.w.t;
        let x = t.evts[s.e as usize];
        let (d, l) = (x.date, x.lieu);
        let avant = self.entre(d, s.qui.first().copied(), 2);
        let km = if x.genre == Genre::Horde { 90.0 } else { 14.0 };
        self.passer(&self.w.titre_de(s.e), Cible::Lieu(l), km, d as f32 - 0.3, avant);
        let mut p = self.plan(Quoi::Carte, "");
        p.evt = Some(s.e);
        let dit = Self::ranger(&mut p, 0.6, phrases(&t.dire(s.e)).into_iter().map(|s| (s, 0)).collect());
        // Une horde se suit : là où elle dort, pas après pas.
        let pas: Vec<(f32, u16)> = t.annales.marches.iter().filter(|m| m.evt == s.e && m.hommes > 0 && m.quand < (d as u32 + 16) * 6).map(|m| (m.quand as f32 / 6.0, m.ou)).collect();
        let suit = if pas.len() > 6 { 9.0 } else { 0.0 };
        let sorts = if s.qui.is_empty() { self.pendant_ce_temps(s.e) } else { self.sorts(s, None) };
        p.dure = Self::ranger(&mut p, dit + 0.3 + suit, sorts) + 0.9;
        p.vues.push((0.0, Cible::Lieu(l), km));
        p.temps.push((0.0, d as f32 - 0.3));
        if suit > 0.0 {
            let fin = pas[pas.len() - 1].0;
            p.temps.extend([(dit, pas[0].0 + 0.1), (dit + suit, fin - 0.2), (p.dure, fin + 0.5)]);
            p.vues.extend([(dit * 0.5, Cible::Lieu(l), 40.0), (dit, Cible::Troupe(s.e), 60.0), (dit + suit * 0.4, Cible::Troupe(s.e), 130.0), (dit + suit, Cible::Troupe(s.e), 170.0), (p.dure, Cible::Lieu(pas[pas.len() - 1].1), 220.0)]);
        } else {
            p.temps.push((p.dure * 0.4, d as f32 + 0.05));
            p.temps.push((p.dure, d as f32 + 1.0));
            p.vues.push((dit * 0.6, Cible::Lieu(l), 1.6));
            if s.qui.is_empty() { self.prendre_de_la_hauteur(&mut p, s.e, dit + 0.4, 3.0); } else { p.vues.push((dit + 0.4, Cible::Lieu(l), 3.0)); p.vues.push((p.dure, Cible::Lieu(l), 60.0)); }
        }
        self.poser(p);
    }

    /// Chez lui, la route, le pré, et le cavalier qui revient.
    fn la_bataille(&mut self, s: &Scene) {
        let t = &self.w.t;
        let d = t.evts[s.e as usize].date;
        let Some(b) = self.w.bataille(s.e) else { return self.de_haut(s) };
        let Some(issue) = b.rejouer(None) else { return self.de_haut(s) };
        // Celui qu'on suit : quelqu'un de la famille, ou le plus jeune de ceux qui vont tomber.
        let trouver = |p: Aid| (0..2).find_map(|c| b.camps[c].liste.binary_search_by_key(&p, |h| h.id).ok().map(|i| (c, i)));
        let k = s.morts.iter().copied().find(|&k| trouver(self.f.0[k].qui).is_some());
        let jeune = || (0..2).flat_map(|c| (0..b.camps[c].liste.len()).map(move |i| (c, i))).filter(|&(c, i)| issue.sorts[c][i].sort.mort() && issue.sorts[c][i].minute > 6).min_by_key(|&(c, i)| (b.camps[c].liste[i].age, b.camps[c].liste[i].id));
        let Some((c, i)) = k.and_then(|k| trouver(self.f.0[k].qui)).or_else(jeune) else { return self.de_haut(s) };
        let (h, sort) = (b.camps[c].liste[i], issue.sorts[c][i]);
        let Some(v) = self.w.vie(h.id) else { return self.de_haut(s) };
        let lui = prenom(h.id, &v);
        let hommes = |c: usize| milliers(b.camps[c].hommes as i64);

        // Chez lui, avant de partir.
        let maison = h.lieu;
        let avant = self.entre(d, k, 3);
        self.passer(&self.w.titre_de(s.e), Cible::Lieu(maison), 5.0, d as f32 - 2.4, avant);
        let mut p = self.plan(Quoi::Carte, "");
        p.evt = Some(s.e);
        p.qui = h.id;
        let mut dit: Vec<(String, u8)> = vec![];
        if let Some(k) = k { dit.extend(self.presenter(k, d, NULLE_PART)); dit.extend(self.enfant(k, d)); }
        else {
            dit.push((format!("{lui} a {}. {} est {} {}.", age_de(h.age as Date * 12), if v.femme() { "Elle" } else { "Il" }, v.metier.nom(v.femme()), t.a_l(maison)), 0));
            dit.push(("De tous ceux qui vont mourir dans ce pré, c'est le plus jeune.".into(), 0));
        }
        dit.push((format!("On sonne les cloches. {} lève {} hommes, et {} est dedans.", majuscule(&t.jf_en(b.camps[c].tete, d)), hommes(c), if v.femme() { "elle" } else { "il" }), 0));
        let part = Self::ranger(&mut p, 0.8, dit) + 0.4;
        let route = 7.5;
        Self::ranger(&mut p, part + 1.0, vec![(format!("En face, {} hommes {}.", hommes(1 - c), t.de_f(b.camps[1 - c].tete, d)), 0)]);
        p.dure = part + route;
        let (a, z) = (self.point(Cible::Lieu(maison)), self.point(Cible::Lieu(b.lieu)));
        p.temps = vec![(0.0, d as f32 - 2.4), (part, d as f32 - 1.6), (p.dure, d as f32 - 0.02)];
        p.vues = vec![(0.0, Cible::Lieu(maison), 5.0), (3.0, Cible::Maison(maison, h.id), 0.5), (part, Cible::Suivre(maison, h.id), 0.22), (part + route * 0.55, Cible::Point((a.0 + z.0) / 2.0, (a.1 + z.1) / 2.0), 110.0), (p.dure, Cible::Champ(b.lieu, s.e), 7.0)];
        self.poser(p);

        // Dans le pré : les minutes, maintenant.
        let mut p = self.plan(Quoi::Bataille, "");
        p.evt = Some(s.e);
        p.qui = h.id;
        let (fin, m) = (issue.minutes as f32, (sort.minute as f32).max(2.5));
        let il = if v.femme() { "elle" } else { "il" };
        let pre = Cible::Pre(0.0, 0.0);
        let a = Self::ranger(&mut p, 2.4, vec![(if self.une_fois("points") { "Chaque point est quelqu'un." } else { "Ils sont tous dans le registre." }.into(), 0)]) + 2.0;
        let bb = Self::ranger(&mut p, a, vec![(format!("{lui} est là. {} a {}.", majuscule(il), arme(h.arme)), 1), (format!("Il lui reste {} minute{} à vivre.", lettres(m as i32), if m >= 2.0 { "s" } else { "" }), 1)]) + 0.4;
        p.minute = m;
        p.temps = vec![(0.0, -2.6), (a, -0.7), (bb, 1.0f32.min(m * 0.3))];
        p.vues = vec![(0.0, pre, 7.0), (2.6, pre, 2.5), (a - 1.6, pre, 1.8), (a + 1.6, Cible::Homme(h.id), 0.10), (bb, Cible::Homme(h.id), 0.07), (bb + 2.6, pre, 1.5)];
        // Ce qui décide de la journée sans lui demander son avis : on va le voir à l'heure où cela arrive.
        let mut forts: Vec<&Fort> = b.forts.iter().filter(|q| (q.minute as f32) > 1.0 && (q.minute as f32) < m - 1.0 && q.quoi != Moment::Choc).collect();
        let prix = |q: &Fort| match q.quoi { Moment::ChefTue => 9, Moment::ParDerriere | Moment::DernierCarre => 8, Moment::MessagerTue | Moment::FauxBruit => 7, Moment::AileImmobile => 6, Moment::Sort => 5, Moment::Deroute | Moment::Reserve => 4, _ => 3 };
        forts.sort_by_key(|q| (std::cmp::Reverse(prix(q)), std::cmp::Reverse(q.n), q.minute));
        let mut vus: Vec<&Fort> = vec![];
        for q in forts { if vus.len() < 3 && vus.iter().all(|v| v.quoi != q.quoi) { vus.push(q); } }
        vus.sort_by_key(|q| q.minute);
        let mut u = bb + 3.4;
        for q in vus {
            let (cible, km) = if matches!(q.quoi, Moment::ChefTue | Moment::Sort | Moment::FauxBruit) && trouver(q.qui).is_some() { (Cible::Homme(q.qui), if q.quoi == Moment::Sort { 0.42 } else { 0.18 }) } else { (pre, 1.4) };
            let dernier = p.temps[p.temps.len() - 1].1;
            p.temps.push((u, (q.minute as f32 - 0.6).max(dernier + 0.05)));
            p.vues.push((u, cible, km));
            let v = Self::ranger(&mut p, u, vec![(majuscule(&self.w.dire_le_moment(b, q)), 0)]);
            p.temps.push((v, (q.minute as f32 + 0.8).max(dernier + 0.1)));
            p.vues.push((v - 0.2, cible, km * 1.15));
            u = v + 1.3;
        }
        // Puis on revient à lui.
        let cc = u.max(bb + 5.0);
        let vu = p.temps[p.temps.len() - 1].1;
        let dd = Self::ranger(&mut p, cc + 1.8, vec![(match sort.sort { Sort::TueEnFuyant => format!("{lui} court."), Sort::Noye => format!("{lui} arrive au bord de l'eau."), _ => format!("{lui} tient encore.") }, 1)]).max(cc + 5.0) + 0.8;
        let par = if sort.par != 0 { self.w.vie(sort.par).map(|q| {
            let (elle, d_ou) = (if q.femme() { "elle" } else { "il" }, trouver(sort.par).map(|(c, i)| b.camps[c].liste[i].lieu));
            format!("C'est {} qui l'a tué{}. {} a {}{}.", prenom(sort.par, &q), if v.femme() { "e" } else { "" }, majuscule(elle), age_de(d - q.ne as Date), d_ou.map_or(String::new(), |l| format!(", et {elle} vient {}", t.de_l(l))))
        }) } else { None };
        let ee = Self::ranger(&mut p, dd + 0.9, vec![(par.unwrap_or_else(|| "Personne n'a vu qui.".into()), 1)]) + 0.5;
        let (haut, bas, vrai) = t.versions(b);
        let mut dit = vec![(format!("{} morts.", milliers(vrai as i64)), 0)];
        if self.une_fois("versions") { dit.push((format!("Le vainqueur en écrira {} chez l'ennemi. Le vaincu en avouera {}.", milliers(haut as i64), milliers(bas as i64)), 0)); }
        p.dure = Self::ranger(&mut p, ee + 2.0, dit).max(ee + 9.0) + 1.0;
        p.temps.extend([(cc, (m - 2.2).max(m * 0.5).max(vu + 0.05)), (dd, m), (dd + 0.8, m + 0.12), (ee, m + 0.5), (ee + 5.5, fin.max(m + 6.0) + 8.0), (p.dure, fin.max(m) + 95.0)]);
        p.vues.extend([(cc + 1.4, Cible::Homme(h.id), 0.08), (dd + 0.4, Cible::Homme(h.id), 0.05), (ee, Cible::Homme(h.id), 0.06), (ee + 4.5, pre, 2.2), (p.dure, pre, 3.0)]);
        self.poser(p);

        // Ils ne le savent pas encore.
        let (chez, enfant) = match k { Some(k) => (maison, self.f.0.get(k + 1).filter(|y| y.vivait(d)).map(|_| k + 1)), None => { let k = self.f.vivants(d).last().copied().unwrap_or(0); (self.f.ou(k, d).0, None) } };
        self.vue = (Cible::Champ(b.lieu, s.e), 3.0);
        if let Some(j) = self.w.courir(b.lieu as usize, d).jours[chez as usize].filter(|&j| j >= 1.0) {
            let mut p = self.plan(Quoi::Nouvelle, "");
            p.evt = Some(s.e);
            let mut dit = vec![(if self.une_fois("nouvelle") { "La nouvelle part au pas d'un cavalier. Tout ce qui est dans la nuit ne sait pas encore.".to_string() } else { "Un cavalier part.".to_string() }, 0)];
            match (k, enfant) {
                (Some(_), Some(y)) => {
                    dit.push((format!("Pendant {} jours, {}, on le croit vivant.", lettres(j as i32 + 1), t.a_l(chez)), 1));
                    let v = self.vie(y);
                    dit.push((format!("{} a {}. C'est {} qu'on suivra.", self.prenom(y), age_de(d - v.ne as Date), if v.femme() { "elle" } else { "lui" }), 1));
                    self.dernier = self.dernier.max(y);
                }
                (Some(_), None) => dit.push((format!("Pendant {} jours, {}, on le croit vivant.", lettres(j as i32 + 1), t.a_l(chez)), 1)),
                _ => dit.extend(self.pendant_ce_temps(s.e)),
            }
            p.dure = Self::ranger(&mut p, 0.8, dit) + 1.2;
            p.temps = vec![(0.0, 0.0), (p.dure - 1.4, j), (p.dure, j + 0.25)];
            let (a, z) = (self.point(Cible::Lieu(b.lieu)), self.point(Cible::Lieu(chez)));
            let loin = ((a.0 - z.0) * (a.0 - z.0) + (a.1 - z.1) * (a.1 - z.1)).sqrt();
            p.vues = vec![(0.0, Cible::Champ(b.lieu, s.e), 3.0), (2.4, Cible::Champ(b.lieu, s.e), 36.0), (p.dure * 0.55, Cible::Point((a.0 + z.0) / 2.0, (a.1 + z.1) / 2.0), (loin * 1.7).max(90.0)), (p.dure, Cible::Lieu(chez), 24.0)];
            self.plans.push(p);
            self.vue = (Cible::Lieu(chez), 24.0);
        }
        self.d = d as f32 + 0.6;
    }

    /// Aujourd'hui, une rue, et un enfant qui n'en sait rien.
    fn finir(&mut self) {
        let t = &self.w.t;
        let k = self.f.0.len() - 1;
        let (qui, v) = (self.f.0[k].qui, *self.vie(k));
        let d = t.date - 1;
        let l = self.w.chez(qui).unwrap_or(v.lieu_mort);
        let avant = self.entre(d, Some(k), 3);
        self.passer("Aujourd'hui", Cible::Lieu(l), 5.0, d as f32, avant);
        let il = self.il(k);
        let mut dit = self.presenter(k, d, NULLE_PART);
        dit.push((format!("Derrière {}, {} vies. {}", if v.femme() { "elle" } else { "lui" }, lettres(k as i32), self.compter()), 0));
        dit.push(("Il a suffi que chacun vive assez longtemps pour avoir un enfant.".into(), 0));
        dit.push((format!("{} n'en sait rien.", majuscule(il)), 1));
        let mut p = self.plan(Quoi::Carte, "");
        p.qui = qui;
        let vu = Self::ranger(&mut p, 1.4, dit);
        let (siens, tous) = self.part.last().copied().unwrap_or((0, 1));
        let reste = vec![(format!("{} personnes vivent aujourd'hui.{}", milliers(tous), match tous - siens { 0 => format!(" Toutes descendent {}.", de_(&self.prenom(0))), n @ 1..=999 => format!(" Toutes descendent {}, sauf {}.", de_(&self.prenom(0)), lettres(n as i32)), _ => format!(" {} descendent {}.", milliers(siens), de_(&self.prenom(0))) }), 0), ("Chacune a une histoire comme celle-là.".to_string(), 0)];
        p.dure = Self::ranger(&mut p, vu + 0.6, reste) + 2.0;
        p.temps = vec![(0.0, d as f32), (p.dure, d as f32 + 0.9)];
        let carte = &t.carte;
        p.vues = vec![(0.0, Cible::Lieu(l), 5.0), (3.2, Cible::Maison(l, qui), 0.5), (vu * 0.8, Cible::Suivre(l, qui), 0.22), (vu, Cible::Suivre(l, qui), 0.2), (p.dure, Cible::Point((carte.l * PAS) as f32 / 2.0, (carte.h * PAS) as f32 / 2.0), (carte.l * PAS) as f32 * 1.02)];
        self.poser(p);
        let mut p = self.plan(Quoi::Generique, "Générique");
        p.dure = 16.0 + 0.95 * self.f.0.len() as f32;
        p.temps = vec![(0.0, d as f32 + 0.9), (p.dure, d as f32 + 0.9)];
        p.vues = vec![(0.0, self.vue.0, self.vue.1), (p.dure, self.vue.0, self.vue.1)];
        self.poser(p);
    }
    /// « La peste en a pris cinq, le pillage deux et la guerre deux. »
    fn compter(&self) -> String {
        const SORTES: [(&[Fin], &str); 10] = [
            (&[Fin::Peste], "la peste"), (&[Fin::Guerre, Fin::Fuite, Fin::Noye], "la guerre"), (&[Fin::Siege], "un siège"), (&[Fin::Sac], "le pillage"), (&[Fin::Feu, Fin::Dragon], "le feu"), (&[Fin::Faim, Fin::Soif], "la faim"),
            (&[Fin::Terre, Fin::Cendre, Fin::Mine], "la terre"), (&[Fin::Eau], "l'eau"), (&[Fin::Froid], "le froid"), (&[Fin::Couches], "un accouchement"),
        ];
        let mut v: Vec<(usize, &str)> = SORTES.iter().map(|(f, s)| (self.f.0.iter().filter(|x| f.contains(&x.v.fin)).count(), *s)).filter(|x| x.0 > 0).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.0));
        let v: Vec<String> = v.iter().take(5).enumerate().map(|(i, (n, s))| format!("{s}{} {}", if i == 0 { " en a pris" } else { "" }, lettres(*n as i32))).collect();
        if v.is_empty() { return String::new(); }
        format!("{}.", majuscule(&enumerer(&v)))
    }
}

impl Film {
    pub fn duree(&self) -> f32 { self.plans.iter().map(|p| p.dure).sum() }
    pub fn json(&self, w: &Loupe) -> String {
        let t = &w.t;
        let n = |x: f32| { let s = format!("{x:.3}"); s.trim_end_matches('0').trim_end_matches('.').to_string() };
        let plans = liste(&self.plans, |p| {
            // La sorte, un lieu, et quelqu'un ou quelque chose. Deux nombres à virgule pour un point.
            let vues = liste(&p.vues, |(u, c, km)| {
                let (g, a, b) = match *c {
                    Cible::Point(x, y) => (0, n(x), n(y)), Cible::Lieu(l) => (1, l.to_string(), "0".into()), Cible::Maison(l, q) => (2, l.to_string(), q.to_string()), Cible::Suivre(l, q) => (3, l.to_string(), q.to_string()),
                    Cible::Pre(x, y) => (4, n(x), n(y)), Cible::Homme(q) => (5, "0".into(), q.to_string()), Cible::Haut => (6, "0".into(), "0".into()), Cible::Troupe(e) => (7, "0".into(), e.to_string()), Cible::Champ(l, e) => (8, l.to_string(), e.to_string()),
                };
                format!("[{},{g},{a},{b},{}]", n(*u), n(*km))
            });
            format!("{{\"q\":\"{}\",\"evt\":{},\"titre\":{},\"dure\":{},\"t\":{},\"v\":{vues},\"dits\":{},\"qui\":{},\"m\":{},\"effets\":{}}}", match p.quoi { Quoi::Carton => "carton", Quoi::Carte => "carte", Quoi::Bataille => "bataille", Quoi::Nouvelle => "nouvelle", Quoi::Generique => "generique" },
                p.evt.map_or("null".into(), |e| e.to_string()), js(&p.titre), n(p.dure), liste(&p.temps, |(u, d)| format!("[{},{}]", n(*u), n(*d))), liste(&p.dits, |d| format!("[{},{},{},{}]", n(d.de), n(d.a), js(&d.texte), d.ton)), p.qui, n(p.minute), liste(&p.effets, |(a, b, q, l)| format!("[{},{},\"{q}\",{l}]", n(*a), n(*b))))
        });
        let famille = liste(self.famille.0.iter().enumerate(), |(k, x)| format!("[{},{},{},{},{},{},{}]", x.qui, js(noms::prenom(x.v.prenom)), x.v.ne, if x.v.vit() { t.date } else { x.v.mort as Date }, x.v.femme() as u8, js(x.v.metier.nom(x.v.femme())), liste(self.famille.jalons(k), |(d, l)| format!("[{},{l}]", d.min(t.date)))));
        format!("{{\"titre\":{},\"plans\":{plans},\"famille\":{famille},\"generique\":{}}}", js(&self.titre), liste(&self.generique, |(a, b)| format!("[{},{}]", js(a), js(b))))
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    /// Tout ce que le film montre est au registre, vivant le jour où on le montre, et l'on a le temps de le lire.
    #[test]
    fn le_film_ne_montre_que_des_gens_qui_ont_vecu() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        for _ in 0..340 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let f = w.film();
        // D'un parent à son enfant, du bateau à quelqu'un qui vit encore.
        let v = &f.famille.0;
        assert!(v.len() > 7 && v[0].v.ne < w.evts[0].date as u16 && v[v.len() - 1].v.vit(), "{} générations", v.len());
        for p in v.windows(2) { assert!(p[1].v.mere == p[0].qui || p[1].v.pere == p[0].qui); }
        // Des jours où l'on s'arrête, et deux minutes au moins.
        assert!(f.plans.iter().filter(|p| p.evt.is_some()).count() > 1 && f.duree() > 120.0, "{} plans, {} secondes", f.plans.len(), f.duree());
        for p in &f.plans {
            // Le temps ne recule pas, et la caméra a toujours où aller.
            assert!(p.temps.windows(2).all(|x| x[0].0 <= x[1].0 && x[0].1 <= x[1].1), "{} : {:?}", p.titre, p.temps);
            assert!(p.vues.windows(2).all(|x| x[0].0 <= x[1].0), "{} : {:?}", p.titre, p.vues);
            if p.quoi == Quoi::Carton { continue; }
            // Une phrase à la fois, finie avant que le plan ne finisse.
            assert!(p.dits.windows(2).all(|x| x[0].a <= x[1].de) && p.dits.last().is_none_or(|d| d.a <= p.dure), "{:?}", p.dits);
            for d in &p.dits { let s = clair(&d.texte); assert!(!["de le ", "de un", "d'le", "  ", "⟦", ". ."].iter().any(|x| s.contains(x)), "{s}"); }
            let date = |u: f32| { let k = p.temps.partition_point(|x| x.0 <= u).max(1); p.temps[k - 1].1 as Date };
            for &(u, c, _) in &p.vues {
                match c {
                    Cible::Maison(_, q) | Cible::Suivre(_, q) => { let x = w.vie(q).unwrap(); assert!(x.ne as Date <= date(u) + 1 && (x.vit() || x.mort as Date >= date(u) - 1), "{} ({} à {}) n'est pas là le mois {} : {:?} {:?} {:?}", nom_de(&x), x.ne, x.mort, date(u), p.titre, p.temps, p.vues); }
                    Cible::Homme(q) => assert!(w.bataille(p.evt.unwrap()).unwrap().camps.iter().any(|c| c.liste.iter().any(|h| h.id == q))),
                    _ => {}
                }
            }
        }
        // Ceux qui vivent aujourd'hui sont ceux que le monde compte, et pas un de plus.
        assert_eq!(w.descendance(v[0].qui).last().unwrap().1 as usize, w.population());
        // Deux fois le même film.
        assert_eq!(f.json(&w), w.film().json(&w));
    }
}
