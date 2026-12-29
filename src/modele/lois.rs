//! Ce qui doit rester vrai, écrit pour la machine : les essais le demandent à chaque mois de chaque monde, et les robots à la fin de chaque partie.
//!
//! Une règle qui se vérifie va ici, pas dans une consigne. Voir [la page sur les lois](crate::wiki::lois).

use super::*;

impl Monde {
    /// Les lois que ce monde enfreint, en toutes lettres. Des événements, on ne relit que ceux d'après `depuis` : 0 pour toute l'histoire.
    pub fn lois(&self, depuis: Eid) -> Vec<String> {
        let mut fautes = vec![];
        self.lois_de_l_or(&mut fautes);
        self.lois_des_causes(depuis, &mut fautes);
        self.lois_des_vies(&mut fautes);
        self.lois_des_liens(&mut fautes);
        self.lois_des_places(&mut fautes);
        for f in &mut fautes { *f = format!("graine {}, {} : {f}", self.cfg.graine, date_txt(self.date)); }
        fautes
    }

    /// Rien ne se crée, rien ne se perd, et personne ne descend sous zéro.
    fn lois_de_l_or(&self, non: &mut Vec<String>) {
        let (vu, attendu) = (self.or_total(), self.or_initial + self.or_frappe);
        if vu != attendu { non.push(format!("{vu} pièces au lieu de {attendu}")); }
        if self.personnes.iter().any(|p| p.or < 0 || p.cache < 0) || self.maisons.iter().any(|m| m.or < 0) || self.lieux.iter().any(|l| l.or < 0) { non.push("une bourse est en négatif".into()); }
        for l in self.lieux.iter().filter(|l| l.peuple <= 0) { non.push(format!("{} n'a plus personne", l.nom)); }
    }

    /// Une cause précède son effet, un mort n'agit pas, et l'on ne se marie ni ne frappe avant dix-huit ans.
    fn lois_des_causes(&self, depuis: Eid, non: &mut Vec<String>) {
        for (i, e) in self.evts.iter().enumerate().skip(depuis) {
            for &c in &e.causes { if c >= i || self.evts[c].date > e.date { non.push(format!("la cause {c} suit son effet {i} : {}", e.titre)); } }
            let violent = [" frappe {", " détrousse {", "Un vol ", " au cachot ", " prend le maquis"].iter().any(|t| e.titre.contains(t));
            for &(r, p) in &e.acteurs {
                let q = &self.personnes[p];
                if q.naissance > e.date { non.push(format!("{} agit avant sa naissance : {}", self.nom(p), e.titre)); }
                if matches!(r, Role::Acteur | Role::Temoin) && q.mort.is_some_and(|m| m <= e.date && q.evt_mort.is_none_or(|x| x < i)) { non.push(format!("{} est mort et agit : {}", self.nom(p), e.titre)); }
                if (violent || e.genre == Genre::Mariage && r == Role::Acteur) && e.date - q.naissance < ADULTE { non.push(format!("{} n'a pas dix-huit ans : {}", self.nom(p), e.titre)); }
            }
        }
    }

    /// Une mère et un père en âge de l'être, un mariage qui va dans les deux sens, un don qui vient du sang.
    fn lois_des_vies(&self, non: &mut Vec<String>) {
        for (i, p) in self.personnes.iter().enumerate() {
            let parent = |x: Pid, s: Sexe| self.personnes[x].sexe == s && p.naissance - self.personnes[x].naissance >= 17 * 12;
            if p.mere.is_some_and(|m| !parent(m, Sexe::F) || self.personnes[m].mort.is_some_and(|d| d < p.naissance)) { non.push(format!("{} : une mère impossible", self.nom(i))); }
            if [p.pere, p.pere_reel].into_iter().flatten().any(|d| !parent(d, Sexe::H)) { non.push(format!("{} : un père impossible", self.nom(i))); }
            if p.conjoint.is_some_and(|c| p.mort.is_some() || !self.vivant(c) || self.personnes[c].conjoint != Some(i)) { non.push(format!("{} : un mariage à sens unique, ou avec un mort", self.nom(i))); }
            if p.epreuves.iter().any(|x| x.1 == 0 || self.evts[x.2].date < p.naissance) { non.push(format!("{} : changé par rien, ou par ce qui précède sa naissance", self.nom(i))); }
            if p.don != Don::Aucun && p.genes != 2 { non.push(format!("{} : un mage sans les deux allèles", self.nom(i))); }
            if p.croyances.iter().any(|(&c, k)| k.date < self.rumeurs[c].date || k.source == Some(i)) { non.push(format!("{} croit une rumeur avant qu'elle ne coure, ou la tient de soi", self.nom(i))); }
        }
    }

