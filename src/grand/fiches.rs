//! Les fiches : la page de n'importe qui, d'un lieu, d'un pays, d'une guerre ou d'une journée. Une seule façon de les écrire, pour le navigateur et pour Obsidian.
//!
//! Repères : une `Fiche` est une suite de `Bloc`, dont les textes portent des jetons (`dits.rs`) : `p` une personne, `l` un lieu, `f` un pays, `e` un événement, `g` une guerre, `m` une maison, `u` un peuple, `c` un culte, `k` deux pays voisins, `h` un épisode du feuilleton, `x` une page à part. `Loupe::fiche()` choisit la bonne. Celle d'une personne est dans `vies.rs`, celle d'un lieu dans `cites.rs`, les pages à part dans `tables.rs`.

use super::ames::*;
use super::dits::*;
use super::evts::{Eid, Genre, NULLE_PART, RIEN};
use super::fiefs::{Fid, Titre, PERSONNE};
use super::loupe::Loupe;
use super::{etincelles::AFFAIRES, noms};
use std::collections::BTreeMap;

/// Un morceau de page.
#[derive(Clone, Debug)]
pub enum Bloc {
    Partie(String),
    Dit(String),
    /// Une phrase qu'on doit voir.
    Fort(String),
    Faits(Vec<(String, String)>),
    /// Des choses datées, dans l'ordre. Le nombre dit ce que cela pèse.
    Fil(Vec<(Date, String, i32)>),
    Liste(Vec<String>),
    /// Ce que cela devient dans l'autre monde (`etsi.rs`).
    Autre(String),
    /// La même chose dans les deux mondes : ce que c'est, ici, et là-bas.
    Deux(Vec<[String; 3]>),
    /// Un tableau à plusieurs colonnes : les entêtes, puis les lignes (`mondes.rs`).
    Table(Vec<String>, Vec<Vec<String>>),
    /// Une courbe : ce qu'elle montre, et ses points.
    Courbe(String, Vec<(Date, i64)>),
    /// Ce qui chauffe : entre qui et qui, combien (sur mille), et ce qu'on en dit.
    Braises(Vec<(String, i32, String)>),
    /// Ce que la page peut faire de plus : une action, son numéro, et ce qu'on lit dessus. Obsidian n'en montre rien.
    Geste(&'static str, u32, String),
}
#[derive(Clone, Debug, Default)]
pub struct Fiche { pub titre: String, pub sous: String, pub blocs: Vec<Bloc>, /// Où cela se passe, pour y mener la carte.
    pub lieu: Option<u16>, pub date: Option<Date> }

impl Fiche {
    pub fn new(titre: impl Into<String>, sous: impl Into<String>) -> Fiche { Fiche { titre: titre.into(), sous: sous.into(), ..Fiche::default() } }
    pub fn partie(&mut self, s: &str) { self.blocs.push(Bloc::Partie(s.into())); }
    pub fn dire(&mut self, s: impl Into<String>) { let s = s.into(); if !s.is_empty() { self.blocs.push(Bloc::Dit(s)); } }
    pub fn fort(&mut self, s: impl Into<String>) { self.blocs.push(Bloc::Fort(s.into())); }
    pub fn liste(&mut self, titre: &str, v: Vec<String>) { if !v.is_empty() { if !titre.is_empty() { self.partie(titre); } self.blocs.push(Bloc::Liste(v)); } }
    pub fn fil(&mut self, titre: &str, mut v: Vec<(Date, String, i32)>) { if !v.is_empty() { v.sort_by_key(|x| x.0); if !titre.is_empty() { self.partie(titre); } self.blocs.push(Bloc::Fil(v)); } }
    pub fn faits(&mut self, v: Vec<(&str, String)>) { let v: Vec<_> = v.into_iter().filter(|x| !x.1.is_empty()).map(|x| (x.0.to_string(), x.1)).collect(); if !v.is_empty() { self.blocs.push(Bloc::Faits(v)); } }
}

/// « 3 ans », « 1 an ».
pub fn ans(n: i32) -> String { format!("{} an{}", milliers(n as i64), if n > 1 { "s" } else { "" }) }
pub fn combien(n: i64, un: &str, des: &str) -> String { if n == 1 { format!("1 {un}") } else { format!("{} {des}", milliers(n)) } }
/// « 3 541 morts », « un mort », « pas un mort ».
pub fn des_morts(n: i64) -> String { match n { 0 => "pas un mort".into(), 1 => "un mort".into(), n => format!("{} morts", milliers(n)) } }
/// « 0,3 », comme on l'écrit ici.
pub fn virgule(x: f64) -> String { format!("{x:.1}").replace('.', ",") }
/// « en 922 », « 922 – 925 », « depuis 966 ».
pub fn de_a(a: Date, b: Option<Date>) -> String { match b { None => format!("depuis {}", an(a)), Some(b) if an(a) == an(b) => format!("en {}", an(a)), Some(b) => format!("{} – {}", an(a), an(b)) } }
/// « Raoul, Aude et Hugues ».
pub fn enumerer(v: &[String]) -> String { match v { [] => String::new(), [a] => a.clone(), [t @ .., d] => format!("{} et {d}", t.join(", ")) } }

/// Les pages à part, et leur numéro.
pub const PAGES: [(&str, &str); 16] = [
    ("accueil", "Le monde"), ("records", "Records"), ("temoin", "Celle qui a tout vu"), ("journees", "Les pires journées"), ("guerres", "Les guerres"), ("batailles", "Les batailles"), ("voisins", "Les pires voisins"), ("pays", "Les pays"), ("villes", "Les villes"),
    ("folies", "Ce qui n'aurait pas dû arriver"), ("savoirs", "Ce qu'on a su, et oublié"), ("cultes", "Ce qu'on a cru"), ("premiers", "Les premiers"), ("masque", "La réponse"), ("generique", "Générique"),
    ("avant", "La terre d'avant"),
];
pub fn page(nom: &str) -> String { let k = PAGES.iter().position(|p| p.0 == nom).unwrap_or(0); format!("⟦x{k}|{}⟧", PAGES[k].1) }

impl Loupe {
    /// La page de ce que désigne un jeton.
    pub fn fiche(&self, lettre: char, n: u32) -> Option<Fiche> {
        let t = &self.t;
        match lettre {
            'p' => self.fiche_de_quelqu_un(n),
            'l' if (n as usize) < t.lieux.len() => Some(self.fiche_du_lieu(n as usize)),
            'f' if (n as usize) < t.fiefs.len() => Some(self.fiche_du_pays(n as Fid)),
            'e' if (n as usize) < t.evts.len() => Some(match self.bataille(n) { Some(_) => self.fiche_de_la_bataille(n), None => self.fiche_de_l_evenement(n) }),
            'g' if (n as usize) < t.guerres.len() => Some(self.fiche_de_la_guerre(n as usize)),
            'm' if (n as usize) < t.maisons.len() => Some(self.fiche_de_la_maison(n as usize)),
            'u' if (n as usize) < t.peuples.len() => Some(self.fiche_du_peuple(n as usize)),
            'c' if (n as usize) < t.foi.cultes.len() => Some(self.fiche_du_culte(n as usize)),
            'k' => self.fiche_de_deux_pays(n),
            'h' => self.episode(n),
            'x' => self.page_a_part(PAGES.get(n as usize)?.0),
            _ => None,
        }
    }
    pub fn page_a_part(&self, nom: &str) -> Option<Fiche> {
        Some(match nom {
            "accueil" => self.accueil(), "records" => self.records(), "temoin" => self.temoin()?, "journees" => self.pires_journees(), "guerres" => self.les_guerres(), "batailles" => self.les_batailles(), "voisins" => self.les_voisins(),
            "pays" => self.les_pays(), "villes" => self.les_villes(), "folies" => self.les_folies(), "savoirs" => self.les_savoirs(), "cultes" => self.les_cultes(), "premiers" => self.les_premiers(), "masque" => self.la_reponse()?, "generique" => self.generique(),
            "avant" => self.la_terre_d_avant(),
            _ => return None,
        })
    }
    pub fn jg(&self, g: u16) -> String { let w = &self.t.guerres[g as usize]; format!("⟦g{g}|{}⟧", self.nom_de_guerre(w)) }
    pub fn jm(&self, m: u16) -> String { self.t.maisons.get(m as usize).map_or(String::new(), |x| format!("⟦m{m}|maison {}⟧", noms::de(&x.nom))) }
    pub fn ju(&self, u: u16) -> String { format!("⟦u{u}|{}⟧", self.t.gens(u)) }
    pub fn jc(&self, c: u8) -> String { self.t.foi.cultes.get(c as usize).map_or("rien".into(), |x| format!("⟦c{c}|{}⟧", x.nom)) }
    /// La bannière sous laquelle on était ce jour-là.
    pub fn sous(&self, l: usize, d: Date) -> String { match self.maitre_en(l, d) { NULLE_PART => String::new(), f => self.t.jf_en(f, d) } }

