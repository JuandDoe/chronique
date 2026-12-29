//! La chronique : un dossier markdown à ouvrir dans Obsidian.

use crate::modele::*;
use crate::terminal::{largeur_visible, Famille, Terminal};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

/// À partir de ce poids, un événement reçoit ses détails (qui, pourquoi, suites) dans les annales.
const SEUIL_PAGE: i32 = 20;
/// Les recueils regroupent les vies nées dans une même tranche d'années et de même initiale.
const TRANCHE_RECUEIL: i32 = 5;
/// Les rumeurs sont rangées par volumes de vingt ans.
const TRANCHE_RUMEURS: i32 = 20;

/// Chemin relatif au dossier du monde, et contenu.
pub type Pages = BTreeMap<String, String>;

/// Ce qui transforme les jetons d'un texte en noms, avec ou sans liens.
pub struct Plume<'a> {
    w: &'a Monde,
    index: std::cell::OnceCell<Index>,
    titres: std::cell::RefCell<Vec<Option<String>>>,
    liens_e: std::cell::RefCell<Vec<Option<String>>>,
    sujets: std::cell::RefCell<Vec<Option<String>>>,
}

/// Les noms des pages, les recueils et volumes, et les relations lues souvent.
/// Relire toute la chronique coûte cher : on ne le fait que si un lien en a besoin.
struct Index {
    p: Vec<String>,
    liens_p: Vec<String>,
    livres: Vec<(String, Vec<Pid>)>,
    r: Vec<String>,
    rumeurs: Vec<(String, Vec<Cid>)>,
    suites: Vec<Vec<Eid>>,
    ennemis_qui: Vec<Vec<usize>>,
    ennemis_cible: Vec<Vec<usize>>,
    ecoles_maitre: Vec<Vec<usize>>,
    ecoles_eleve: Vec<Vec<usize>>,
    meurtres: Vec<Vec<Pid>>,
    croyants: Vec<Vec<Pid>>,
    rumeurs_par_evt: Vec<Vec<Cid>>,
    actes_par: Vec<Vec<Eid>>,
    reliques_par_main: Vec<Vec<usize>>,
    chevaux: Vec<Option<usize>>,
    chiens: Vec<Option<usize>>,
    eclats: Vec<i32>,
    captifs: Vec<Option<usize>>,
    bandes: Vec<Option<usize>>,
    compagnies: Vec<Option<usize>>,
    projets: Vec<Option<usize>>,
    promesses: Vec<Option<usize>>,
    tetes: Vec<Option<usize>>,
}

/// Ce que désigne un jeton : on l'habille en lien dans le dossier, en couleur dans le terminal.
#[derive(Clone, Copy)]
enum SorteNom { Personne, Lieu, Maison }

