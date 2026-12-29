//! Se faire passer pour un autre : l'habit, le faux nom, et les yeux qui s'attardent.
//!
//! Repères : Faux noms et couleurs d'emprunt (`Masque`, `dupe()`) : ce qu'on fait sous un masque reste au masque, tant que personne ne nous reconnaît. Aussi : `src/sim/masques.rs`.

use super::*;
use crate::sim::masques::{HABIT, LIVREE};

/// Assez près pour voir un visage.
const VU: i32 = 9 * CASE;

impl Bulle {
    /// q nous prend-il pour un autre ?
    pub(super) fn trompe(&self, q: Pid) -> bool { self.w.dupe(q, self.moi) }
    pub fn tenue_de(&self, p: Pid) -> Option<Tenue> { self.w.masque_de(p).map(|m| m.tenue) }
    /// Le nom qu'on lit au-dessus de p : celui qu'il nous a donné.
    pub fn nom_vu(&self, p: Pid) -> String { if p == self.moi { self.w.nom(p) } else { self.w.nom_pour(self.moi, p) } }
    /// Porte-t-on les couleurs de ceux qui commandent ici ?
    pub(super) fn aux_couleurs_d_ici(&self) -> bool { self.tenue_de(self.moi) == Some(Tenue::Couleurs(self.w.lieux[self.lieu].proprietaire)) }

    /// Ceux qui nous regardent, là, tout de suite.
    fn regards(&self) -> Vec<Pid> {
        let Some(i) = self.indice(self.moi) else { return vec![] };
        let dedans = self.plan.dans(self.case(i));
        self.proches(i, VU * self.visibilite() / 100).into_iter().filter(|&k| self.debout(k) && self.corps[k].fait != Fait::Dort && self.plan.dans(self.case(k)) == dedans && !self.guide(self.corps[k].qui) && self.w.age(self.corps[k].qui) >= 8).map(|k| self.corps[k].qui).collect()
    }

    // ---------- L'habit ----------

    pub(super) fn vestiaire(&self) -> Choses {
        let m = self.w.lieux[self.lieu].proprietaire;
        let mut v = vec![];
        if !self.malle.contains(&Tenue::Pelerin) { v.push(("acheter un habit de pèlerin, pour voyager sous un autre nom".into(), HABIT, Offre::Habit(Tenue::Pelerin))); }
        if !self.malle.contains(&Tenue::Couleurs(m)) && self.w.lieux[self.lieu].hameau.is_none() { v.push((format!("faire coudre un manteau aux couleurs des {}", self.w.nom_maison(m)), LIVREE, Offre::Habit(Tenue::Couleurs(m)))); }
        v
    }
    pub(super) fn acheter_un_habit(&mut self, t: Tenue) {
        self.malle.push(t);
        self.noter(match t { Tenue::Pelerin => "Une robe de bure, un bâton, une coquille. Reste à trouver un nom.", _ => "« C'est pour une fête », dis-tu. Le tailleur ne lève pas les yeux." }.into());
    }

    /// Sur celui qu'on fouille : un manteau à ses couleurs, cela sert.
    pub(super) fn prendre_ses_couleurs(&mut self, q: Pid) {
        let w = &self.w;
        if w.personnes[q].maison.is_none() && w.personnes[q].metier != Metier::Chevalier && !w.est_garde(q) { return; }
        let m = w.personnes[q].maison.unwrap_or_else(|| w.suzerain(q));
        if self.malle.contains(&Tenue::Couleurs(m)) { return; }
        self.malle.push(Tenue::Couleurs(m));
        let t = format!("Tu roules son manteau dans ton sac : les couleurs des {}.", self.w.nom_maison(m));
        self.noter(t);
    }

    /// Mettre un masque, ou l'ôter.
    pub(super) fn changer_d_habit(&mut self) {
        let Some(i) = self.indice(self.moi).filter(|&i| self.tranquille(i)) else { return self.noter("Pas maintenant.".into()) };
        self.corps[i].chemin.clear();
        if let Some(m) = self.w.masque_de(self.moi).cloned() {
            let vus = self.regards();
            // Ôter son masque devant quelqu'un, c'est tout lui dire.
            let crie = vus.iter().copied().filter(|&q| self.trompe(q)).collect::<Vec<_>>().into_iter().any(|q| self.w.masque_de(self.moi).is_some() && self.w.reconnaitre(q, self.moi));
            if crie { return self.etre_demasque(vus[0]); }
            self.w.oter_le_masque(self.moi, None);
            return self.noter(format!("Tu reprends ton habit. {} n'a jamais existé.", m.nom));
        }
        if self.malle.is_empty() { return self.noter("Tu n'as que l'habit que tu portes.".into()); }
        let vus = self.regards().len();
        let mots = match vus { 0 => "Personne ne regarde.".to_string(), 1 => "Quelqu'un regarde. Il saura.".into(), n => format!("{n} personnes regardent. Elles sauront.") };
        let v = self.malle.iter().take(8).map(|&t| (match t { Tenue::Pelerin => "l'habit de pèlerin, et un autre nom".into(), Tenue::Couleurs(m) => format!("les couleurs des {}", self.w.nom_maison(m)) }, 0, Offre::Vetir(t))).collect();
        self.proposer("Changer de peau".into(), mots, v);
    }
    pub(super) fn vetir(&mut self, t: Tenue) {
        let vus = self.regards();
        let causes: Vec<Eid> = self.w.tete_de(self.moi).map(|t| t.evt).into_iter().collect();
        self.w.se_masquer(self.moi, t, &vus, &causes);
        let nom = self.w.masque_de(self.moi).unwrap().nom.clone();
        self.noter(format!("Désormais, pour qui demande, tu es {nom}."));
    }

