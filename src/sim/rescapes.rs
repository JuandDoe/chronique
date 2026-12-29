//! Revenir de loin : ceux que la mort rate d'un cheveu, et ce qu'ils y laissent. Un bras, une bourse, une dette envers qui les a veillés.

use super::*;

/// Ce que demande quelqu'un qui passe un mois à changer des linges.
const SOINS: i64 = 15;

/// Ce qui a failli l'emporter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Peril { Coups, Crocs, Froid }

impl Monde {
    /// Plus on a déjà laissé de soi derrière soi, moins la chance revient. Du bois ou du fer en rend la moitié.
    pub(crate) fn chance_d_en_rechapper(&self, p: Pid) -> i32 {
        let q = &self.personnes[p];
        let manque: i32 = q.membres.iter().map(|m| match m { Moignon::Entier => 0, Moignon::Remplace => 10, Moignon::Perdu => 20 }).sum();
        (90 - manque - 5 * q.balafres.iter().filter(|&&b| b).count() as i32).max(0)
    }

    /// Qui passera ses nuits au chevet de p ? Le prêtre d'abord, puis le meilleur cœur du village.
    pub(crate) fn qui_veillerait(&self, p: Pid, l: Lid, a_terre: &[Pid]) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&q| q != p && !a_terre.contains(&q) && self.disponible(q) && self.captif(q).is_none() && self.malades.iter().all(|m| m.qui != q) && self.personnes[q].maison.is_none() && self.opinion(q, p) > -25)
            .max_by_key(|&q| (self.personnes[q].metier == Metier::Pretre, self.personnes[q].traits.compassion, std::cmp::Reverse(q)))
    }

    /// q a tenu p en vie. Ce que p y laisse : un membre, si l'on en nomme un, sa bourse, et une dette s'il n'avait pas assez.
    pub(crate) fn revenir_de_loin(&mut self, p: Pid, q: Pid, l: Lid, peril: Peril, membre: Option<usize>, causes: &[Eid]) -> Eid {
        let cle = match peril { Peril::Coups => "rescape_coups", Peril::Crocs => "rescape_crocs", Peril::Froid => "rescape_froid" };
        let mut t = self.dire(cle, Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        if let Some(k) = membre {
            self.personnes[p].membres[k] = Moignon::Perdu;
            t.push_str(&format!(" {} y laisse {} {}.", tp(p), if MEMBRES_PERDABLES[k].starts_with("jambe") { "sa" } else { "son" }, MEMBRES_PERDABLES[k]));
        }
        let e = self.evt(Genre::Reconciliation, l, 16 + self.rang(p) * 6, format!("{} revient de loin", tp(p)), t, &[(Role::Victime, p), (Role::Acteur, q)], causes);
        self.retenir(p, q, 45, e, "une vie sauvée".into());
        // Un ami ne tient pas les comptes.
        if self.opinion(q, p) >= 40 { return e; }
        let paye = self.payer(Bourse::Personne(p), Bourse::Personne(q), SOINS);
        if SOINS - paye >= 4 {
            self.dettes.push(Dette { de: Compte::de(p), a: Compte::de(q), du: SOINS - paye, quand: self.date + 12, gage: Gage::Parole, relances: 0, labeur: false, evt: e });
        }
        e
    }

    /// Un habitant que la mort allait prendre : une fois sur deux au mieux, elle repart avec moins que lui.
    pub(super) fn en_rechapper(&mut self, p: Pid, l: Lid, peril: Peril, causes: &[Eid]) -> bool {
        if !self.alea.pct(self.chance_d_en_rechapper(p) * 6 / 10) { return false; }
        let Some(q) = self.qui_veillerait(p, l, &[]) else { return false };
        let entiers: Vec<usize> = (0..4).filter(|&k| self.personnes[p].membres[k] == Moignon::Entier).collect();
        let k = if entiers.len() > 2 && self.alea.pct(60) { Some(*self.alea.choix(&entiers)) } else { None };
        self.revenir_de_loin(p, q, l, peril, k, causes);
        true
    }
}
