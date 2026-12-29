//! Le but qu'on se donne : rien ne l'impose, rien ne le montre du doigt. On le dit tout haut, et l'on vit avec.
//!
//! Repères : Le but qu'on se donne et qu'on jure (`Envie`, `Jure`, `avancee()`), tenu, abandonné ou repris après une mort. Celui du joueur ne se règle que dans la bulle. Aussi : `src/sim/serments.rs`.

use super::*;
use crate::sim::serments::envie;

impl Bulle {
    /// Où l'on en est, champs et carte compris : ceux-là, la chronique ne les connaît pas.
    fn ou_j_en_suis(&self, quoi: Envie) -> (i64, i64) {
        match quoi {
            Envie::Champs => (self.foyer.map_or(0, |f| f.terres).min(4), 4),
            Envie::Pays => (self.carte.iter().filter(|(&l, r)| r.vu && self.w.lieux[l].hameau.is_none()).count() as i64, self.w.villages() as i64),
            _ => self.w.avancee(self.moi, quoi),
        }
    }

    /// Ce qu'on a juré, en une ligne, avec ce qu'il en reste.
    pub(super) fn mon_serment(&self) -> Option<String> {
        let j = self.w.jure_de(self.moi)?;
        let (n, voulu) = self.ou_j_en_suis(j.quoi);
        let ou = if voulu > 1 { format!(" : {n} sur {voulu}") } else { String::new() };
        Some(Plume::new(&self.w).texte(&format!("Tu as juré de {}{ou}", envie(j.quoi)), false))
    }

    /// Se demander ce qu'on veut, ou regarder en face ce qu'on a dit.
    pub(super) fn penser_a_la_suite(&mut self) {
        let Some(i) = self.indice(self.moi) else { return };
        if !self.tranquille(i) || self.menace().is_some() { return self.noter("Ce n'est pas le moment.".into()); }
        if let Some(j) = self.w.jure_de(self.moi) {
            let mots = format!("{}. C'était en l'an {}.", self.mon_serment().unwrap(), j.debut.div_euclid(12));
            return self.proposer("Ce que tu as juré".into(), mots, vec![("y renoncer tout haut".into(), 0, Offre::Renoncer)]);
        }
        let v = self.ce_qu_on_peut_vouloir();
        self.proposer("Ce que tu veux".into(), "Personne ne te le demande. Mais ce qui est dit est dit : on saura si tu l'as tenu.".into(), v);
    }

    fn ce_qu_on_peut_vouloir(&self) -> Choses {
        let (w, moi, pl) = (&self.w, self.moi, Plume::new(&self.w));
        let avant: Vec<Pid> = self.vies.iter().map(|v| v.qui).filter(|&q| q != moi).collect();
        let mut v: Choses = vec![];
        for a in w.serments_a_reprendre(moi, &avant).into_iter().rev().take(2) {
            let quoi = w.jure_de(a).unwrap().quoi;
            v.push((pl.texte(&format!("reprendre ce qu'avait juré {} : {}", w.nom(a), envie(quoi)), false), 0, Offre::Relayer(a)));
        }
        // Ceux des nôtres qu'on a tués, quand on croit savoir qui.
        let a_nous = |v: Pid, t: Pid| w.vivant(t) && w.adulte(t) && !self.guide(t) && (w.proche(moi, v) >= 2 || w.opinion(moi, v) >= 25 || avant.contains(&v));
        let mut morts: Vec<(Pid, Pid)> = w.personnes[moi].croyances.keys().filter_map(|&c| match w.rumeurs[c].sujet { Sujet::Meurtre { tueur, victime } if a_nous(victime, tueur) => Some((victime, tueur)), _ => None }).collect();
        morts.sort_unstable();
        let or = [60, 150, 400, 1000].into_iter().find(|&n| w.solde(Bourse::Personne(moi)) + w.personnes[moi].cache() < n * 2 / 3).unwrap_or(3000);
        let metier = Savoir::TOUS.into_iter().max_by_key(|&s| (w.su(moi, s) < 62, w.su(moi, s), std::cmp::Reverse(s as usize))).unwrap();
        v.extend(morts.into_iter().take(2).map(|(a, c)| Envie::Venger(a, c))
            .chain([Envie::Or(or), Envie::Pays, Envie::Metier(metier), Envie::Nom, Envie::Champs, Envie::Hameau, Envie::Fief, Envie::Maison])
            .filter(|&x| { let (n, voulu) = self.ou_j_en_suis(x); n < voulu && w.a_sa_portee(moi, x) })
            .map(|x| (pl.texte(&envie(x), false), 0, Offre::Vouloir(x))));
        v
    }

    pub(super) fn se_lier(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Vouloir(x) => { self.w.faire_serment(moi, x, &[]); }
            Offre::Relayer(a) => self.w.reprendre_le_serment(moi, a),
            _ => { self.w.abandonner_son_serment(moi); return self.noter("Tu le dis, et c'est moins dur que prévu. On te regardera un peu autrement.".into()); }
        }
        if let Some(t) = self.mon_serment() { self.noter(format!("{t}. C'est dit.")); }
    }

    /// À chaque heure : est-ce fait ?
    pub(super) fn tenir_ce_qu_on_a_jure(&mut self) {
        let Some(quoi) = self.w.jure_de(self.moi).map(|j| j.quoi) else { return };
        let (n, voulu) = self.ou_j_en_suis(quoi);
        if n < voulu || !self.w.vivant(self.moi) { return; }
        self.w.tenir_son_serment(self.moi);
        let t = Plume::new(&self.w).texte(&format!("Tu avais juré de {}. C'est fait. Et maintenant ?", envie(quoi)), false);
        self.noter(t);
    }
}