    /// Une guerre porte le nom de ce qu'on y voulait, ou de ceux qui l'ont faite.
    pub fn nom_de_guerre(&self, w: &super::guerre::Guerre) -> String {
        use super::guerre::But;
        let t = &self.t;
        // « de Longuelac », « des Gardecroixains » : le nom d'alors, sans son titre.
        let court = |f: u16| if f as usize >= t.fiefs.len() { "de personne".to_string() } else { let n = t.nom_alors(f, w.debut + 1); [" des ", " de ", " d'", " du "].iter().filter_map(|m| n.find(m)).min().map_or(format!("de {n}"), |i| n[i + 1..].to_string()) };
        let ans = (w.fin.unwrap_or(t.date) - w.debut) / 12;
        let a = w.camps[0].first().copied().unwrap_or(t.evts[w.evt as usize].trones[0]);
        if ans >= 9 { return format!("la guerre de {} ans", lettres(ans)); }
        match w.but {
            But::Trone(_) => format!("la guerre des héritiers {}", court(a)),
            But::Gueux => format!("la guerre des fourches {}", court(w.ennemi)),
            But::Foi => format!("la croisade de {}", an(w.debut)),
            But::Passage => format!("la grande horde de {}", an(w.debut)),
            But::Abaisser => format!("la grande ligue de {}", an(w.debut)),
            But::Vengeance => format!("la vengeance {}", court(a)),
            But::Terre(f) => format!("la guerre {}", court(f)),
            _ => format!("la guerre {} et {}", court(a), court(w.ennemi)),
        }
    }

