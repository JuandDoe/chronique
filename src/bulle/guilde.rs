//! La seconde porte, derrière les chandelles : vendre ce qu'on cherche, prendre une besogne, en commander une, être d'un coup à plusieurs, ou aller tout dire à l'intendant. Ce que fait la guilde sans le joueur est dans `sim/guilde.rs`.
//!
//! Repères : La guilde (`Guilde`, `Casse`, `Projete`, `Commande`, `Besogne`) : recel, contrats, coups à plusieurs, traîtres ; la charrette de l'impôt (`Motif::Convoi`). Aussi : `src/sim/guilde.rs`, `jeu/src/guilde.rs`.

use super::*;
use crate::sim::{DELATION, GRILLE, RECEL};

/// La nuit où l'on entre au manoir. `fin` : l'aube.
#[derive(Clone, Debug)]
pub(super) struct Nuit { guilde: Eid, quoi: Projete, gens: Vec<Pid>, scene: u32, fin: u64 }

impl Bulle {
    /// La charrette de l'impôt, au milieu de la route.
    pub fn charrette(&self) -> Option<(Case, (i32, i32))> {
        self.route?;
        let (_, c, d) = self.charrette.filter(|x| x.0 == self.scene)?;
        Some((c, d))
    }

    /// Qui a une seconde porte ne la montre pas à tout le monde.
    fn du_metier(&self, q: Pid) -> bool {
        let (w, moi) = (&self.w, self.moi);
        w.prix_de_sa_tete(moi) > 0 || w.savoir(moi, Savoir::Discretion) >= 14 || w.opinion(q, moi) >= 15 || w.relique_de(moi, Chose::Lame).is_some_and(|r| w.reliques[r].du.is_some_and(|d| d != moi))
    }
    /// L'étal, pour qui parle au receleur ou à l'un des siens.
    pub(super) fn parler_aux_chandelles(&self, q: Pid) -> Option<Choses> {
        let g = self.w.guilde_de(q).filter(|g| self.route.is_none() && self.captif.is_none() && g.lieu == self.lieu && !self.w.a_l_ecart(q))?;
        if self.w.opinion(q, self.moi) < -35 { return None; }
        Some(vec![(if g.gens[0] == q { "demander à voir les autres chandelles" } else { "demander où l'on achète des chandelles, la nuit" }.into(), 0, Offre::Etal(g.evt))])
    }
    fn mots_de_besogne(&self, c: &Commande) -> String {
        let (w, l) = (&self.w, self.w.personnes[c.cible].lieu);
        Plume::new(w).texte(&match c.quoi { Besogne::Bourse => format!("la bourse {}, {}", crate::sim::dp(c.cible), crate::sim::al(l)), Besogne::Raclee => format!("coucher {}, {}, dans la boue", crate::sim::tp(c.cible), crate::sim::al(l)) }, false)
    }
    /// Un ami, un parent, quelqu'un derrière une grille.
    fn au_trou(&self) -> Option<Pid> {
        let (w, moi) = (&self.w, self.moi);
        w.captifs.iter().filter(|k| !k.brigands && !k.mine && k.qui != moi && (w.opinion(k.qui, moi) > 25 || w.proche(k.qui, moi) >= 2)).map(|k| k.qui).max_by_key(|&q| (w.proche(q, moi), w.opinion(q, moi), q))
    }

