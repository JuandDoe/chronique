//! La chronique : un dossier markdown à ouvrir dans Obsidian.

use crate::modele::*;
use crate::terminal::Terminal;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

/// En dessous de ce poids, un événement vit dans les annales de l'année plutôt que dans sa propre page.
const SEUIL_PAGE: i32 = 20;

/// Chemin relatif au dossier du monde, et contenu.
pub type Pages = BTreeMap<String, String>;

/// Ce qui transforme les jetons d'un texte en noms, avec ou sans liens.
pub struct Plume<'a> {
    w: &'a Monde,
    index: std::cell::OnceCell<Index>,
}

/// Le nom des pages et les suites de chaque événement. Relire toute la chronique coûte cher : on ne le fait que si un lien en a besoin.
struct Index { p: Vec<String>, e: Vec<Option<String>>, suites: Vec<Vec<Eid>> }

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

fn article(nom: &str, prep: &str) -> (String, String) {
    // Rend la préposition et le nom à lier : ("aux ", "Tourbières").
    let (contracte, simple) = if prep == "à" { ("aux ", "à ") } else { ("des ", "de ") };
    if let Some(r) = nom.strip_prefix("Les ") { return (contracte.into(), r.into()); }
    if let Some(r) = nom.strip_prefix("La ") { return (format!("{simple}la "), r.into()); }
    if prep == "à" { return (simple.into(), nom.into()); }
    let d = de(nom);
    (d[..d.len() - nom.len()].into(), nom.into())
}

