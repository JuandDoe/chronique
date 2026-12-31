//! La vie de n'importe qui. Personne ne l'a écrite : elle se lit dans le registre, dans ceux qui l'entouraient, et dans ce qui est passé par son village.
//!
//! Repères : `fiche_de_quelqu_un()` fait la page ; `fil_de_vie()` met bout à bout la famille, le village et la guerre, avec l'âge qu'on avait ; `caractere_de()` dit ce que tout le monde savait de lui ; `cousins()` cherche ce que deux personnes ont de commun. `brume()` et `vecu()` : ceux qui ont passé un siècle dans le brouillard ne l'ont pas vécu.

use super::ames::*;
use super::dits::*;
use super::evts::{Eid, Genre, NULLE_PART};
use super::fiches::{ans, combien, enumerer, Bloc, Fiche};
use super::fiefs::{Titre, PERSONNE};
use super::folie::Creux;
use super::loupe::Loupe;
use super::melee::Arme;
use super::registre::{Fin, Vie};
use std::collections::{BTreeMap, BTreeSet};

/// Ce qu'on dit de quelqu'un, quand un trait dépasse. Fort puis faible, homme puis femme.
const TRAITS: [(Trait, [&str; 4]); 8] = [
    (Trait::Courage, ["courageux", "courageuse", "peureux", "peureuse"]), (Trait::Ambition, ["ambitieux", "ambitieuse", "content de peu", "contente de peu"]),
    (Trait::Compassion, ["bon avec les bêtes et les gens", "bonne avec les bêtes et les gens", "dur", "dure"]), (Trait::Ruse, ["rusé", "rusée", "facile à tromper", "facile à tromper"]),
    (Trait::Foi, ["pieux", "pieuse", "mécréant", "mécréante"]), (Trait::Parole, ["de parole", "de parole", "menteur", "menteuse"]),
    (Trait::Guerre, ["fort comme deux", "forte comme deux", "maladroit de ses mains", "maladroite de ses mains"]), (Trait::Folie, ["sujet à des absences", "sujette à des absences", "posé", "posée"]),
];

pub fn arme(a: Arme) -> &'static str { match a { Arme::Fourche => "une fourche", Arme::Lance => "une lance", Arme::Pique => "une pique", Arme::Epee => "une épée", Arme::Arc => "un arc", Arme::Arbalete => "une arbalète", Arme::Cheval => "un cheval", Arme::Poudre => "un tube de fer et de la poudre" } }

impl Loupe {
    /// L'armée perdue dont il était, s'il en était (`folie.rs`).
    pub fn brume(&self, p: Aid, v: &Vie) -> Option<&Creux> {
        self.folie.creux.iter().find(|c| if c.rendu { v.etat & HORS_DU_TEMPS != 0 && c.depuis > v.ne as Date && (v.vit() || v.mort as Date >= c.retour) } else { c.hommes.iter().any(|h| h.ame.id == p) })
    }
    /// L'âge qu'il a vécu à une date : pour lui, le brouillard n'a pas duré.
    pub fn vecu(&self, p: Aid, v: &Vie, d: Date) -> i32 {
        let d = if v.vit() { d } else { d.min(v.mort as Date) };
        let perdu = self.brume(p, v).map_or(0, |c| (if c.rendu { d.min(c.retour) } else { d } - c.depuis).max(0));
        (d - v.ne as Date - perdu).max(0) / 12
    }
    /// Ce que tout le monde savait de lui.
    pub fn caractere_de(&self, p: Aid, femme: bool) -> String {
        let etoile = self.etoile(p);
        let mut v: Vec<(i32, &str)> = TRAITS.iter().filter_map(|(q, m)| { let x = caractere(etoile, *q); if x >= 73 { Some((100 - x, m[femme as usize])) } else if x <= 27 { Some((x, m[2 + femme as usize])) } else { None } }).collect();
        v.sort_unstable();
        enumerer(&v.iter().take(3).map(|x| x.1.to_string()).collect::<Vec<_>>())
    }
    /// « berger de Brumevent, 712 – 756 ».
    pub fn portrait(&self, p: Aid) -> String {
        self.vie(p).map_or_else(String::new, |v| self.portrait_su(&v))
    }
    pub(super) fn portrait_su(&self, v: &Vie) -> String {
        let l = if v.vit() || v.lieu_mort as usize >= self.lieux.len() { v.lieu_ne } else { v.lieu_mort };
        format!("{} {}, {}", if v.age(self.date) < 14 { "enfant" } else { v.metier.nom(v.femme()) }, clair(&self.t.de_l(l)), self.annees_de(v))
    }
    fn annees_de(&self, v: &Vie) -> String { let ne = an(v.ne as i32); let ne = if ne < 1 { "avant le débarquement".into() } else { ne.to_string() }; if v.vit() { format!("né{} en {ne}", if v.femme() { "e" } else { "" }) } else { format!("{ne} – {}", an(v.mort as i32)) } }

