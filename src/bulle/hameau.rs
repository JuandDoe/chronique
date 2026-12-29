//! Fonder un hameau au bord d'une route, bâtir là où l'on se tient, y faire venir du monde.
//!
//! Repères : Fonder et bâtir un hameau, avec ou sans joueur ; ses habitants, ses récoltes, ses ennuis. Il coupe une route en deux (`etape()`) sans figurer parmi les `voisins` des villages. Aussi : `src/sim/hameau.rs`.

use super::*;
use crate::sim::{hameau::{CAISSE, FONDER, MEFIANCE}, pays::Travaux};

/// De quoi charger une charrette.
const CHARRETTE: i64 = 4;

impl Bulle {
    pub fn mon_hameau(&self) -> Option<Lid> { self.w.hameau_de(self.moi) }

    // ---------- Bâtir ----------

    /// Ce qu'on peut bâtir à l'endroit où l'on se tient.
    pub(super) fn envisager_de_batir(&mut self) {
        let Some(i) = self.indice(self.moi) else { return };
        if !self.tranquille(i) || self.menace().is_some() { return self.noter("Ce n'est pas le moment.".into()); }
        if let Some(h) = self.hors { return self.proposer(self.nom_du_pays(h), "Pas une route, pas une fumée.".into(), self.choix_des_bois()); }
        if let Some((a, b)) = self.route {
            let nom = |l: Lid| self.w.lieux[l].nom.clone();
            let maquis: Vec<_> = self.choix_du_maquis().into_iter().chain(self.cueillir()).collect();
            if self.mon_hameau().is_some() && !maquis.is_empty() { return self.proposer("Le bord de la route".into(), "Des arbres, et personne.".into(), maquis); }
            if let Some(l) = self.mon_hameau() { return self.noter(format!("Tu as déjà {}. C'est assez d'ouvrage pour une vie.", nom(l))); }
            if let Some(&l) = [a, b].iter().find(|&&l| self.w.lieux[l].hameau.is_some()) { return self.noter(format!("Trop près : il y a déjà {} sur cette route.", nom(l))); }
            let mut v = vec![("planter un piquet, monter une cabane, et rester : fonder un hameau".to_string(), FONDER, Offre::Fonder)];
            v.extend(maquis);
            return self.proposer("Le bord de la route".into(), "De l'herbe, de l'eau pas loin, et personne.".into(), v);
        }
        if let Some(m) = self.au_siege() { let (mots, v) = self.choix_de_ma_maison(m); return self.proposer(self.w.lieux[self.lieu].nom.clone(), mots, v.into_iter().filter(|c| c.2 != Offre::Dormir).collect()); }
        if self.mon_fief() == Some(self.lieu) { let (mots, v) = self.choix_du_seigneur(); return self.proposer(self.w.lieux[self.lieu].nom.clone(), mots, v); }
        if self.mon_hameau() != Some(self.lieu) { return self.lorgner_sur_le_village(); }
        let x = &self.w.lieux[self.lieu];
        let h = x.hameau.as_ref().unwrap();
        let s = |n: usize| if n > 1 { "s" } else { "" };
        let (ames, lits) = (self.w.par_lieu[self.lieu].len(), h.lits());
        let mut mots = format!("{ames} âme{}, {lits} lits. {} de grain, {} en caisse.", s(ames), match x.grenier { 0 => "Pas".into(), 1 => "1 mesure".into(), n => format!("{n} mesures") }, pieces(x.or()));
        for c in &h.chantiers { mots += &format!("\nEn chantier : {}, encore {} heures d'ouvrage.", c.quoi.nom(), c.reste); }
        let v = Edifice::TOUS.into_iter().filter(|&e| e != Edifice::Palissade || h.batis.iter().chain(&h.chantiers).all(|b| b.quoi != e)).map(|e| (format!("bâtir ici {}", e.nom()), e.prix(), Offre::Elever(e))).collect();
        let murs = Travaux::Murer;
        let mut v: Vec<_> = v;
        if self.w.peut_travailler(self.lieu, murs) { v.push(("remplacer la palissade par des murs".into(), murs.prix(), Offre::Travaux(Some(murs)))); }
        self.proposer(x.nom.clone(), mots, v);
    }

    /// Le prix vient d'être versé à l'endroit où l'on est.
    pub(super) fn batir(&mut self, o: Offre, prix: i64) {
        let (moi, ici) = (self.moi, self.lieu);
        match o {
            Offre::Fonder => {
                let Some((a, b)) = self.route else { return };
                let vers = if a == ici { b } else { a };
                // La tente devient une cabane.
                if self.au_camp() { let n = self.w.personnes[moi].cache(); self.w.payer(Bourse::Cache(moi), Bourse::Personne(moi), n); self.camp = None; }
                let terrain = self.terrain();
                let l = self.w.fonder_hameau(moi, ici, vers, terrain);
                self.w.payer(Bourse::Lieu(ici), Bourse::Lieu(l), CAISSE);
                // L'ancienne maison se revend à moitié prix, si le village a de quoi.
                if let Some(f) = self.foyer { let n = self.w.payer(Bourse::Lieu(f.lieu), Bourse::Personne(moi), f.valeur() / 2); self.noter(format!("Tu laisses ton ancienne maison pour {}.", pieces(n))); }
                let (avec, _) = self.quitter();
                for c in &avec { if self.w.vivant(c.qui) { self.w.placer(c.qui, l); } }
                self.lieu = l;
                self.foyer = Some(Foyer::new(l));
                self.peupler();
                self.poser(avec, ici);
                let t = Plume::new(&self.w).texte(&format!("Une cabane, un puits, un nom : {}. Tout le reste est à faire.", crate::sim::tl(l)), false);
                self.noter(t);
            }
            Offre::Elever(e) => {
                let Some(zone) = self.emplacement(e) else {
                    self.w.payer(Bourse::Lieu(ici), Bourse::Personne(moi), prix);
                    return self.noter(format!("Pas la place ici pour {}. Écarte-toi des murs et du grand chemin, sans trop t'éloigner du puits.", e.nom()));
                };
                // Le bois et la pierre viennent du village.
                let h = self.w.lieux[ici].hameau.as_mut().unwrap();
                h.chantiers.push(Bati { quoi: e, zone, reste: e.travail() });
                let village = h.entre.0;
                self.w.payer(Bourse::Lieu(ici), Bourse::Lieu(village), prix);
                self.remodeler();
                self.noter(format!("Des piquets, une corde : ici, il y aura {}. Il reste à le faire.", e.nom()));
            }
            _ => {}
        }
    }