    fn montrer_l_etal(&mut self, evt: Eid, mots: String) {
        let (w, moi) = (&self.w, self.moi);
        let Some(g) = w.guilde(evt).cloned() else { return };
        let chef = g.gens[0];
        let mut v: Choses = vec![];
        if let Some(r) = w.relique_de(moi, Chose::Lame).filter(|_| w.disponible(chef) && w.relique_de(chef, Chose::Lame).is_none()) { v.push((format!("poser {} sur le comptoir, contre {}", w.nom_de_relique(r), pieces(RECEL.min(w.personnes[chef].or()))), 0, Offre::Receler(evt))); }
        for c in g.commandes.iter().filter(|c| c.cible != moi && !self.bande.contains(&c.cible)).take(2) {
            if c.prise && self.besogne_faite(c) { v.push((format!("« C'est fait. » {}", majuscule(&self.mots_de_besogne(c))), 0, Offre::Livraison(evt, c.evt))); }
            else if !c.prise { v.push((format!("{} : {} pour toi", self.mots_de_besogne(c), pieces(c.somme * 2 / 3)), 0, Offre::Besogne(evt, c.evt))); }
        }
        match g.coup {
            Some(c) if c.vendu.is_none_or(|x| x.0 != moi) => v.push((Plume::new(w).texte(&match c.quoi {
                Projete::Coffre => format!("être de la partie, cette nuit : le coffre du manoir {}", crate::sim::dl(c.lieu)),
                Projete::Convoi => format!("être de la partie : la charrette de l'impôt {}, sur la route", crate::sim::dl(g.lieu)),
                Projete::Ami(p) => format!("être de la partie, cette nuit : sortir {} du cachot {}", crate::sim::tp(p), crate::sim::dl(c.lieu)),
            }, false), 0, Offre::Partie(evt))),
            Some(_) => {}
            None => {
                if let Some(p) = self.au_trou() { v.push((format!("payer pour qu'on sorte {} du cachot, et en être", w.nom(p)), GRILLE, Offre::Grille(evt, p))); }
                else if w.mains_libres(&g).len() >= 3 && w.opinion(chef, moi) >= 5 && w.maisons[w.lieux[g.lieu].proprietaire].or() >= 30 { v.push(("parler du coffre du seigneur".into(), 0, Offre::Projet(evt))); }
            }
        }
        if g.commandes.len() < 3 {
            // Ceux qui nous veulent du mal, et qu'on préférerait ne pas croiser.
            let mut t: Vec<Pid> = w.vivants.iter().copied().filter(|&q| w.adulte(q) && w.disponible(q) && !g.gens.contains(&q) && w.proche(q, moi) < 2 && w.opinion(q, moi) < -25 && !g.commandes.iter().any(|c| c.cible == q)).collect();
            t.sort_by_key(|&q| (w.ennemi_de(q).is_none_or(|k| k.cible != moi), w.opinion(q, moi), q));
            if let Some(&q) = t.first() { v.push((format!("un nom, et de l'or : qu'on couche {}", w.nom(q)), Besogne::Raclee.prix(), Offre::Payer(evt, q))); }
        }
        v.push(("acheter une chandelle, et t'en aller".into(), 0, Offre::Chandelle));
        let mots = if mots.is_empty() { format!("Une table, {} chaises, une odeur de suif. On te laisse la seule qui tourne le dos à la porte.", g.gens.len() + 1) } else { mots };
        self.proposer("Derrière les chandelles".into(), mots, v);
    }

    /// L'a-t-on fait nous-mêmes, depuis qu'on l'a accepté ?
    fn besogne_faite(&self, c: &Commande) -> bool {
        if c.quoi == Besogne::Raclee { return self.couches.contains(&(c.cible, c.evt)); }
        self.w.personnes[c.cible].evts.iter().rev().take_while(|&&e| e > c.evt).any(|&e| {
            let x = &self.w.evts[e];
            x.acteurs.contains(&(Role::Acteur, self.moi)) && x.acteurs.contains(&(Role::Victime, c.cible)) && (x.titre.contains(" détrousse ") || x.titre.starts_with("Un vol ")) && self.w.personnes[c.cible].or() < 5
        })
    }
    /// q vient de tomber devant nous : quelqu'un a peut-être payé pour le voir.
    pub(super) fn cocher_la_besogne(&mut self, q: Pid) {
        let v: Vec<Eid> = self.w.guildes.iter().flat_map(|g| &g.commandes).filter(|c| c.prise && c.quoi == Besogne::Raclee && c.cible == q).map(|c| c.evt).collect();
        for e in v { self.couches.push((q, e)); }
    }

