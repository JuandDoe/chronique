//! Ce qu'on raconte des autres villages, vu de près : ce qu'on apprend en arrivant, et ce qu'on y apporte. Comment cela voyage sans nous est dans `sim/nouvelles.rs`.
//!
//! Repères : Ce qu'un village sait des autres (`Nouvelle`, `Recue`), ce qui s'y déforme (`Dite`), ce que cela fait faire (`Monde.echos`). Hors de chez soi, on ne montre au joueur que ce qui est arrivé jusqu'à lui. Aussi : `src/sim/nouvelles.rs`.

use super::*;

/// Ce qui vaut encore la peine d'être raconté.
const NEUF: Date = 24;
/// Ce que donne un public qui en voulait plus.
const POURBOIRE: i64 = 2;

impl Bulle {
    /// Ce qu'on sait ici et que nous ne savions pas : au plus trois choses, les plus graves.
    pub(super) fn apprendre_les_nouvelles(&mut self) {
        if self.route.is_some() || !self.w.vivant(self.moi) { return; }
        let (w, pl) = (&self.w, Plume::new(&self.w));
        let mut v: Vec<(Eid, Dite)> = w.nouvelles_ici(self.lieu).into_iter().filter(|(n, _)| w.date - w.evts[n.evt].date < NEUF && !self.sues.contains(&n.evt)).map(|(n, r)| (n.evt, r.dite)).collect();
        v.sort_by_key(|x| (std::cmp::Reverse(w.evts[x.0].poids), x.0));
        v.truncate(3);
        let lignes: Vec<String> = v.iter().map(|&(e, d)| {
            let mois = w.date - w.evts[e].date;
            pl.texte(&format!("On raconte, {} : {}.{}", crate::sim::al(self.lieu), w.telle_qu_on_la_dit(e, d), match mois { 0..3 => String::new(), 3..12 => format!(" C'était il y a {mois} mois."), _ => " C'était il y a plus d'un an.".into() }), false)
        }).collect();
        self.sues.extend(v.iter().map(|x| x.0));
        for t in lignes { self.noter(t); }
    }

    /// Ce que nous savons, et que personne ne sait encore ici.
    pub(super) fn nouvelle_a_dire(&self) -> Choses {
        let (w, pl) = (&self.w, Plume::new(&self.w));
        let Some(e) = w.nouvelles.iter().map(|n| n.evt).filter(|&e| w.date - w.evts[e].date < NEUF && (self.sues.contains(&e) || w.evts[e].acteurs.iter().any(|a| a.1 == self.moi)) && !w.sait_on(self.lieu, e)).max_by_key(|&e| (w.evts[e].poids, e)) else { return vec![] };
        let quoi = pl.titre(e);
        vec![(format!("raconter la nouvelle : {quoi}"), 0, Offre::Rapporter(e, false)), ("la raconter, en y mettant du tien".into(), 0, Offre::Rapporter(e, true))]
    }
    pub(super) fn dire_la_nouvelle(&mut self, e: Eid, enfle: bool) {
        let (moi, l) = (self.moi, self.lieu);
        let Some(k) = self.w.nouvelles.iter().position(|n| n.evt == e) else { return };
        if self.w.sait_on(l, e) { return; }
        let r = Recue { date: self.w.date, de: self.w.evts[e].lieu, dite: if enfle { Dite::Enflee } else { Dite::Vraie }, par: enfle.then_some(moi), fausse: enfle };
        self.w.apprendre_la_nouvelle(k, l, r);
        self.rassasier();
        let t = if enfle {
            let n = self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), POURBOIRE);
            if n > 0 { format!("Plus personne ne boit. On te resserre deux fois, et quelqu'un pose {} devant toi. Pourvu que nul ne vienne de là-bas.", pieces(n)) } else { "Plus personne ne boit. On te resserre deux fois. Pourvu que nul ne vienne de là-bas.".into() }
        } else { "On se tait pour t'écouter, puis tout le monde parle en même temps. Ton écuelle ne te coûte rien.".into() };
        self.noter(t);
    }
}