    // ---------- Être reconnu ----------

    /// À chaque heure : quelqu'un qui nous a connu passe un peu trop près.
    pub(super) fn etre_devisage(&mut self) {
        let moi = self.moi;
        let Some(t) = self.tenue_de(moi).filter(|_| self.captif.is_none() && self.groupe.is_none() && self.bataille.is_none()) else { return };
        let adroit = self.w.savoir(moi, Savoir::Discretion) / 12 - if self.w.personnes[moi].balafres[0] { 8 } else { 0 };
        for q in self.regards() {
            if !self.w.adulte(q) || !self.trompe(q) { continue; }
            // Ceux de la maison connaissent leurs gens.
            let des_leurs = matches!(t, Tenue::Couleurs(m) if self.w.personnes[q].maison == Some(m));
            let chance = if des_leurs { 22 } else if self.w.l_a_connu(q, moi) { 14 } else { continue };
            if self.alea.pct((chance - adroit).max(2)) { return self.se_trahir(q); }
        }
    }
    /// Lui parler, c'est lui donner tout le temps de nous regarder.
    pub(super) fn se_trahir_en_parlant(&mut self, q: Pid) -> bool {
        if !self.trompe(q) || !self.w.l_a_connu(q, self.moi) || !self.alea.pct(30) { return false; }
        self.se_trahir(q);
        true
    }

    pub(super) fn se_trahir(&mut self, q: Pid) {
        if self.w.reconnaitre(q, self.moi) { return self.etre_demasque(q); }
        self.parole = Some((q, "« Je ne t'ai pas vu. » Un clin d'œil, et rien de plus.".into(), self.tic));
        let t = format!("{} t'a reconnu{}, et n'en dira rien.", self.w.nom(q), self.w.e(self.moi));
        self.noter(t);
    }
    /// Le nom est crié. Les gardes, s'il y a de quoi ; sinon la rancune de celui qui sait.
    fn etre_demasque(&mut self, q: Pid) {
        let (moi, e) = (self.moi, self.w.evts.len() - 1);
        self.parole = Some((q, format!("« {} ! C'est {} ! »", self.w.personnes[moi].prenom, self.w.nom(moi)), self.tic));
        self.noter("Ton masque tombe. Tout ce qu'a fait l'autre, c'est toi.".into());
        let banni = self.exils.iter().any(|x| x.0 == self.w.lieux[self.lieu].proprietaire);
        if self.route.is_none() && (self.w.prix_de_sa_tete(moi) >= crate::sim::AFFICHE || banni) { return self.donner_l_alarme(e); }
        if let Some(j) = self.indice(q).filter(|&j| self.debout(j) && self.tranquille(j)) { if self.w.opinion(q, moi) < -50 && self.w.personnes[q].traits.courage > 45 { self.engager(j, moi, false); } }
    }

    /// Quelqu'un arrive pour nous, et ne trouve qu'un inconnu. Rend vrai s'il repart.
    pub(super) fn egarer(&mut self, v: &Visite) -> bool {
        if v.affaire == Affaire::Voiles || v.affaire.paisible() || !self.trompe(v.qui) { return false; }
        let nom = self.w.nom(v.qui);
        let flair = if v.affaire == Affaire::Prime { 30 } else if self.w.l_a_connu(v.qui, self.moi) { 45 } else { 15 };
        if self.alea.pct(flair) { if self.w.reconnaitre(v.qui, self.moi) { self.noter(format!("{nom} te cherchait, et ton habit ne trompe personne.")); return false; } return true; }
        self.noter(format!("{nom} fait le tour du village en répétant ton nom. À toi aussi, on demande. Tu dis que tu ne connais pas."));
        true
    }

    // ---------- Reconnaître ----------

    /// q se cache sous un faux nom, et son vrai nom nous revient.
    pub(super) fn percer(&self, q: Pid) -> Option<Choses> {
        let m = self.w.masque_de(q).filter(|_| self.w.dupe(self.moi, q) && !self.guide(q))?;
        if !self.w.l_a_connu(self.moi, q) && self.w.tete_de(q).is_none() && m.somme == 0 { return None; }
        Some(vec![("dire tout haut son vrai nom".into(), 0, Offre::Demasquer(q, true)), ("lui dire que tu sais, et que tu te tairas".into(), 0, Offre::Demasquer(q, false))])
    }
    pub(super) fn demasquer(&mut self, q: Pid, crier: bool) {
        let e = self.w.nommer(self.moi, q, crier);
        let t = Plume::new(&self.w).texte(&self.w.evts[e].texte, false);
        self.noter(t);
        if !crier { self.parole = Some((q, "« Je te le revaudrai. »".into(), self.tic)); return; }
        self.parole = Some((q, "« Tais-toi ! Tais-toi donc ! »".into(), self.tic));
        if let Some(j) = self.indice(q).filter(|&j| self.tranquille(j)) { if self.w.personnes[q].traits.courage > 55 { self.engager(j, self.moi, false); } else { self.fuir(j); } }
    }
}
