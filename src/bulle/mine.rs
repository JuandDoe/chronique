//! Au fond : piocher, étayer, garder une pépite, comploter à voix basse, et remonter tous ensemble. On y descend aussi de son plein gré, pour la paye ou pour quelqu'un. Les règles de la galerie sont dans `sim/mine.rs`.
//!
//! Repères : La mine et le bagne (`Galerie`, `Captif.mine`, `Geole::Mine`) : éboulements, pépites, soulèvements ; y descendre libre. Le bâtiment est `Usage::Mine`. Aussi : `src/sim/mine.rs`.

use super::*;

/// Ce que vaut un jour de pioche, pour qui en remonte libre.
const PAYE: i64 = 7;
const LIME: i64 = 4;

impl Bulle {
    /// Le bâtiment où l'on nous tient.
    pub(super) fn prison(&self) -> Option<usize> { self.plan.premier(if self.captif.is_some_and(|k| k.geole == Geole::Mine) { Usage::Mine } else { Usage::Manoir }) }

    pub(super) fn etre_envoye_a_la_mine(&mut self, l: Lid, m: Mid, mois: i32, somme: i64, cause: Option<Eid>) {
        let moi = self.moi;
        if self.lieu != l || self.route.is_some() { self.etre_emmene(l); }
        let evt = self.w.envoyer_a_la_mine(moi, m, l, cause);
        self.captif = Some(Captivite { geole: Geole::Mine, par: self.w.decideur(m).unwrap_or(moi), mois, somme, evt, en_fuite: false });
        self.complices.clear();
        self.garder_captif();
        let t = Plume::new(&self.w).texte(&format!("On te rive un fer à la cheville. Un puits, une échelle, le noir : la mine {}. {mois} mois. « Ici, on ne compte pas les jours, dit quelqu'un. On compte les paniers. »", crate::sim::dl(l)), false);
        self.noter(t);
    }

    /// Le joueur reste au fond. Faux s'il n'y a pas de fond ici.
    pub(super) fn rester_au_fond(&mut self) -> bool {
        let (Some(b), Some(i)) = (self.plan.premier(Usage::Mine), self.indice(self.moi)) else { return false };
        if self.plan.dans(self.case(i)) != Some(b) || self.corps[i].dedans.is_some() {
            let c = self.place_dans(b, self.moi, Fait::Travaille);
            (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, c);
            self.corps[i].dedans = None;
            self.groupe = None;
            for k in 0..self.corps.len() { if self.corps[k].combat.contre == Some(self.moi) || k == i { self.cesser(k); } }
        }
        true
    }

    /// Les forçats de la chronique sont au fond, eux aussi. Vrai si i en est un.
    pub(super) fn tenir_au_fond(&mut self, i: usize) -> bool {
        let p = self.corps[i].qui;
        if !self.w.captif(p).is_some_and(|k| k.mine) { return false; }
        let Some(b) = self.plan.premier(Usage::Mine) else { return false };
        if self.plan.dans(self.case(i)) != Some(b) {
            let c = self.place_dans(b, p, Fait::Travaille);
            (self.corps[i].x, self.corps[i].y) = Self::repere(p, c);
            self.corps[i].chemin.clear();
        }
        (self.corps[i].fait, self.corps[i].cible, self.corps[i].arme) = (Fait::Travaille, None, Arme::Marteau);
        self.corps[i].dedans = (!self.pieces.contains(&b)).then_some(b);
        true
    }

    fn compagnons_de_chaine(&self) -> Vec<Pid> { self.w.forcats(self.lieu).into_iter().filter(|&q| q != self.moi && self.w.adulte(q) && self.indice(q).is_some_and(|i| !self.sonne(i))).collect() }

    /// Ce qu'on peut faire de sa journée, au bout d'une chaîne.
    pub(super) fn choix_du_forcat(&self, k: Captivite) -> (String, Choses) {
        let mut v = vec![("piocher jusqu'au soir".to_string(), 0, Offre::Piocher), ("étayer la galerie, au lieu de piocher".into(), 0, Offre::Etayer)];
        let n = self.complices_encore_la().len();
        if n > 0 { v.push((format!("donner le signal : vous êtes {}", n + 1), 0, Offre::Signal)); }
        for q in self.compagnons_de_chaine().into_iter().filter(|q| !self.complices.contains(q)).take(2) { v.push((format!("parler bas à {}", self.w.nom(q)), 0, Offre::Comploter(q))); }
        v.push(("limer ton fer et filer, seul".into(), 0, Offre::Evader));
        v.push(("racheter ta peine".into(), k.somme, Offre::Racheter));
        (format!("Au fond de la mine, encore {} mois", k.mois), v)
    }
    fn complices_encore_la(&self) -> Vec<Pid> { self.compagnons_de_chaine().into_iter().filter(|q| self.complices.contains(q)).collect() }
    /// Ce que dit la pierre.
    pub(super) fn craquements(&self) -> String {
        match self.w.galerie(self.lieu).map_or(0, |g| g.peril) { ..15 => "", 15..40 => "Un peu de poussière tombe du plafond.", 40..70 => "Le bois craque. Les anciens lèvent la tête.", _ => "Les étais plient. Plus personne ne chante." }.into()
    }