pub fn majuscule(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn nom_fichier(s: &str) -> String {
    let t: String = s.chars().filter(|c| !"\\/:*?\"<>|#^[]«»".contains(*c)).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(90).collect::<String>().trim_end_matches(['.', ' ']).to_string()
}

/// Une phrase vient de finir : ce qui suit prend une majuscule.
fn au_debut(o: &str) -> bool { o.is_empty() || [". ", ". » ", "? » ", "! » "].iter().any(|x| o.ends_with(x)) }

fn article(nom: &str, prep: &str) -> (String, String) {
    // Rend la préposition et le nom à lier : ("aux ", "Tourbières").
    let (contracte, simple) = if prep == "à" { ("aux ", "à ") } else { ("des ", "de ") };
    if let Some(r) = nom.strip_prefix("Les ") { return (contracte.into(), r.into()); }
    if let Some(r) = nom.strip_prefix("La ") { return (format!("{simple}la "), r.into()); }
    if prep == "à" { return (simple.into(), nom.into()); }
    let d = de(nom);
    (d[..d.len() - nom.len()].into(), nom.into())
}

fn initiale(nom: &str) -> String {
    let c = nom.chars().next().unwrap_or('?');
    let u = c.to_uppercase().next().unwrap_or(c);
    match u {
        'À' | 'Â' | 'Ä' | 'Á' | 'Ã' | 'Å' | 'Æ' => "A",
        'Ç' => "C",
        'É' | 'È' | 'Ê' | 'Ë' => "E",
        'Î' | 'Ï' | 'Í' | 'Ì' => "I",
        'Ñ' => "N",
        'Ô' | 'Ö' | 'Ó' | 'Ò' | 'Õ' | 'Œ' => "O",
        'Ù' | 'Û' | 'Ü' | 'Ú' => "U",
        'Ý' | 'Ÿ' => "Y",
        x if x.is_ascii_alphabetic() => return x.to_string(),
        _ => "Autres",
    }.to_string()
}

impl<'a> Plume<'a> {
    pub fn new(w: &'a Monde) -> Self { Plume { w, index: std::cell::OnceCell::new(), titres: std::cell::RefCell::new(vec![]), liens_e: std::cell::RefCell::new(vec![]), sujets: std::cell::RefCell::new(vec![]) } }
    fn index(&self) -> &Index { self.index.get_or_init(|| self.indexer()) }
    fn indexer(&self) -> Index {
        let w = self.w;
        let mut vus = BTreeSet::new();
        let mut unique = |base: String| {
            let mut n = base.clone();
            let mut i = 2;
            // Windows et macOS confondent majuscules et minuscules.
            while !vus.insert(n.to_lowercase()) { n = format!("{base} ({i})"); i += 1; }
            n
        };
        for l in &w.lieux { unique(l.nom.clone()); }
        for m in 0..w.maisons.len() { unique(format!("Maison {}", w.nom_maison(m))); }
        let mut groupes: BTreeMap<(String, i32), Vec<Pid>> = BTreeMap::new();
        for p in 0..w.personnes.len() {
            let debut = an(w.personnes[p].naissance).div_euclid(TRANCHE_RECUEIL) * TRANCHE_RECUEIL;
            groupes.entry((initiale(&w.nom(p)), debut)).or_default().push(p);
        }
        let mut p = vec![String::new(); w.personnes.len()];
        let mut livres = vec![];
        for ((lettre, debut), pids) in groupes {
            let nom = unique(nom_fichier(&format!("Recueil {lettre} {debut}-{}", debut + TRANCHE_RECUEIL - 1)));
            for &x in &pids { p[x] = format!("{nom}#^p{x}"); }
            livres.push((nom, pids));
        }
        let liens_p: Vec<String> = p.iter().enumerate().map(|(x, page)| format!("[[{page}|{}]]", w.nom(x))).collect();
        let mut par_rumeur: BTreeMap<i32, Vec<Cid>> = BTreeMap::new();
        for (c, r) in w.rumeurs.iter().enumerate() {
            let debut = an(r.date).div_euclid(TRANCHE_RUMEURS) * TRANCHE_RUMEURS;
            par_rumeur.entry(debut).or_default().push(c);
        }
        let mut r = vec![String::new(); w.rumeurs.len()];
        let mut rumeurs = vec![];
        for (debut, cids) in par_rumeur {
            let nom = unique(nom_fichier(&format!("Rumeurs {debut}-{}", debut + TRANCHE_RUMEURS - 1)));
            for &c in &cids { r[c] = format!("{nom}#^r{c}"); }
            rumeurs.push((nom, cids));
        }
        let mut suites = vec![vec![]; w.evts.len()];
        for (i, e) in w.evts.iter().enumerate() {
            for &c in &e.causes { suites[c].push(i); }
        }
        let mut ennemis_qui = vec![vec![]; w.personnes.len()];
        let mut ennemis_cible = vec![vec![]; w.personnes.len()];
        for (i, k) in w.ennemis.iter().enumerate() { ennemis_qui[k.qui].push(i); ennemis_cible[k.cible].push(i); }
        let mut ecoles_maitre = vec![vec![]; w.personnes.len()];
        let mut ecoles_eleve = vec![vec![]; w.personnes.len()];
        for (i, k) in w.ecoles.iter().enumerate() { ecoles_maitre[k.maitre].push(i); ecoles_eleve[k.eleve].push(i); }
        let mut meurtres = vec![vec![]; w.personnes.len()];
        let mut croyants = vec![vec![]; w.rumeurs.len()];
        let mut rumeurs_par_evt = vec![vec![]; w.evts.len()];
        for (c, r) in w.rumeurs.iter().enumerate() {
            if r.vraie { if let Sujet::Meurtre { tueur, victime } = r.sujet { meurtres[tueur].push(victime); } }
            rumeurs_par_evt[r.evt].push(c);
        }
        for (p, q) in w.personnes.iter().enumerate() { for &c in q.croyances.keys() { if c < croyants.len() { croyants[c].push(p); } } }
        let np = w.personnes.len();
        let mut actes_par = vec![vec![]; np];
        for (i, e) in w.evts.iter().enumerate() {
            for &(r, p) in &e.acteurs { if r == Role::Acteur && !actes_par[p].contains(&i) { actes_par[p].push(i); } }
        }
        let mut reliques_par_main = vec![vec![]; np];
        for (r, q) in w.reliques.iter().enumerate() { if let Some(p) = q.main { reliques_par_main[p].push(r); } }
        let mut chevaux = vec![None; np];
        let mut chiens = vec![None; np];
        for (i, a) in w.animaux.iter().enumerate() {
            if a.mort.is_some() { continue; }
            if let Some(p) = a.maitre {
                match a.espece { Betail::Cheval => chevaux[p] = Some(i), Betail::Chien => chiens[p] = Some(i) }
            }
        }
        let mut eclats = vec![0; np];
        for &(p, n) in &w.eclats { eclats[p] = n; }
        let mut captifs: Vec<Option<usize>> = vec![None; np];
        for (i, k) in w.captifs.iter().enumerate() { captifs[k.qui].get_or_insert(i); }
        let mut bandes: Vec<Option<usize>> = vec![None; np];
        for (i, b) in w.bandes.iter().enumerate() { for &p in &b.gens { bandes[p].get_or_insert(i); } }
        let mut compagnies: Vec<Option<usize>> = vec![None; np];
        for (i, c) in w.compagnies.iter().enumerate() { for &(p, _) in &c.gens { compagnies[p].get_or_insert(i); } }
        let mut projets: Vec<Option<usize>> = vec![None; np];
        for (i, k) in w.projets.iter().enumerate() { projets[k.qui].get_or_insert(i); }
        let mut promesses: Vec<Option<usize>> = vec![None; np];
        for (i, k) in w.promesses.iter().enumerate() { promesses[k.a].get_or_insert(i); promesses[k.b].get_or_insert(i); }
        let mut tetes: Vec<Option<usize>> = vec![None; np];
        for (i, t) in w.tetes.iter().enumerate() { tetes[t.qui].get_or_insert(i); }
        Index { p, liens_p, livres, r, rumeurs, suites, ennemis_qui, ennemis_cible, ecoles_maitre, ecoles_eleve, meurtres, croyants, rumeurs_par_evt,
            actes_par, reliques_par_main, chevaux, chiens, eclats, captifs, bandes, compagnies, projets, promesses, tetes }
    }

    /// Le nom d'une relique, avec un lien vers son histoire.
    /// Les vies les plus lourdes à porter en ce moment, et d'où vient ce poids.
    fn page_destins(&self) -> String {
        let w = self.w;
        let mut o = String::from("---\ntype: destins\n---\n# Destins\n\nCeux qui portent le plus lourd en ce moment, et d'où cela leur vient. Le jeu permet de reprendre leur vie.\n");
        for s in w.sorts() {
            let _ = write!(o, "\n## {}\n\n{}, {}\n", s.destin.nom(w.femme(s.qui)), self.texte(&format!("{{p:{}}}", s.qui), true), self.texte(&w.conter(s), true));
            if let Some(e) = s.evt { let _ = write!(o, "\nCela vient de là : {} ({}).\n", self.lien_evt(e), an(w.evts[e].date)); }
        }
        o
    }

    fn relique(&self, r: usize) -> String { let n = majuscule(&self.texte(&self.w.nom_de_relique(r), false)); format!("[[Reliques#{n}|{n}]]") }
    fn page_reliques(&self) -> String {
        let w = self.w;
        let mut o = String::from("---\ntype: reliques\n---\n# Reliques\n\nLes objets dont on sait le nom, et ce qu'ils ont vu.\n");
        for (r, q) in w.reliques.iter().enumerate() {
            let _ = writeln!(
                o,
                "\n## {}\n\n{}. {}\n",
                majuscule(&self.texte(&w.nom_de_relique(r), false)),
                majuscule(&self.texte(&w.histoire_de_relique(r), true)),
                match q.main {
                    Some(p) if w.vivant(p) => format!("{} la porte.", self.p(p)).replace("la porte", if q.chose == Chose::Lame { "la porte" } else { "le porte" }),
                    Some(p) => format!("Perdue de vue depuis la mort {}.", self.texte(&format!("{{dp:{p}}}"), true))
                        .replace("Perdue", if q.chose == Chose::Lame { "Perdue" } else { "Perdu" }),
                    None => match w.ruines.iter().position(|x| x.relique == Some(r)) {
                        Some(k) => format!("On dit qu'il faut chercher ici : {}.", self.texte(&w.nom_de_ruine(k), true)),
                        None => "Nul ne sait où.".into(),
                    },
                }
            );
            for &(p, e) in &q.passe { let _ = writeln!(o, "- *{}* : {} ({})", an(w.evts[e].date), self.p(p), self.lien_evt(e)); }
            for &(p, e) in &q.tues { let _ = writeln!(o, "- *{}* : tue {} ({})", an(w.evts[e].date), self.p(p), self.lien_evt(e)); }
        }
        o
    }

    /// Chaque chanson, et ce qui s'est vraiment passé.
    fn page_chansons(&self) -> String {
        let w = self.w;
        let mut o = String::from("---\ntype: chansons\n---\n# Chansons\n\nCe qu'on chante dans les tavernes, et ce qui est vraiment arrivé.\n");
        for c in &w.chansons {
            let couplets: Vec<String> = c.couplets.iter().map(|t| format!("> {}", self.texte(t, false).replace(" / ", "  \n> "))).collect();
            let _ = writeln!(o, "\n## {}\n\n{}\n", majuscule(&self.texte(&c.titre, false)), couplets.join("\n>\n"));
            let _ = writeln!(o, "- **En vérité** : {} ({}){}", self.lien_evt(c.fait), an(w.evts[c.fait].date), match c.ecart {
                Ecart::Nombre => String::new(), Ecart::Lieu(l) => format!(", et c'était {}", self.texte(&format!("{{al:{l}}}"), true)), Ecart::Autre(p) => format!(", et c'était {}", self.p(p)) });
            let _ = writeln!(o, "- **De** {}, {}{}", self.p(c.auteur), an(c.depuis), c.client.map_or(String::new(), |p| format!(", pour l'or {}", self.texte(&format!("{{dp:{p}}}"), true))));
            let _ = writeln!(o, "- **Où l'on sait l'air** : {}{}", c.connue.iter().map(|l| self.texte(&format!("{{l:{l}}}"), true)).collect::<Vec<_>>().join(", "), c.oubliee.map_or(String::new(), |d| format!(". Plus personne ne la chante depuis {}", an(d))));
        }
        o
    }

    fn page_maison(&self, m: Mid) -> String { format!("Maison {}", self.w.nom_maison(m)) }

    /// Résout les jetons `{p:3}`, `{dl:2}`... en texte, chaque sorte de nom passant par `rendre`.
    fn resoudre<R: FnMut(SorteNom, usize, &str) -> String>(&self, t: &str, mut rendre: R) -> String {
        let mut o = String::new();
        let mut r = t;
        while let Some(i) = r.find('{') {
            o.push_str(&r[..i]);
            let f = i + r[i..].find('}').expect("jeton fermé");
            let (k, n) = r[i + 1..f].split_once(':').expect("jeton valide");
            let n: usize = n.parse().expect("identifiant");
            match k {
                "p" => { let nom = self.w.nom(n); o.push_str(&rendre(SorteNom::Personne, n, &nom)); }
                "f" => { let nom = &self.w.personnes[n].prenom; o.push_str(&rendre(SorteNom::Personne, n, nom)); }
                "df" => {
                    let nom = &self.w.personnes[n].prenom;
                    let d = de(nom);
                    o.push_str(&d[..d.len() - nom.len()]);
                    o.push_str(&rendre(SorteNom::Personne, n, nom));
                }
                "dp" => {
                    let nom = self.w.nom(n);
                    let d = de(&nom);
                    o.push_str(&d[..d.len() - nom.len()]);
                    o.push_str(&rendre(SorteNom::Personne, n, &nom));
                }
                "l" => {
                    let nom = &self.w.lieux[n].nom;
                    let debut = au_debut(&o);
                    match nom.split_once(' ').filter(|x| !debut && (x.0 == "Les" || x.0 == "La")) {
                        Some((a, r)) => { o.push_str(&a.to_lowercase()); o.push(' '); o.push_str(&rendre(SorteNom::Lieu, n, r)); }
                        None => o.push_str(&rendre(SorteNom::Lieu, n, nom)),
                    }
                }
                "al" | "dl" => {
                    let (mut a, nom) = article(&self.w.lieux[n].nom, if k == "al" { "à" } else { "de" });
                    if au_debut(&o) { a = majuscule(&a); }
                    o.push_str(&a);
                    o.push_str(&rendre(SorteNom::Lieu, n, &nom));
                }
                "m" => { let nom = self.w.nom_maison(n); o.push_str(&rendre(SorteNom::Maison, n, nom)); }
                "dm" => {
                    let nom = self.w.nom_maison(n);
                    let d = de(nom);
                    o.push_str(&d[..d.len() - nom.len()]);
                    o.push_str(&rendre(SorteNom::Maison, n, nom));
                }
                _ => panic!("jeton inconnu : {k}"),
            }
            r = &r[f + 1..];
        }
        o.push_str(r);
        o
    }

    /// Résout les jetons `{p:3}`, `{dl:2}`... en liens ou en texte simple.
    pub fn texte(&self, t: &str, liens: bool) -> String {
        self.resoudre(t, |sorte, n, nom| {
            if !liens { return nom.to_string(); }
            // Sans liens, pas besoin de savoir comment les pages s'appellent.
            let page = match sorte {
                SorteNom::Personne => self.index().p[n].clone(),
                SorteNom::Lieu => self.w.lieux[n].nom.clone(),
                SorteNom::Maison => self.page_maison(n),
            };
            if page == nom { format!("[[{page}]]") } else { format!("[[{page}|{nom}]]") }
        })
    }

    /// Résout les jetons comme `texte`, mais en couleurs pour le terminal, sans les astérisques du markdown.
    pub fn texte_console(&self, t: &str, terminal: &Terminal) -> String {
        let brut = self.resoudre(t, |sorte, _, nom| match sorte {
            SorteNom::Personne => terminal.personne(nom),
            SorteNom::Lieu => terminal.lieu(nom),
            SorteNom::Maison => terminal.maison(nom),
        });
        let mut o = String::new();
        let mut reste = brut.as_str();
        while let Some(i) = reste.find('*') {
            o.push_str(&reste[..i]);
            let apres = &reste[i + 1..];
            match apres.find('*') {
                Some(f) => {
                    let note = crate::terminal::sans_style(&apres[..f]);
                    o.push_str(&terminal.discret_italique(&note));
                    reste = &apres[f + 1..];
                }
                None => { o.push('*'); reste = apres; }
            }
        }
        o.push_str(reste);
        o
    }

    pub fn titre(&self, e: Eid) -> String {
        let mut c = self.titres.borrow_mut();
        if c.len() <= e { c.resize(e + 1, None); }
        if let Some(t) = &c[e] { return t.clone(); }
        let t = majuscule(&self.texte(&self.w.evts[e].titre, false));
        c[e] = Some(t.clone());
        t
    }

    /// Les événements qui descendent des actes de p depuis sa naissance, hors ceux où il paraît.
    fn suites_de_personne(&self, p: Pid, debut: Date) -> Vec<Eid> {
        let w = self.w;
        let ix = self.index();
        let mut vu = vec![false; w.evts.len()];
        let mut pile: Vec<Eid> = vec![];
        for &e in &ix.actes_par[p] {
            if w.evts[e].date >= debut && !vu[e] { vu[e] = true; pile.push(e); }
        }
        let mut v = vec![];
        while let Some(e) = pile.pop() {
            if !w.evts[e].acteurs.iter().any(|a| a.1 == p) { v.push(e); }
            for &s in &ix.suites[e] {
                if !vu[s] && w.evts[s].date >= debut { vu[s] = true; pile.push(s); }
            }
        }
        v
    }

    fn lien_evt(&self, e: Eid) -> String {
        {
            let c = self.liens_e.borrow();
            if let Some(l) = c.get(e).and_then(|x| x.as_ref()) { return l.clone(); }
        }
        let t = self.titre(e);
        let l = format!("[[{} Annales#^e{e}|{t}]]", an(self.w.evts[e].date));
        let mut c = self.liens_e.borrow_mut();
        if c.len() <= e { c.resize(e + 1, None); }
        c[e] = Some(l.clone());
        l
    }
    fn lien_rumeur(&self, c: Cid) -> String { format!("[[{}|Rumeur {}]]", self.index().r[c], c + 1) }
    fn p(&self, p: Pid) -> String { self.index().liens_p[p].clone() }

    fn caractere(&self, p: Pid) -> String {
        let t = self.w.personnes[p].traits;
        let e = self.w.e(p);
        let f = !e.is_empty();
        let v = [
            (t.ambition, format!("dévoré{e} d'ambition"), "sans ambition".to_string()),
            (t.honneur, "esclave de sa parole".into(), "sans parole".into()),
            (t.courage, "intrépide".into(), if f { "craintive" } else { "craintif" }.into()),
            (t.ruse, format!("rusé{e}"), if f { "naïve" } else { "naïf" }.into()),
            (t.compassion, "de grand cœur".into(), if f { "froide" } else { "froid" }.into()),
            (t.avidite, "avide".into(), if f { "désintéressée" } else { "désintéressé" }.into()),
            (t.piete, if f { "très pieuse" } else { "très pieux" }.into(), if f { "indifférente aux prêtres" } else { "indifférent aux prêtres" }.into()),
            (t.armes, "redoutable à l'épée".into(), format!("peu doué{e} pour les armes")),
        ];
        let mut s: Vec<(i32, String)> = v.into_iter().map(|(x, h, b)| ((x - 50).abs(), if x >= 50 { h } else { b })).filter(|x| x.0 >= 12).collect();
        s.sort_by_key(|x| -x.0);
        s.truncate(4);
        if s.is_empty() { return "D'un caractère égal.".into(); }
        majuscule(&s.into_iter().map(|x| x.1).collect::<Vec<_>>().join(", ")) + "."
    }

    /// Ce que la vie a changé en lui, et ce qui l'a le plus changé.
    fn ce_qu_il_est_devenu(&self, p: Pid) -> String {
        let mut v: Vec<(i32, Trempe, Eid)> = Trempe::TOUTES.into_iter().filter_map(|t| { let (n, e) = self.w.change(p, t); (n.abs() >= 10).then(|| e.map(|e| (n, t, e))).flatten() }).collect();
        v.sort_by_key(|x| -x.0.abs());
        v.iter().take(2).map(|&(n, t, e)| format!(" {} depuis {} : {}.", majuscule(t.devenir(n > 0, self.w.femme(p))), an(self.w.evts[e].date), self.lien_evt(e))).collect()
    }

    fn sujet(&self, c: Cid) -> String {
        {
            let cache = self.sujets.borrow();
            if let Some(s) = cache.get(c).and_then(|x| x.as_ref()) { return s.clone(); }
        }
        let r = &self.w.rumeurs[c];
        let t = match r.sujet {
            Sujet::Meurtre { tueur, victime } => format!("{{p:{tueur}}} a tué {{p:{victime}}}"),
            Sujet::Batard { enfant, pere } => format!("{{p:{enfant}}} serait l'enfant {{dp:{pere}}}"),
            Sujet::Mage { qui } => format!("{{p:{qui}}} porterait le don"),
        };
        let s = self.texte(&t, true);
        let mut cache = self.sujets.borrow_mut();
        if cache.len() <= c { cache.resize(c + 1, None); }
        cache[c] = Some(s.clone());
        s
    }

    pub fn metier(&self, p: Pid) -> &'static str {
        let f = self.w.femme(p);
        match (self.w.personnes[p].metier, f) {
            (Metier::Noble, _) => "noble",
            (Metier::Chevalier, true) => "chevaleresse",
            (Metier::Chevalier, false) => "chevalier",
            (Metier::Pretre, true) => "prêtresse",
            (Metier::Pretre, false) => "prêtre",
            (Metier::Marchand, true) => "marchande",
            (Metier::Marchand, false) => "marchand",
            (Metier::Artisan, true) => "artisane",
            (Metier::Artisan, false) => "artisan",
            (Metier::Paysan, true) => "paysanne",
            (Metier::Paysan, false) => "paysan",
        }
    }

    fn page_personne(&self, p: Pid) -> String {
        let w = self.w;
        let q = &w.personnes[p];
        let mut o = format!("## {}\n\n", w.nom(p));
        let e = w.e(p);
        let vie = match q.mort {
            Some(m) => format!("{} – {}, {}", an(q.naissance), an(m), self.texte(&q.cause_mort, true)),
            None => format!("né{e} en {}, {} ans en l'an {}", an(q.naissance), w.age(p), an(w.date)),
        };
        if let Some(r) = q.renom { let _ = writeln!(o, "**Dit{e} {}.**\n", r.surnom(w.femme(p))); }
        let _ = writeln!(o, "*{}* ^p{p}\n\n{}\n", majuscule(&format!("{}, {}", self.metier(p), vie)), self.caractere(p) + &self.ce_qu_il_est_devenu(p));

        self.son_etat(p, &mut o);
        o.push_str("### Famille\n\n");
        self.les_siens(p, &mut o);
        self.ce_qui_l_anime(p, &mut o);
        self.sa_vie(p, &mut o);
        self.sa_memoire(p, &mut o);
        self.ses_secrets(p, &mut o);
        o
    }

    /// Ce qu'on voit en le croisant : ses blessures, ses fers, ce qu'il porte.
    fn son_etat(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        let e = w.e(p);
        let mut etat = vec![];
        for (k, m) in q.membres.iter().enumerate() {
            let nom = MEMBRES_PERDABLES[k];
            match m { Moignon::Entier => {} Moignon::Perdu => etat.push(format!("a perdu {} {nom}", if k < 2 { "le" } else { "la" })), Moignon::Remplace => etat.push(format!("porte {} à la place {} {nom}", if k < 2 { "du fer" } else { "du bois" }, if k < 2 { "du" } else { "de la" })) }
        }
        if q.balafres[0] { etat.push("a une balafre au visage".into()); }
        if q.balafres[1] { etat.push("a une cicatrice en travers du torse".into()); }
        if q.mort.is_none() {
            if w.tremblement(p) > 0 { etat.push("a la main qui tremble".into()); }
            let ix = self.index();
            if let Some(k) = ix.captifs[p].map(|k| &w.captifs[k]).filter(|k| k.mine) { etat.push(format!("creuse, enchaîné{e}, au fond de la mine {}, depuis {}", self.texte(&format!("{{dl:{}}}", k.lieu), true), an(w.evts[k.evt].date))); }
            else if let Some(k) = ix.captifs[p].map(|k| &w.captifs[k]) { etat.push(format!("est aux mains {} depuis {}", self.texte(&format!("{{dp:{}}}", k.par), true), an(w.evts[k.evt].date))); }
            if let Some(b) = ix.bandes[p].map(|b| &w.bandes[b]) { etat.push(if b.gens[0] == p { "mène une bande dans les bois".into() } else { format!("vit dans les bois avec {}", self.p(b.gens[0])) }); }
            if let Some(c) = ix.compagnies[p].map(|c| &w.compagnies[c]) {
                let e = c.gens.iter().find(|g| g.0 == p).unwrap().1;
                etat.push(if c.gens[0].0 == p {
                    format!("mène une compagnie sur les routes, avec {}", c.gens[1..].iter().map(|g| self.p(g.0)).collect::<Vec<_>>().join(", "))
                } else {
                    format!("{} dans la compagnie {}", e.verbe(), self.texte(&format!("{{dp:{}}}", c.gens[0].0), true))
                });
            }
            if let Some(t) = ix.tetes[p].map(|t| &w.tetes[t]) { etat.push(format!("a sa tête mise à prix, {} pièces d'or", t.somme)); }
            if let Some((m, _)) = q.serment { etat.push(format!("sert les {}", self.texte(&format!("{{m:{m}}}"), true))); }
            for &r in &ix.reliques_par_main[p] { etat.push(format!("{} {}", if q.mort.is_none() { "porte" } else { "est parti avec" }, self.relique(r))); }
            for a in [ix.chevaux[p], ix.chiens[p]].into_iter().flatten() { etat.push(format!("a {}", w.histoire_d_animal(a))); }
            if q.terres > 0 { etat.push(format!("possède {} champ{}", q.terres, if q.terres > 1 { "s" } else { "" })); }
        }
        if !etat.is_empty() { let _ = writeln!(o, "{}.\n", majuscule(&etat.join(", "))); }
    }

    /// Sa maison, son sang, ses amis, ses maîtres.
    fn les_siens(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        let e = w.e(p);
        if let Some(m) = q.maison { let _ = writeln!(o, "- Maison : [[{}|{}]]", self.page_maison(m), w.nom_maison(m)); }
        let _ = writeln!(o, "- Vit{} : {}", if q.mort.is_some() { " (dernier lieu)" } else { "" }, self.texte(&format!("{{l:{}}}", q.lieu), true));
        if let Some((l, e)) = q.venu { let _ = writeln!(o, "- A quitté : {}, en {}", self.texte(&format!("{{l:{l}}}"), true), an(w.evts[e].date)); }
        for (t, x) in [("Père", q.pere), ("Mère", q.mere)] { if let Some(x) = x { let _ = writeln!(o, "- {t} : {}", self.p(x)); } }
        if !q.unions.is_empty() { let _ = writeln!(o, "- Union : {}", q.unions.iter().map(|&x| self.p(x)).collect::<Vec<_>>().join(", ")); }
        if let Some(k) = self.index().promesses[p].map(|k| &w.promesses[k]) { let _ = writeln!(o, "- Promis{e} à : {}, depuis {}", self.p(if k.a == p { k.b } else { k.a }), an(w.evts[k.evt].date)); }
        for (nom, ami) in [("Amis", true), ("Rivaux", false)] {
            let v: Vec<String> = q.liens.iter().filter(|k| k.ami == ami).map(|k| self.p(k.avec)).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {nom} : {}", v.join(", ")); }
        }
        for (nom, sien) in [("A juré de retrouver", true), ("Cherché{e} par", false)] {
            let idx = if sien { &self.index().ennemis_qui[p] } else { &self.index().ennemis_cible[p] };
            let v: Vec<String> = idx.iter().map(|&i| &w.ennemis[i])
                .map(|k| format!("{} ({}) : {}", self.p(if sien { k.cible } else { k.qui }), match k.retours { 0 => "pas encore revu".into(), 1 => "une rencontre".into(), n => format!("{n} rencontres") }, self.lien_evt(k.evt))).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {} : {}", nom.replace("{e}", e), v.join(", ")); }
        }
        for (nom, sien) in [("A appris auprès de", false), ("A formé", true)] {
            let idx = if sien { &self.index().ecoles_maitre[p] } else { &self.index().ecoles_eleve[p] };
            let v: Vec<String> = idx.iter().map(|&i| &w.ecoles[i]).map(|k| format!("{} ({}, {}{})", self.p(if sien { k.eleve } else { k.maitre }), k.quoi.nom(), an(k.depuis), if k.fache { ", fâchés" } else { "" })).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {nom} : {}", v.join(", ")); }
        }
        if !q.enfants.is_empty() { let _ = writeln!(o, "- Enfants : {}", q.enfants.iter().map(|&x| self.p(x)).collect::<Vec<_>>().join(", ")); }

        // Ce que le monde doit à ceux dont on parle : tout ce qui descend de leurs actes.
        if q.renom.is_some() || q.maison.is_some_and(|m| w.maisons[m].chefs.iter().any(|c| c.0 == p)) {
            let mut v = self.suites_de_personne(p, q.naissance);
            let n = v.len();
            v.sort_by_key(|&e| (std::cmp::Reverse(w.evts[e].poids), e));
            if n > 0 { let _ = writeln!(o, "- Sans {} : {} n'aurai{}t pas eu lieu, dont {}", if w.femme(p) { "elle" } else { "lui" }, if n > 1 { format!("{n} événements") } else { "un événement".into() }, if n > 1 { "en" } else { "" },
                v.iter().take(3).map(|&e| self.lien_evt(e)).collect::<Vec<_>>().join(", ")); }
        }
    }

    /// Son but, et son projet en cours.
    fn ce_qui_l_anime(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        if q.mort.is_none() && w.adulte(p) {
            let b = match q.but {
                But::Pouvoir => "Le pouvoir.".into(), But::Vengeance(x) => format!("Se venger {}.", self.texte(&format!("{{dp:{x}}}"), true)),
                But::Amour(x) => format!("L'amour {}.", self.texte(&format!("{{dp:{x}}}"), true)), But::Devoir => "Faire son devoir.".into(),
                But::Richesse => "S'enrichir.".into(), But::Survie => "Que personne ne découvre son don.".into(),
            };
            let _ = writeln!(o, "\n### Ce qui l'anime\n\n{b}");
            if let Some(j) = w.jure_de(p) { let _ = writeln!(o, "\n{}", self.serment(j)); }
            if let Some(k) = self.index().projets[p].map(|k| &w.projets[k]) { let _ = writeln!(o, "\n{}", self.projet(k)); }
        }
    }

    /// Tous les événements où il a tenu un rôle.
    fn sa_vie(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        let mut evts = q.evts.clone();
        evts.sort_unstable();
        evts.dedup();
        if !evts.is_empty() {
            o.push_str("\n### Sa vie\n\n");
            for x in evts { let _ = writeln!(o, "- **{}** : {}", an(w.evts[x].date), self.lien_evt(x)); }
        }
    }

    /// Ce qu'il n'oublie pas, et ce qu'il croit savoir.
    fn sa_memoire(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        let mut s: Vec<&Souvenir> = q.souvenirs.iter().filter(|s| s.poids.abs() >= 25).collect();
        s.sort_by_key(|s| (s.poids, s.evt));
        if !s.is_empty() {
            let _ = writeln!(o, "\n### Ce qu'{} n'oublie pas\n", w.il(p));
            for s in s.into_iter().take(14) {
                let h = s.herite_de.map(|h| format!(", rancune héritée {}", self.texte(&format!("{{dp:{h}}}"), true))).unwrap_or_default();
                let _ = writeln!(o, "- {} envers {} : {} ({}, {}{h})", if s.poids < -70 { "Haine" } else if s.poids < 0 { "Rancune" } else { "Gratitude" },
                    self.p(s.cible), self.texte(&s.motif, true), an(w.evts[s.evt].date), self.lien_evt(s.evt));
            }
        }
        if !q.croyances.is_empty() {
            let _ = writeln!(o, "\n### Ce qu'{} croit savoir\n", w.il(p));
            for (&c, k) in &q.croyances {
                let src = match k.source { Some(x) => format!("appris {}", self.texte(&format!("{{dp:{x}}}"), true)), None => "de première main".into() };
                let _ = writeln!(o, "- {} ({}, {}) → {}", self.sujet(c), an(k.date), src, self.lien_rumeur(c));
            }
        }
    }

    /// Ce que personne ne sait de lui.
    fn ses_secrets(&self, p: Pid, o: &mut String) {
        let w = self.w;
        let q = &w.personnes[p];
        let mut sec = vec![];
        if q.pere_reel != q.pere { if let Some(x) = q.pere_reel { sec.push(format!("Son vrai père est {}.", self.p(x))); } }
        if q.don != Don::Aucun { sec.push(format!("Porte le don. Il lui a déjà pris {} an{} de vie. Raison : {}/100.", q.usure, if q.usure > 1 { "s" } else { "" }, q.raison)); }
        match self.index().eclats[p] { 0 => {} 1 => sec.push("Garde un éclat de verre noir dans un chiffon.".into()), n => sec.push(format!("Garde {n} éclats de verre noir dans un chiffon.")) }
        if q.don == Don::Aucun && q.genes > 0 && q.maison.is_some() { sec.push("Le don dort dans son sang.".into()); }
        if let Some(a) = q.amour { sec.push(format!("Aime {}.", self.p(a))); }
        for &victime in &self.index().meurtres[p] {
            sec.push(format!("A fait tuer ou tué {}.", self.p(victime)));
        }
        if !sec.is_empty() {
            o.push_str("\n> [!danger]- Ce que la chronique sait, et pas les autres\n");
            for x in sec { let _ = writeln!(o, "> - {x}"); }
        }
    }

    fn projet(&self, k: &Projet) -> String {
        let pas: String = (0..3).map(|i| if i < k.etape { '●' } else { '○' }).collect();
        format!("**Projet** : {} depuis {}. Étapes : {pas}{}. {}", self.texte(&crate::sim::projets::intention(k.but), true), an(k.debut),
            match k.echecs { 0 => String::new(), 1 => ", 1 échec".into(), n => format!(", {n} échecs") }, self.lien_evt(k.evt))
    }

    fn serment(&self, j: &Jure) -> String {
        let (n, voulu) = self.w.avancee(j.qui, j.quoi);
        let ou = if voulu > 1 && !self.w.joue(j.qui) { format!(" ({n} sur {voulu})") } else { String::new() };
        format!("**Serment** : {} depuis {}{ou}. {}", self.texte(&crate::sim::serments::envie(j.quoi), true), an(j.debut), self.lien_evt(j.evt))
    }

    /// Ce qui entoure un grand événement, dans les annales de son année : qui, pourquoi, suites et rumeurs.
    fn details_evt(&self, e: Eid) -> String {
        let w = self.w;
        let v = &w.evts[e];
        let mut o = String::new();
        if !v.acteurs.is_empty() {
            o.push_str("\n**Qui**\n\n");
            let mut vus = BTreeSet::new();
            for &(r, p) in &v.acteurs {
                if !vus.insert(p) { continue; }
                let _ = writeln!(o, "- {}{}", self.p(p), match r { Role::Temoin => " (témoin)", Role::Victime => " (victime)", _ => "" });
            }
        }
        if !v.causes.is_empty() {
            o.push_str("\n**Pourquoi**\n\n");
            let mut vus = BTreeSet::new();
            self.arbre(&mut o, e, 0, &mut vus);
        }
        let s = &self.index().suites[e];
        if !s.is_empty() {
            o.push_str("\n**Ce qui en a découlé**\n\n");
            for &x in s.iter().take(25) {
                let d = an(w.evts[x].date) - an(v.date);
                let _ = writeln!(o, "- **{}**{} : {}", an(w.evts[x].date), if d >= 8 { format!(", {d} ans plus tard") } else { String::new() }, self.lien_evt(x));
            }
        }
        let rs = &self.index().rumeurs_par_evt[e];
        if !rs.is_empty() {
            o.push_str("\n**Ce qui s'en dit**\n\n");
            for &c in rs { let _ = writeln!(o, "- {} → {}", self.sujet(c), self.lien_rumeur(c)); }
        }
        o
    }

    fn arbre(&self, o: &mut String, e: Eid, prof: usize, vus: &mut BTreeSet<Eid>) {
        for &c in &self.w.evts[e].causes {
            if !vus.insert(c) { continue; }
            let _ = writeln!(o, "{}- **{}** : {}", "  ".repeat(prof), an(self.w.evts[c].date), self.lien_evt(c));
            if prof < 3 { self.arbre(o, c, prof + 1, vus); }
        }
    }

    fn page_maison_txt(&self, m: Mid) -> String {
        let w = self.w;
        let q = &w.maisons[m];
        let mut o = format!("---\ntype: maison\nfondée: {}\nactive: {}\n---\n# Maison {}\n\n*« {} »*\n\nElle porte {}.\n\n", an(q.fondee), q.eteinte.is_none(), w.nom_maison(m), q.devise, q.blason.dit());
        match q.eteinte {
            Some(d) => { let _ = writeln!(o, "Éteinte en {}.\n", an(d)); }
            None => {
                let t = w.terres(m);
                let _ = writeln!(o, "{}Siège : [[{}]]. Trésor : {} pièces d'or. Force : {}.\n\nTerres : {}\n", if w.trone == m { "**Tient le Haut-Siège.** " } else { "" }, w.lieux[q.siege].nom, q.or(), w.force(m),
                    t.iter().map(|&l| format!("[[{}]]", w.lieux[l].nom)).collect::<Vec<_>>().join(", "));
                if let Some(d) = w.decideur(m) {
                    o.push_str("## Ce que son chef pense des autres\n\n");
                    for n in 0..w.maisons.len() {
                        if n == m || !w.active(n) { continue; }
                        let Some(c) = w.decideur(n) else { continue };
                        let v = w.opinion(d, c);
                        let g = w.pire_grief(d, n).map(|s| format!(" À cause de : {}.", self.texte(&s.motif, true))).unwrap_or_default();
                        let _ = writeln!(o, "- {} : {}{}.{g}", self.texte(&format!("{{m:{n}}}"), true), if v < -60 { "haine" } else if v < -15 { "méfiance" } else if v < 20 { "indifférence" } else { "estime" }, if w.pacte(m, n).is_some() { ", liés par un pacte" } else { "" });
                    }
                    o.push('\n');
                }
            }
        }
        o.push_str("## Chefs\n\n");
        for (i, (p, d)) in q.chefs.iter().enumerate() {
            let f = q.chefs.get(i + 1).map(|x| x.1).or(q.eteinte).map(|x| an(x).to_string()).unwrap_or("…".into());
            let _ = writeln!(o, "{}. {} ({} – {f})", i + 1, self.p(*p), an(*d));
        }
        let mb = w.membres(m);
        if !mb.is_empty() {
            o.push_str("\n## Membres vivants\n\n");
            for p in mb { let _ = writeln!(o, "- {}, {} ans", self.p(p), w.age(p)); }
        }
        let pr: Vec<&Promesse> = w.promesses.iter().filter(|k| k.ma == m || k.mb == m).collect();
        if !pr.is_empty() {
            o.push_str("\n## Promesses de mariage\n\n");
            for k in pr { let _ = writeln!(o, "- {} et {} : {}, dot de {} pièces d'or", self.p(k.a), self.p(k.b), self.lien_evt(k.evt), k.dot); }
        }
        o.push_str("\n## Histoire\n\n");
        let mut ev: Vec<Eid> = q.evts.iter().copied().filter(|&e| w.evts[e].poids >= 38).collect();
        ev.sort_unstable();
        ev.dedup();
        for e in ev { let _ = writeln!(o, "- **{}** : {}", an(w.evts[e].date), self.lien_evt(e)); }
        o
    }

    fn garde(&self, t: &Tenure) -> String { match t.gardes.iter().filter(|&&g| self.w.vivant(g)).count() { 0 => String::new(), 1 => " Un garde veille.".into(), n => format!(" {n} gardes veillent.") } }

    fn page_lieu(&self, l: Lid) -> String {
        let w = self.w;
        let q = &w.lieux[l];
        let mut o = format!("---\ntype: lieu\nterrain: {:?}\nhabitants: {}\n---\n# {}\n\n", q.terrain, q.peuple, q.nom);
        let _ = writeln!(o, "Terre des {}. {} habitants, {} mesures de blé en réserve.{}{}\n", self.texte(&format!("{{m:{}}}", q.proprietaire), true), q.peuple, q.grenier,
            if q.mine { match w.forcats(l).len() { 0 => " On y creuse l'or.".into(), 1 => " On y creuse l'or, un forçat au fond.".into(), n => format!(" On y creuse l'or, {n} forçats au fond.") } } else { String::new() }, if q.colere > 50 { " La colère gronde." } else { "" });
        if q.hameau.is_none() {
            let _ = writeln!(o, "{}\n", self.texte(&crate::bulle::plan::Allure::de(w, l).mots(l), true));
            let etat = |d: Denree| match w.penurie(l, d) { Some(e) => format!("{} : plus rien, {}", d.nom(), self.lien_evt(e)), None => format!("{} : {} mois", d.nom(), w.avance(l, d) / 10) };
            let _ = writeln!(o, "Dans les remises. {}.{}{}\n", majuscule(&Denree::MATIERES.map(etat).join(" ; ")), if q.matiere.outils < 60 { " Les outils sont usés, et la moisson s'en ressent." } else { "" },
                q.matiere.arret.map_or(String::new(), |a| format!(" On n'y tire plus {} : {}.", match Denree::de(q.terrain) { Denree::Fourrures => "de fourrures".into(), d => format!("de {}", d.nom()) }, self.lien_evt(a.1))));
        }
        let us: Vec<String> = crate::modele::Usance::TOUTES.into_iter().filter(|&u| w.coutume(l, u) != 0).map(|u| format!("{}{}", u.dit(w.coutume(l, u)), w.origine_de_la_coutume(l, u).map_or(String::new(), |e| format!(" ({})", self.lien_evt(e))))).collect();
        if !us.is_empty() { let _ = writeln!(o, "Les usages. {}.\n", majuscule(&us.join(" ; "))); }
        if let Some(k) = w.port(l) {
            let bord = |k: Option<usize>, autre: &str| k.and_then(|k| w.fleuve.get(k)).map_or(autre.to_string(), |&v| format!("[[{}]]", w.lieux[v].nom));
            let _ = writeln!(o, "Au bord du fleuve, entre {} et {}.{}{}\n", bord(k.checked_sub(1), "les montagnes"), bord(Some(k + 1), "la mer"),
                w.passeur_de(l).map_or(String::new(), |p| format!(" Passeur : {}.", self.p(p))), w.peage_de(l).map_or(String::new(), |k| format!(" Une chaîne barre l'eau depuis l'an {}.", an(w.evts[k.evt].date))));
        }
        let su: Vec<String> = w.nouvelles_ici(l).into_iter().take(6).map(|(n, r)| {
            let (mois, dit) = (r.date - w.evts[n.evt].date, self.texte(&w.telle_qu_on_la_dit(n.evt, r.dite), false));
            format!("- {}, {} mois après : {}{}", date_txt(r.date), mois, self.lien_evt(n.evt), if r.dite == Dite::Vraie { String::new() } else { format!(". Ici, on dit : « {dit} »") })
        }).collect();
        if !su.is_empty() { let _ = writeln!(o, "Ce qu'on a appris d'ailleurs :\n\n{}\n", su.join("\n")); }
        let _ = writeln!(o, "Voisins : {}\n", q.voisins.iter().map(|&v| format!("[[{}]]", w.lieux[v].nom)).collect::<Vec<_>>().join(", "));
        if let (Some(h), Some(t)) = (&q.hameau, &q.tenure) {
            let batis: Vec<String> = crate::modele::Edifice::TOUS.iter().map(|&e| (h.compte(e), e)).filter(|x| x.0 > 0).map(|(n, e)| if n == 1 { e.nom().to_string() } else { format!("{n} {}s", e.nom().split_once(' ').unwrap().1) }).collect();
            let _ = writeln!(o, "Un hameau, au bord de la route entre [[{}]] et [[{}]]. {} : {}. On y a bâti {}.{}{}\n", w.lieux[h.entre.0].nom, w.lieux[h.entre.1].nom, if w.vivant(t.maitre) { "À sa tête" } else { "Le dernier à l'avoir tenu" }, self.p(t.maitre), batis.join(", "),
                self.garde(t), if t.repousses >= 2 { " Il ne doit plus rien à personne." } else if t.insoumis.is_some() { " Il refuse de payer l'impôt." } else { "" });
        } else if let Some(t) = &q.tenure {
            let _ = writeln!(o, "Seigneur du lieu : {}, {}. L'impôt prend {} pièces sur cent.{}{}\n", self.p(t.maitre), self.lien_evt(t.origine), t.taille, self.garde(t), if t.repousses >= 2 { " La maison a renoncé." } else if t.insoumis.is_some() { " La maison n'en touche rien." } else { "" });
        }
        for r in w.ruines.iter().enumerate().filter(|(_, r)| r.entre.0 == l || r.entre.1 == l) {
            let (n, r) = r;
            let vers = if r.entre.0 == l { r.entre.1 } else { r.entre.0 };
            let _ = writeln!(o, "À l'écart de la route {} : {} ({}).{}\n", self.texte(&format!("{{dl:{vers}}}"), true), self.texte(&w.nom_de_ruine(n), true), self.lien_evt(r.evt), match r.vide { Some((d, _)) => format!(" On l'a vidé en {}.", an(d)), None => String::new() });
        }
        for t in w.trouvailles.iter().filter(|t| w.plus_proche(t.ou) == l) { let _ = writeln!(o, "Loin des routes : {}, que {} a trouvé{} ({}).\n", t.nom, self.p(t.par), match t.quoi { Merveille::Pierres => "es", Merveille::Arbre => "", _ => "e" }, self.lien_evt(t.evt)); }
        for x in w.perdus.iter().filter(|x| x.trouve.is_none() && w.personnes[x.qui].lieu == l) { let _ = writeln!(o, "On attend toujours {} ({}).\n", self.p(x.qui), self.lien_evt(x.evt)); }
        for (n, f) in w.friches.iter().enumerate().filter(|(_, f)| f.entre.0 == l || f.entre.1 == l) {
            let vers = if f.entre.0 == l { f.entre.1 } else { f.entre.0 };
            let _ = writeln!(o, "Sur la route {} : {} ({}). Rien n'y pousse.\n", self.texte(&format!("{{dl:{vers}}}"), true), self.texte(&w.nom_de_friche(n), true), self.lien_evt(f.evt));
        }
        if let Some(e) = q.hameau.as_ref().and_then(|h| h.desert) { let _ = writeln!(o, "Il n'y a plus personne, depuis {}.\n", an(w.evts[e].date)); }
        let v = &q.visage;
        let champs = |n: usize| if n > 1 { format!("{n} champs") } else { "un champ".into() };
        let mut change: Vec<String> = vec![];
        if let Some(e) = v.bourg { change.push(format!("un bourg ({})", self.lien_evt(e))); }
        match v.murs { Some(m) if m.pans == crate::sim::pays::PANS => change.push(format!("des murs tout autour ({})", self.lien_evt(m.evt))), Some(m) => change.push(format!("des murs sur {} côté{} ({})", m.pans, if m.pans > 1 { "s" } else { "" }, self.lien_evt(m.evt))), None => {} }
        if let Some(e) = v.pont { change.push(format!("un pont de pierre ({})", self.lien_evt(e))); }
        if let Some(&e) = v.defriches.last() { change.push(format!("{} pris sur les arbres, le dernier en {}", champs(v.defriches.len()), an(w.evts[e].date))); }
        if let Some(&e) = v.ronces.last() { change.push(format!("{} aux ronces ({})", champs(v.ronces.len()), self.lien_evt(e))); }
        if !change.is_empty() { let _ = writeln!(o, "Ce que les années en ont fait : {}.\n", change.join(", ")); }
        if !q.ouvrages.is_empty() { let _ = writeln!(o, "On y voit {}.\n", q.ouvrages.iter().map(|&i| crate::sim::projets::OUVRAGES[i].0).collect::<Vec<_>>().join(", ")); }
        o.push_str("## Visages\n\n");
        for &p in w.vivants.iter().filter(|&&p| w.personnes[p].lieu == l && w.age(p) >= 14) { let _ = writeln!(o, "- {}, {}", self.p(p), self.metier(p)); }
        o.push_str("\n## Histoire\n\n");
        for &e in q.evts.iter().filter(|&&e| w.evts[e].poids >= 28) { let _ = writeln!(o, "- **{}** : {}", an(w.evts[e].date), self.lien_evt(e)); }
        o
    }

    fn bloc_rumeur(&self, c: Cid) -> String {
        let w = self.w;
        let r = &w.rumeurs[c];
        let ceux = &self.index().croyants[c];
        let mut l: Vec<(Pid, &Croyance)> = ceux.iter().map(|&p| (p, &w.personnes[p].croyances[&c])).collect();
        let mut o = format!("## {}\n\nEntendue pour la première fois en {}. ^r{c}\n", self.sujet(c), date_txt(r.date));
        l.sort_by_key(|x| (x.1.date, x.0));
        o.push_str("\n### Son chemin\n\n");
        let _ = writeln!(o, "{} croyant{}.", l.len(), if l.len() > 1 { "s" } else { "" });
        for (p, k) in l.iter().take(60) {
            let _ = writeln!(o, "- **{}** : {}{}", an(k.date), self.p(*p), k.source.map(|s| format!(", par {}", self.p(s))).unwrap_or_default());
        }
        let _ = writeln!(o, "\n> [!danger]- La vérité\n> {} Origine : {}.\n>\n> Source : {}", if r.vraie { "C'est vrai." } else { "**C'est faux.**" }, self.texte(&r.origine, true), self.lien_evt(r.evt));
        o
    }

    fn page_recueil_txt(&self, nom: &str, pids: &[Pid]) -> String {
        let mut o = format!("---\ntype: recueil\n---\n# {nom}\n\n");
        for &p in pids {
            o.push_str(&self.page_personne(p));
            o.push('\n');
        }
        o
    }

    fn page_rumeurs_txt(&self, nom: &str, cids: &[Cid]) -> String {
        let mut o = format!("---\ntype: rumeurs\n---\n# {nom}\n\n");
        for &c in cids {
            o.push_str(&self.bloc_rumeur(c));
            o.push('\n');
        }
        o
    }

    /// Les grandes histoires : les chaînes de causes les plus riches, repérées après coup.
    pub fn recits(&self, n: usize) -> Vec<Vec<Eid>> {
        const LONG: usize = 9;
        let w = self.w;
        let val = |e: Eid| {
            let v = &w.evts[e];
            let b = match v.genre {
                Genre::Trahison => 62, Genre::Folie => 58, Genre::Meurtre => 52, Genre::Complot | Genre::Revelation => 46, Genre::Magie | Genre::Duel => 42,
                Genre::Eveil | Genre::Succession | Genre::Anoblissement => 34,
                Genre::Renom => 30,
                Genre::Age => 22,
                Genre::Betes => 26,
                Genre::Coutume => 30,
                Genre::Fleuve => 24,
                Genre::Ennemi | Genre::Enquete => 42,
                Genre::Mine => 36,
                Genre::Voyage => 26,
                Genre::Jeu => 30,
                Genre::Mer => 42,
                Genre::Guilde => 36,
                Genre::Siege => 48,
                Genre::Foire => 14,
                Genre::Enfance => 12,
                Genre::Friche => 30,
                Genre::Ruine => 32,
                Genre::Relique => 36,
                Genre::Compagnie => 30,
                Genre::Amitie | Genre::Rivalite | Genre::Projet => 40,
                Genre::Rumeur | Genre::Proces | Genre::Affront | Genre::Amour | Genre::Revolte => 32,
                Genre::Guerre | Genre::Paix | Genre::Chantage | Genre::Reconciliation | Genre::Fiancailles => 24, _ => 8,
            };
            b + v.poids / 2
        };
        let mut best: Vec<Vec<(i32, Option<Eid>)>> = Vec::with_capacity(w.evts.len());
        for e in 0..w.evts.len() {
            let mut v = vec![(val(e), None)];
            for k in 1..LONG {
                let mut m = (i32::MIN, None);
                for &c in &w.evts[e].causes {
                    let Some(&(s, _)) = best[c].get(k - 1) else { continue };
                    if s == i32::MIN { continue; }
                    let ecart = (an(w.evts[e].date) - an(w.evts[c].date)).min(30);
                    let (ge, gc) = (w.evts[e].genre, w.evts[c].genre);
                    let meme = if ge == gc { -30 } else if ge == Genre::Proces && gc == Genre::Complot { -25 } else { 0 };
                    let s = s + val(e) + ecart + meme;
                    if s > m.0 { m = (s, Some(c)); }
                }
                v.push(m);
            }
            best.push(v);
        }
        let mut fins: Vec<(i32, Eid, usize)> = (0..w.evts.len()).flat_map(|e| (3..LONG).map(move |k| (e, k)))
            .filter(|&(e, k)| best[e][k].0 > 0).map(|(e, k)| (best[e][k].0, e, k)).collect();
        fins.sort_unstable_by(|a, b| b.cmp(a));
        let mut pris: BTreeSet<Eid> = BTreeSet::new();
        let mut out = vec![];
        if n == 0 { return out; }
        for (_, e, k) in fins {
            let mut ch = vec![e];
            let (mut x, mut j) = (e, k);
            while let Some(c) = best[x][j].1 { ch.push(c); x = c; j -= 1; }
            ch.reverse();
            if ch.iter().filter(|x| pris.contains(x)).count() > 1 { continue; }
            pris.extend(&ch);
            out.push(ch);
            if out.len() == n { break; }
        }
        out
    }

    /// Un titre par récit, tiré de son épisode le plus marquant, sans répéter la même formule.
    pub fn titres(&self, rs: &[Vec<Eid>]) -> Vec<String> {
        let mut vus = BTreeSet::new();
        let mut genres: Vec<Genre> = vec![];
        rs.iter().enumerate().map(|(i, r)| {
            let f = r.iter().copied().filter(|e| !vus.contains(e)).max_by_key(|&e| {
                let v = &self.w.evts[e];
                (v.poids - 9 * genres.iter().filter(|&&g| g == v.genre).count() as i32, e)
            }).unwrap_or(r[0]);
            genres.push(self.w.evts[f].genre);
            vus.insert(f);
            let v = &self.w.evts[f];
            let qui = |role: Role| v.acteurs.iter().find(|a| a.0 == role).map(|a| a.1);
            let l = v.lieu;
            let t = match (v.genre, qui(Role::Acteur), qui(Role::Victime)) {
                (Genre::Meurtre, Some(a), Some(b)) => [format!("Qui a tué {{p:{b}}} ?"), format!("Le sang {{dp:{b}}}"), format!("Ce que {{p:{a}}} a fait"), format!("La place vide {{dp:{b}}}")][i % 4].clone(),
                (Genre::Succession, Some(a), Some(b)) => [format!("L'anneau {{dp:{b}}}"), format!("{{p:{a}}} s'assied"), format!("L'héritage {{dp:{b}}}")][i % 3].clone(),
                (Genre::Trahison, Some(a), _) => [format!("Le serment {{dp:{a}}}"), format!("La bannière retournée {{dp:{a}}}")][i % 2].clone(),
                (Genre::Paix, Some(a), _) if v.poids > 80 => format!("Le trône pour {{p:{a}}}"),
                (Genre::Bataille, ..) => format!("La boue {{dl:{l}}}"),
                (Genre::Folie, Some(a), _) => format!("Le feu dans les mains {{dp:{a}}}"),
                (Genre::Magie, Some(a), _) => format!("Ce que la magie prend à {{p:{a}}}"),
                (Genre::Guerre, ..) => format!("Un mois de mars {}", an(v.date)),
                _ => v.titre.clone(),
            };
            majuscule(&self.texte(&t, false))
        }).collect()
    }

    /// Ceux qui reviennent dans le récit : leur nom, leurs passages, et la date du premier.
    fn visages(&self, r: &[Eid]) -> Vec<(Pid, usize, Date)> {
        let w = self.w;
        let mut n: BTreeMap<Pid, (usize, Date)> = BTreeMap::new();
        for &e in r { for &(_, p) in &w.evts[e].acteurs { n.entry(p).or_insert((0, w.evts[e].date)).0 += 1; } }
        let mut v: Vec<(usize, Pid, Date)> = n.into_iter().map(|(p, (k, d))| (k, p, d)).filter(|x| x.0 >= 2).collect();
        v.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1));
        v.into_iter().take(6).map(|(k, p, d)| (p, k, d)).collect()
    }

    /// Les visages d'un récit : qui ils sont, et combien de fois ils y passent.
    fn distribution(&self, r: &[Eid], liens: bool) -> String {
        let w = self.w;
        let mut o = String::new();
        for (p, _, d) in self.visages(r) {
            let q = &w.personnes[p];
            let age = (d - q.naissance) / 12;
            let quoi = match q.maison { Some(m) => format!("des {}", self.texte(&format!("{{m:{m}}}"), liens)), None => self.metier(p).into() };
            let c = self.caractere(p);
            let _ = writeln!(o, "- **{}**, {age} ans, {quoi}. {c}", self.texte(&format!("{{p:{p}}}"), liens));
        }
        o
    }

    pub fn recit_txt(&self, r: &[Eid], liens: bool) -> String {
        let w = self.w;
        let d = self.distribution(r, liens);
        let mut o = if d.is_empty() { String::new() } else { format!("{d}\n") };
        let mut avant: Option<Date> = None;
        for &e in r {
            let v = &w.evts[e];
            let saut = avant.map(|a| (v.date - a) / 12).filter(|&x| x >= 2).map(|x| if x >= 25 { format!(", une génération plus tard ({x} ans)") } else { format!(", {x} ans plus tard") }).unwrap_or_default();
            let t = if liens { self.lien_evt(e) } else { self.titre(e) };
            let _ = writeln!(o, "### {}{saut} — {t}\n\n{}\n", majuscule(&date_txt(v.date)), self.texte(&v.texte, liens));
            avant = Some(v.date);
        }
        o
    }

    /// Toute l'histoire en un regard : ce qui s'est passé, siècle après siècle, et qui tient le pays à la fin.
    pub fn bilan_console(&self, t: &Terminal) -> Vec<String> {
        let w = self.w;
        let (Some(debut), Some(fin)) = (w.evts.first().map(|e| an(e.date)), w.evts.last().map(|e| an(e.date))) else { return vec![] };
        let large = t.largeur().saturating_sub(4);
        // Le nom, la courbe, le compte. Trop étroit, on se passe de courbe.
        let noms = Famille::TOUTES.iter().map(|f| f.nom().chars().count()).max().unwrap_or(0) + 3;
        let cases = large.saturating_sub(noms + 8).min((fin - debut + 1).max(1) as usize);
        let mut o = vec![];
        let mut comptes = [[0usize; 96]; 6];
        for e in &w.evts {
            let k = Famille::TOUTES.iter().position(|&f| f == Terminal::famille(e.genre)).unwrap();
            comptes[k][((an(e.date) - debut).max(0) as usize * cases.max(1) / (fin - debut + 1).max(1) as usize).min(95)] += 1;
        }
        let ligne = |nom: String, dessin: String, n: usize| { let vide = noms.saturating_sub(largeur_visible(&nom)); format!("{nom}{}{dessin} {}", " ".repeat(vide), t.titre(&format!("{n:>6}"))) };
        for (k, &f) in Famille::TOUTES.iter().enumerate() {
            o.push(ligne(format!("{} {}", t.marque_famille(f), f.nom()), if cases < 10 { String::new() } else { t.courbe(&comptes[k][..cases], f) }, comptes[k].iter().sum()));
        }
        if cases >= 10 { let (a, z) = (debut.to_string(), fin.to_string()); o.push(format!("{}{}", " ".repeat(noms), t.discret(&format!("{a}{}{z}", " ".repeat(cases.saturating_sub(a.len() + z.len())))))); }
        let mut maisons: Vec<(usize, Mid)> = (0..w.maisons.len()).filter(|&m| w.active(m)).map(|m| (w.lieux.iter().filter(|l| l.proprietaire == m).count(), m)).filter(|x| x.0 > 0).collect();
        maisons.sort_by_key(|&(n, m)| (std::cmp::Reverse(n), m));
        o.extend([String::new(), t.accent(&format!("Qui tient le pays en {fin}, en lieux"))]);
        let max = maisons.first().map_or(1, |x| x.0);
        for &(n, m) in maisons.iter().take(5) {
            let nom: String = w.nom_maison(m).chars().take(noms - 2).collect();
            let long = (large.saturating_sub(noms + 8).min(40) * n / max).max(1);
            let vide = noms.saturating_sub(nom.chars().count());
            o.push(format!("{}{}{} {n}", t.maison(&nom), " ".repeat(vide), t.barre(1.0, long)));
        }
        if maisons.len() > 5 { o.push(t.discret_italique(&format!("et {} autres maisons", maisons.len() - 5))); }
        o
    }

    /// Le même récit, mis en page pour le terminal : couleurs, cadres, filets et texte replié.
    pub fn recit_console(&self, r: &[Eid], titre: &str, numero: usize, terminal: &Terminal) -> String {
        if r.is_empty() { return String::new(); }
        let w = self.w;
        let mut o = String::new();
        let (debut, fin) = (w.evts[r[0]].date, w.evts[*r.last().unwrap()].date);
        let episodes = if r.len() > 1 { "épisodes" } else { "épisode" };
        let periode = if an(debut) == an(fin) {
            format!("En {} · {} {episodes}", an(debut), r.len())
        } else {
            format!("De {} à {} · {} {episodes}", date_txt(debut), date_txt(fin), r.len())
        };
        let t = terminal;
        let entete = vec![t.titre(titre), t.discret_italique(&periode)];
        o.push_str(&t.panneau(&format!("{} Récit {numero}", t.symbole()), &entete));
        o.push('\n');
        let visages = self.visages(r);
        if !visages.is_empty() {
            o.push_str(&t.filet("LES VISAGES"));
            o.push('\n');
            for (p, _, d) in visages {
                let q = &w.personnes[p];
                let age = (d - q.naissance) / 12;
                let quoi = match q.maison { Some(m) => format!("des {}", t.maison(w.nom_maison(m))), None => self.metier(p).into() };
                let ligne = format!("{} {}, {}, {}.", t.marque(), t.personne(&w.nom(p)), t.discret(&format!("{age} ans")), quoi);
                o.push_str(&sous(t, &ligne, "  "));
                o.push_str(&sous(t, &t.italique(&self.caractere(p)), "    "));
            }
            o.push('\n');
        }
        let mut avant: Option<Date> = None;
        for &e in r {
            let v = &w.evts[e];
            let saut = avant.map(|a| (v.date - a) / 12).filter(|&x| x >= 2).map(|x| if x >= 25 { format!("une génération plus tard ({x} ans)") } else { format!("{x} ans plus tard") });
            let mut ligne = format!("{} {}", t.marque_genre(v.genre), t.date(&majuscule(&date_txt(v.date))));
            if let Some(s) = saut { ligne.push_str(&format!(" {} {}", t.discret("·"), t.discret_italique(&s))); }
            ligne.push_str(&format!(" {} {}", t.discret("—"), t.titre(&self.titre(e))));
            // Un fil relie les épisodes, jusqu'au dernier.
            let retrait = if Some(&e) == r.last() { "    ".to_string() } else { format!("  {} ", t.fil()) };
            for (i, l) in t.envelopper(&ligne, t.largeur().saturating_sub(4)).iter().enumerate() { let _ = writeln!(o, "{}{l}", if i == 0 { "  " } else { &retrait }); }
            o.push_str(&sous(t, &self.texte_console(&v.texte, t), &retrait));
            let _ = writeln!(o, "{}", retrait.trim_end());
            avant = Some(v.date);
        }
        o
    }

    fn carte(&self) -> String {
        let w = self.w;
        let teintes = couleurs(w);
        let xx = w.lieux.iter().map(|l| l.x).max().unwrap() + 90;
        let y0 = w.lieux.iter().map(|l| l.y).max().unwrap() + 80;
        let mut y = y0;
        let mut o = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 XX YY\" font-family=\"Georgia, serif\"><rect width=\"XX\" height=\"YY\" fill=\"#efe6d2\"/>");
        let trace: Vec<String> = w.trace_du_fleuve().iter().map(|(x, y)| format!("{x},{y}")).collect();
        let _ = write!(o, "<polyline points=\"{}\" fill=\"none\" stroke=\"#8fb3c4\" stroke-width=\"9\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>", trace.join(" "));
        for (i, l) in w.lieux.iter().enumerate() {
            for &v in &l.voisins { if v > i { let _ = write!(o, "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#b9a988\" stroke-width=\"2\" stroke-dasharray=\"5 5\"/>", l.x, l.y, w.lieux[v].x, w.lieux[v].y); } }
        }
        for (i, l) in w.lieux.iter().enumerate() {
            let m = &w.maisons[l.proprietaire];
            let s = m.siege == i;
            let r = if s { 19 } else { 11 };
            let _ = write!(o, "<circle cx=\"{}\" cy=\"{}\" r=\"{r}\" fill=\"{}\" stroke=\"#2b2118\" stroke-width=\"{}\"/>", l.x, l.y, teintes[l.proprietaire], if s { 3 } else { 1 });
            let _ = write!(o, "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"16\" fill=\"#2b2118\">{}</text>", l.x, l.y + r + 17, l.nom);
        }
        let mut x = 30;
        for m in (0..w.maisons.len()).filter(|&m| w.active(m)) {
            let n = format!("{}{}", w.nom_maison(m), if m == w.trone { " (Haut-Siège)" } else { "" });
            let _ = write!(o, "<circle cx=\"{}\" cy=\"{}\" r=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" font-size=\"16\" fill=\"#2b2118\">{n}</text>", x, y, teintes[m], x + 14, y + 6);
            x += 48 + n.chars().count() as i32 * 8;
            if x > xx - 180 { x = 30; y += 30; }
        }
        (o + "</svg>\n").replace("XX", &xx.to_string()).replace("YY", &(y + 30).to_string())
    }

    /// Écrit tout le monde d'un coup dans un dossier neuf.
    pub fn ecrire(&self, dossier: &Path) -> io::Result<usize> {
        let mut pages = self.pages();
        pages.insert(".obsidian/graph.json".into(), graphe());
        for (chemin, t) in &pages {
            let f = dossier.join(chemin);
            fs::create_dir_all(f.parent().unwrap())?;
            fs::write(f, t)?;
        }
        Ok(pages.len())
    }

    /// Toutes les pages, chemin et contenu, telles que le monde les raconte à cet instant.
    pub fn pages(&self) -> Pages {
        let w = self.w;
        let mut pages = Pages::new();
        let mut poser = |chemin: String, t: String| { pages.insert(chemin, t); };
        let ix = self.index();
        for m in 0..w.maisons.len() {
            poser(format!("maisons/{}/{}.md", w.nom_maison(m), self.page_maison(m)), self.page_maison_txt(m));
        }
        for (nom, pids) in &ix.livres {
            poser(format!("recueils/{nom}.md"), self.page_recueil_txt(nom, pids));
        }
        for (l, lieu) in w.lieux.iter().enumerate() { poser(format!("lieux/{}.md", lieu.nom), self.page_lieu(l)); }
        poser("Reliques.md".into(), self.page_reliques());
        poser("Chansons.md".into(), self.page_chansons());
        poser("Destins.md".into(), self.page_destins());
        poser("lieux/carte.svg".into(), self.carte());
        for (nom, cids) in &ix.rumeurs {
            poser(format!("rumeurs/{nom}.md"), self.page_rumeurs_txt(nom, cids));
        }
        let mut annees: BTreeMap<i32, Vec<Eid>> = BTreeMap::new();
        for (e, ev) in w.evts.iter().enumerate() {
            annees.entry(an(ev.date)).or_default().push(e);
        }
        for (a, v) in &annees {
            let mut t = format!("---\ntype: annales\nan: {a}\n---\n# L'an {a}\n\n");
            for &e in v {
                let ev = &w.evts[e];
                if ev.poids >= SEUIL_PAGE {
                    let _ = writeln!(t, "### {}\n\n*{}, {}* ^e{e}\n\n{}\n", self.titre(e), majuscule(&date_txt(ev.date)), self.texte(&format!("{{l:{}}}", ev.lieu), true), self.texte(&ev.texte, true));
                    t.push_str(&self.details_evt(e));
                    t.push('\n');
                } else {
                    let _ = write!(t, "- *{}* : {}", date_txt(ev.date), self.texte(&ev.texte, true));
                    let _ = writeln!(t, " ^e{e}\n");
                }
            }
            poser(format!("evenements/{a}/{a} Annales.md"), t);
        }
        let recits = self.recits(15);
        let titres = self.titres(&recits);
        let mut idx = String::new();
        for (i, r) in recits.iter().enumerate() {
            let t = nom_fichier(&format!("Récit {:02} - {}", i + 1, titres[i]));
            let (a, b) = (an(w.evts[r[0]].date), an(w.evts[*r.last().unwrap()].date));
            let _ = writeln!(idx, "{}. [[{t}|{}]] ({a} – {b})", i + 1, titres[i]);
            poser(format!("recits/{t}.md"), format!("---\ntype: récit\n---\n# {}\n\n*De {a} à {b}. Chaque épisode est une conséquence du précédent.*\n\n{}", titres[i], self.recit_txt(r, true)));
        }
        poser("Accueil.md".into(), self.accueil(&idx));
        pages
    }

    /// Les derniers événements marquants, le plus récent en tête : la page à garder ouverte en mode vivant.
    pub fn en_direct(&self) -> String {
        let w = self.w;
        let mut o = format!("# En direct\n\n**{}** · {} vivants · [[Accueil]] · [[{} Annales|les annales de l'année]]\n", majuscule(&date_txt(w.date)), w.vivants.len(), an(w.date));
        let mut avant = None;
        for e in (0..w.evts.len()).rev().filter(|&e| w.evts[e].poids >= SEUIL_PAGE).take(25) {
            let v = &w.evts[e];
            if avant != Some(v.date) { let _ = writeln!(o, "\n## {}", majuscule(&date_txt(v.date))); }
            avant = Some(v.date);
            let _ = writeln!(o, "\n**{}**\n\n{}", self.lien_evt(e), self.texte(&v.texte, true));
            if let Some(&c) = v.causes.iter().max_by_key(|&&c| (w.evts[c].poids, c)) {
                let _ = writeln!(o, "\n*Pourquoi : {} ({})*", self.lien_evt(c), an(w.evts[c].date));
            }
        }
        o
    }

    fn accueil(&self, recits: &str) -> String {
        let w = self.w;
        let c = |g: Genre| w.evts.iter().filter(|e| e.genre == g).count();
        let mut o = format!("# Chronique du monde n° {}\n\nDe l'an {AN_DEBUT} à l'an {}. {} personnes suivies, {} vivantes, {} événements.\n\n![[carte.svg]]\n\n## Les grandes histoires\n\nLe programme les a repérées tout seul, en remontant les causes.\n\n{recits}\n## Les maisons aujourd'hui\n\n",
            w.cfg.graine, an(w.date), w.personnes.len(), w.vivants.len(), w.evts.len());
        for m in (0..w.maisons.len()).filter(|&m| w.active(m)) {
            let d = w.decideur(m).map(|d| self.p(d)).unwrap_or_default();
            let _ = writeln!(o, "- [[{}|{}]] : {} terre{}, menée par {d}{}", self.page_maison(m), w.nom_maison(m), w.terres(m).len(), if w.terres(m).len() > 1 { "s" } else { "" }, if m == w.trone { ", **tient le Haut-Siège**" } else { "" });
        }
        let mortes: Vec<String> = (0..w.maisons.len()).filter(|&m| !w.active(m)).map(|m| format!("[[{}|{}]]", self.page_maison(m), w.nom_maison(m))).collect();
        if !mortes.is_empty() { let _ = writeln!(o, "\nÉteintes : {}", mortes.join(", ")); }
        let faux = w.rumeurs.iter().filter(|r| !r.vraie).count();
        let _ = writeln!(
            o,
            "\n## En chiffres\n\n- {} guerres, {} batailles, {} trahisons\n- {} meurtres, {} duels, {} procès\n- {} fiançailles arrangées, {} encore en cours\n- {} éveils du don\n- {} rumeurs, dont {faux} fausses\n",
            c(Genre::Guerre),
            c(Genre::Bataille),
            c(Genre::Trahison),
            c(Genre::Meurtre),
            c(Genre::Duel),
            c(Genre::Proces),
            w.evts.iter().filter(|e| e.genre == Genre::Fiancailles && e.titre.starts_with("Fian")).count(),
            w.promesses.len(),
            c(Genre::Eveil),
            w.rumeurs.len()
        );
        if !w.epoques.is_empty() {
            o.push_str("## Les époques\n\n");
            for x in &w.epoques {
                let fin = x.fin.map_or("aujourd'hui".into(), |f| an(f.0).to_string());
                let _ = writeln!(o, "- **{} – {fin}** : {}, {}", an(x.depuis), self.lien_evt(x.evt), if x.fin.is_none() { x.air.trait_() } else { x.air.jadis() });
            }
            o.push('\n');
        }
        o.push_str("[[Destins|Ceux qui portent le plus lourd en ce moment]] · [[Reliques]] · [[Chansons]]\n\n");
        if !w.projets.is_empty() {
            o.push_str("## Projets en cours\n\n");
            for k in &w.projets { let _ = writeln!(o, "- {} : {}", self.p(k.qui), self.projet(k).replacen("**Projet** : ", "", 1)); }
            o.push('\n');
        }
        let jures: Vec<&Jure> = w.jures.iter().filter(|j| w.vivant(j.qui)).collect();
        if !jures.is_empty() {
            o.push_str("## Ce qu'ils se sont juré\n\n");
            for j in jures { let _ = writeln!(o, "- {} : {}", self.p(j.qui), self.serment(j).replacen("**Serment** : ", "", 1)); }
            o.push('\n');
        }
        o.push_str("## Comment lire\n\nSur chaque événement, « Pourquoi » remonte aux causes et « Ce qui en a découlé » descend vers les suites. Sur chaque personne, les encadrés rouges repliés contiennent ce que les autres ignorent.\n");
        o
    }
}

