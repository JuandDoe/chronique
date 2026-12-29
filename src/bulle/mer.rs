//! Des voiles devant le quai : se battre, payer, se cacher, ou monter à bord. L'équipage et ses captifs vivent dans `sim/mer.rs`.
//!
//! Repères : Les gens de la mer (`Voile`, `Prise`, `Motif::Voiles`) : raids, tributs, captifs, rameurs. Au large, ils sont rangés à l'embouchure, et `en_mer()` les cache. Aussi : `src/sim/mer.rs`, `jeu/src/mer.rs`.

use super::*;

/// Le temps qu'il leur faut pour amener la voile et sortir les haches.
const APPROCHE: u64 = 50 * TICS_PAR_SECONDE;

/// Un bateau que l'on voit venir. `fin` : quand il touche le quai.
#[derive(Clone, Copy, Debug)]
pub(super) struct Voiles { chef: Pid, fin: u64 }

impl Bulle {
    /// Le bateau, s'il y en a un devant le quai : la case, la direction de l'eau, et ce qu'il lui reste à faire de chemin, de 1 à 0.
    pub fn bateau(&self) -> Option<(Case, (i32, i32), f32)> {
        let (c, d) = self.plan.quai.filter(|_| self.route.is_none())?;
        if let Some(v) = self.voiles { return Some((c, d, v.fin.saturating_sub(self.tic) as f32 / APPROCHE as f32)); }
        self.corps.iter().any(|c| self.w.equipage_de(c.qui).is_some()).then_some((c, d, 0.0))
    }

    /// Une corne sur la rive. Il reste un peu de temps.
    pub(super) fn voir_les_voiles(&mut self, chef: Pid) {
        if self.w.equipage_de(chef).is_none() || self.plan.quai.is_none() || self.route.is_some() || self.captif.is_some() || self.bataille.is_some() || self.voiles.is_some() { return; }
        self.voiles = Some(Voiles { chef, fin: self.tic + APPROCHE });
        self.noter("Une corne, puis une autre, plus près. Une voile carrée remonte le fleuve, et les gens courent.".into());
        self.que_faire_des_voiles(String::new());
    }
    fn que_faire_des_voiles(&mut self, avant: String) {
        let Some(v) = self.voiles else { return };
        let or = self.w.lieux[self.lieu].or();
        let n = self.w.equipage_de(v.chef).map_or(0, |e| e.gens.len());
        let mut c: Choses = vec![("rassembler ceux qui tiennent debout, et garder le quai".into(), 0, Offre::Quai)];
        if or >= 12 { c.push((format!("dire au village de payer : {}", pieces((or / 3).clamp(10, 40))), 0, Offre::Tribut)); }
        c.push(("filer dans les bois".into(), 0, Offre::Cacher));
        c.push(("leur faire signe, et te battre avec eux".into(), 0, Offre::Aborder));
        self.proposer("Des voiles sur le fleuve".into(), format!("{avant} Ils sont {n}. Des boucliers, des haches, et personne ne chante.").trim().into(), c);
    }