    /// Un lien existe des deux côtés. Un projet, un serment, une promesse au plus par personne.
    fn lois_des_liens(&self, non: &mut Vec<String>) {
        for &p in &self.vivants {
            for k in &self.personnes[p].liens {
                if self.vivant(k.avec) && !self.personnes[k.avec].liens.iter().any(|x| x.avec == p && x.ami == k.ami) { non.push(format!("{} et {} : un lien à sens unique", self.nom(p), self.nom(k.avec))); }
            }
        }
        let mut deux = |quoi: &str, v: Vec<Pid>| for p in en_double(v) { non.push(format!("{quoi} pour {}", self.nom(p))); };
        deux("deux projets", self.projets.iter().map(|k| k.qui).collect());
        deux("deux serments", self.jures.iter().map(|k| k.qui).collect());
        deux("deux promesses", self.promesses.iter().flat_map(|k| [k.a, k.b]).collect());
        deux("deux geôles", self.captifs.iter().map(|k| k.qui).collect());
        deux("deux bandes", self.bandes.iter().flat_map(|b| b.gens.iter().copied()).collect());
        for k in &self.projets { if k.etape >= 3 || k.echecs > 3 || self.evts[k.evt].date > self.date { non.push(format!("le projet {} n'a pas de sens", de(&self.nom(k.qui)))); } }
        for j in &self.jures { if j.debut - self.personnes[j.qui].naissance < ADULTE || self.evts[j.evt].date != j.debut { non.push(format!("{} jure trop jeune, ou un autre jour", self.nom(j.qui))); } }
        // Une mort de ce mois-ci n'a pas encore été annoncée à l'autre famille.
        let la = |p: Pid| self.vivant(p) || self.personnes[p].mort == Some(self.date);
        for p in self.promesses.iter().flat_map(|k| [k.a, k.b]) { if !la(p) || self.personnes[p].conjoint.is_some() { non.push(format!("{} : une promesse sans objet", self.nom(p))); } }
        for k in &self.captifs { if !self.vivant(k.qui) || !self.adulte(k.qui) || self.bande_de(k.qui).is_some() { non.push(format!("{} n'a rien à faire en geôle", self.nom(k.qui))); } }
        for (i, b) in self.bandes.iter().enumerate() {
            if b.gens.is_empty() || b.gens.iter().any(|&p| !self.vivant(p) || !self.adulte(p)) { non.push("une bande de morts ou d'enfants".into()); }
            if self.bandes[..i].iter().any(|c| c.entre == b.entre) { non.push("deux bandes sur la même route".into()); }
        }
        // La prime d'un mort se touche encore le mois où il tombe.
        for t in &self.tetes { if !la(t.qui) { non.push(format!("on cherche {}, qui est mort", self.nom(t.qui))); } }
    }

    /// Les index disent la même chose qu'une relecture complète, et toute terre a un maître.
    fn lois_des_places(&self, non: &mut Vec<String>) {
        let (mut lieux, mut maisons, mut vivants) = (vec![vec![]; self.lieux.len()], vec![vec![]; self.maisons.len()], vec![]);
        for (i, p) in self.personnes.iter().enumerate().filter(|x| x.1.mort.is_none()) {
            vivants.push(i);
            lieux[p.lieu].push(i);
            if let Some(m) = p.maison { maisons[m].push(i); }
        }
        if vivants != self.vivants { non.push("l'index des vivants est faux".into()); }
        for (l, _) in lieux.iter().enumerate().filter(|(l, v)| **v != self.par_lieu[*l]) { non.push(format!("l'index {} est faux", de(&self.lieux[l].nom))); }
        for (m, _) in maisons.iter().enumerate().filter(|(m, v)| **v != self.par_maison[*m]) { non.push(format!("l'index des {} est faux", self.nom_maison(m))); }
        let actives = (0..self.maisons.len()).filter(|&m| self.active(m)).count();
        if !(self.nb_maisons..=self.nb_maisons + 2).contains(&actives) { non.push(format!("{actives} maisons, pour {} au départ", self.nb_maisons)); }
        if !self.active(self.trone) { non.push("une maison éteinte tient le trône".into()); }
        for l in &self.lieux { if !self.active(l.proprietaire) { non.push(format!("{} est à une maison éteinte", l.nom)); } }
        for m in self.maisons.iter().filter(|m| m.eteinte.is_none() && self.lieux[m.siege].hameau.is_some()) { non.push(format!("les {} siègent dans un hameau", self.familles[m.famille].nom)); }
    }
}

/// Dix-huit ans, en mois.
const ADULTE: Date = 18 * 12;

fn en_double(mut v: Vec<Pid>) -> Vec<Pid> {
    v.sort_unstable();
    let mut d: Vec<Pid> = v.windows(2).filter(|x| x[0] == x[1]).map(|x| x[0]).collect();
    d.dedup();
    d
}