/// Replie un texte sous un retrait, ligne par ligne.
fn sous(t: &Terminal, texte: &str, retrait: &str) -> String {
    let largeur = t.largeur().saturating_sub(largeur_visible(retrait)).max(1);
    let mut o = String::new();
    for l in t.envelopper(texte, largeur) { o.push_str(retrait); o.push_str(&l); o.push('\n'); }
    o
}

/// La couleur de chaque maison, la même sur toutes les cartes. Une maison prend la teinte la moins portée
/// par celles qui vivent en même temps qu'elle, et la garde. Au-delà de douze, on éclaircit ou on fonce.
pub fn couleurs(w: &Monde) -> Vec<String> {
    const TEINTES: [[u8; 3]; 12] = [
        [0xc8, 0x55, 0x3d], [0x3f, 0x7c, 0xac], [0xd9, 0xa4, 0x41], [0x5a, 0x93, 0x67], [0x8e, 0x6b, 0xbf], [0xd1, 0x7a, 0x9f],
        [0x4b, 0xb3, 0xb0], [0xa3, 0xb1, 0x4b], [0xb0, 0x74, 0x4a], [0x8a, 0x9b, 0xb0], [0xe0, 0x8a, 0x3c], [0x6f, 0x6f, 0xd0],
    ];
    let mut choix: Vec<usize> = vec![];
    w.maisons.iter().enumerate().map(|(i, m)| {
        let mut pris = [0; TEINTES.len()];
        for j in 0..i { if w.maisons[j].eteinte.is_none_or(|f| f > m.fondee) { pris[choix[j]] += 1; } }
        let k = (0..TEINTES.len()).min_by_key(|&k| pris[k]).unwrap();
        choix.push(k);
        let nuance = [0, 22, -22, 40, -38][pris[k] % 5];
        let [r, v, b] = TEINTES[k].map(|c| { let c = c as i32; c + (if nuance > 0 { 255 - c } else { c }) * nuance / 100 });
        format!("#{r:02x}{v:02x}{b:02x}")
    }).collect()
}

/// Couleurs du graphe Obsidian : un réglage de départ, que le lecteur peut ensuite changer.
pub fn graphe() -> String {
    let g = [("path:maisons", 0xB56576), ("path:recueils", 0x8D99AE), ("path:evenements", 0xE09F3E), ("path:rumeurs", 0x9B5DE5), ("path:lieux", 0x4F772D), ("path:recits", 0xD62828)]
        .iter().map(|(q, c)| format!("{{\"query\":\"{q}\",\"color\":{{\"a\":1,\"rgb\":{c}}}}}")).collect::<Vec<_>>().join(",");
    format!("{{\"showOrphans\":false,\"colorGroups\":[{g}]}}")
}