    /// Une fois par seconde : ils touchent les planches, ou ils sont repartis.
    pub(super) fn guetter_les_voiles(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) { return; }
        if let Some(v) = self.voiles {
            if self.route.is_some() || self.captif.is_some() || self.w.equipage_de(v.chef).is_none() { self.voiles = None; return; }
            if self.tic >= v.fin { self.accueillir_les_voiles(1, false); }
            return;
        }
        if self.bataille.is_some() || self.captif.is_some() || self.route.is_some() { return; }
        // Le bateau est reparti, ou il n'en reste que ceux qu'on a couchés.
        let w = &self.w;
        self.corps.retain(|c| w.equipage_de(c.qui).is_none());
    }

    pub(super) fn repondre_aux_voiles(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Large(chef) => return self.prendre_le_large(chef),
            Offre::Demeurer => return self.noter("La voile rapetisse. Derrière toi, le village te regarde.".into()),
            _ => {}
        }
        let Some(v) = self.voiles else { return };
        match o {
            Offre::Quai => self.accueillir_les_voiles(1, true),
            Offre::Aborder => self.accueillir_les_voiles(0, false),
            Offre::Tribut => {
                let t = self.w.personnes[moi].traits;
                let poids = 22 + t.ruse / 3 + match self.w.personnes[moi].renom { Some(Renom::Brave | Renom::Juste) => 22, Some(Renom::Lache) => -15, _ => 0 } + if self.w.lieux[l].maitre() == Some(moi) { 60 } else { 0 };
                if !self.alea.pct(poids.min(95)) { return self.que_faire_des_voiles("« Et l'hiver, on mange quoi ? » On ne t'écoute plus.".into()); }
                let n = (self.w.lieux[l].or() / 3).clamp(10, 40);
                self.w.acheter_les_voiles(v.chef, l, n, Some(moi));
                self.voiles = None;
                self.noter(format!("On pose un coffre au bout des planches, et l'on recule. {} compte, lentement, puis fait un signe. La voile remonte.", self.w.nom(v.chef)));
            }
            Offre::Cacher => {
                self.voiles = None;
                let e = self.w.subir_un_raid(v.chef, l);
                self.w.reputer(moi, Renom::Lache, 30, e);
                let w = &self.w;
                self.corps.retain(|c| w.vivant(c.qui) && w.personnes[c.qui].lieu == l);
                if !self.s_appliquer(4) { return; }
                let t = Plume::new(&self.w).texte(&self.w.evts[e].texte, false);
                self.noter(format!("Sous les fougères, on entend tout. {t}"));
            }
            _ => {}
        }
    }

    /// Les planches du quai. `mien` : 1 avec le village, 0 avec eux.
    fn accueillir_les_voiles(&mut self, mien: usize, crier: bool) {
        let Some(v) = self.voiles.take() else { return };
        let siens = self.les_miens();
        let mut champ = self.w.debarquer(v.chef, self.lieu, &siens);
        champ.mien = mien;
        if crier {
            // Une voix qui sait ce qu'elle veut, et deux ou trois de plus lâchent leur fenêtre.
            let w = &self.w;
            let plus: Vec<Pid> = w.par_lieu[self.lieu].iter().copied().filter(|p| w.disponible(*p) && w.age(*p) < 56 && !siens.contains(p) && !champ.camps[1].contains(p) && (w.personnes[*p].traits.courage > 34 || w.opinion(*p, self.moi) > 20)).take(3).collect();
            champ.camps[1].extend(plus);
        }
        let (eux, avec, e) = (champ.camps[0].clone(), champ.camps[1].len(), champ.evt);
        if mien == 0 {
            for q in self.w.par_lieu[self.lieu].clone() { if !self.guide(q) && self.w.adulte(q) && !eux.contains(&q) { self.w.retenir(q, self.moi, -50, e, "de leur côté, le jour des voiles".into()); } }
        }
        self.deployer(champ, siens);
        for (k, &p) in eux.iter().enumerate() {
            let Some(i) = self.indice(p) else { continue };
            let c = &mut self.corps[i];
            (c.arme, c.harnois) = (if k < 3 { Arme::Epee } else { Arme::Marteau }, Harnois::plein(if k == 0 { Armure::Mailles } else { Armure::Cuir }));
        }
        self.noter(if mien == 0 { format!("{} te regarde, regarde tes mains, et te lance une hache. « Alors, saute. »", self.w.nom(v.chef)) } else {
            format!("Ils sautent sur les planches. {}", match avec { 0 => "Personne n'est venu avec toi.".into(), 1 => "Un seul des tiens est là.".to_string(), n => format!("Vous êtes {} sur le quai.", n + 1) })
        });
    }

    /// On s'est battu avec eux, et le village est à terre.
    pub(super) fn partager_le_butin(&mut self, chef: Pid, e: Eid) {
        let moi = self.moi;
        let n = (self.w.personnes[chef].or() / 4).clamp(0, 20);
        let n = self.w.payer(Bourse::Personne(chef), Bourse::Personne(moi), n);
        self.w.reputer(moi, Renom::Cruel, 55, e);
        self.commettre(e, 35);
        if !self.w.vivant(chef) { return; }
        self.proposer("Ils rechargent le bateau".into(), format!("{} pousse {} vers toi du bout du pied, et montre un banc de nage vide.", self.w.nom(chef), pieces(n)), vec![("t'asseoir, et prendre la rame".into(), 0, Offre::Large(chef)), ("rester à terre".into(), 0, Offre::Demeurer)]);
    }

    /// Trois mois d'eau grise.
    fn prendre_le_large(&mut self, chef: Pid) {
        let moi = self.moi;
        let Some(v) = self.w.equipage_de(chef).cloned() else { return self.noter("Le banc de nage est déjà loin.".into()) };
        let Some(&mer) = self.w.fleuve.last() else { return };
        self.w.prendre_la_rame(moi, chef, v.evt);
        for _ in 0..3 { self.tic += JOUR; self.mois(); if !self.w.vivant(moi) || self.captif.is_some() { return; } }
        self.rassasier();
        let n = self.w.personnes[chef].or() / 5;
        let n = self.w.payer(Bourse::Personne(chef), Bourse::Personne(moi), n.min(25));
        let depuis = self.lieu;
        let (avec, _) = self.quitter();
        self.querelles.clear();
        self.accoster(avec, mer, depuis);
        self.noter(format!("Trois mois de sel, de poisson sec et d'épaules mortes. On t'a montré comment tenir une hache. Ta part : {}.", pieces(n)));
    }

    /// Tombé sur les planches, on se réveille sur l'eau.
    pub(super) fn etre_emporte(&mut self, chef: Pid) -> bool {
        let Some(gens) = self.w.equipage_de(chef).map(|v| v.gens.clone()).filter(|_| self.w.vivant(chef)) else { return false };
        let evt = self.bataille.as_ref().map_or(0, |b| b.champ.evt);
        self.bataille = None;
        self.enlever_le_joueur(chef, gens.into_iter().filter(|&p| p != chef).take(3).collect(), evt);
        self.noter("Du goudron, de l'eau sous les planches. On t'a gardé : il paraît que tu tiens bien debout.".into());
        true
    }

}
