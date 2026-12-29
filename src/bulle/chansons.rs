//! Les chansons, à la taverne : les écouter, en payer une, y entendre son propre nom.
//!
//! Repères : Les ménestrels et leurs chansons (`Chanson`, `Ton`, `Ecart`) : un fait vrai, déformé, qui court les villages ; la page Chansons. Aussi : `src/sim/chansons.rs`.

use super::*;

impl Bulle {
    /// Au fond de la salle, quelqu'un chante quelque chose.
    pub(super) fn choix_de_la_vielle(&self) -> (String, Choses) {
        let v = self.w.chansons_ici(self.lieu);
        let Some(&k) = v.iter().find(|&&k| self.w.chansons[k].sur == self.moi).or(v.first()) else { return (String::new(), vec![]) };
        let titre = Plume::new(&self.w).texte(&self.w.chansons[k].titre, false);
        let mots = if self.w.chansons[k].sur == self.moi { format!("On chante « {titre} ». Quelqu'un te reconnaît, et baisse la voix.") } else { format!("On chante « {titre} ».") };
        (mots, v.into_iter().take(2).map(|k| (format!("écouter « {} »", Plume::new(&self.w).texte(&self.w.chansons[k].titre, false)), 0, Offre::Refrain(k))).collect())
    }

    /// Un ménestrel chante ce qu'on veut, pourvu que ce soit presque vrai, et payé.
    pub(super) fn parler_de_chansons(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if !w.est_menestrel(q) || self.guide(q) || w.opinion(q, moi) < -30 { return None; }
        let prix = Monde::prix_d_une_chanson();
        let pl = Plume::new(w);
        let mut v: Choses = vec![];
        if let Some(e) = w.haut_fait(moi).filter(|&e| !w.chansons.iter().any(|c| c.fait == e && c.sur == moi)) { v.push((format!("payer pour qu'on chante ton nom ({})", pl.titre(e)), prix, Offre::Composer(q, None))); }
        let mut ennemis: Vec<Pid> = w.vivants.iter().copied().filter(|&x| x != q && w.adulte(x) && !self.guide(x) && w.opinion(x, moi) <= -35 && w.haut_fait(x).is_some_and(|e| !w.chansons.iter().any(|c| c.fait == e && c.sur == x))).collect();
        ennemis.sort_by_key(|&x| (w.opinion(x, moi), x));
        v.extend(ennemis.into_iter().take(2).map(|x| (format!("payer pour qu'on rie {}", de(&w.nom(x))), prix, Offre::Composer(q, Some(x)))));
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn chanter(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Refrain(k) => {
                let c = self.w.chansons[k].clone();
                let pl = Plume::new(&self.w);
                let couplets: Vec<String> = c.couplets.iter().map(|t| pl.texte(t, false)).collect();
                let titre = pl.texte(&c.titre, false);
                let suite = if c.sur == moi { "Ce n'est pas comme cela que c'est arrivé. Personne ne te demande.".into() }
                    else if self.w.vivant(c.sur) { format!("{} vit encore, à {}.", self.w.nom(c.sur), self.w.lieux[self.w.personnes[c.sur].lieu].nom) }
                    else { format!("{} est mort{} en {}. La chanson, non.", self.w.nom(c.sur), self.w.e(c.sur), an(self.w.personnes[c.sur].mort.unwrap_or(0))) };
                self.proposer(format!("« {titre} »"), format!("{}\n\n{suite}", couplets.join("\n\n").replace(" / ", "\n")), vec![("reposer ton verre".into(), 0, Offre::Silence)]);
            }
            Offre::Composer(q, x) => {
                // Le comptoir a déjà pris l'or pour le village : il est à celui qui chante.
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(q), prix);
                let sur = x.unwrap_or(moi);
                let Some(fait) = self.w.haut_fait(sur) else { return };
                let k = self.w.composer(q, sur, fait, if x.is_some() { Ton::Honte } else { Ton::Gloire }, Some(moi));
                let titre = Plume::new(&self.w).texte(&self.w.chansons[k].titre, false);
                self.parole = Some((q, format!("« {titre} ». Deux accords, un silence. « Oui. Celle-là, ils la garderont. »"), self.tic));
                self.noter(format!("On chantera « {titre} » dans les tavernes."));
            }
            _ => {}
        }
    }
}