    pub fn fiche_de_quelqu_un(&self, p: Aid) -> Option<Fiche> {
        let v = self.vie(p)?;
        let mut famille = BTreeSet::from([p]);
        if v.mere != 0 { famille.insert(v.mere); }
        Some(self.avec_enfants(p, v, &self.enfants(&famille), &BTreeMap::new()))
    }

    /// Quand on écrit tout un coffre, on cherche les enfants de tout le monde en une seule lecture.
    pub(super) fn avec_enfants(&self, p: Aid, v: Vie, enfants: &BTreeMap<Aid, Vec<Aid>>, meres: &BTreeMap<Aid, Vie>) -> Fiche {
        let t = &self.t;
        let femme = v.femme();
        let (e, il) = (if femme { "e" } else { "" }, if femme { "elle" } else { "il" });
        let fin = if v.vit() { t.date } else { v.mort as Date };
        let age = v.age(t.date);
        let q = t.figures.get(&p);
        let noble = q.filter(|q| q.fief != PERSONNE && q.titre >= Titre::Comte);
        let quoi = match noble { Some(q) => format!("{} {}", q.titre.dire(femme), clair(&t.de_l(t.fiefs[q.fief as usize].siege))), None if age < 14 && !v.vit() => format!("mort{e} enfant"), None => v.metier.nom(femme).to_string() };
        let mut f = Fiche::new(t.nom(p), format!("{}, {}", quoi, self.annees_de(&v)));
        let ou = if (v.lieu_mort as usize) < t.lieux.len() && (!v.vit() || self.chez(p).is_some()) { v.lieu_mort } else { v.lieu_ne };
        (f.lieu, f.date) = (Some(ou), Some(fin));

        // La première phrase.
        let premier = v.mere == 0 && v.pere == 0;
        let d_ou = if premier && (v.ne as Date) < DEBARQUEMENT { format!("{} est descendu{e} du bateau en l'an 1, à {}. Avant, on ne sait pas.", majuscule(il), ans((DEBARQUEMENT - v.ne as Date) / 12)) } else if premier { format!("On ne sait pas d'où {il} vient. On l'a vu{e} pour la première fois {} en {}.", t.a_l(v.lieu_ne), an(v.ne as i32)) } else { String::new() };
        f.dire(d_ou);
        if let Some(m) = noble { f.dire(format!("{} a tenu {}.{}", majuscule(il), t.jf_en(m.fief, fin), if m.maison != PERSONNE { format!(" {} est de la {}.", majuscule(il), self.jm(m.maison)) } else { String::new() })); }
        let c = self.caractere_de(p, femme);
        if age >= 12 && !c.is_empty() { f.dire(format!("On {} {} {c}.", if femme { "la" } else { "le" }, if v.vit() { "dit" } else { "disait" })); }
        // Un sur cent mille sait mener des hommes, et peut mourir berger.
        if t.genie_de(p) > 988 && age >= 16 { f.fort(if self.traces(p).any(|e| matches!(t.evts[e as usize].genre, Genre::Genie | Genre::Bataille)) { "Il en naît un comme cela par siècle : il regarde une plaine, et sait déjà.".to_string() } else { format!("{} aurait pu mener une armée mieux que personne en ce siècle. Personne ne l'a su, et {il} non plus.", majuscule(il)) }); }

        // Les siens.
        let miens = enfants[&p].as_slice();
        let fratrie = enfants.get(&v.mere).map_or(&[][..], Vec::as_slice);
        let bref = |q: Aid| { let Some(v) = self.vie(q) else { return String::new() }; format!("{} ({}{})", t.jp(q), an(v.ne as i32), if v.vit() { String::new() } else if v.fin == Fin::Berceau { ", au berceau".into() } else { format!(" – {}, {}", an(v.mort as i32), t.finit(&v)) }) };
        let parent = |q: Aid| if q == 0 { String::new() } else { let v = self.vie(q); format!("{}{}", t.jp(q), v.map_or(String::new(), |v| format!(", {}", v.metier.nom(v.femme())))) };
        f.faits(vec![
            ("Père", parent(v.pere)), ("Mère", parent(v.mere)),
            (if v.a_ete_veuf() && v.conjoint == 0 { "Veuf" } else if femme { "Mari" } else { "Femme" }, if v.conjoint != 0 { parent(v.conjoint) } else { String::new() }),
            ("Né à", t.jl(v.lieu_ne)), (if v.vit() { "Vit à" } else { "Mort à" }, if ou != v.lieu_ne { t.jl(ou) } else { String::new() }),
        ].into_iter().map(|(k, x)| (match k { "Né à" if femme => "Née à", "Mort à" if femme => "Morte à", "Veuf" if femme => "Veuve", k => k }, x)).collect());
        if age > 0 { f.blocs.push(Bloc::Geste("maison", p, "Aller chez ".to_string() + if femme { "elle" } else { "lui" })); }
        f.fil("Sa vie", self.fil_de_vie(p, &v, fratrie, miens));
        // Après.
        let mut apres: Vec<(Date, String, i32)> = self.traces(p).filter(|&e| !v.vit() && t.evts[e as usize].date > v.mort as Date).map(|e| self.ligne(e)).collect();
        if let Some(s) = t.memoire.pierres.iter().find(|s| s.noms.iter().any(|n| n.0 == p)) { let d = &t.evts[s.deuil as usize]; apres.push((d.date, format!("On grave son nom {}, avec {} autres.", t.a_l(s.lieu), lettres(s.noms.len() as i32 - 1)), 20)); }
        f.fil("Après", apres);
        if !v.vit() && v.evt > 0 && t.morts_de(v.evt - 1) > 60 { f.dire(format!("{} personnes sont mortes avec {} : {}.", milliers(t.morts_de(v.evt - 1) - 1), if femme { "elle" } else { "lui" }, t.appeler(v.evt - 1))); }
        if !v.vit() && v.fin == Fin::Guerre && self.bataille(v.evt - 1).is_some_and(|b| b.camps.iter().all(|c| !c.liste.is_empty())) { f.blocs.push(Bloc::Geste("bataille", v.evt - 1, "Revoir ce jour-là".into())); }
        // Dans la ligne : quiconque y était, vivant ou mort, peut revivre la bataille à sa place, choisi et suivi par son Aid. Suivre quelqu'un ne réécrit pas l'histoire : le rejeu garde ses dés, son issue et sa simulation.
        for &e in self.batailles_de(p) {
            let Some(b) = self.bataille(e) else { continue };
            let d = t.evts[b.evt as usize].date;
            if d < v.ne as Date || d > fin { continue; }
            f.blocs.push(Bloc::Geste("ligne", b.evt, format!("Vivre {} dans la ligne", clair(&t.appeler(b.evt)))));
        }
        // Marcher avec les armées dont il a été membre : toutes les haltes et tous les membres sont dans les appels, sans échantillon.
        if !self.marches_de(p).is_empty() { f.blocs.push(Bloc::Geste("marche", p, "Marcher avec l’armée".into())); }
        // Vivre la catastrophe : celles qui sont tombées sur un lieu où il vivait, dans les années où il y était. La page pose la rue à cette date et le malheur se déchaîne (`malheur.js`).
        for e in self.catastrophes_de(p, &v, fin) {
            f.blocs.push(Bloc::Geste("catastrophe", e, format!("Vivre {}", clair(&t.appeler(e)))));
        }
        f.liste(if miens.len() == 1 { "Son enfant" } else { "Ses enfants" }, miens.iter().map(|&q| bref(q)).collect());
        if fratrie.len() > 1 { f.liste("Du même ventre", fratrie.iter().filter(|&&q| q != p).map(|&q| bref(q)).collect()); }
        // De mère en mère, jusqu'au bateau.
        let mut l = vec![];
        let mut q = v.mere;
        while q != 0 {
            let Some(m) = meres.get(&q).copied().or_else(|| t.registre.vie(q)) else { break };
            l.push((q, m));
            q = m.mere;
        }
        if l.len() > 2 {
            f.partie("De mère en mère");
            let (q, m) = l.last().unwrap();
            f.dire(format!("{} femmes entre {} et le bateau. La première s'appelait ⟦p{q}|{}⟧.", majuscule(&lettres(l.len() as i32)), if femme { "elle" } else { "lui" }, t.nom_su(*q, m)));
            f.dire(l.iter().map(|(q, m)| format!("⟦p{q}|{}⟧", super::noms::prenom(m.prenom))).collect::<Vec<_>>().join(", "));
        }
        // Et le maître du pays ? Le même sang, si l'on remonte assez.
        let maitre = self.maitre_en(ou as usize, fin);
        if maitre != NULLE_PART { if let Some(s) = t.etat_en(maitre, fin).map(|e| e.seigneur).filter(|&s| s != 0 && s != p) { f.blocs.push(Bloc::Geste("cousins", s, format!("Ce que {} et {} ont en commun", t.nom(p), t.nom(s)))); } }
        if noble.is_some() || self.traces(p).next().is_some() { f.blocs.push(Bloc::Geste("premiers", p, "De qui descend-on, mille ans après ?".into())); }
        f
    }

