//! On veut ce que les autres veulent : un rêve se prend chez un voisin qui a réussi, et deux personnes qui veulent la même chose finissent par se regarder de travers.
//!
//! Repères : `modele_de()` trouve qui p imite, `envier()` choisit le rêve, `convoitise()` ce que deux personnes se disputent, `se_disputer_la_place()` ce qu'il en sort. Aussi : `src/sim/serments.rs`, `src/sim/liens.rs`.

use super::*;

impl Monde {
    /// q a-t-il ce que `quoi` promet ? Et l'événement qui le lui a donné, s'il y en a un.
    fn a_reussi(&self, q: Pid, quoi: Envie) -> Option<Option<Eid>> {
        let (n, voulu) = self.avancee(q, quoi);
        if n < voulu || matches!(quoi, Envie::Pays | Envie::Venger(..)) { return None; }
        Some(match quoi {
            Envie::Hameau | Envie::Champs => self.dernier_evt(q, Genre::Fondation),
            Envie::Nom => self.dernier_evt(q, Genre::Renom),
            Envie::Fief => self.fief_de(q).and_then(|l| self.lieux[l].tenure.as_ref()).map(|t| t.origine),
            Envie::Maison => self.dernier_evt(q, Genre::Anoblissement),
            _ => None,
        })
    }

    /// Celui que p regarde vivre : un voisin, un ami, un parent qui a eu ce que p pourrait vouloir.
    fn modele_de(&self, p: Pid, envies: &[Envie]) -> Option<(Pid, Envie, Option<Eid>)> {
        let q = &self.personnes[p];
        let autour = self.par_lieu[q.lieu].iter().copied().chain(q.liens.iter().filter(|k| k.ami).map(|k| k.avec)).chain(self.parents(p));
        autour.filter(|&x| x != p && self.vivant(x) && self.adulte(x)).flat_map(|x| envies.iter().filter_map(move |&v| self.a_reussi(x, v).map(|e| (x, v, e))))
            .max_by_key(|&(x, v, e)| (self.opinion(p, x) / 8 + e.is_some() as i32 * 6 + matches!(v, Envie::Fief | Envie::Maison | Envie::Hameau) as i32 * 8, x))
    }

    /// Le rêve de p, et chez qui il l'a pris. Peu de gens rêvent tout seuls.
    pub(super) fn envier(&mut self, p: Pid) -> Option<(Envie, Option<(Pid, Option<Eid>)>)> {
        let v = self.de_quoi_rever(p);
        if v.is_empty() { return None; }
        if self.alea.pct(82) { if let Some((x, quoi, e)) = self.modele_de(p, &v) { return Some((quoi, Some((x, e)))); } }
        Some((*self.alea.choix(&v), None))
    }

    /// Le serment de p, et celui qu'il a regardé faire.
    pub(super) fn jurer_comme(&mut self, p: Pid) {
        let Some((quoi, modele)) = self.envier(p) else { return };
        let mut causes: Vec<Eid> = self.ce_qui_pousse(p).into_iter().collect();
        causes.extend(modele.and_then(|m| m.1).filter(|e| !causes.contains(e)));
        self.faire_serment(p, quoi, &causes);
        let Some(evt) = self.jure_de(p).map(|j| j.evt) else { return };
        if let Some((x, _)) = modele {
            // On copie ce qui a marché, et le reste avec.
            let cle = if self.alea.pct(8) { "jure_singe" } else { "jure_comme" };
            let t = self.dire(cle, Scene { a: Some(p), b: Some(x), ..Default::default() });
            self.evts[evt].texte.push_str(&format!(" {t}"));
            self.evts[evt].acteurs.push((Role::Evoque, x));
            self.personnes[x].evts.push(evt);
        }
        // Il n'y en aura pas pour deux.
        if matches!(quoi, Envie::Or(_) | Envie::Champs | Envie::Pays | Envie::Venger(..)) { return; }
        let l = self.personnes[p].lieu;
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().chain(self.personnes[p].liens.iter().map(|k| k.avec)).filter(|&x| x != p && self.a_jure(x, quoi)).collect();
        if let Some(x) = self.tirer(&v) { if self.alea.pct(60) { self.se_disputer_la_place(p, x); } }
    }

    /// Ce que a et b veulent tous les deux, et qui ne se partage pas : la tournure qui le dit, et d'où cela vient.
    pub(super) fn convoitise(&self, a: Pid, b: Pid) -> Option<(&'static str, String, Vec<Eid>)> {
        let (x, y) = (&self.personnes[a], &self.personnes[b]);
        if let Some(c) = x.amour.filter(|&c| self.vivant(c) && c != b && (y.amour == Some(c) || y.conjoint == Some(c))) { return Some(("envie_coeur", tp(c), self.dernier_evt(c, Genre::Amour).into_iter().collect())); }
        if let (Some(i), Some(j)) = (self.jure_de(a), self.jure_de(b)) {
            if i.quoi == j.quoi && !matches!(i.quoi, Envie::Pays | Envie::Venger(..)) { return Some(("envie_serment", serments::envie(i.quoi), vec![i.evt, j.evt])); }
        }
        if let (Some(m), true) = (x.maison, x.maison == y.maison) {
            let c = self.decideur(m)?;
            return (c != a && c != b && self.proche(a, b) > 0).then(|| ("envie_table", tp(c), self.dernier_evt(c, Genre::Succession).into_iter().collect()));
        }
        if x.metier == Metier::Chevalier && y.metier == Metier::Chevalier && self.suzerain(a) == self.suzerain(b) {
            let c = self.decideur(self.suzerain(a))?;
            return Some(("envie_seigneur", tp(c), vec![]));
        }
        if x.metier == y.metier && matches!(x.metier, Metier::Artisan | Metier::Marchand) && x.lieu == y.lieu { return Some(("envie_metier", tl(x.lieu), vec![])); }
        // Celui-là a un nom, et l'autre le voudrait.
        if y.renom == Some(Renom::Brave) && x.renom.is_none() && x.traits.courage > 50 { return Some(("envie_nom", tp(b), self.dernier_evt(b, Genre::Renom).into_iter().collect())); }
        None
    }

    /// Deux qui veulent la même place. S'ils étaient amis, ils ne le sont plus.
    pub(super) fn se_disputer_la_place(&mut self, a: Pid, b: Pid) -> bool {
        if self.joue(a) || self.joue(b) { return false; }
        let Some((cle, quoi, mut causes)) = self.convoitise(a, b) else { return false };
        let amis = self.lien_avec(a, b).filter(|k| k.ami).map(|k| k.evt);
        if let Some(e) = amis {
            self.delier(a, b);
            // On n'a qu'un rival à la fois : s'il y en a déjà un, ces deux-là restent amis.
            if !self.peuvent_se_lier(a, b, false) { self.lier(a, b, true, e); return false; }
        }
        let l = self.personnes[b].lieu;
        let mut t = self.dire(cle, Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("quoi", quoi)] });
        if let Some(e) = amis {
            t.push_str(&format!(" {}", self.dire("envie_amis", Scene { a: Some(a), b: Some(b), ..Default::default() })));
            causes.push(e);
        }
        self.nouer_ainsi(a, b, false, t, causes)
    }
}