    /// La place libre la plus proche du joueur.
    fn emplacement(&mut self, e: Edifice) -> Option<(i32, i32, i32, i32)> {
        let ici = self.case(self.indice(self.moi)?);
        self.w.emplacement(self.lieu, e, ici, &self.plan)
    }

    /// Combien de bâtiments finis et en cours : quand cela change, le plan change.
    pub(super) fn ouvrages(&self) -> (usize, usize, [usize; 4], [bool; 3]) {
        let ((a, b), w, l) = (self.batis_et_chantiers(), &self.w, self.lieu);
        let v = &w.lieux[l].visage;
        (a, b, [v.defriches.len(), v.ronces.len(), v.bourg.is_some() as usize + 2 * v.pont.is_some() as usize, v.murs.map_or(0, |m| m.pans as usize)], [w.crue_ici(l).is_some(), w.siege_devant(l).is_some(), w.foire_ici(l)])
    }
    fn batis_et_chantiers(&self) -> (usize, usize) { self.w.lieux[self.lieu].hameau.as_ref().map_or(((self.w.lieux[self.lieu].fief().is_some() || self.w.manoirs.contains(&self.lieu)) as usize, 0), |h| (h.batis.len(), h.chantiers.len())) }

    /// Le hameau a changé pendant qu'on y est. Ceux qui se tenaient là s'écartent.
    pub(super) fn remodeler(&mut self) {
        let plan = Plan::new(&self.w, self.lieu);
        // Un toit a brûlé : ses murs ne portent plus le même numéro. Tout le monde est dehors.
        let avant = std::mem::replace(&mut self.plan, plan);
        if self.plan.batiments.len() < avant.batiments.len() {
            for i in 0..self.corps.len() { if let Some(b) = self.corps[i].dedans.take().or(avant.dans(self.case(i))) { (self.corps[i].x, self.corps[i].y) = Self::repere(self.corps[i].qui, avant.batiments[b].porte); } }
            self.pieces.clear();
        }
        self.scene += 1;
        (self.seuil, self.comptoir, self.labeur) = (None, None, None);
        for i in 0..self.corps.len() {
            let c = self.case(i);
            if !self.plan.sol(c).passe() { let c = self.plan.praticable(c).unwrap_or(CENTRE); (self.corps[i].x, self.corps[i].y) = Self::repere(self.corps[i].qui, c); }
            self.corps[i].chemin.clear();
            if self.corps[i].dedans.is_none() { self.corps[i].cible = None; }
        }
    }

    /// Une heure de nos bras en vaut deux : c'est pour nous.
    pub(super) fn bucher(&mut self, k: usize) {
        if self.w.ouvrager(self.lieu, k, 2) { self.remodeler(); self.noter("Tu recules de trois pas pour regarder. C'est fini, et ça tient debout.".into()); }
    }

    // ---------- Du monde ----------

    /// Offrir un toit à q et aux siens, s'il ne nous veut pas de mal et si les lits suffisent.
    pub(super) fn inviter(&self, q: Pid) -> Option<Choses> {
        let (w, l) = (&self.w, self.mon_hameau()?);
        let gens = w.maisonnee(q);
        let x = &w.personnes[q];
        if x.lieu == l || !w.adulte(q) || w.age(q) > 60 || x.metier == Metier::Chevalier || w.opinion(q, self.moi) <= MEFIANCE || gens.len() > w.lits_libres(l) { return None; }
        if gens.iter().any(|&p| w.personnes[p].maison.is_some() || p == self.moi || self.escorte.is_some_and(|x| x.qui == p)) { return None; }
        let siens = match gens.len() { 1 => String::new(), n => format!(", avec les siens ({n} en tout)") };
        Some(vec![(format!("offrir à {} un toit à {}{siens}", x.prenom, w.lieux[l].nom), CHARRETTE, Offre::Loger(q))])
    }

    pub(super) fn loger(&mut self, q: Pid, prix: i64) {
        let Some(l) = self.mon_hameau() else { return };
        self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), prix);
        for p in self.w.maisonnee(q) { if self.bande.contains(&p) { self.quitter_la_bande(p); } }
        self.w.accueillir(q, l);
        self.parole = Some((q, "« Un toit à nous ? On charge la charrette. »".into(), self.tic));
    }

    /// Après la moisson, la moitié de ce que la caisse a de trop revient au maître des lieux.
    pub(super) fn toucher_sa_part(&mut self) {
        let Some(l) = self.mon_hameau().filter(|_| self.w.date.rem_euclid(12) == 8) else { return };
        let x = &self.w.lieux[l];
        let n = self.w.payer(Bourse::Lieu(l), Bourse::Personne(self.moi), (x.or() - CAISSE - 2 * x.peuple) / 2);
        let t = format!("La moisson {} : {} pour toi.", de(&self.w.lieux[l].nom), if n == 0 { "rien".into() } else { pieces(n) });
        self.noter(t);
    }
}