    /// Les catastrophes qui sont tombées sur un lieu où cette personne vivait, dans les années où elle y était.
    /// Seules celles que la page sait montrer dans la rue (`FLEAUX` de `malheur.js`) : le feu, l'eau, la vague, la secousse, la cendre, le souffle.
    fn catastrophes_de(&self, p: Aid, v: &Vie, fin: Date) -> Vec<Eid> {
        let t = &self.t;
        let ne = v.ne as Date;
        // Les genres que `malheur.js` sait dessiner dans la rue, et qui passent le filtre « gros » de `vue.rs`.
        const FLEAUX: &[Genre] = &[Genre::Incendie, Genre::Sac, Genre::Raid, Genre::DigueRompue, Genre::Vague, Genre::Tremblement, Genre::Eruption, Genre::LacSouffle, Genre::DernierSort];
        let mut r = vec![];
        let depart = if v.lieu_mort != v.lieu_ne { (ne + 20 * 12).min(fin) } else { fin };
        for (l, de, a_) in [(v.lieu_ne, ne, depart), (v.lieu_mort, depart, fin)] {
            if l as usize >= t.lieux.len() || de >= a_ { continue; }
            for &e in self.ici(l as usize) {
                let x = &t.evts[e as usize];
                if x.lieu != l || !FLEAUX.contains(&x.genre) || !(de..=a_).contains(&x.date) || x.qui.contains(&p) { continue; }
                // Il faut que l'événement soit dans les colonnes que la page reçoit (`gros` dans `vue.rs`).
                if x.poids < 20 && t.morts_de(e) < 40 { continue; }
                if !r.contains(&e) { r.push(e); }
            }
        }
        r.sort_unstable();
        r
    }