    // ---------- Un événement ----------

    /// Une ligne de fil : la phrase d'un événement.
    pub fn ligne(&self, e: Eid) -> (Date, String, i32) { let x = &self.t.evts[e as usize]; (x.date, self.t.dire(e), x.poids as i32) }
    /// Un événement, avec un jeton qui mène à sa page.
    pub fn renvoi(&self, e: Eid) -> String { let x = &self.t.evts[e as usize]; format!("⟦e{e}|{}⟧ : {}", an(x.date), self.t.dire(e)) }

    fn fiche_de_l_evenement(&self, e: Eid) -> Fiche {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let mut f = Fiche::new(majuscule(&self.titre_de(e)), format!("{}{}", en_toutes_lettres(x.date), if x.lieu != NULLE_PART { format!(", {}", t.a_l(x.lieu)) } else { String::new() }));
        (f.lieu, f.date) = (Some(x.lieu).filter(|&l| l != NULLE_PART), Some(x.date));
        f.fort(t.dire(e));
        if matches!(x.genre, Genre::Sac | Genre::Deportation | Genre::Peste | Genre::Eruption | Genre::Tremblement | Genre::Vague | Genre::LacSouffle | Genre::Incendie | Genre::DigueRompue) && x.n[0] > 40 { self.qui_est_la_dessous(&mut f, e); }
        self.causes_et_suites(&mut f, e);
        f
    }
    /// Le registre sait qui.
    fn qui_est_la_dessous(&self, f: &mut Fiche, e: Eid) {
        let o = self.t.fosse(e);
        if o.tous() == 0 { return; }
        let mut v = vec![];
        for (n, un, des) in [(o.hommes, "homme", "hommes"), (o.femmes, "femme", "femmes"), (o.enfants, "enfant", "enfants"), (o.vieux, "vieux", "vieux")] { if n > 0 { v.push(combien(n as i64, un, des)); } }
        f.dire(format!("Le registre les connaît tous : {}.", enumerer(&v)));
        let n = self.morts_de_ce_jour(e, 12);
        if !n.is_empty() { f.liste("Quelques-uns d'entre eux", n); }
    }
    /// Quelques-uns de ceux que cet événement a tués, au hasard mais toujours les mêmes.
    pub fn morts_de_ce_jour(&self, e: Eid, combien: usize) -> Vec<String> {
        let t = &self.t;
        let d = t.evts[e as usize].date;
        let sel = t.cle_evt(e);
        let mut v = self.relire(t.seaux_nes_entre(d - 96 * 12, d), |p, v, r| if v.evt == e + 1 && !v.vit() { r.push((super::des::brasser(u64::from(v.etoile) ^ sel), p, v.age(d), v.metier, v.femme(), v.lieu_ne)); });
        v.sort_unstable_by_key(|x| x.0);
        v.into_iter().take(combien).map(|(_, p, age, metier, femme, ne)| if age < 12 { format!("{}, {}, {}", t.jp(p), if age == 0 { "moins d'un an".into() } else { ans(age) }, t.de_l(ne)) } else { format!("{}, {}, {} {}", t.jp(p), metier.nom(femme), ans(age), t.de_l(ne)) }).collect()
    }

    /// L'étincelle, ce qui a suivi, et ce qui se serait passé.
    pub fn causes_et_suites(&self, f: &mut Fiche, e: Eid) {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let chaine = t.etincelle(e);
        if chaine.len() > 1 {
            f.partie("D'où cela vient");
            let p = &t.evts[chaine[0] as usize];
            if p.genre == Genre::Querelle && t.morts_de(e) > 50 { f.fort(format!("{} morts pour {}.", milliers(t.morts_de(e)), AFFAIRES[p.n[0] as usize % AFFAIRES.len()])); }
            f.blocs.push(Bloc::Fil(chaine.iter().map(|&c| { let (d, s, p) = self.ligne(c); (d, format!("⟦e{c}|↪⟧ {s}"), p) }).collect()));
            f.blocs.push(Bloc::Geste("etsi", chaine[0], "Et si cela n'était pas arrivé ?".into()));
        } else {
            let v: Vec<String> = x.pourquoi().map(|c| self.renvoi(c)).collect();
            f.liste("Pourquoi", v);
            if t.peut_s_effacer(e) { f.blocs.push(Bloc::Geste("etsi", e, "Et si cela n'était pas arrivé ?".into())); }
        }
        let (suites, morts) = t.suites(e);
        if suites.len() > 1 {
            f.partie("Ce qui en est venu");
            let mut v: Vec<Eid> = suites.iter().copied().filter(|&s| s != e).collect();
            let n = v.len();
            f.dire(format!("{}, et {} jusqu'à la fin des annales.", combien(n as i64, "événement en descend", "événements en descendent"), combien(morts, "mort", "morts")));
            v.sort_by_key(|&s| (std::cmp::Reverse(t.evts[s as usize].poids), s));
            v.truncate(8);
            v.sort_unstable();
            f.blocs.push(Bloc::Fil(v.iter().map(|&s| self.ligne(s)).collect()));
        }
        if x.lieu != NULLE_PART && (x.poids >= 30 || t.morts_de(e) > 300) { self.pas_encore(f, e); }
    }

