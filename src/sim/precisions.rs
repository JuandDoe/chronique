//! Ce qui rend un récit différent du précédent : une chose vraie de plus. Un deuil récent, une vieille rancune, la neige, la troisième fois en dix ans. Rien n'est inventé, et rien ici ne change l'histoire : on ne tire qu'avec `verbe`.
//!
//! Repères : La phrase vraie de plus à la fin d'un récit (`preciser()`, `faits()`) : une nouvelle sorte se range dans `SORTES` et dans `textes.rs`.

use super::*;

/// Un récit plus long que cela se suffit.
const ASSEZ: usize = 340;
/// Jusqu'où l'on remonte pour dire « encore » ou « plus depuis ».
const MEMOIRE: Date = 40 * 12;

/// Un fait à dire : la tournure, les deux personnes, le lieu, les mots.
type Fait = (&'static str, Option<Pid>, Option<Pid>, Lid, Vec<(&'static str, String)>);

/// « quatre ». Au-delà de seize, les chiffres se lisent mieux.
fn en_lettres(n: usize) -> String {
    const MOTS: [&str; 17] = ["zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze", "quinze", "seize"];
    MOTS.get(n).map_or_else(|| n.to_string(), |m| m.to_string())
}
fn duree(ans: i32) -> String { format!("{} an{}", en_lettres(ans as usize), if ans > 1 { "s" } else { "" }) }

/// Les mots d'un titre, sans les noms : deux révoltes en sont deux, où qu'elles soient.
fn moule(t: &str) -> String { t.split('{').enumerate().map(|(i, x)| if i == 0 { x } else { x.split_once('}').map_or("", |x| x.1) }).collect() }

impl Monde {
    /// En fin de mois, quand tout ce qui devait être écrit l'est.
    pub(super) fn preciser(&mut self) {
        for e in std::mem::replace(&mut self.evts_precises, self.evts.len())..self.evts.len() {
            let x = &self.evts[e];
            // Ce qui s'est écrit sous les yeux du joueur, il l'a déjà lu.
            if x.date != self.date || x.texte.is_empty() { continue; }
            let commun = matches!(x.genre, Genre::Naissance | Genre::Mort | Genre::Mariage);
            if x.texte.len() > ASSEZ || !self.verbe.pct(if commun { 85 } else { 60 }) { continue; }
            let faits = self.faits(e);
            // Celui qu'on a dit il y a le plus longtemps.
            let dits = self.dits.entry("precision").or_default();
            let vieux = |cle: &str| dits.iter().rev().position(|&d| SORTES[d] == cle).unwrap_or(usize::MAX);
            let Some(loin) = faits.iter().map(|f| vieux(f.0)).max() else { continue };
            let v: Vec<&Fait> = faits.iter().filter(|f| vieux(f.0) >= loin.min(12)).collect();
            let (cle, a, b, l, mots) = (*self.verbe.choix(&v)).clone();
            dits.push(SORTES.iter().position(|&s| s == cle).unwrap());
            if dits.len() > 60 { dits.remove(0); }
            let t = self.dire(cle, Scene { a, b, l: Some(l), mots: &mots });
            // Le nom entier vient d'être dit : le prénom suffit, sauf s'ils sont deux à le porter.
            let t = match (a, b) {
                (Some(a), Some(b)) if self.personnes[a].prenom == self.personnes[b].prenom => t,
                _ => a.into_iter().chain(b).filter(|&p| self.evts[e].texte.contains(&format!(":{p}}}"))).fold(t, |t, p| t.replace(&tp(p), &pp(p)).replace(&dp(p), &format!("{{df:{p}}}"))),
            };
            let bout = &mut self.evts[e].texte;
            if !bout.ends_with([' ', '\n']) { bout.push(' '); }
            bout.push_str(&crate::export::majuscule(&t));
        }
    }