    pub(super) fn trafiquer(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Chandelle => self.noter("Elle sent le mouton. Elle éclaire à peine. C'est bien une chandelle.".into()),
            Offre::Etal(evt) => {
                let Some(chef) = self.w.guilde(evt).map(|g| g.gens[0]) else { return };
                if !self.du_metier(chef) { return self.noter("« Celles-là, ou celles-là. Il n'y en a pas d'autres. » On regarde tes mains, puis la rue derrière toi.".into()); }
                self.montrer_l_etal(evt, String::new());
            }
            Offre::Receler(evt) => {
                let (Some(chef), Some(r)) = (self.w.guilde(evt).map(|g| g.gens[0]), self.w.relique_de(moi, Chose::Lame)) else { return };
                let n = self.w.receler(moi, chef, r, l);
                self.montrer_l_etal(evt, format!("La lame disparaît sous la table. On te compte {}.", pieces(n)));
            }
            Offre::Besogne(evt, c) => {
                if let Some(x) = self.w.guilde_mut(evt).and_then(|g| g.commandes.iter_mut().find(|x| x.evt == c)) { x.prise = true; }
                self.montrer_l_etal(evt, "« Reviens quand c'est fait. Pas avant. »".into());
            }
            Offre::Livraison(evt, c) => {
                let Some(g) = self.w.guilde(evt).cloned() else { return };
                let Some(x) = g.commandes.iter().find(|x| x.evt == c).copied() else { return };
                self.w.guilde_mut(evt).unwrap().commandes.retain(|x| x.evt != c);
                self.couches.retain(|k| k.1 != c);
                let n = self.w.payer(Bourse::Personne(g.gens[0]), Bourse::Personne(moi), x.somme * 2 / 3);
                self.w.retenir(g.gens[0], moi, 14, c, "une besogne proprement faite".into());
                self.montrer_l_etal(evt, format!("On pousse {} vers toi, du bout d'un doigt. « On ne se connaît pas. »", pieces(n)));
            }
            Offre::Payer(evt, q) => {
                // Le comptoir a encaissé pour le village : on le rend, et c'est la guilde qu'on paie.
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), prix);
                self.w.commander_a_la_guilde(evt, moi, q, Besogne::Raclee);
                self.montrer_l_etal(evt, format!("On répète le nom : {}. On ne l'écrit pas.", self.w.nom(q)));
            }
            Offre::Projet(evt) => {
                let Some(g) = self.w.guilde(evt).cloned() else { return };
                let siege = self.w.maisons[self.w.lieux[g.lieu].proprietaire].siege;
                self.w.projeter(evt, Projete::Coffre, siege, g.gens[0]);
                self.montrer_l_etal(evt, "On dessine un manoir dans la farine. Quelqu'un souffle dessus dès qu'on entend un pas.".into());
            }
            Offre::Grille(evt, p) => {
                let (Some(g), Some(k)) = (self.w.guilde(evt).cloned(), self.w.captif(p).copied()) else { return };
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(g.gens[0]), prix);
                self.w.projeter(evt, Projete::Ami(p), k.lieu, g.gens[0]);
                self.partir_en_nuit(evt);
            }
            Offre::Partie(evt) => self.partir_en_nuit(evt),
            Offre::Moucharder(evt) => {
                let m = self.w.lieux[l].proprietaire;
                let n = self.w.vendre_la_guilde(moi, evt, m);
                self.noter(format!("L'intendant écrit les noms, l'un sous l'autre, et te compte {}. « Et vous, cette nuit-là, vous serez où ? » Tu sors par la petite porte.", pieces(n)));
            }
            _ => {}
        }
    }

    /// Au manoir, on paie pour savoir quelle nuit.
    pub(super) fn choix_du_mouchard(&self, m: Mid) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        w.guildes.iter().filter(|g| g.coup.is_some_and(|c| c.vendu.is_none() && w.lieux[c.lieu].proprietaire == m) && g.gens.iter().any(|&p| w.opinion(p, moi) > 0) && (g.coup.unwrap().attendu || w.personnes[moi].evts.iter().any(|&e| w.evts[e].genre == Genre::Guilde)))
            .map(|g| (format!("dire à l'intendant ce que prépare {} : {}", w.nom(g.gens[0]), pieces(DELATION)), 0, Offre::Moucharder(g.evt))).take(1).collect()
    }

    // ---------- La nuit ----------

    fn partir_en_nuit(&mut self, evt: Eid) {
        let Some(g) = self.w.guilde(evt).cloned() else { return };
        let Some(c) = g.coup else { return };
        let gens: Vec<Pid> = self.w.mains_libres(&g).into_iter().filter(|&p| c.vendu.is_none_or(|v| v.0 != p)).take(4).collect();
        if gens.len() < 2 { return self.montrer_l_etal(evt, "On compte les chaises vides. « Pas ce soir. »".into()); }
        if c.quoi == Projete::Convoi { return self.guetter_la_charrette(evt, gens); }
        // On attend une heure du matin, puis l'on marche sans lanterne.
        let h = self.tic % JOUR / HEURE;
        self.w.guilde_mut(evt).unwrap().coup.as_mut().unwrap().attendu = true;
        self.passer_des_heures((25 - h) % 24, &mut []);
        if !self.w.vivant(self.moi) || self.captif.is_some() { return; }
        if self.w.guilde(evt).and_then(|g| g.coup).map(|x| x.evt) != Some(c.evt) { return self.noter("Personne au rendez-vous. Une chandelle, éteinte, au milieu de la table.".into()); }
        self.etre_emmene(c.lieu);
        let Some(b) = self.plan.premier(Usage::Manoir) else { return };
        let porte = self.plan.batiments[b].porte;
        let gens: Vec<Pid> = gens.into_iter().filter(|&p| self.w.disponible(p)).collect();
        let dehors = self.plan.batiments[b].piece.as_ref().map_or((0, 1), |p| p.vers);
        for (k, &p) in gens.iter().enumerate() {
            self.placer_sur(p, (porte.0 - 2 * dehors.0 + dehors.1 * (2 * k as i32 - 3), porte.1 - 2 * dehors.1 + dehors.0 * (2 * k as i32 - 3)));
            let i = self.indice(p).unwrap();
            self.cesser(i);
            (self.corps[i].fait, self.corps[i].dedans, self.corps[i].pause) = (Fait::Attend, None, self.tic + 4 * HEURE);
        }
        for p in self.les_miens() { if let Some(i) = self.indice(p) { (self.corps[i].x, self.corps[i].y) = Self::repere(p, (porte.0 - 3 * dehors.0, porte.1 - 3 * dehors.1)); } }
        self.entree = Some((self.scene, b));
        self.nuit = Some(Nuit { guilde: evt, quoi: c.quoi, gens, scene: self.scene, fin: self.tic + 4 * HEURE });
        self.noter(match c.quoi {
            Projete::Ami(p) => format!("Une heure du matin. La serrure du manoir cède sans un bruit. {} est au fond, derrière une grille.", self.w.nom(p)),
            _ => "Une heure du matin. La serrure du manoir cède sans un bruit. « Le coffre. On reste dehors, on siffle si ça bouge. »".into(),
        });
    }

    /// Une fois par seconde : sommes-nous devant la grille, ou déjà loin ?
    pub(super) fn veiller_sur_la_nuit(&mut self) {
        let Some(n) = self.nuit.clone().filter(|_| self.tic.is_multiple_of(TICS_PAR_SECONDE)) else { return };
        let moi = self.moi;
        if self.w.guilde(n.guilde).and_then(|g| g.coup).is_none() { self.nuit = None; return; }
        // Le village s'est réveillé, ou l'on est parti sans eux.
        if self.scene != n.scene && self.route.is_some() || self.captif.is_some() || self.tic > n.fin || self.a_terre(moi) {
            self.nuit = None;
            self.w.rater_la_nuit(n.guilde, &n.gens);
            return self.noter("Dehors, plus personne. On ne t'a pas attendu.".into());
        }
        let Projete::Ami(p) = n.quoi else { return };
        let (Some(b), Some(i)) = (self.plan.premier(Usage::Manoir), self.indice(moi)) else { return };
        let Some(c) = self.plan.batiments[b].piece.as_ref().and_then(|p| p.cellule) else { return };
        if carre(self.case(i), c.grille) > 8 { return; }
        if self.tomber_dans_le_piege(&n) { return; }
        self.nuit = None;
        let e = self.w.ouvrir_la_grille(n.guilde, moi, p);
        if self.plan.ouvrir_la_cage(b, true) { self.scene += 1; }
        self.entree = Some((self.scene, b));
        self.noter(format!("De la graisse, une lime, trois tours. {} te regarde comme si tu étais le jour qui se lève.", self.w.nom(p)));
        self.finir_la_nuit(&n, e, 25);
    }

    /// Le coffre du manoir, la nuit où l'on n'est pas seul. Faux si ce n'est pas cette nuit-là.
    pub(super) fn vider_a_plusieurs(&mut self, b: usize) -> bool {
        let Some(n) = self.nuit.clone().filter(|n| n.quoi == Projete::Coffre && self.plan.premier(Usage::Manoir) == Some(b)) else { return false };
        if self.tomber_dans_le_piege(&n) { return true; }
        self.nuit = None;
        let mut gens = vec![self.moi];
        gens.extend(&n.gens);
        let avant = self.w.personnes[self.moi].or();
        let (e, pris) = self.w.vider_le_manoir(n.guilde, &gens, true);
        let mien = self.w.personnes[self.moi].or() - avant;
        self.noter(format!("Il y a {} dans le coffre. On compte dans le noir, au toucher. Ta part : {}.", pieces(pris), pieces(mien)));
        self.finir_la_nuit(&n, e, 30);
        true
    }

    /// Il faut encore sortir.
    fn finir_la_nuit(&mut self, n: &Nuit, e: Eid, bruit: i32) {
        for &p in &n.gens { self.w.retenir(p, self.moi, 18, e, "une nuit où personne n'a parlé".into()); if let Some(i) = self.indice(p) { self.corps[i].pause = 0; self.fuir(i); } }
        self.pratiquer(self.moi, Savoir::Discretion, 240);
        if self.alea.pct((bruit - self.w.savoir(self.moi, Savoir::Discretion) / 4).max(5)) {
            self.noter("Un sifflement, dehors. Un seul, très court.".into());
            self.commettre(e, 10);
            self.donner_l_alarme(e);
        }
    }

    fn tomber_dans_le_piege(&mut self, n: &Nuit) -> bool {
        let vendu = self.w.guilde(n.guilde).and_then(|g| g.coup).and_then(|c| c.vendu);
        let Some(v) = vendu else { return false };
        self.nuit = None;
        if v.0 == self.moi { return false; }
        let mut gens = vec![self.moi];
        gens.extend(&n.gens);
        let Some(e) = self.w.fermer_le_piege(n.guilde, &gens) else { return false };
        self.noter("Toutes les chandelles s'allument en même temps. Quelqu'un était déjà assis. « Vous êtes en retard. »".into());
        for &p in &n.gens { if let Some(i) = self.indice(p) { self.corps[i].pause = 0; self.fuir(i); } }
        self.commettre(e, 8);
        self.donner_l_alarme(e);
        true
    }

    // ---------- La route ----------

    fn guetter_la_charrette(&mut self, evt: Eid, gens: Vec<Pid>) {
        let c = self.w.guilde(evt).and_then(|g| g.coup).unwrap();
        let (l, m) = (self.lieu, self.w.lieux[c.lieu].proprietaire);
        let siens = self.les_miens();
        let vendu = c.vendu.is_some();
        // L'aube, sur la route du manoir.
        self.w.guilde_mut(evt).unwrap().coup.as_mut().unwrap().attendu = true;
        self.passer_des_heures((30 - self.tic % JOUR / HEURE) % 24, &mut []);
        if !self.w.vivant(self.moi) || self.w.guilde(evt).and_then(|g| g.coup).map(|x| x.evt) != Some(c.evt) { return; }
        let siege = self.w.maisons[m].siege;
        let vers = if siege == l { self.plan.sorties[0].0 } else { let s = self.sortie_vers(siege); self.plan.sorties[s].0 };
        let gens: Vec<Pid> = gens.into_iter().filter(|&p| self.w.disponible(p)).take(3).collect();
        let garde: Vec<Pid> = self.w.hommes_d_armes(m, if vendu { 6 } else { 1 + siens.len().min(3) }).into_iter().filter(|p| !siens.contains(p)).collect();
        self.etre_emmene_sur_la_route(vers);
        let mut tous = siens.clone();
        tous.extend(&gens);
        let (_, mut champ) = self.w.arreter_le_convoi(evt, &tous, &garde);
        champ.camps[0] = gens;
        self.noter(if vendu { "La charrette s'arrête toute seule. La bâche se soulève : ce n'est pas de l'or qu'il y a dessous.".into() } else { format!("L'arbre est tombé où il fallait. Deux lanternes, une bâche, et {} lances qui se retournent.", garde.len()) });
        // Au milieu du chemin, là où il passe.
        let trajet = self.plan.chemin(self.plan.sorties[0].1, self.plan.sorties[1].1).unwrap_or_default();
        let k = (0..trajet.len()).min_by_key(|&k| (carre(trajet[k], CENTRE), k)).unwrap_or(0);
        let ou = trajet.get(k).copied().unwrap_or(CENTRE);
        let devant = trajet.get(k + 4).copied().unwrap_or((ou.0 + 4, ou.1));
        self.charrette = Some((self.scene, ou, (devant.0 - ou.0, devant.1 - ou.1)));
        self.deployer(champ, siens);
    }
    /// Ce que laisse la charrette, une fois le bruit retombé.
    pub(super) fn fouiller_la_charrette(&mut self, gagne: bool, avant: i64) {
        if !gagne { return; }
        let n = self.w.personnes[self.moi].or() - avant;
        self.noter(format!("Sous la paille, des sacs. On partage sur une souche : {} pour toi.", pieces(n)));
        self.commettre(self.bataille.as_ref().map_or(0, |b| b.champ.evt), 10);
    }
}