    /// Ils ne le savent pas encore : la nouvelle marche, et des gens vivent en attendant dans un monde qui n'existe plus.
    fn pas_encore(&self, f: &mut Fiche, e: Eid) {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let jours = self.courir(x.lieu as usize, x.date).jours;
        let mut v: Vec<(f32, String)> = vec![];
        // Ceux que cela regarde d'abord : les deux pays, puis les grandes villes.
        for (k, &s) in x.trones.iter().enumerate() {
            if s == PERSONNE { continue; }
            let l = t.fiefs[s as usize].siege as usize;
            if let Some(j) = jours[l].filter(|&j| j >= 2.0) { v.push((j, format!("{} l'apprend le {} jour.{}", majuscule(&t.jl(l as u16)), ordinal(j as i32 + 1), if k == 0 { "" } else { " On y fêtait autre chose." }))); }
        }
        let gros = { let mut g: Vec<usize> = (0..t.lieux.len()).filter(|&l| jours[l].is_some_and(|j| j > 3.0)).collect(); g.sort_by_key(|&l| (std::cmp::Reverse(t.gens_en(l, x.date)), l)); g.truncate(3); g };
        for l in gros { let j = jours[l].unwrap(); v.push((j, format!("{}, {} habitants : le {} jour.", t.jl(l as u16), milliers(t.gens_en(l, x.date) as i64), ordinal(j as i32 + 1)))); }
        if let Some((l, j)) = jours.iter().enumerate().filter_map(|(l, j)| j.map(|j| (l, j))).max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))) { if j > 6.0 { v.push((j, format!("{} est le dernier à l'apprendre, {} jours après.", t.jl(l as u16), lettres(j as i32)))); } }
        let jamais = jours.iter().enumerate().filter(|(l, j)| j.is_none() && t.lieux[*l].fonde <= x.date && t.lieux[*l].mort.is_none_or(|m| m > x.date)).count();
        if v.is_empty() { return; }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.dedup_by(|a, b| a.1 == b.1);
        f.partie("Ils ne le savent pas encore");
        f.blocs.push(Bloc::Liste(v.into_iter().map(|x| x.1).chain((jamais > 0).then(|| format!("{} ne l'{} jamais.", majuscule(&combien(jamais as i64, "village", "villages")), if jamais > 1 { "apprendront" } else { "apprendra" }))).collect()));
        f.blocs.push(Bloc::Geste("nouvelle", e, "Voir la nouvelle marcher".into()));
    }

    /// Un titre court : « La bataille d'Orval », « La peste de 743 », « Une borne déplacée ».
    pub fn titre_de(&self, e: Eid) -> String {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let (a, al) = (an(x.date), clair(&t.a_l(x.lieu)));
        let s = |p: Aid| clair(&t.jp(p));
        match x.genre {
            Genre::Querelle => AFFAIRES[x.n[0] as usize % AFFAIRES.len()].into(),
            Genre::Debarquement => "le débarquement".into(),
            Genre::Fondation => format!("la fondation {}", clair(&t.de_l(x.lieu))),
            Genre::Abandon => format!("la dernière porte {}", clair(&t.de_l(x.lieu))),
            Genre::Chef => format!("{} prend la parole", s(x.qui[0])),
            Genre::Heritage => format!("l'héritage {}", de(&s(x.qui[0]))),
            Genre::Regence => format!("un enfant règne {al}"),
            Genre::Digue => format!("à l'abri de la digue {al}"),
            Genre::Noyee => format!("l'enfant dans les roseaux {al}"),
            Genre::Guerre => t.guerres.iter().find(|w| w.evt == e).map_or(format!("la guerre de {a}"), |w| self.nom_de_guerre(w)),
            Genre::Couronne => format!("{} couronné{}", s(x.qui[0]), if self.vie(x.qui[0]).is_some_and(|v| v.femme()) { "e" } else { "" }),
            Genre::Siege | Genre::Chute | Genre::SiegeLeve | Genre::Assaut => format!("le siège {}", clair(&t.de_l(x.lieu))),
            Genre::Empire => "un empire".into(), Genre::Peuple => format!("les {}", t.gens(x.n[0] as u16)),
            Genre::Eclatement => format!("la fin {}", de(&clair(&t.jf_en(x.trones[0], x.date))).replace("de le ", "du ")),
            Genre::ChefTue => format!("la mort {}", de(&s(x.qui[0]))),
            Genre::Horde => format!("la horde {}", de(&s(x.qui[0]))),
            Genre::Croisement => "les deux armées qui se sont manquées".into(),
            Genre::Ligue => format!("la ligue contre {}", clair(&t.jf_en(x.trones[1], x.date))), Genre::Rassemblement => format!("les feux {}", clair(&t.de_l(x.lieu))),
            Genre::Paix => format!("la paix de {a}"), Genre::GrandHiver => format!("le grand hiver de {a}"), Genre::Secheresse => format!("la sécheresse de {a}"), Genre::CriseOr => "l'or qui ne vaut plus rien".into(),
            Genre::Eclipse => format!("l'éclipse de {a}"), Genre::Boeufs => "les bœufs".into(), Genre::Sauterelles => "les sauterelles".into(), Genre::Danse => "la danse".into(), Genre::Ile => "l'île".into(), Genre::IleCoule => "l'île repart".into(),
            Genre::RoiDesGueux => "le roi des gueux".into(), Genre::Gueux => "les fourches".into(), Genre::Schisme => "le mot".into(), Genre::FinAnnoncee => "la fin du monde, pour mars".into(), Genre::Avril => "avril".into(),
            Genre::Savoir | Genre::SavoirPerdu => super::savoirs::SAVOIRS.get(x.n[0] as usize).map_or("un savoir".into(), |s| s.nom.to_string()),
            Genre::Creux => "l'armée qu'on n'a pas retrouvée".into(), Genre::Ressortis => "ils demandent si la guerre est finie".into(), Genre::PetiteFille => "l'enfant de son enfant".into(), Genre::AnneesVolees => "les années des autres".into(),
            Genre::Dragon => "le dragon".into(), Genre::DragonTue => "la mort du dragon".into(), Genre::Coupe => "la coupe".into(), Genre::Verre => "le Verre".into(), Genre::Mur => "le mur".into(), Genre::MurPasse => "le mur est en verre".into(), Genre::VerreArrete => "le Verre s'arrête".into(),
            Genre::Oubli => "l'année où l'on a tout oublié".into(), Genre::VilleDesMages => "la ville des mages".into(), Genre::DernierSort => "le dernier sort".into(), Genre::RoiDeVerre => "le roi de verre".into(), Genre::ProcesDuMort => "le procès du mort".into(), Genre::Poisson => "la charrette de poisson".into(),
            Genre::Hantise => "la bataille qui recommence".into(), Genre::DerniereVeuve => "la dernière veuve".into(), Genre::FinDuMonde => "la fin".into(), Genre::Deesse => "un dieu naît".into(), Genre::Glace => "l'armée sur la glace".into(), Genre::Genie => format!("{}, que personne ne regardait", s(x.qui[0])),
            Genre::Arme => "une arme nouvelle".into(), Genre::VilleNoyee => "le clocher sous l'eau".into(), Genre::Fleuve => "le fleuve passe ailleurs".into(), Genre::LacSouffle => "le lac a soufflé".into(), Genre::Salaires => "ceux qui restent font les prix".into(),
            _ => { let s = clair(&t.appeler(e)); if s.starts_with("l'année") { format!("{al}, en {a}") } else { s } }
        }
    }

    // ---------- Une bataille ----------

    fn fiche_de_la_bataille(&self, e: Eid) -> Fiche {
        let t = &self.t;
        let x = &t.evts[e as usize];
        let b = self.bataille(e).unwrap();
        let mut f = Fiche::new(format!("La bataille {}", clair(&t.de_l(x.lieu))), format!("{}, {}", en_toutes_lettres(x.date), if (b.guerre as usize) < t.guerres.len() { format!("pendant {}", self.jg(b.guerre)) } else { String::new() }));
        (f.lieu, f.date) = (Some(x.lieu), Some(x.date));
        f.fort(t.dire(e));
        if b.camps.iter().all(|c| !c.liste.is_empty()) { f.blocs.push(Bloc::Geste("bataille", e, "Revoir la bataille, homme par homme".into())); }
        for (k, c) in b.camps.iter().enumerate() {
            let morts = c.tues + c.fuyards + c.noyes;
            let part = morts as i64 * 100 / c.hommes.max(1) as i64;
            f.faits(vec![
                (if k == b.gagnant as usize { "Vainqueur" } else { "Vaincu" }, t.jf_en(c.tete, x.date)),
                ("Mené par", format!("{}{}", t.jp(c.chef), if c.genie > 940 { ", qui voit des choses que les autres ne voient pas" } else if c.genie < 250 { ", qui n'aurait pas dû" } else { "" })),
                ("En ligne", milliers(c.hommes as i64)),
                ("Morts", format!("{} sur cent, {}{}{}", part, milliers(morts as i64), if c.fuyards > 0 { format!(", dont {} de dos", milliers(c.fuyards as i64)) } else { String::new() }, if c.noyes > 0 { format!(" et {} noyés", milliers(c.noyes as i64)) } else { String::new() })),
                ("Pris", if c.pris > 0 { milliers(c.pris as i64) } else { String::new() }),
            ]);
        }
        f.liste("La journée", b.forts.iter().map(|m| self.dire_le_moment(b, m)).collect());
        if b.heros != 0 && b.coups > 3 { f.dire(format!("{} en a tué {} de sa main.", t.jp(b.heros), lettres(b.coups as i32))); }
        if b.morts() > 200 {
            let (haut, bas, vrai) = t.versions(b);
            f.partie("Trois nombres");
            f.liste("", vec![format!("Le vainqueur écrit : {} ennemis morts.", milliers(haut as i64)), format!("Le vaincu avoue : {}.", milliers(bas as i64)), format!("Le registre compte : {}, des deux côtés.", milliers(vrai as i64))]);
        }
        f.liste("Le lendemain", t.dire_le_lendemain(b));
        self.causes_et_suites(&mut f, e);
        f
    }
    pub fn dire_le_moment(&self, b: &super::bataille::Bataille, m: &super::melee::Fort) -> String {
        use super::melee::Moment as M;
        let t = &self.t;
        let d = t.evts[b.evt as usize].date;
        let camp = |k: u8| t.jf_en(b.camps[k as usize].tete, d);
        let n = milliers(m.n as i64);
        let s = match m.quoi {
            M::Choc => "les premiers se touchent.".into(),
            M::ChefTue => format!("{} tombe.{}", t.jp(m.qui), if m.par != 0 { format!(" C'est {} qui l'a frappé.", t.jp(m.par)) } else { String::new() }),
            M::FauxBruit => format!("on crie que {} est mort. Il se relève, et personne ne le voit.", t.jp(m.qui)),
            M::MessagerTue => format!("un messager tombe. {n} hommes, derrière, attendent un ordre qui ne viendra pas."),
            M::Reserve => format!("{n} hommes de réserve avancent."),
            M::AileImmobile => format!("une aile {} ne bouge pas : {n} hommes regardent mourir les autres.", de(&camp(m.camp))),
            M::AileRompue => format!("une aile lâche, {n} hommes avec elle."),
            M::ParDerriere => format!("{n} hommes arrivent par derrière."),
            M::Sort => format!("{} lève la main. {n} hommes disparaissent.", t.jp(m.qui)),
            M::DernierCarre => format!("tout le monde court. {} hommes {} restent, et ne partiront pas.", n, t.de_l(m.lieu)),
            M::Deroute => "c'est fini. On commence à mourir de dos.".into(),
        };
        format!("{}e minute : {s}", m.minute.max(1))
    }

    // ---------- Une guerre ----------

    fn fiche_de_la_guerre(&self, g: usize) -> Fiche {
        let t = &self.t;
        let w = &t.guerres[g];
        let x = &t.evts[w.evt as usize];
        let mut f = Fiche::new(majuscule(&self.nom_de_guerre(w)), format!("{} – {}", en_toutes_lettres(w.debut), w.fin.map_or("elle dure encore".into(), en_toutes_lettres)));
        (f.lieu, f.date) = (Some(x.lieu).filter(|&l| l != NULLE_PART), Some(w.debut));
        f.fort(t.dire(w.evt));
        // Ceux qui en sont, retrouvés dans ce qui s'est passé : les camps se vident à la paix.
        let mut camps: [Vec<u16>; 2] = w.camps.clone();
        for e in t.evts.iter().skip(w.evt as usize).take_while(|e| e.date <= w.fin.unwrap_or(t.date)).filter(|e| e.genre == Genre::Ralliement && e.n[0] == g as i32) { let (a, b) = (e.trones[0], e.trones[1]); for c in &mut camps { if c.contains(&b) && !c.contains(&a) && a != PERSONNE { c.push(a); } } }
        for (k, c) in camps.iter().enumerate() { f.faits(vec![(if k == 0 { "D'un côté" } else { "De l'autre" }, c.iter().take(9).map(|&p| t.jf_en(p, w.debut)).collect::<Vec<_>>().join(", ")), ("Soldats morts", milliers(w.morts[k] as i64))]); }
        f.faits(vec![("Autres morts", milliers(w.civils as i64)), ("Batailles", if w.batailles > 0 { w.batailles.to_string() } else { "aucune : des murs, des granges et des routes".into() })]);
        let b: Vec<Eid> = t.batailles_de(g).map(|b| b.evt).collect();
        let mut v: Vec<Eid> = b.clone();
        for (e, y) in t.evts.iter().enumerate().skip(w.evt as usize) {
            if y.date > w.fin.unwrap_or(t.date) { break; }
            if matches!(y.genre, Genre::Chute | Genre::Sac | Genre::Siege | Genre::ChefTue | Genre::Paix | Genre::Bouches | Genre::Croisement | Genre::Trahison) && t.remonter(e as Eid, Genre::Guerre).is_some_and(|z| std::ptr::eq(z, x)) { v.push(e as Eid); }
        }
        v.sort_by_key(|&e| (std::cmp::Reverse(t.evts[e as usize].poids), e));
        v.truncate(24);
        f.fil("Ce qui s'y est passé", v.into_iter().map(|e| self.ligne(e)).collect());
        self.causes_et_suites(&mut f, w.evt);
        f
    }

    // ---------- Un pays ----------

    fn fiche_du_pays(&self, k: Fid) -> Fiche {
        let t = &self.t;
        let x = &t.fiefs[k];
        let etats: Vec<_> = t.annales.par_terre.get(k).into_iter().flatten().map(|&i| t.annales.pays[i as usize]).collect();
        let nom = t.nom_alors(k as u16, x.mort.unwrap_or(t.date));
        let mut f = Fiche::new(majuscule(&nom), match x.mort { Some(m) => format!("{} – {}", an(x.fonde), an(m)), None => format!("depuis {}", an(x.fonde)) });
        (f.lieu, f.date) = (Some(x.siege), x.mort.map(|m| m - 12));
        let gens: Vec<(Date, i64)> = t.annales.cliches.iter().filter(|c| c.date >= x.fonde && x.mort.is_none_or(|m| c.date <= m + 120)).map(|c| { let v = t.terres_en(c.date); (c.date, v.iter().enumerate().filter(|(l, &h)| h as usize == k && *l < c.gens.len()).map(|(l, _)| c.gens[l] as i64).sum()) }).collect();
        let haut = gens.iter().max_by_key(|g| g.1).copied().unwrap_or((0, 0));
        // Il a changé de nom avec sa fortune.
        let mut titres: Vec<(Date, String)> = vec![];
        for e in &etats { let n = t.annales.noms[e.nom as usize].clone(); if titres.last().is_none_or(|q| q.1 != n) { titres.push((e.date, n)); } }
        if titres.len() > 1 { f.dire(format!("On l'a appelé {}.", enumerer(&titres.iter().take(9).map(|q| format!("{} en {}", q.1, an(q.0))).collect::<Vec<_>>()))); }
        // Une terre qui dépend d'une autre se compte avec elle : on ne montre que ce qu'elle a été quand elle ne devait rien à personne.
        let libre = gens.iter().filter(|g| g.1 > 0).count() > 2;
        if libre { f.dire(format!("En {}, au plus haut, {} personnes y vivaient.", an(haut.0), milliers(haut.1))); }
        f.faits(vec![("Capitale", t.jl(x.siege)), ("Peuple", self.ju(t.lieux[x.siege as usize].peuple)), ("Maison", if x.commune { "aucune : on y vote".into() } else { self.jm(x.maison) }),
            ("Relève de", if x.vit() && x.suzerain != PERSONNE { t.jf(x.suzerain) } else { String::new() }), ("Gens", if x.vit() { milliers(x.gens as i64) } else { String::new() })]);
        if libre { f.blocs.push(Bloc::Courbe("Ceux qui y vivaient, quand elle ne devait rien à personne".into(), gens)); }
        // Ceux qui l'ont tenu.
        let mut regnes: Vec<(Aid, Date)> = vec![];
        for e in &etats { if e.seigneur != 0 && regnes.last().is_none_or(|r| r.0 != e.seigneur) { regnes.push((e.seigneur, e.date)); } }
        let fin = |i: usize| regnes.get(i + 1).map_or(x.mort.unwrap_or(t.date), |r| r.1);
        f.liste(if x.commune { "Ceux qui ont eu la clé" } else { "Ceux qui l'ont tenu" }, regnes.iter().enumerate().rev().take(60).map(|(i, r)| {
            let q = t.figures.get(&r.0);
            format!("{} : {}{}", de_a(r.1, (i + 1 < regnes.len() || !x.vit()).then_some(fin(i))), t.jp(r.0), q.filter(|q| q.mort.is_some_and(|m| m <= fin(i) + 24)).map_or(String::new(), |q| format!(", {}", accorder(q.fin.dire(q.femme), q.femme))))
        }).collect());
        let mut g: Vec<usize> = (0..t.guerres.len()).filter(|&g| t.evts[t.guerres[g].evt as usize].trones.contains(&(k as u16))).collect();
        let n = g.len();
        g.sort_by_key(|&g| { let w = &t.guerres[g]; std::cmp::Reverse((w.morts[0] + w.morts[1] + w.civils, g)) });
        g.truncate(12);
        f.liste(&format!("Ses guerres, {n} en tout"), g.into_iter().map(|g| { let w = &t.guerres[g]; format!("{} : {}, {}", de_a(w.debut, w.fin), self.jg(g as u16), des_morts((w.morts[0] + w.morts[1] + w.civils) as i64)) }).collect());
        let mut v: Vec<Eid> = t.evts.iter().enumerate().filter(|(_, e)| e.trones.contains(&(k as u16)) && e.poids >= 26 && !matches!(e.genre, Genre::Guerre | Genre::Famine)).map(|(e, _)| e as Eid).collect();
        v.sort_by_key(|&e| (std::cmp::Reverse(t.evts[e as usize].poids), e));
        v.truncate(30);
        f.fil("Son histoire", v.into_iter().map(|e| self.ligne(e)).collect());
        f
    }

    // ---------- Une maison, un peuple, un culte ----------

    fn fiche_de_la_maison(&self, m: usize) -> Fiche {
        let t = &self.t;
        let x = &t.maisons[m];
        let mut f = Fiche::new(format!("La maison {}", noms::de(&x.nom)), match x.eteinte { Some(d) => format!("{} – {}, éteinte", an(x.fonde), an(d)), None => format!("depuis {}", an(x.fonde)) });
        f.lieu = Some(x.berceau);
        f.dire(format!("Tout commence avec {}, {}.", t.jp(x.souche), t.a_l(x.berceau)));
        let gens: Vec<_> = t.figures.values().filter(|q| q.maison as usize == m).collect();
        let mut terres: BTreeMap<u16, u32> = BTreeMap::new();
        for q in &gens { if q.fief != PERSONNE { *terres.entry(q.fief).or_default() += 1; } }
        let mut terres: Vec<_> = terres.into_iter().collect();
        terres.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
        f.liste("Ce qu'ils ont tenu", terres.into_iter().take(12).map(|(k, n)| format!("{} : {}", t.jf(k), combien(n as i64, "fois", "fois"))).collect());
        // Comment on meurt, dans cette famille.
        let mut fins: BTreeMap<super::registre::Fin, i64> = BTreeMap::new();
        for q in &gens { if q.mort.is_some() { *fins.entry(q.fin).or_default() += 1; } }
        let mut v: Vec<_> = fins.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        f.liste("Comment on y meurt", v.iter().take(6).map(|(q, n)| format!("{} : {n}", q.dire(false))).collect());
        f.liste("Les siens", gens.iter().take(120).map(|q| format!("{} ({} – {})", t.jp(q.id), an(q.ne), q.mort.map_or("".into(), |m| an(m).to_string()))).collect());
        f
    }
    fn fiche_du_peuple(&self, u: usize) -> Fiche {
        let t = &self.t;
        let x = &t.peuples[u];
        let mut f = Fiche::new(format!("Les {}", x.nom), format!("depuis {}", an(x.ne)));
        f.lieu = Some(x.berceau);
        f.fort(t.dire(x.evt));
        f.dire(match x.parent { Some(p) => format!("Avant, c'étaient des {}.", self.ju(p)), None => "Ils sont là depuis le premier jour.".into() });
        use super::fiefs::Coutume;
        f.dire(format!("{} {}", match x.coutume { Coutume::Aine => "Chez eux, l'aîné prend tout.", Coutume::Partage => "Chez eux, on partage entre les enfants, et l'on se bat ensuite.", Coutume::Frere => "Chez eux, c'est le frère qui hérite, puis le fils du frère.", Coutume::Election => "Chez eux, on choisit celui qui suivra, et l'on s'en veut longtemps." }, if x.egaux { "Une fille vaut un fils." } else { "Les filles passent après." }));
        let mut d = super::des::Cle::new(t.graine, "parler", u as i64).des();
        let g = |f: bool, d: &mut super::des::Des| (0..5).map(|_| noms::prenom(noms::donner(x.style, f, d)).to_string()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        f.faits(vec![("On s'y appelle", enumerer(&g(false, &mut d))), ("Ou bien", enumerer(&g(true, &mut d))), ("On habite", enumerer(&(0..4).map(|_| noms::lieu(x.style, &mut d)).collect::<Vec<_>>()))]);
        let mut v: Vec<usize> = (0..t.lieux.len()).filter(|&l| t.lieux[l].vivant() && t.lieux[l].peuple as usize == u).collect();
        let n: usize = v.iter().map(|&l| t.lieux[l].ames.len()).sum();
        f.dire(format!("Ils sont {} dans {} lieux.", milliers(n as i64), milliers(v.len() as i64)));
        v.sort_by_key(|&l| (std::cmp::Reverse(t.lieux[l].ames.len()), l));
        f.liste("Leurs villes", v.iter().take(10).map(|&l| format!("{} : {}", t.jl(l as u16), milliers(t.lieux[l].ames.len() as i64))).collect());
        let mut h: Vec<_> = t.haines.iter().filter(|(k, _)| k.0 as usize == u || k.1 as usize == u).collect();
        h.sort_by_key(|(_, h)| std::cmp::Reverse(h.0));
        f.liste("Ce qu'ils n'ont pas oublié", h.into_iter().filter(|h| h.1.0 > 20).take(6).map(|(k, h)| format!("{} : {}", self.ju(if k.0 as usize == u { k.1 } else { k.0 }), t.appeler(h.1))).collect());
        f
    }
    fn fiche_du_culte(&self, c: usize) -> Fiche {
        let t = &self.t;
        let x = &t.foi.cultes[c];
        let mut f = Fiche::new(majuscule(&x.nom), format!("depuis {}", an(x.ne)));
        f.lieu = Some(x.saint).filter(|&l| l != NULLE_PART);
        f.fort(format!("On y dit que {}.", super::foi::DOGMES[x.dogme as usize % super::foi::DOGMES.len()].0));
        if x.evt != RIEN { f.dire(t.dire(x.evt)); }
        if (x.parent as usize) < t.foi.cultes.len() { f.dire(format!("On s'est séparé {}.", de(&self.jc(x.parent)))); }
        f.faits(vec![("Le premier", if x.fondateur != 0 { t.jp(x.fondateur) } else { String::new() }), ("Lieux", milliers(x.lieux as i64)), ("Ville sainte", if x.saint != NULLE_PART { t.jl(x.saint) } else { String::new() })]);
        f
    }

    /// Le titre qu'on donne à un pays, pour un mot de moins.
    pub fn est_grand(&self, f: Fid) -> bool { self.t.fiefs[f].titre >= Titre::Duc }
}

/// « mort de faim » devient « morte de faim ».
pub fn accorder(s: &str, femme: bool) -> String {
    if !femme { return s.into(); }
    let mut m = s.splitn(2, ' ');
    let (t, reste) = (m.next().unwrap_or(""), m.next().unwrap_or(""));
    let t = match t { "mort" => "morte", "tué" => "tuée", "noyé" => "noyée", "emporté" => "emportée", "enseveli" => "ensevelie", "assassiné" => "assassinée", "exécuté" => "exécutée", _ => t };
    if t == "jamais" { return "jamais revenue".into(); }
    if reste.is_empty() { t.into() } else { format!("{t} {}", if reste.starts_with("pendant") || !reste.contains("revenu") { reste.to_string() } else { reste.replace("revenu", "revenue") }) }
}