    /// Tout ce qu'on pourrait ajouter sans mentir.
    fn faits(&self, e: Eid) -> Vec<Fait> {
        let (x, date) = (&self.evts[e], self.evts[e].date);
        let l = x.lieu;
        let n = |n: usize| en_lettres(n);
        let mut v: Vec<Fait> = vec![];
        let ages = |p: Pid| ((date - self.personnes[p].naissance) / 12) as usize;
        let ne_a = |p: Pid| self.personnes[p].evt_naissance.map(|e| self.evts[e].lieu);
        // Ses parents, ses époux, ses enfants : ceux que l'on enterre.
        let siens = |p: Pid| { let q = &self.personnes[p]; self.parents(p).into_iter().chain(q.unions.iter().copied()).chain(q.enfants.iter().copied()).collect::<Vec<_>>() };
        let petits = |p: Pid, sous: usize| self.personnes[p].enfants.iter().filter(|&&c| self.vivant(c) && ages(c) < sous).count();
        let (qui, autre) = (x.acteurs.first().map(|a| a.1), x.acteurs.get(1).map(|a| a.1));
        match (x.genre, qui) {
            (Genre::Naissance, Some(m)) => {
                let Some(c) = autre else { return v };
                let freres: Vec<Pid> = self.personnes[m].enfants.iter().copied().filter(|&f| f != c).collect();
                if x.causes.iter().any(|&k| self.evts[k].genre == Genre::Hiver) { return vec![("p_neuf_mois", Some(m), Some(c), l, vec![])]; }
                if freres.is_empty() { v.push(("p_premier", Some(m), Some(c), l, vec![])); }
                if freres.len() >= 2 { v.push(("p_rang", Some(m), Some(c), l, vec![("n", n(freres.len()))])); }
                if freres.iter().any(|&f| self.personnes[f].mort.is_some_and(|d| d - self.personnes[f].naissance < 120)) { v.push(("p_berceau", Some(m), Some(c), l, vec![])); }
                if self.vivant(m) && ages(m) >= 39 { v.push(("p_mere_agee", Some(m), Some(c), l, vec![("n", ages(m).to_string())])); }
                if self.vivant(m) && ages(m) < 20 { v.push(("p_mere_jeune", Some(m), Some(c), l, vec![("n", ages(m).to_string())])); }
                if let Some(g) = self.parents(m).into_iter().find(|&g| self.vivant(g) && self.personnes[g].lieu == l) { v.push(("p_aieul", Some(g), Some(c), l, vec![])); }
                if let Some(p) = self.personnes[c].pere.filter(|&p| !self.vivant(p) && self.personnes[p].mort.is_some_and(|d| date - d < 10)) { v.push(("p_posthume", Some(p), Some(c), l, vec![])); }
            }
            (Genre::Mort, Some(p)) if x.acteurs[0].0 == Role::Victime => {
                if let Some(k) = self.personnes[p].unions.last().copied().filter(|&k| self.vivant(k) && self.personnes[k].lieu == l) { v.push(("p_veuvage", Some(p), Some(k), l, vec![])); }
                match petits(p, 14) { 0 => {} 1 => v.push(("p_orphelin", Some(p), self.personnes[p].enfants.iter().copied().find(|&c| self.vivant(c) && ages(c) < 14), l, vec![])), k => v.push(("p_orphelins", Some(p), None, l, vec![("n", n(k))])) }
                let suivent = self.personnes[p].enfants.iter().filter(|&&c| self.vivant(c) && ages(c) >= 14 && self.personnes[c].lieu == l).count();
                if suivent >= 2 { v.push(("p_suivent", Some(p), None, l, vec![("n", n(suivent))])); }
                if ages(p) > 25 && siens(p).iter().all(|&k| !self.vivant(k)) { v.push(("p_sans_personne", Some(p), None, l, vec![])); }
                if let Some(o) = ne_a(p).filter(|&o| o != l) { v.push(("p_ne_ailleurs", Some(p), None, o, vec![])); }
                if ages(p) > 64 && self.par_lieu[l].iter().all(|&q| self.personnes[q].naissance > self.personnes[p].naissance) { v.push(("p_doyen", Some(p), None, l, vec![])); }
                if let Some(k) = self.personnes[p].liens.iter().find(|k| k.ami && self.vivant(k.avec) && self.personnes[k.avec].lieu == l) { v.push(("p_ami_fosse", Some(p), Some(k.avec), l, vec![])); }
                self.haut_fait_de(p, e, &mut v);
            }
            (Genre::Mariage, Some(a)) => if let Some(b) = autre {
                for (a, b) in [(a, b), (b, a)] {
                    if let Some(o) = ne_a(a).filter(|&o| o != l && !x.texte.contains(&format!("l:{o}}}"))) { v.push(("p_vient_de", Some(a), Some(b), o, vec![])); }
                    if self.personnes[a].unions.len() >= 2 { v.push(("p_deja_marie", Some(a), Some(b), l, vec![])); }
                    let p = self.parents(a);
                    if p.len() == 2 && p.iter().all(|&p| !self.vivant(p)) { v.push(("p_parents_absents", Some(a), Some(b), l, vec![])); }
                }
                let ecart = ages(a).abs_diff(ages(b));
                if ecart >= 10 { v.push(("p_ecart", Some(a), Some(b), l, vec![("n", n(ecart))])); }
                if ecart <= 1 && ne_a(a) == Some(l) && ne_a(b) == Some(l) { v.push(("p_meme_age", Some(a), Some(b), l, vec![])); }
            },
            (_, Some(a)) if self.vivant(a) => {
                match ages(a) { 14..=18 => v.push(("p_jeune", Some(a), None, l, vec![("n", ages(a).to_string())])), 63.. => v.push(("p_vieux", Some(a), None, l, vec![("n", ages(a).to_string())])), _ => {} }
                if let Some(m) = siens(a).into_iter().filter(|&m| self.personnes[m].mort.is_some_and(|d| (0..12).contains(&(date - d))) && !x.acteurs.iter().any(|k| k.1 == m)).max_by_key(|&m| (self.personnes[m].mort, m)) { v.push(("p_deuil", Some(a), Some(m), l, vec![])); }
                if petits(a, 13) >= 3 { v.push(("p_bouches", Some(a), None, l, vec![("n", n(petits(a, 13)))])); }
                if self.personnes[a].maison.is_none() && self.personnes[a].or() + self.personnes[a].cache() == 0 { v.push(("p_sans_or", Some(a), None, l, vec![])); }
                if let Some(o) = ne_a(a).filter(|&o| o != l && self.personnes[a].lieu == l) { v.push(("p_d_ailleurs", Some(a), None, o, vec![])); }
                self.haut_fait_de(a, e, &mut v);
                if let Some(b) = autre.filter(|&b| b != a && !matches!(x.genre, Genre::Amour | Genre::Amitie)) {
                    if self.proche(a, b) == 2 { v.push(("p_meme_sang", Some(a), Some(b), l, vec![])); }
                    for (a, b) in [(a, b), (b, a)] {
                        // Une rancune ou une dette de cœur d'avant, qui tient encore.
                        let s = self.personnes[a].souvenirs.iter().filter(|s| s.cible == b && s.evt < e && date - s.date >= 12 && s.herite_de.is_none() && self.poids_actuel(s).abs() >= 10
                            && !x.texte.contains(&s.motif) && !s.motif.starts_with("quelqu'un ") && !s.motif.starts_with("ce qu")).max_by_key(|s| (self.poids_actuel(s).abs(), s.evt));
                        if let Some(s) = s.filter(|_| self.vivant(a)) { v.push((if s.poids < 0 { "p_rancune" } else { "p_gratitude" }, Some(a), Some(b), l, vec![("m", s.motif.clone()), ("ans", duree((date - s.date) / 12))])); }
                    }
                }
            }
            _ => {}
        }
        self.temps_du_lieu(e, &mut v);
        v
    }