    /// Tout, dans l'ordre, avec l'âge qu'on avait.
    fn fil_de_vie(&self, p: Aid, v: &Vie, fratrie: &[Aid], miens: &[Aid]) -> Vec<(Date, String, i32)> {
        let t = &self.t;
        let femme = v.femme();
        let il = if femme { "elle" } else { "il" };
        let (ne, fin) = (v.ne as Date, if v.vit() { t.date } else { v.mort as Date });
        let brume = self.brume(p, v);
        let a = |d: Date| match self.vecu(p, v, d) { 0 => "La première année".to_string(), n => format!("À {}", ans(n)) };
        let mut r: Vec<(Date, String, i32)> = vec![];
        // « (la peste de 737) », mais pas « (l'année 716) » : la date est déjà en marge.
        let par = |x: &Vie| if x.evt == 0 { String::new() } else { let s = t.appeler(x.evt - 1); if clair(&s).starts_with("l'année") { String::new() } else { format!(" ({s})") } };
        // Naître.
        if v.mere != 0 {
            let rang = fratrie.iter().position(|&q| q == p).map_or(1, |k| k + 1) as i32;
            let petits = fratrie.iter().take(rang as usize - 1).filter(|&&q| self.vie(q).is_some_and(|x| x.fin == Fin::Berceau || !x.vit() && x.age(0) < 5)).count() as i32;
            let pere = t.registre.vie(v.pere);
            let sans = pere.filter(|x| !x.vit() && (x.mort as Date) < ne);
            r.push((ne, format!("Naît {}, {} enfant {}{}.{}", t.a_l(v.lieu_ne), ordinal(rang), de(&t.jp(v.mere)), if petits > 0 { format!(", dont {} {} déjà mort{}", lettres(petits), if petits > 1 { "sont" } else { "est" }, if petits > 1 { "s" } else { "" }) } else { String::new() }, sans.map_or(String::new(), |x| format!(" Son père était mort depuis {} mois{}.", lettres(ne - x.mort as Date), par(&x)))), 60));
        }
        // Perdre.
        for (q, qui) in [(v.pere, "son père"), (v.mere, "sa mère")] { if let Some(x) = t.registre.vie(q).filter(|x| q != 0 && !x.vit() && (ne..=fin).contains(&(x.mort as Date))) {
            let jour = x.mort as Date == fin && !v.vit();
            r.push((x.mort as Date, format!("{}, {il} perd {qui}, {}{}.", if jour { "Le même mois".to_string() } else { a(x.mort as Date) }, t.finit(&x), par(&x)), 40));
        } }
        let mut n = 0;
        for &q in fratrie {
            if q == p { continue; }
            if let Some(x) = self.vie(q).filter(|x| !x.vit() && x.age(0) >= 5 && x.fin.violente() && (ne + 36..=fin).contains(&(x.mort as Date))) { n += 1; if n < 4 { r.push((x.mort as Date, format!("{}, {} {}, {}{}.", a(x.mort as Date), if x.femme() { "sa sœur" } else { "son frère" }, t.jp(q), t.finit(&x), par(&x)), 26)); } }
        }
        // Se marier : personne ne note le jour ; le premier enfant le dit.
        let conjoint = if v.conjoint != 0 { v.conjoint } else { miens.first().and_then(|&q| t.registre.vie(q)).map_or(0, |x| if femme { x.pere } else { x.mere }) };
        if let Some(c) = self.vie(conjoint) {
            if let Some(&q) = miens.first() { if let Some(x) = t.registre.vie(q) { r.push((x.ne as Date, format!("{}, son premier enfant : {}. {} s'appelle {}.", a(x.ne as Date), super::noms::prenom(x.prenom), if femme { "Le père" } else { "La mère" }, t.jp(conjoint)), 24)); } }
            if !c.vit() && (ne..fin).contains(&(c.mort as Date)) { r.push((c.mort as Date, format!("{}, {il} est {} : {}, {}{}.", a(c.mort as Date), if femme { "veuve" } else { "veuf" }, t.jp(conjoint), t.finit(&c), par(&c)), 44)); }
        }
        // Enterrer ses enfants. On n'écrit pas ceux du berceau un par un.
        let morts: Vec<(Aid, Vie)> = miens.iter().filter_map(|&q| self.vie(q).map(|x| (q, x))).filter(|(_, x)| !x.vit() && (x.mort as Date) <= fin).collect();
        let petits = morts.iter().filter(|x| x.1.age(0) < 5).count();
        for (q, x) in morts.iter().filter(|x| x.1.age(0) >= 5).take(6) { r.push((x.mort as Date, format!("{}, {il} enterre {}, {}, {}{}.", a(x.mort as Date), t.jp(*q), ans(self.vecu(*q, x, x.mort as Date)), t.finit(x), par(x)), 36)); }
        if petits > 0 { let d = morts.iter().filter(|x| x.1.age(0) < 5).map(|x| x.1.mort as Date).max().unwrap_or(fin); r.push((d, format!("{} de ses enfants {} pas passé cinq ans.", majuscule(&lettres(petits as i32)), if petits > 1 { "n'ont" } else { "n'a" }), 25)); }
        // Ce qui est passé par là.
        let mut ici: Vec<(i32, Eid)> = vec![];
        let depart = if v.lieu_mort != v.lieu_ne { (ne + 20 * 12).min(fin) } else { fin };
        for (l, de, a_) in [(v.lieu_ne, ne, depart), (v.lieu_mort, depart, fin)] {
            if l as usize >= t.lieux.len() || de >= a_ { continue; }
            for &e in self.ici(l as usize) { let x = &t.evts[e as usize]; if (de..=a_).contains(&x.date) && x.lieu == l && !x.qui.contains(&p) { let m = t.morts_de(e); let g = t.gens_en(l as usize, x.date).max(1) as i64; let note = x.poids as i32 + (m * 200 / g).min(120) as i32; if note >= 40 && x.genre != Genre::Querelle { ici.push((-note, e)); } } }
        }
        ici.sort_unstable();
        ici.dedup();
        for &(n, e) in ici.iter().take(9) { let x = &t.evts[e as usize]; if v.evt == e + 1 { continue; } r.push((x.date, format!("{}. {}", a(x.date), t.dire(e)), (-n).min(60) - 20)); }
        // Ce qu'il a fait, ou ce qu'on lui a fait.
        for e in self.traces(p) { let x = &t.evts[e as usize]; if x.date <= fin && x.genre != Genre::Bataille && v.evt != e + 1 { r.push((x.date, if x.date - ne > 11 { format!("{}. {}", a(x.date), t.dire(e)) } else { t.dire(e) }, 50)); } }
        // Dans la ligne.
        let mut n = 0;
        for b in &t.batailles {
            let d = t.evts[b.evt as usize].date;
            if d < ne + 14 * 12 || d > fin || v.evt == b.evt + 1 { continue; }
            for (k, c) in b.camps.iter().enumerate() {
                if c.chef == p { r.push((d, format!("{}, {il} mène {} hommes à {}, et {}.", a(d), milliers(c.hommes as i64), t.appeler(b.evt), if k == b.gagnant as usize { "gagne" } else { "perd" }), 54)); }
                else if let Ok(i) = c.liste.binary_search_by_key(&p, |h| h.id) { n += 1; if n < 9 { r.push((d, format!("{}, {il} est dans la ligne à {}, avec {}. {}", a(d), t.appeler(b.evt), arme(c.liste[i].arme), if k == b.gagnant as usize { format!("{} rentre.", majuscule(il)) } else { format!("{} a couru assez vite.", majuscule(il)) }), 46)); } }
            }
        }
        // Mourir.
        if !v.vit() {
            let la = if (v.lieu_mort as usize) < t.lieux.len() { t.a_l(v.lieu_mort) } else { String::new() };
            let mut s = format!("{}, {}{} {la}.", a(fin), t.finit(v), par(v));
            if fin == ne || v.fin == Fin::Berceau { s = format!("N'a pas passé le berceau. {} s'appelait {}.", majuscule(il), super::noms::prenom(v.prenom)); }
            r.push((fin, s, 70));
        } else if brume.is_none_or(|c| c.rendu) { r.push((fin, format!("{} vit encore, à {}.", majuscule(il), ans(self.vecu(p, v, t.date))), 40)); }
        // Entre les deux, il n'était nulle part.
        if let Some(c) = brume {
            r.retain(|x| x.0 <= c.depuis || c.rendu && x.0 >= c.retour);
            r.push((c.depuis, format!("{}, {il} entre dans ⟦e{}|le brouillard⟧, près {}, avec {} autres.{}", a(c.depuis), c.evt, t.de_l(c.lieu), milliers(t.evts[c.evt as usize].n[0] as i64 - 1), if c.rendu { "" } else { " Personne ne les a revus." }), 65));
            if c.rendu {
                let parti = |q: Aid| self.vie(q).filter(|x| !x.vit() && (c.depuis..c.retour).contains(&(x.mort as Date)));
                let seul = parti(conjoint).map_or(String::new(), |x| format!(" Sa femme est morte en {}.", an(x.mort as Date)));
                // Ses enfants ont vécu leur vie. Le plus vieux est mort plus vieux que lui.
                let avant: Vec<Aid> = miens.iter().copied().filter(|&q| self.vie(q).is_some_and(|x| (x.ne as Date) < c.depuis && (x.vit() || x.mort as Date > c.depuis))).collect();
                let vieux = avant.iter().filter_map(|&q| parti(q).map(|x| (x.age(0), q, x))).max_by_key(|x| (x.0, x.1));
                let tous = avant.iter().all(|&q| parti(q).is_some());
                let enfants = vieux.map_or(String::new(), |(n, q, x)| {
                    let (qui, plus) = (format!("⟦p{q}|{}⟧", super::noms::prenom(x.prenom)), n - self.vecu(p, v, c.depuis));
                    let age = format!("{}{}", ans(n), if plus > 0 { format!(", {} de plus que lui", lettres(plus)) } else { String::new() });
                    if tous && avant.len() > 1 { format!(" Ses {} enfants sont morts. {qui} avait {age}.", lettres(avant.len() as i32)) } else { format!(" {qui} est mort{} à {age}.", if x.femme() { "e" } else { "" }) }
                });
                r.push((c.retour, format!("Pour lui, c'est le même matin. Dehors, {} ans ont passé.{seul}{enfants}", lettres((c.retour - c.depuis) / 12)), 65));
            }
        }
        r.sort_by_key(|x| (x.0, x.2 == 70));
        r
    }

