//! Passer une porte. Tant qu'aucun des nôtres n'est dans un bâtiment, ceux qui s'y trouvent sont hors de vue (`dedans`) ; dès qu'on y entre, ils sont là.

use super::*;

impl Bulle {
    /// Le bâtiment où se tient ce corps, visible ou non.
    pub(super) fn est_dans(&self, c: &Corps, b: usize) -> bool { c.dedans == Some(b) || self.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE))) == Some(b) }
    /// Hors de vue, derrière un mur.
    pub fn cache(&self, (x, y): (i32, i32)) -> bool { self.plan.dans((x.div_euclid(CASE), y.div_euclid(CASE))).is_some_and(|b| !self.pieces.contains(&b) && self.plan.batiments[b].usage != Usage::Ruine && !self.desert()) }

    pub(super) fn ouvert(&self, u: Usage) -> bool {
        let h = self.heure().0;
        match u { Usage::Chapelle | Usage::Grenier | Usage::Camp | Usage::Ruine => true, Usage::Taverne => h >= 6, Usage::Port => (5..21).contains(&h),
            Usage::Mine => (6..20).contains(&h), Usage::Foire => (7..20).contains(&h), Usage::Forge | Usage::Atelier => (7..20).contains(&h), Usage::Manoir => (8..20).contains(&h), Usage::Logis => false }
    }
    /// Peut-on passer cette porte sans la forcer ?
    pub(super) fn acces(&self, b: usize) -> bool {
        self.captif.is_some() || self.desert() || self.en_feu(b) || self.brule(b) || self.pieces.contains(&b) || self.entree == Some((self.scene, b)) || self.chez_nous() == Some(b) || self.route.is_none() && self.mon_hameau() == Some(self.lieu) || self.ouvert(self.plan.batiments[b].usage)
    }
    pub(super) fn porte_fermee(&mut self, b: usize) {
        let u = self.plan.batiments[b].usage;
        self.porte_close(
            b,
            match u {
                Usage::Logis => "Tu frappes. Personne n'ouvre à un inconnu.".into(),
                Usage::Atelier => "L'atelier est fermé à cette heure.".into(),
                Usage::Manoir => "Le manoir est fermé à cette heure.".into(),
                Usage::Forge => "La forge est fermée à cette heure.".into(),
                Usage::Mine => "L'échelle est remontée pour la nuit.".into(),
                Usage::Port => "Pas de lumière chez le passeur.".into(),
                Usage::Foire => "On a tiré les toiles. Quelqu'un ronfle sur la caisse.".into(),
                _ => "La taverne est fermée à cette heure.".into(),
            },
        );
    }

    /// Une case de ce bâtiment pour p : un lit s'il dort, sinon un coin libre.
    pub(super) fn place_dans(&mut self, b: usize, p: Pid, fait: Fait) -> Case {
        let Some(k) = &self.plan.batiments[b].piece else { return self.plan.batiments[b].porte };
        if matches!(fait, Fait::Dort | Fait::SeRemet) && !k.lits.is_empty() { return k.lits[p % k.lits.len()]; }
        *self.alea.choix(&k.places)
    }

    /// Qui les nôtres peuvent-ils voir, maintenant ? Ceux des pièces où l'on entre se montrent, ceux des pièces qu'on quitte disparaissent.
    pub(super) fn reveler(&mut self) {
        let mut vues: Vec<usize> = self.les_miens().into_iter().filter_map(|p| self.corps_de(p)).filter(|c| c.dedans.is_none()).filter_map(|c| self.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE)))).collect();
        // Un témoin entre avec celui qu'il suit.
        if self.temoin { vues.extend(self.suivi().and_then(|q| self.corps_de(q)).and_then(|c| c.dedans.or_else(|| self.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE)))))); }
        vues.sort_unstable();
        vues.dedup();
        if vues == self.pieces { return; }
        let avant = std::mem::replace(&mut self.pieces, vues);
        for i in 0..self.corps.len() {
            if self.guide(self.corps[i].qui) { continue; }
            if self.corps[i].dedans.is_some_and(|b| self.pieces.contains(&b)) { self.corps[i].dedans = None; continue; }
            let c = &self.corps[i];
            if let Some(Cible::Batiment(b)) = c.cible { if c.chemin.is_empty() && avant.contains(&b) && !self.pieces.contains(&b) && self.tranquille(i) && self.est_dans(&self.corps[i], b) { self.corps[i].dedans = Some(b); } }
        }
    }

    /// Un pas de plus nous ferait passer une porte interdite ?
    pub(super) fn arrete_a_la_porte(&mut self, i: usize) -> bool {
        let Some(&but) = self.corps[i].chemin.last() else { return false };
        if self.plan.sol(but) != Sol::Porte || !self.guide(self.corps[i].qui) { return false; }
        let Some(b) = self.plan.dans(but).filter(|&b| self.plan.dans(self.case(i)) != Some(b) && !self.acces(b)) else { return false };
        // On ne poursuit pas quelqu'un à travers une porte close.
        self.cesser(i);
        if self.corps[i].qui == self.moi { self.interlocuteur = None; self.porte_fermee(b); }
        true
    }

    // ---------- Fouiller chez les autres ----------

    /// Aller jusqu'au coffre de ce bâtiment.
    pub(super) fn aller_au_coffre(&mut self, b: usize) {
        let (Some(i), Some(c)) = (self.indice(self.moi), self.plan.batiments.get(b).and_then(|x| x.piece.as_ref()).and_then(|p| p.coffre)) else { return };
        let Some(c) = self.plan.praticable(c) else { return };
        self.diriger(i, c);
        self.coffre = Some(b);
    }
    pub(super) fn devant_le_coffre(&mut self) {
        let Some(b) = self.coffre else { return };
        let Some(i) = self.indice(self.moi) else { self.coffre = None; return };
        if !self.corps[i].chemin.is_empty() { return; }
        self.coffre = None;
        let Some(c) = self.plan.batiments.get(b).and_then(|x| x.piece.as_ref()).and_then(|p| p.coffre) else { return };
        if carre(self.case(i), c) > 2 { return; }
        if self.plan.batiments[b].usage == Usage::Ruine { return self.devant_la_tombe(); }
        if self.chez_nous() == Some(b) { return self.noter("Ton coffre. Une couverture, un couteau rouillé, et la place pour le reste.".into()); }
        let n = self.eveilles(b).len();
        self.proposer("Un coffre".into(), match n { 0 => "Personne ne regarde.".into(), 1 => "Quelqu'un te regarde.".into(), n => format!("{n} personnes te regardent.") }, { let mut v = self.chez_quelqu_un(b); v.insert(0, ("vider le coffre".into(), 0, Offre::Coffre(b))); v });
    }
    /// Ceux qui, dans cette pièce, ont les yeux ouverts.
    fn eveilles(&self, b: usize) -> Vec<Pid> { self.corps.iter().filter(|c| self.w.adulte(c.qui) && !self.guide(c.qui) && c.sante.sonne == 0 && c.fait != Fait::Dort && self.est_dans(c, b)).map(|c| c.qui).collect() }

    /// Une fois par seconde, dans une maison où l'on n'a rien à faire, ou dans un couloir de prison.
    pub(super) fn guetter(&mut self) {
        if let Some((_, b)) = self.entree.filter(|x| x.0 == self.scene && self.pieces.contains(&x.1)) {
            let Some(i) = self.indice(self.moi) else { return };
            let (ici, adroit) = (self.ou(i), self.w.savoir(self.moi, Savoir::Discretion));
            let gens: Vec<usize> = (0..self.corps.len()).filter(|&k| { let c = &self.corps[k]; self.w.adulte(c.qui) && !self.guide(c.qui) && self.tranquille(k) && self.est_dans(c, b) }).collect();
            for k in gens {
                let dort = self.corps[k].fait == Fait::Dort && self.corps[k].chemin.is_empty();
                let chance = if dort { if self.ecart(k, ici) < 5 * CASE { 4 - adroit / 30 } else { 1 } } else { 40 - adroit / 4 };
                if self.alea.pct(chance) { return self.etre_surpris(b, k); }
            }
        }
        if self.captif.is_some_and(|k| k.en_fuite) {
            let (Some(i), Some(b)) = (self.indice(self.moi), self.prison()) else { return };
            let (ici, adroit) = (self.ou(i), self.w.savoir(self.moi, Savoir::Discretion));
            let vu = self.eveilles(b).into_iter().find(|&q| self.w.captif(q).is_none() && { let k = self.indice(q).unwrap(); self.tranquille(k) && self.ecart(k, ici) < 6 * CASE && self.alea.pct(14 - adroit / 10) });
            let Some(q) = vu else { return };
            let e = self.captif.map_or(0, |k| k.evt);
            self.noter(format!("« Hé ! Le prisonnier ! » {} t'a vu{}.", self.w.nom(q), self.w.e(self.moi)));
            self.donner_l_alarme(e);
        }
    }

    fn etre_surpris(&mut self, b: usize, k: usize) {
        self.entree = None;
        let (q, l, moi) = (self.corps[k].qui, self.lieu, self.moi);
        let e = self.w.voler(moi, l, self.chez(b), &[q], true);
        self.noter(format!("{} se dresse. « Au voleur ! »", self.w.nom(q)));
        self.commettre(e, 8);
        if self.w.personnes[q].traits.courage > 50 && self.w.proche(q, moi) < 2 {
            self.querelles.push(Querelle::new(self.les_miens(), vec![q], e));
            self.engager(k, moi, false);
        } else { self.fuir(k); }
        self.donner_l_alarme(e);
    }

    // ---------- Le cachot ----------

    /// Remet le joueur derrière la grille. Faux s'il n'y en a pas ici.
    pub(super) fn mettre_en_cage(&mut self) -> bool {
        let Some(b) = self.plan.premier(Usage::Manoir) else { return false };
        let Some(c) = self.plan.batiments[b].piece.as_ref().and_then(|p| p.cellule) else { return false };
        let Some(i) = self.indice(self.moi) else { return false };
        let ici = self.case(i);
        if (ici.0 - c.fond.0).abs() <= 1 && (ici.1 - c.fond.1).abs() <= 1 { return true; }
        if self.plan.ouvrir_la_cage(b, false) { self.scene += 1; }
        // Qui se tenait dans l'ouverture fait un pas en arrière, côté couloir.
        let recul = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| (c.grille.0 + d.0, c.grille.1 + d.1)).into_iter().filter(|&x| self.plan.sol(x).passe()).max_by_key(|&x| ((x.0 - c.fond.0).pow(2) + (x.1 - c.fond.1).pow(2), x));
        for k in 0..self.corps.len() { if k != i && self.case(k) == c.grille { if let Some(x) = recul { (self.corps[k].x, self.corps[k].y) = Self::repere(self.corps[k].qui, x); self.corps[k].chemin.clear(); } } }
        (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, c.fond);
        self.corps[i].dedans = None;
        self.groupe = None;
        for k in 0..self.corps.len() { if self.corps[k].combat.contre == Some(self.moi) || k == i { self.cesser(k); } }
        true
    }

    /// Les prisonniers de la chronique sont derrière la grille, et n'y sont plus le jour où on les relâche. Vrai si i y reste.
    pub(super) fn tenir_la_cage(&mut self, i: usize) -> bool {
        let Some(b) = self.plan.premier(Usage::Manoir) else { return false };
        let Some(c) = self.plan.batiments[b].piece.as_ref().and_then(|p| p.cellule) else { return false };
        let (p, ici, porte) = (self.corps[i].qui, self.case(i), self.plan.batiments[b].porte);
        let (pris, dedans) = (self.w.captif(p).is_some_and(|k| !k.mine), (ici.0 - c.fond.0).abs() <= 1 && (ici.1 - c.fond.1).abs() <= 1);
        if pris == dedans { return pris; }
        (self.corps[i].x, self.corps[i].y) = Self::repere(p, if pris { c.fond } else { porte });
        (self.corps[i].fait, self.corps[i].cible, self.corps[i].dedans) = (Fait::Attend, None, pris.then_some(b));
        self.corps[i].chemin.clear();
        pris
    }

    /// La serrure a cédé. Reste le couloir, et ceux qui s'y trouvent.
    pub(super) fn sortir_de_la_cage(&mut self) -> bool {
        let (Some(b), Some(i)) = (self.plan.premier(Usage::Manoir), self.indice(self.moi)) else { return false };
        if !self.plan.ouvrir_la_cage(b, true) { return false; }
        self.scene += 1;
        if let Some(k) = &mut self.captif { k.en_fuite = true; }
        self.noter("Le verrou cède. La grille s'ouvre sans un bruit, ou presque. Il reste à sortir.".into());
        let c = self.plan.batiments[b].porte;
        self.diriger(i, c);
        true
    }

    /// En fuite : a-t-on passé la porte, ou nous a-t-on repris ?
    pub(super) fn courir_dehors(&mut self) {
        let Some(k) = self.captif else { return };
        let Some(i) = self.indice(self.moi) else { self.captif = None; return };
        if self.plan.dans(self.case(i)).is_some() { return; }
        self.captif = None;
        self.w.s_evader(self.moi, k.par, self.lieu, k.evt);
        self.w.mettre_a_prix(self.moi, k.evt, 10);
        self.finir_la_revolte(true);
        self.noter("L'air du dehors. Ne te retourne pas.".into());
        if self.alea.pct(35) { self.donner_l_alarme(k.evt); }
    }
}