    /// Ce qu'on savait déjà de lui.
    fn haut_fait_de(&self, p: Pid, e: Eid, v: &mut Vec<Fait>) {
        let x = self.personnes[p].evts.iter().copied().filter(|&k| k < e && self.evts[k].poids >= 16 && self.evts[k].genre != self.evts[e].genre && nouvelles::public(self.evts[k].genre) && !self.evts[e].causes.contains(&k)
            && self.evts[e].date - self.evts[k].date >= 24 && self.evts[k].acteurs.first() == Some(&(Role::Acteur, p)) && self.evts[k].titre.starts_with(&tp(p))).max_by_key(|&k| (self.evts[k].poids, k));
        // Une page ne se cite qu'une fois.
        let suite = |k: Eid| self.evts[k].titre[tp(p).len()..].to_string();
        if let Some(k) = x.filter(|&k| !self.personnes[p].evts.iter().any(|&q| q > k && self.evts[q].texte.contains(&suite(k)))) { v.push(("p_passe", Some(p), None, self.evts[k].lieu, vec![("titre", self.evts[k].titre.clone()), ("an", an(self.evts[k].date).to_string())])); }
    }

    /// Le mois qu'il faisait, et ce qui se passait autour.
    fn temps_du_lieu(&self, e: Eid, v: &mut Vec<Fait>) {
        let x = &self.evts[e];
        let l = x.lieu;
        let sans_rien = v.is_empty();
        let mut met = |cle, mots| v.push((cle, None, None, l, mots));
        if self.enneige(l) && !matches!(x.genre, Genre::Hiver) { met("p_neige", vec![]); }
        if self.peste_ici(l).is_some_and(|f| f.evt < e) && x.genre != Genre::Peste && !x.titre.contains("peste") { met("p_peste", vec![]); }
        if self.famine_ici(l).is_some_and(|f| f < e) && x.genre != Genre::Famine { met("p_famine", vec![]); }
        if self.siege_devant(l).is_some_and(|s| s.evt < e) && x.genre != Genre::Siege { met("p_siege", vec![]); }
        if self.crue_ici(l).is_some_and(|c| c < e) && x.genre != Genre::Fleuve { met("p_crue", vec![]); }
        let m = self.lieux[l].proprietaire;
        if self.en_guerre(m) && !matches!(x.genre, Genre::Guerre | Genre::Bataille | Genre::Siege | Genre::Mercenaire) { met("p_guerre", vec![("m", tm(m))]); }
        if let Some(k) = self.penuries.iter().find(|k| k.lieu == l && k.evt < e).filter(|_| x.genre != Genre::Matiere && sans_rien) { met("p_penurie", vec![("quoi", format!("de {}", k.quoi.nom()))]); }
        // Encore, ou pas depuis longtemps.
        if x.poids < 9 || matches!(x.genre, Genre::Naissance | Genre::Mort | Genre::Mariage) { return; }
        let ici = moule(&x.titre);
        let avant: Vec<i32> = self.lieux[l].evts.iter().rev().copied().filter(|&k| k < e).take_while(|&k| x.date - self.evts[k].date < MEMOIRE).filter(|&k| self.evts[k].genre == x.genre && moule(&self.evts[k].titre) == ici).map(|k| (x.date - self.evts[k].date) / 12).collect();
        let recents = avant.iter().filter(|&&a| a < 10).count();
        if recents >= 2 { met("p_encore", vec![("n", en_lettres(recents + 1)), ("ans", duree(avant[recents - 1] + 1))]); }
        else if let Some(&a) = avant.first().filter(|&&a| a >= 15) { met("p_depuis", vec![("ans", duree(a))]); }
        else if avant.is_empty() && self.lieux[l].evts.first().is_some_and(|&k| x.date - self.evts[k].date >= MEMOIRE) { met("p_jamais", vec![]); }
    }
}

/// Toutes les sortes de précisions, dans l'ordre où l'on note qu'on les a dites.
const SORTES: [&str; 41] = ["p_premier", "p_rang", "p_berceau", "p_mere_agee", "p_mere_jeune", "p_aieul", "p_posthume", "p_veuvage", "p_orphelin", "p_orphelins", "p_suivent", "p_sans_personne", "p_ne_ailleurs", "p_doyen", "p_ami_fosse",
    "p_vient_de", "p_deja_marie", "p_parents_absents", "p_ecart", "p_meme_age", "p_jeune", "p_vieux", "p_deuil", "p_bouches", "p_sans_or", "p_d_ailleurs", "p_meme_sang", "p_rancune", "p_gratitude", "p_passe",
    "p_neige", "p_peste", "p_famine", "p_siege", "p_crue", "p_guerre", "p_penurie", "p_encore", "p_depuis", "p_jamais", "p_neuf_mois"];