    /// Le roi et le mendiant : la plus proche de nous dont les deux descendent.
    pub fn cousins(&self, a: Aid, b: Aid) -> Option<Fiche> {
        let t = &self.t;
        if self.vie(a).is_none() || self.vie(b).is_none() { return None; }
        let mut f = Fiche::new(format!("{} et {}", t.nom(a), t.nom(b)), "");
        match self.commun(a, b) {
            Some(c) => {
                let v = self.vie(c.qui)?;
                let g = |n: u32, q: Aid| if n == 0 { format!("{} lui-même", t.jp(q)) } else { format!("{} est à {} de là", t.jp(q), combien(n as i64, "génération", "générations")) };
                f.fort(format!("Tous les deux descendent {}, {}.", de(&t.jp(c.qui)), self.portrait(c.qui)));
                f.dire(format!("{}, et {}.", majuscule(&g(c.de_a, a)), g(c.de_b, b)));
                f.dire(format!("{} a eu {} enfants. {}", if v.femme() { "Elle" } else { "Il" }, lettres(self.enfants_de(c.qui).len() as i32), if v.vit() { String::new() } else { format!("{}, à {}.", majuscule(&t.finit(&v)), ans(v.age(0))) }));
            }
            None => f.fort("Rien. On a remonté jusqu'au bateau, et pas un nom ne se répète. Ils n'ont de commun que la mer.".to_string()),
        }
        Some(f)
    }
    /// De qui l'on descend, et par combien de chemins.
    pub fn d_ou_l_on_vient(&self, p: Aid) -> Option<Fiche> {
        let t = &self.t;
        self.vie(p)?;
        let v = self.premiers(p);
        let mut f = Fiche::new(format!("D'où vient {}", t.nom(p)), "");
        let total: f64 = v.iter().map(|x| x.1).sum();
        let tous = (1..t.annees.first().copied().unwrap_or(1)).count();
        f.fort(format!("{} sur les {} qui sont descendus du bateau.", majuscule(&milliers(v.len() as i64)), milliers(tous as i64)));
        f.dire(format!("Et {} chemins pour y remonter : les mêmes gens reviennent sans cesse, parce qu'il n'y en avait pas d'autres.", milliers(total as i64)));
        f.liste("Ceux qui reviennent le plus", v.iter().take(12).map(|&(q, n)| format!("{}, {} fois", t.jp(q), milliers(n as i64))).collect());
        Some(f)
    }
}