    pub(super) fn trimer(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Piocher => {
                if !self.passer_une_journee_au_fond() { return; }
                let l = self.lieu;
                if self.la_galerie_tombe(5) { return; }
                if self.alea.pct(30) { self.w.personnes[moi].traits.armes = (self.w.personnes[moi].traits.armes + 1).min(100); }
                if self.w.lieux[l].or() >= 4 && self.alea.pct(26) {
                    return self.proposer("Quelque chose brille".into(), "Gros comme un ongle, sous ta semelle. Le garde bâille.".into(), vec![("le garder dans ta botte".into(), 0, Offre::Botte(true)), ("le rendre au garde".into(), 0, Offre::Botte(false))]);
                }
                let t = *self.alea.choix(&["Douze paniers. On t'en compte onze.", "La pioche, le panier, l'échelle. Tu ne sens plus tes paumes.", "Quelqu'un chante, plus bas. Tu tapes en mesure.", "Tu rêves debout. Un coup de bâton te réveille."]);
                self.noter(t.into());
            }
            Offre::Etayer => {
                if !self.passer_une_journee_au_fond() { return; }
                if let Some(g) = self.w.galerie_mut(self.lieu) { g.peril = (g.peril - 35).max(0); }
                let e = self.captif.map_or(0, |k| k.evt);
                for q in self.compagnons_de_chaine() { self.w.retenir(q, moi, 12, e, "des poutres droites".into()); }
                if self.alea.pct(25) { if let Some(k) = &mut self.captif { k.mois += 1; } return self.noter("Des poutres neuves, bien calées. Le garde compte tes paniers vides : un mois de plus.".into()); }
                self.noter("Tu cales des poutres toute la journée. Les autres te regardent faire, et l'un d'eux te laisse sa soupe.".into());
            }
            Offre::Botte(garde) => {
                let l = self.lieu;
                if !garde { if let Some(k) = &mut self.captif { k.mois -= 2; } self.noter("Le garde mord dedans, et efface deux traits sur le mur. Peut-être les tiens.".into()); if self.captif.is_some_and(|k| k.mois <= 0) { self.compter_la_peine(); } return; }
                if self.alea.pct(82 + self.w.savoir(moi, Savoir::Discretion) / 6) {
                    self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), 4);
                    self.w.cacher_une_pepite(moi, l);
                    return self.noter("Tu boites un peu en remontant. Quatre pièces d'or, à peu près, sous le talon.".into());
                }
                if let Some(k) = &mut self.captif { k.mois += 3; }
                let or = self.w.personnes[moi].or();
                self.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), or);
                if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(14); self.corps[i].touche = self.tic; }
                self.noter("« Enlève tes bottes. » Il savait. Des coups, trois mois de plus, et tout ce que tu avais de côté.".into());
            }
            Offre::Comploter(q) => {
                let t = self.w.personnes[q].traits;
                let nom = self.w.nom(q);
                let chance = 34 + self.w.opinion(q, moi) / 2 + t.courage / 3;
                if !self.passer_une_journee_au_fond() { return; }
                if !self.w.vivant(q) || self.w.captif(q).is_none() { return self.noter(format!("Tu voulais parler à {nom}. Sa place est vide.")); }
                if self.alea.pct(chance.clamp(10, 95)) { self.complices.push(q); return self.noter(format!("{nom} ne lève pas les yeux de sa pioche. « Quand tu veux. »")); }
                if t.honneur < 40 && self.alea.pct(30) {
                    self.complices.clear();
                    if let Some(k) = &mut self.captif { k.mois += 4; }
                    self.w.retenir(moi, q, -40, self.captif.map_or(0, |k| k.evt), "un mot de trop au garde".into());
                    return self.noter(format!("{nom} a une double ration, ce soir. Toi, quatre mois de plus. Plus personne ne te parle."));
                }
                self.noter(format!("« Tais-toi. Il écoute. » {nom} s'éloigne, autant que la chaîne le permet."));
            }
            Offre::Signal => self.donner_le_signal(),
            Offre::Reculer => self.laisser_dessous(),
            Offre::Degager(q) => {
                let l = self.lieu;
                let e = self.w.lieux[l].evts.iter().rev().copied().find(|&e| self.w.evts[e].genre == Genre::Mine).unwrap_or(0);
                if self.captif.is_some() { self.rester_au_fond(); }
                let force = 48 + self.w.personnes[moi].traits.armes / 3 - self.w.declin(moi);
                if self.alea.pct(force.clamp(15, 95)) {
                    self.w.degager(moi, q, l, e);
                    if self.captif.is_some() && !self.complices.contains(&q) { self.complices.push(q); }
                    return self.noter(format!("Une main sort des pierres. Tu tires. {} vit, et crache de la poussière en jurant ton nom.", self.w.nom(q)));
                }
                if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(16); }
                self.w.ensevelir(q, l, e);
                let w = &self.w;
                self.corps.retain(|c| w.vivant(c.qui));
                self.noter(format!("Tes ongles sont partis avec la pierre. On n'entend plus {}.", self.w.nom(q)));
            }
            _ => {}
        }
    }

    /// Un mois de peine. Faux si quelque chose l'a interrompu.
    fn passer_une_journee_au_fond(&mut self) -> bool {
        self.tic += JOUR;
        self.mois();
        self.rassasier();
        if let Some(i) = self.indice(self.moi) { self.corps[i].sante.guerir(4); }
        self.w.vivant(self.moi) && self.captif.is_some_and(|k| k.geole == Geole::Mine)
    }

    /// Le plafond a-t-il tenu, aujourd'hui ?
    fn la_galerie_tombe(&mut self, part: i32) -> bool {
        let (l, moi) = (self.lieu, self.moi);
        let peril = self.w.galerie(l).map_or(0, |g| g.peril);
        if !self.alea.pct(2 + peril / part) { return false; }
        let autre = self.w.forcats(l).into_iter().find(|&q| q != moi && self.indice(q).is_some());
        let pris: Vec<Pid> = autre.into_iter().chain([moi]).collect();
        self.w.eboulement(l, &pris);
        let Some(i) = self.indice(moi) else { return true };
        self.corps[i].sante.meurtrir(20);
        self.corps[i].touche = self.tic;
        self.noter("Un craquement, puis plus de lumière du tout.".into());
        if let Some(q) = autre {
            self.proposer(format!("{} est dessous", self.w.nom(q)), "On entend frapper, sous les pierres. Trois coups, puis deux. Le reste du plafond hésite.".into(), vec![("creuser avec les mains".into(), 0, Offre::Degager(q)), ("reculer".into(), 0, Offre::Reculer)]);
        }
        true
    }
    /// On a reculé.
    fn laisser_dessous(&mut self) {
        let l = self.lieu;
        let Some(&e) = self.w.lieux[l].evts.iter().rev().find(|&&e| self.w.evts[e].genre == Genre::Mine && self.w.evts[e].acteurs.iter().any(|a| a.1 == self.moi)) else { return };
        let Some(q) = self.w.evts[e].acteurs.iter().map(|a| a.1).find(|&q| q != self.moi && self.w.captif(q).is_some()) else { return };
        if self.alea.pct(65) { self.w.ensevelir(q, l, e); self.noter("Les coups s'arrêtent dans la nuit.".into()); }
        else { self.w.retenir(q, self.moi, -45, e, "des pas qui s'éloignaient".into()); self.noter(format!("{} s'en est sorti{} sans toi. Et t'a entendu reculer.", self.w.nom(q), self.w.e(q))); }
        let w = &self.w;
        self.corps.retain(|c| w.vivant(c.qui));
    }

    fn donner_le_signal(&mut self) {
        let (moi, l) = (self.moi, self.lieu);
        let (Some(b), Some(i)) = (self.plan.premier(Usage::Mine), self.indice(moi)) else { return };
        let mut nous = vec![moi];
        nous.extend(self.complices_encore_la());
        let e = self.w.lever_le_bagne(moi, &nous, l);
        if let Some(k) = &mut self.captif { k.en_fuite = true; }
        self.leve = Some(e);
        let (porte, ici) = (self.plan.batiments[b].porte, self.case(i));
        for &q in &nous {
            let k = self.indice(q).unwrap();
            let c = self.place_dans(b, q, Fait::Travaille);
            let c = if q == moi { ici } else { c };
            (self.corps[k].x, self.corps[k].y) = Self::repere(q, c);
            (self.corps[k].arme, self.corps[k].dedans, self.corps[k].degaine) = (Arme::Marteau, None, true);
            self.corps[k].sante.guerir(20);
        }
        // Ceux qui gardent l'échelle : des chevaliers s'il y en a, sinon les plus costauds du village.
        let mut eux: Vec<Pid> = self.w.par_lieu[l].iter().copied().filter(|&q| self.w.disponible(q) && self.w.age(q) < 55 && self.w.personnes[q].maison.is_none() && !self.guide(q) && nous.iter().all(|&n| self.w.proche(q, n) < 2)).collect();
        eux.sort_by_key(|&q| (std::cmp::Reverse((self.w.personnes[q].metier == Metier::Chevalier, self.w.personnes[q].traits.courage)), q));
        eux.truncate((nous.len() / 2 + 1).min(4));
        for (n, &q) in eux.iter().enumerate() {
            self.placer_sur(q, (porte.0 + n as i32 % 2, porte.1 + n as i32 / 2));
            let k = self.indice(q).unwrap();
            self.cesser(k);
            let c = &mut self.corps[k];
            (c.dedans, c.fait, c.degaine) = (None, Fait::Garde, true);
            if c.arme.vaut() < Arme::Gourdin.vaut() { c.arme = Arme::Gourdin; }
        }
        self.noter(format!("Tu poses ta pioche sur la chaîne, et tu frappes. {} chaînes tombent. Personne ne crie. On monte.", nous.len()));
        if eux.is_empty() { return; }
        let mut q = Querelle::new(nous.clone(), eux.clone(), e);
        q.vue = true;
        self.querelles.push(q);
        for (n, &p) in nous.iter().enumerate().skip(1) { let k = self.indice(p).unwrap(); self.engager(k, eux[n % eux.len()], false); }
        for (n, &p) in eux.iter().enumerate() { let k = self.indice(p).unwrap(); self.engager(k, nous[n % nous.len()], false); }
    }

    /// Dehors, ou repris : le bagne se referme, ou s'ouvre pour tout le monde.
    pub(super) fn finir_la_revolte(&mut self, dehors: bool) {
        let Some(e) = self.leve.take() else { return };
        let mut nous = vec![self.moi];
        nous.extend(self.complices.iter().copied().filter(|&q| self.w.vivant(q)));
        self.complices.clear();
        if dehors {
            self.w.s_echapper_du_bagne(&nous, e);
            match nous.len() { 1 => {} 2 => self.noter(format!("Derrière toi, {} sort du trou en clignant des yeux.", self.w.nom(nous[1]))), n => self.noter(format!("Derrière toi, {} autres sortent du trou en clignant des yeux.", n - 1)) }
        }
    }

    // ---------- Y descendre libre ----------

    pub(super) fn choix_de_la_mine(&self) -> (String, Choses) {
        let w = &self.w;
        let gens = self.compagnons_de_chaine();
        let mut v = vec![(format!("descendre piocher jusqu'au soir, pour {}", pieces(PAYE)), 0, Offre::Descendre)];
        for &q in gens.iter().take(4) { v.push((format!("glisser une lime à {}", w.nom(q)), LIME, Offre::Lime(q))); }
        let mots = match gens.len() { 0 => "Un trou, une échelle, une odeur de suif.".into(), 1 => format!("Au fond, on n'entend qu'une chaîne : {}.", w.nom(gens[0])), n => format!("Au fond, {n} chaînes tapent en mesure.") };
        (format!("{mots} {}", self.craquements()).trim().into(), v)
    }
    pub(super) fn descendre(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Descendre => {
                if !self.s_appliquer(8) { return self.noter("Tu remontes avant l'heure. Pas de panier plein, pas d'or.".into()); }
                let n = self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), PAYE);
                if self.alea.pct(25) { self.w.personnes[moi].traits.armes = (self.w.personnes[moi].traits.armes + 1).min(70.max(self.w.personnes[moi].traits.armes)); }
                self.noter(format!("Huit heures sans ciel. On te compte {} dans la main, et le jour te fait mal aux yeux.", pieces(n)));
                self.la_galerie_tombe(9);
            }
            Offre::Lime(q) => {
                let Some(k) = self.w.captif(q).copied() else { return };
                let nom = self.w.nom(q);
                if self.alea.pct((44 + self.w.personnes[moi].traits.ruse / 4 + self.w.savoir(moi, Savoir::Discretion) / 2).min(94)) {
                    self.pratiquer(moi, Savoir::Discretion, 140);
                    self.w.delivrer(moi, q, l, k.evt);
                    let e = self.w.evts.len() - 1;
                    self.w.retenir(q, moi, 60, e, "une lime dans un pain".into());
                    self.w.s_echapper_du_bagne(&[q], e);
                    self.corps.retain(|c| c.qui != q);
                    return self.noter(format!("Une lime dans un pain. Au matin, il manque quelqu'un au fond : {nom}."));
                }
                let e = self.w.agiter_les_gardes(moi, q, l, k.evt);
                self.noter("Le garde rompt le pain en deux. Il te regarde.".into());
                self.commettre(e, 8);
                self.donner_l_alarme(e);
            }
            _ => {}
        }
    }
}