impl<'a> Plume<'a> {
    pub fn new(w: &'a Monde) -> Self { Plume { w, index: std::cell::OnceCell::new() } }
    fn index(&self) -> &Index { self.index.get_or_init(|| self.indexer()) }
    fn indexer(&self) -> Index {
        let w = self.w;
        let mut vus = HashSet::new();
        let mut unique = |base: String| {
            let mut n = base.clone();
            let mut i = 2;
            // Windows et macOS confondent majuscules et minuscules.
            while !vus.insert(n.to_lowercase()) { n = format!("{base} ({i})"); i += 1; }
            n
        };
        for l in &w.lieux { unique(l.nom.clone()); }
        for m in 0..w.maisons.len() { unique(format!("Maison {}", w.nom_maison(m))); }
        let p: Vec<String> = (0..w.personnes.len()).map(|p| unique(format!("{} {}", w.nom(p), an(w.personnes[p].naissance)))).collect();
        let mut suites = vec![vec![]; w.evts.len()];
        let pages_e: Vec<Option<String>> = (0..w.evts.len()).map(|e| {
            (w.evts[e].poids >= SEUIL_PAGE).then(|| unique(nom_fichier(&format!("{} {}", an(w.evts[e].date), majuscule(&self.texte(&w.evts[e].titre, false))))))
        }).collect();
        for (i, e) in w.evts.iter().enumerate() {
            for &c in &e.causes { suites[c].push(i); }
        }
        Index { p, e: pages_e, suites }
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
                    let debut = o.is_empty() || o.ends_with(". ");
                    match nom.split_once(' ').filter(|x| !debut && (x.0 == "Les" || x.0 == "La")) {
                        Some((a, r)) => { o.push_str(&a.to_lowercase()); o.push(' '); o.push_str(&rendre(SorteNom::Lieu, n, r)); }
                        None => o.push_str(&rendre(SorteNom::Lieu, n, nom)),
                    }
                }
                "al" | "dl" => {
                    let (mut a, nom) = article(&self.w.lieux[n].nom, if k == "al" { "à" } else { "de" });
                    if o.is_empty() || o.ends_with(". ") { a = majuscule(&a); }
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

    pub fn titre(&self, e: Eid) -> String { majuscule(&self.texte(&self.w.evts[e].titre, false)) }

    fn lien_evt(&self, e: Eid) -> String {
        let t = self.titre(e);
        match &self.index().e[e] {
            Some(p) => format!("[[{p}|{t}]]"),
            None => format!("[[{} Annales#^e{e}|{t}]]", an(self.w.evts[e].date)),
        }
    }
    fn p(&self, p: Pid) -> String { self.texte(&format!("{{p:{p}}}"), true) }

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

    fn sujet(&self, c: Cid) -> String {
        let r = &self.w.rumeurs[c];
        let t = match r.sujet {
            Sujet::Meurtre { tueur, victime } => format!("{{p:{tueur}}} a tué {{p:{victime}}}"),
            Sujet::Batard { enfant, pere } => format!("{{p:{enfant}}} serait l'enfant {{dp:{pere}}}"),
            Sujet::Mage { qui } => format!("{{p:{qui}}} porterait le don"),
        };
        self.texte(&t, true)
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
        let mut o = String::from("---\ntype: personnage\n");
        let _ = writeln!(o, "naissance: {}", an(q.naissance));
        if let Some(m) = q.mort { let _ = writeln!(o, "mort: {}", an(m)); }
        let _ = writeln!(o, "vivant: {}\nmétier: {}", q.mort.is_none(), self.metier(p));
        if let Some(m) = q.maison { let _ = writeln!(o, "maison: \"[[{}]]\"", self.page_maison(m)); }
        if q.don != Don::Aucun { o.push_str("don: true\n"); }
        let _ = writeln!(o, "---\n# {}\n", w.nom(p));
        let e = w.e(p);
        let vie = match q.mort {
            Some(m) => format!("{} – {}, {}", an(q.naissance), an(m), self.texte(&q.cause_mort, true)),
            None => format!("né{e} en {}, {} ans en l'an {}", an(q.naissance), w.age(p), an(w.date)),
        };
        if let Some(r) = q.renom { let _ = writeln!(o, "**Dit{e} {}.**\n", r.surnom(w.femme(p))); }
        let _ = writeln!(o, "*{}*\n\n{}\n", majuscule(&format!("{}, {}", self.metier(p), vie)), self.caractere(p));

        let mut etat = vec![];
        for (k, m) in q.membres.iter().enumerate() {
            let nom = MEMBRES_PERDABLES[k];
            match m { Moignon::Entier => {} Moignon::Perdu => etat.push(format!("a perdu {} {nom}", if k < 2 { "le" } else { "la" })), Moignon::Remplace => etat.push(format!("porte {} à la place {} {nom}", if k < 2 { "du fer" } else { "du bois" }, if k < 2 { "du" } else { "de la" })) }
        }
        if q.balafres[0] { etat.push("a une balafre au visage".into()); }
        if q.balafres[1] { etat.push("a une cicatrice en travers du torse".into()); }
        if q.mort.is_none() {
            if w.tremblement(p) > 0 { etat.push("a la main qui tremble".into()); }
            if let Some(k) = w.captif(p).filter(|k| k.mine) { etat.push(format!("creuse, enchaîné{e}, au fond de la mine {}, depuis {}", self.texte(&format!("{{dl:{}}}", k.lieu), true), an(w.evts[k.evt].date))); }
            else if let Some(k) = w.captif(p) { etat.push(format!("est aux mains {} depuis {}", self.texte(&format!("{{dp:{}}}", k.par), true), an(w.evts[k.evt].date))); }
            if let Some(b) = w.bande_de(p) { etat.push(if b.gens[0] == p { "mène une bande dans les bois".into() } else { format!("vit dans les bois avec {}", self.p(b.gens[0])) }); }
            if let Some(c) = w.compagnie_de(p) {
                let e = c.gens.iter().find(|g| g.0 == p).unwrap().1;
                etat.push(if c.gens[0].0 == p {
                    format!("mène une compagnie sur les routes, avec {}", c.gens[1..].iter().map(|g| self.p(g.0)).collect::<Vec<_>>().join(", "))
                } else {
                    format!("{} dans la compagnie {}", e.verbe(), self.texte(&format!("{{dp:{}}}", c.gens[0].0), true))
                });
            }
            if w.prix_de_sa_tete(p) > 0 { etat.push(format!("a sa tête mise à prix, {} pièces d'or", w.prix_de_sa_tete(p))); }
            if let Some((m, _)) = q.serment { etat.push(format!("sert les {}", self.texte(&format!("{{m:{m}}}"), true))); }
            for r in (0..w.reliques.len()).filter(|&r| w.reliques[r].main == Some(p)) { etat.push(format!("{} {}", if q.mort.is_none() { "porte" } else { "est parti avec" }, self.relique(r))); }
            for a in [Betail::Cheval, Betail::Chien].into_iter().filter_map(|x| w.bete_de(p, x)) { etat.push(format!("a {}", w.histoire_d_animal(a))); }
            if q.terres > 0 { etat.push(format!("possède {} champ{}", q.terres, if q.terres > 1 { "s" } else { "" })); }
        }
        if !etat.is_empty() { let _ = writeln!(o, "{}.\n", majuscule(&etat.join(", "))); }

        o.push_str("## Famille\n\n");
        if let Some(m) = q.maison { let _ = writeln!(o, "- Maison : [[{}|{}]]", self.page_maison(m), w.nom_maison(m)); }
        let _ = writeln!(o, "- Vit{} : {}", if q.mort.is_some() { " (dernier lieu)" } else { "" }, self.texte(&format!("{{l:{}}}", q.lieu), true));
        if let Some((l, e)) = q.venu { let _ = writeln!(o, "- A quitté : {}, en {}", self.texte(&format!("{{l:{l}}}"), true), an(w.evts[e].date)); }
        for (t, x) in [("Père", q.pere), ("Mère", q.mere)] { if let Some(x) = x { let _ = writeln!(o, "- {t} : {}", self.p(x)); } }
        if !q.unions.is_empty() { let _ = writeln!(o, "- Union : {}", q.unions.iter().map(|&x| self.p(x)).collect::<Vec<_>>().join(", ")); }
        if let Some(k) = w.promis(p) { let _ = writeln!(o, "- Promis{e} à : {}, depuis {}", self.p(if k.a == p { k.b } else { k.a }), an(w.evts[k.evt].date)); }
        for (nom, ami) in [("Amis", true), ("Rivaux", false)] {
            let v: Vec<String> = q.liens.iter().filter(|k| k.ami == ami).map(|k| self.p(k.avec)).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {nom} : {}", v.join(", ")); }
        }
        for (nom, sien) in [("A juré de retrouver", true), ("Cherché{e} par", false)] {
            let v: Vec<String> = w.ennemis.iter().filter(|k| p == if sien { k.qui } else { k.cible })
                .map(|k| format!("{} ({}) : {}", self.p(if sien { k.cible } else { k.qui }), match k.retours { 0 => "pas encore revu".into(), 1 => "une rencontre".into(), n => format!("{n} rencontres") }, self.lien_evt(k.evt))).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {} : {}", nom.replace("{e}", e), v.join(", ")); }
        }
        for (nom, sien) in [("A appris auprès de", false), ("A formé", true)] {
            let v: Vec<String> = w.ecoles.iter().filter(|k| p == if sien { k.maitre } else { k.eleve }).map(|k| format!("{} ({}, {}{})", self.p(if sien { k.eleve } else { k.maitre }), k.quoi.nom(), an(k.depuis), if k.fache { ", fâchés" } else { "" })).collect();
            if !v.is_empty() { let _ = writeln!(o, "- {nom} : {}", v.join(", ")); }
        }
        if !q.enfants.is_empty() { let _ = writeln!(o, "- Enfants : {}", q.enfants.iter().map(|&x| self.p(x)).collect::<Vec<_>>().join(", ")); }

        // Ce que le monde doit à ceux dont on parle : tout ce qui descend de leurs actes.
        if q.renom.is_some() || q.maison.is_some_and(|m| w.maisons[m].chefs.iter().any(|c| c.0 == p)) {
            let suites = w.suites_de(&[p], q.naissance);
            let mut v: Vec<Eid> = (0..w.evts.len()).filter(|&e| suites[e] && !w.evts[e].acteurs.iter().any(|a| a.1 == p)).collect();
            let n = v.len();
            v.sort_by_key(|&e| (std::cmp::Reverse(w.evts[e].poids), e));
            if n > 0 { let _ = writeln!(o, "- Sans {} : {} n'aurai{}t pas eu lieu, dont {}", if w.femme(p) { "elle" } else { "lui" }, if n > 1 { format!("{n} événements") } else { "un événement".into() }, if n > 1 { "en" } else { "" },
                v.iter().take(3).map(|&e| self.lien_evt(e)).collect::<Vec<_>>().join(", ")); }
        }

        if q.mort.is_none() && w.adulte(p) {
            let b = match q.but {
                But::Pouvoir => "Le pouvoir.".into(), But::Vengeance(x) => format!("Se venger {}.", self.texte(&format!("{{dp:{x}}}"), true)),
                But::Amour(x) => format!("L'amour {}.", self.texte(&format!("{{dp:{x}}}"), true)), But::Devoir => "Faire son devoir.".into(),
                But::Richesse => "S'enrichir.".into(), But::Survie => "Que personne ne découvre son don.".into(),
            };
            let _ = writeln!(o, "\n## Ce qui l'anime\n\n{b}");
            if let Some(k) = w.projet_de(p) { let _ = writeln!(o, "\n{}", self.projet(k)); }
        }
        let mut evts = q.evts.clone();
        evts.sort_unstable();
        evts.dedup();
        if !evts.is_empty() {
            o.push_str("\n## Sa vie\n\n");
            for x in evts { let _ = writeln!(o, "- **{}** : {}", an(w.evts[x].date), self.lien_evt(x)); }
        }
        let fin = q.mort.unwrap_or(w.date);
        let mut s: Vec<&Souvenir> = q.souvenirs.iter().filter(|s| s.poids.abs() >= 25).collect();
        s.sort_by_key(|s| (s.poids, s.evt));
        if !s.is_empty() {
            let _ = writeln!(o, "\n## Ce qu'{} n'oublie pas\n", w.il(p));
            for s in s.into_iter().take(14) {
                let h = s.herite_de.map(|h| format!(", rancune héritée {}", self.texte(&format!("{{dp:{h}}}"), true))).unwrap_or_default();
                let _ = writeln!(o, "- {} envers {} : {} ({}, {}{h})", if s.poids < -70 { "Haine" } else if s.poids < 0 { "Rancune" } else { "Gratitude" },
                    self.p(s.cible), self.texte(&s.motif, true), an(w.evts[s.evt].date), self.lien_evt(s.evt));
            }
        }
        if !q.croyances.is_empty() {
            let _ = writeln!(o, "\n## Ce qu'{} croit savoir\n", w.il(p));
            for (&c, k) in &q.croyances {
                let src = match k.source { Some(x) => format!("appris {}", self.texte(&format!("{{dp:{x}}}"), true)), None => "de première main".into() };
                let _ = writeln!(o, "- {} ({}, {}) → [[{}]]", self.sujet(c), an(k.date), src, page_rumeur(c));
            }
        }
        let mut sec = vec![];
        if q.pere_reel != q.pere { if let Some(x) = q.pere_reel { sec.push(format!("Son vrai père est {}.", self.p(x))); } }
        if q.don != Don::Aucun { sec.push(format!("Porte le don. Il lui a déjà pris {} an{} de vie. Raison : {}/100.", q.usure, if q.usure > 1 { "s" } else { "" }, q.raison)); }
        match w.eclats_de(p) { 0 => {} 1 => sec.push("Garde un éclat de verre noir dans un chiffon.".into()), n => sec.push(format!("Garde {n} éclats de verre noir dans un chiffon.")) }
        if q.don == Don::Aucun && q.genes > 0 && q.maison.is_some() { sec.push("Le don dort dans son sang.".into()); }
        if let Some(a) = q.amour { sec.push(format!("Aime {}.", self.p(a))); }
        for r in w.rumeurs.iter().filter(|r| r.vraie) {
            if let Sujet::Meurtre { tueur, victime } = r.sujet { if tueur == p { sec.push(format!("A fait tuer ou tué {}.", self.p(victime))); } }
        }
        if !sec.is_empty() {
            o.push_str("\n> [!danger]- Ce que la chronique sait, et pas les autres\n");
            for x in sec { let _ = writeln!(o, "> - {x}"); }
        }
        let _ = fin;
        o
    }

    fn projet(&self, k: &Projet) -> String {
        let pas: String = (0..3).map(|i| if i < k.etape { '●' } else { '○' }).collect();
        format!("**Projet** : {} depuis {}. Étapes : {pas}{}. {}", self.texte(&crate::sim::projets::intention(k.but), true), an(k.debut),
            match k.echecs { 0 => String::new(), 1 => ", 1 échec".into(), n => format!(", {n} échecs") }, self.lien_evt(k.evt))
    }

    fn page_evt(&self, e: Eid) -> String {
        let w = self.w;
        let v = &w.evts[e];
        let mut o = format!("---\ntype: événement\ngenre: {:?}\nan: {}\nimportance: {}\nlieu: \"[[{}]]\"\n---\n# {}\n\n*{}, {}*\n\n{}\n", v.genre, an(v.date), v.poids,
            w.lieux[v.lieu].nom, self.titre(e), majuscule(&date_txt(v.date)), self.texte(&format!("{{l:{}}}", v.lieu), true), self.texte(&v.texte, true));
        if !v.acteurs.is_empty() {
            o.push_str("\n## Qui\n\n");
            let mut vus = BTreeSet::new();
            for &(r, p) in &v.acteurs {
                if !vus.insert(p) { continue; }
                let _ = writeln!(o, "- {}{}", self.p(p), match r { Role::Temoin => " (témoin)", Role::Victime => " (victime)", _ => "" });
            }
        }
        if !v.causes.is_empty() {
            o.push_str("\n## Pourquoi\n\n");
            let mut vus = BTreeSet::new();
            self.arbre(&mut o, e, 0, &mut vus);
        }
        let s = &self.index().suites[e];
        if !s.is_empty() {
            o.push_str("\n## Ce qui en a découlé\n\n");
            for &x in s.iter().take(25) {
                let d = an(w.evts[x].date) - an(v.date);
                let _ = writeln!(o, "- **{}**{} : {}", an(w.evts[x].date), if d >= 8 { format!(", {d} ans plus tard") } else { String::new() }, self.lien_evt(x));
            }
        }
        let rs: Vec<Cid> = (0..w.rumeurs.len()).filter(|&c| w.rumeurs[c].evt == e).collect();
        if !rs.is_empty() {
            o.push_str("\n## Ce qui s'en dit\n\n");
            for c in rs { let _ = writeln!(o, "- {} → [[{}]]", self.sujet(c), page_rumeur(c)); }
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
                let _ = writeln!(o, "{}Siège : [[{}]]. Trésor : {} pièces d'or. Force : {}.\n\nTerres : {}\n", if w.trone == m { "**Tient le Haut-Siège.** " } else { "" }, w.lieux[q.siege].nom, q.or, w.force(m),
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
        if !q.ouvrages.is_empty() { let _ = writeln!(o, "On y voit {}.\n", q.ouvrages.iter().map(|&i| crate::sim::projets::OUVRAGES[i].0).collect::<Vec<_>>().join(", ")); }
        o.push_str("## Visages\n\n");
        for &p in w.vivants.iter().filter(|&&p| w.personnes[p].lieu == l && w.age(p) >= 14) { let _ = writeln!(o, "- {}, {}", self.p(p), self.metier(p)); }
        o.push_str("\n## Histoire\n\n");
        for &e in q.evts.iter().filter(|&&e| w.evts[e].poids >= 28) { let _ = writeln!(o, "- **{}** : {}", an(w.evts[e].date), self.lien_evt(e)); }
        o
    }

    fn page_rumeur_txt(&self, c: Cid) -> String {
        let w = self.w;
        let r = &w.rumeurs[c];
        let ceux: Vec<(Pid, &Croyance)> = w.personnes.iter().enumerate().filter_map(|(p, q)| q.croyances.get(&c).map(|k| (p, k))).collect();
        let mut o = format!("---\ntype: rumeur\nan: {}\ncroyants: {}\n---\n# On dit que…\n\n**{}**\n\nEntendue pour la première fois en {}.\n", an(r.date), ceux.len(), self.sujet(c), date_txt(r.date));
        let mut l = ceux;
        l.sort_by_key(|x| (x.1.date, x.0));
        o.push_str("\n## Son chemin\n\n");
        for (p, k) in l.iter().take(60) {
            let _ = writeln!(o, "- **{}** : {}{}", an(k.date), self.p(*p), k.source.map(|s| format!(", par {}", self.p(s))).unwrap_or_default());
        }
        let _ = writeln!(o, "\n> [!danger]- La vérité\n> {} Origine : {}.\n>\n> Source : {}", if r.vraie { "C'est vrai." } else { "**C'est faux.**" }, self.texte(&r.origine, true), self.lien_evt(r.evt));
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
            o.push_str(&sous(t, &ligne, "  "));
            o.push_str(&sous(t, &self.texte_console(&v.texte, t), "    "));
            o.push('\n');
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
        for m in 0..w.maisons.len() {
            poser(format!("maisons/{}/{}.md", w.nom_maison(m), self.page_maison(m)), self.page_maison_txt(m));
        }
        for p in 0..w.personnes.len() {
            let d = match w.personnes[p].maison { Some(m) => format!("maisons/{}/membres", w.nom_maison(m)), None => "personnages".into() };
            poser(format!("{d}/{}.md", self.index().p[p]), self.page_personne(p));
        }
        for (l, lieu) in w.lieux.iter().enumerate() { poser(format!("lieux/{}.md", lieu.nom), self.page_lieu(l)); }
        poser("Reliques.md".into(), self.page_reliques());
        poser("Chansons.md".into(), self.page_chansons());
        poser("Destins.md".into(), self.page_destins());
        poser("lieux/carte.svg".into(), self.carte());
        for c in 0..w.rumeurs.len() { poser(format!("rumeurs/{}.md", page_rumeur(c)), self.page_rumeur_txt(c)); }
        let mut annees: BTreeMap<i32, Vec<Eid>> = BTreeMap::new();
        for (e, ev) in w.evts.iter().enumerate() {
            annees.entry(an(ev.date)).or_default().push(e);
            if let Some(p) = &self.index().e[e] { poser(format!("evenements/{}/{p}.md", an(ev.date)), self.page_evt(e)); }
        }
        for (a, v) in &annees {
            let mut t = format!("---\ntype: annales\nan: {a}\n---\n# L'an {a}\n\n");
            for &e in v {
                match &self.index().e[e] {
                    Some(_) => { let _ = writeln!(t, "- *{}* : **{}**\n", date_txt(w.evts[e].date), self.lien_evt(e)); }
                    None => {
                        let _ = write!(t, "- *{}* : {}", date_txt(w.evts[e].date), self.texte(&w.evts[e].texte, true));
                        let _ = writeln!(t, " ^e{e}\n");
                    }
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
        o.push_str("[[Destins|Ceux qui portent le plus lourd en ce moment]] · [[Reliques]] · [[Chansons]]\n\n");
        if !w.projets.is_empty() {
            o.push_str("## Projets en cours\n\n");
            for k in &w.projets { let _ = writeln!(o, "- {} : {}", self.p(k.qui), self.projet(k).replacen("**Projet** : ", "", 1)); }
            o.push('\n');
        }
        o.push_str("## Comment lire\n\nSur chaque événement, « Pourquoi » remonte aux causes et « Ce qui en a découlé » descend vers les suites. Sur chaque personne, les encadrés rouges repliés contiennent ce que les autres ignorent.\n");
        o
    }
}

/// Replie un texte sous un retrait, ligne par ligne.
fn sous(t: &Terminal, texte: &str, retrait: &str) -> String {
    let largeur = t.largeur().saturating_sub(retrait.chars().count()).max(1);
    let mut o = String::new();
    for l in t.envelopper(texte, largeur) { o.push_str(retrait); o.push_str(&l); o.push('\n'); }
    o
}

fn page_rumeur(c: Cid) -> String { format!("Rumeur {:04}", c + 1) }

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
    let g = [("path:maisons", 0xB56576), ("path:personnages", 0x8D99AE), ("path:evenements", 0xE09F3E), ("path:rumeurs", 0x9B5DE5), ("path:lieux", 0x4F772D), ("path:recits", 0xD62828)]
        .iter().map(|(q, c)| format!("{{\"query\":\"{q}\",\"color\":{{\"a\":1,\"rgb\":{c}}}}}")).collect::<Vec<_>>().join(",");
    format!("{{\"showOrphans\":false,\"colorGroups\":[{g}]}}")
}