impl Vie { fn a_ete_veuf(&self) -> bool { self.etat & VEUF != 0 } }

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::melee::Sort;
    use crate::grand::{Taille, Terre};

    /// Le geste « Vivre ... dans la ligne » est sur la fiche de chacun de ceux qui étaient là, mort ou vivant, et pas sur celle d'un étranger à la bataille.
    #[test]
    fn vivre_sa_bataille_depuis_la_fiche() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        while t.batailles.iter().all(|b| b.camps[0].liste.is_empty()) { t.passer_un_an(); assert!(t.an() < 760, "personne ne s'est battu"); }
        let w = Loupe::new(t);
        let b = w.batailles.iter().find(|b| b.camps.iter().all(|c| !c.liste.is_empty())).unwrap();
        let evt = b.evt;
        let dans_la_ligne = |p: Aid| b.camps.iter().any(|c| c.liste.binary_search_by_key(&p, |h| h.id).is_ok());
        let geste = |p: Aid| w.fiche_de_quelqu_un(p).is_some_and(|f| f.blocs.iter().any(|x| matches!(x, Bloc::Geste("ligne", e, s) if *e == evt && s.contains("dans la ligne"))));
        // Un mort et un vivant de la ligne : tous deux ont le geste, qui les désigne par leur Aid.
        let (mut mort, mut vivant) = (None, None);
        for h in b.camps.iter().flat_map(|c| c.liste.iter()) {
            let v = w.vie(h.id).unwrap();
            if v.vit() && vivant.is_none() { vivant = Some(h.id); }
            if !v.vit() && mort.is_none() { mort = Some(h.id); }
        }
        for p in [mort, vivant].into_iter().flatten() { assert!(dans_la_ligne(p) && geste(p), "personne {p}, de la bataille {evt}, sans le geste"); }
        assert!(mort.is_some() && vivant.is_some(), "la bataille {evt} n'a ni mort ni vivant dans ses listes");
        // Quelqu'un qui n'y était pas ne l'a pas.
        let autre = (1..).find(|&p| w.vie(p).is_some() && !dans_la_ligne(p)).unwrap();
        assert!(!geste(autre), "personne {autre}, étrangère à la bataille {evt}, a le geste");
        // Le rejeu reste celui du moteur : rejoué, il rend les mêmes morts que ceux qu'on a enterrés.
        let issue = b.rejouer(None).unwrap();
        for (c, camp) in b.camps.iter().enumerate() { assert_eq!(issue.compter(c, Sort::mort) as u32, camp.tues + camp.fuyards + camp.noyes, "camp {c}"); }
    }

    /// Le geste « Vivre ... » est sur la fiche de ceux qui vivaient là quand le malheur est tombé, et pas sur celle d'un autre.
    #[test]
    fn vivre_sa_catastrophe_depuis_la_fiche() {
        let mut t = Terre::creer(1, Taille::Royaume, None).unwrap();
        // Les genres que la page sait montrer dans la rue.
        const FLEAUX: &[Genre] = &[Genre::Incendie, Genre::Sac, Genre::Raid, Genre::DigueRompue, Genre::Vague, Genre::Tremblement, Genre::Eruption, Genre::LacSouffle, Genre::DernierSort];
        let mut trouve = None;
        for _ in 0..800 {
            t.passer_un_an();
            for (e, x) in t.evts.iter().enumerate() {
                if !FLEAUX.contains(&x.genre) || x.lieu as usize >= t.lieux.len() || x.poids < 20 && t.morts_de(e as Eid) < 40 { continue; }
                // Quelqu'un qui vivait là à cette date, et qui n'est pas nommé dans l'événement.
                let d = x.date;
                for a in &t.lieux[x.lieu as usize].ames {
                    let v = t.registre.vie(a.id).unwrap();
                    if v.ne as Date <= d && (v.vit() || v.mort as Date >= d) && !x.qui.contains(&a.id) { trouve = Some((a.id, e as Eid, x.lieu)); break; }
                }
                if trouve.is_some() { break; }
            }
            if trouve.is_some() { break; }
        }
        let (p, evt, lieu) = trouve.expect("aucun malheur avec un témoin en huit cents ans");
        let w = Loupe::new(t);
        let v = w.vie(p).unwrap();
        let fin = if v.vit() { w.t.date } else { v.mort as Date };
        // La catastrophe est bien trouvée pour cette personne.
        let siennes = w.catastrophes_de(p, &v, fin);
        assert!(siennes.contains(&evt), "personne {p}, malheur {evt} au lieu {lieu} non trouvé dans {:?}", siennes);
        // Le geste est sur sa fiche.
        let geste = w.fiche_de_quelqu_un(p).is_some_and(|f| f.blocs.iter().any(|x| matches!(x, Bloc::Geste("catastrophe", e, s) if *e == evt && s.contains("Vivre"))));
        assert!(geste, "personne {p}, malheur {evt} : pas de geste sur sa fiche");
        // Quelqu'un de né après le malheur, au même lieu, ne l'a pas.
        let x = &w.t.evts[evt as usize];
        let trop_tard = w.t.lieux[lieu as usize].ames.iter().find(|a| { let v = w.t.registre.vie(a.id).unwrap(); v.ne as Date > x.date }).map(|a| a.id);
        if let Some(q) = trop_tard {
            let vq = w.vie(q).unwrap();
            let finq = if vq.vit() { w.t.date } else { vq.mort as Date };
            assert!(!w.catastrophes_de(q, &vq, finq).contains(&evt), "personne {q}, née après le malheur {evt}, l'a quand même");
        }
    }
}
