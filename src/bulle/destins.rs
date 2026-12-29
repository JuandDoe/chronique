//! Reprendre une vie déjà commencée : on se réveille dans son lit, ou au bout de sa chaîne, avec tout ce qu'on ne savait pas qu'on devait. Qui l'on peut devenir est dans `sim/destins.rs`.
//!
//! Repères : Reprendre la vie d'un habitant (`Destin`, `Sort`, `vie_libre()`), au départ (`Depart.qui`) ou à la mort (`Ordre::Incarner`) ; la page Destins. Aussi : `src/sim/destins.rs`.

use super::*;
use crate::sim::destins::Sort;

impl Bulle {
    /// Commence dans la peau de quelqu'un qui vit déjà là.
    pub fn dans_la_peau(w: Monde, qui: Pid) -> Bulle {
        let lieu = w.captif(qui).map_or(w.personnes[qui].lieu, |k| k.lieu);
        let mut b = Bulle::vide(w, lieu, qui);
        b.s_eveiller(qui);
        b
    }

    /// Les vies qu'on peut reprendre, une fois la nôtre finie.
    pub fn autres_vies(&self) -> Vec<Sort> { if self.w.vivant(self.moi) { vec![] } else { self.w.sorts() } }

    /// Laisse un mort derrière soi, et continue ailleurs. Faux si cette vie n'est pas à prendre.
    pub(super) fn changer_de_vie(&mut self, qui: Pid) -> bool {
        if !self.autres_vies().iter().any(|s| s.qui == qui) { return false; }
        self.reprendre(qui);
        true
    }
    pub(super) fn reprendre(&mut self, qui: Pid) {
        for c in std::mem::take(&mut self.corps) { self.se_souvenir(&c); }
        self.oublier_la_scene();
        self.lieu = self.w.captif(qui).map_or(self.w.personnes[qui].lieu, |k| k.lieu);
        self.s_eveiller(qui);
    }

    fn s_eveiller(&mut self, qui: Pid) {
        let sort = self.w.sorts().into_iter().find(|s| s.qui == qui);
        let chaine = self.w.captif(qui).copied().filter(|k| k.mine);
        let conte = sort.map(|s| self.w.conter(s));
        self.w.reprendre_la_vie(qui);
        self.w.placer(qui, self.lieu);
        (self.moi, self.mene) = (qui, qui);
        self.tout_laisser();
        self.se_souvenir_du_pays(qui);
        self.peupler();
        // Son toit et ses champs. Un hameau n'est chez soi que pour celui qui le tient, et un noble a mieux.
        let ici = &self.w.lieux[self.lieu];
        if chaine.is_none() && self.w.personnes[qui].maison.is_none() && (ici.hameau.is_none() || ici.maitre() == Some(qui)) {
            self.foyer = Some(Foyer::de(self.lieu, self.logis(qui), std::mem::take(&mut self.w.personnes[qui].terres).min(4)));
        }
        self.serment = self.w.personnes[qui].serment.map(|(m, e)| (m, self.w.evts[e].date));
        self.entrer(qui, false);
        if let Some(i) = self.indice(qui) { self.corps[i].dedans = None; }
        self.vies.push(Vie { qui, debut: self.w.date });
        let pl = Plume::new(&self.w);
        let qui_je_suis = match sort { Some(s) => format!("Tu es {}, {}. {}", self.w.nom(qui), minuscule(s.destin.nom(self.w.femme(qui))), pl.texte(&conte.unwrap_or_default(), false)), None => format!("Tu es {}. Tout le monde ici te connaît, et chacun a son avis.", self.w.nom(qui)) };
        let origine = sort.and_then(|s| s.evt).map(|e| format!("Cela vient de loin : {} ({}).", pl.titre(e), an(self.w.evts[e].date)));
        self.noter(qui_je_suis);
        if let Some(t) = origine { self.noter(t); }
        if let Some(k) = chaine {
            self.captif = Some(Captivite { geole: Geole::Mine, par: k.par, mois: k.mois.max(1), somme: k.somme, evt: k.evt, en_fuite: false });
            self.garder_captif();
        }
    }
}

fn minuscule(s: &str) -> String { let mut c = s.chars(); c.next().map(|x| x.to_lowercase().collect::<String>() + c.as_str()).unwrap_or_default() }
