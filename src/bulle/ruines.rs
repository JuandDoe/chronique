//! Les lieux perdus vus de près : un vieux fort, un tombeau, un tertre, à l'écart de la route. Et ceux qui y dorment.
//!
//! Repères : Forts, tertres et tombeaux à l'écart des routes (`ruine_sur()`), hameaux déserts ; les reliques : qui les porte et qui les a portées. Aussi : `src/sim/ruines.rs`.

use super::*;
use crate::sim::reliques::{Reponse, COMMANDE, MAITRE, OCCASION};

/// Ce qu'une lame qui a un nom ajoute à chaque coup.
const FIL: i32 = 5;

impl Bulle {
    /// La ruine de la route où l'on marche.
    pub fn ruine(&self) -> Option<usize> { let (a, b) = self.en_chemin()?; self.w.ruine_sur(a, b) }
    pub fn ecriteau_de_la_ruine(&self) -> Option<String> { self.ruine().map(|r| majuscule(&Plume::new(&self.w).texte(&self.w.nom_de_ruine(r), false))) }
    /// Un hameau que tout le monde a quitté : plus un toit, plus une serrure.
    pub fn desert(&self) -> bool { self.route.is_none() && self.w.lieux[self.lieu].hameau.as_ref().is_some_and(|h| h.desert.is_some()) }

    /// Les dégâts de p, l'arme à la main.
    pub(super) fn mordant(&self, p: Pid, a: Arme) -> (i32, i32) {
        let (min, max, ..) = a.coup();
        let n = if a == Arme::Epee && self.w.relique_de(p, Chose::Lame).is_some_and(|r| self.w.reliques[r].brisee.is_none()) { FIL } else { 0 };
        (min + n, max + n)
    }
    pub(super) fn nom_de_l_arme(&self, p: Pid, a: Arme) -> String {
        match self.w.relique_de(p, Chose::Lame).filter(|&r| a == Arme::Epee && self.w.reliques[r].brisee.is_none()) { Some(r) => self.w.nom_de_relique(r), None => a.nom().into() }
    }

    /// En arrivant sur la route : on devine des murs, si l'on regarde.
    pub(super) fn deviner_la_ruine(&mut self) {
        let Some(r) = self.ruine() else { return };
        if !self.ruines_vues.insert(self.w.ruines[r].evt) { return; }
        self.noter(
            match self.w.ruines[r].quoi {
                Vestige::Tertre => "À l'écart de la route, un cercle de pierres dans l'herbe haute.",
                Vestige::Tombeau => "Loin du chemin, quelque chose de gris entre les arbres.",
                Vestige::Fort(_) => "Au-dessus des fourrés, un pan de mur. Plus personne n'y allume de feu.",
            }
            .into(),
        );
    }

    /// Une fois par seconde. Une ruine n'est pas toujours vide.
    pub(super) fn hanter(&mut self) {
        let Some(r) = self.ruine().filter(|_| self.hantee != Some(self.scene)) else { return };
        let Some(b) = self.plan.premier(Usage::Ruine).filter(|b| self.pieces.contains(b)) else { return };
        let Some(i) = self.indice(self.moi).filter(|&i| self.plan.dans(self.case(i)) == Some(b)) else { return };
        self.hantee = Some(self.scene);
        let ((x, y), entre) = (self.case(i), self.w.ruines[r].entre);
        // On nous attend dehors, entre nous et la route.
        let c = (x + if x < CENTRE.0 { 9 } else { -9 }, y + if y < CENTRE.1 { 9 } else { -9 });
        let tenue = self.w.bande_sur(entre.0, entre.1).is_some();
        if self.groupe.is_none() && (tenue || self.alea.pct(18)) {
            let l = if self.alea.pct(50) { entre.0 } else { entre.1 };
            self.noter(if tenue { "Des cendres encore chaudes, des os de poulet. Quelqu'un dort ici." } else { "Une pierre roule, dehors. Tu n'es pas seul à avoir vu ces murs." }.replace("seul", if self.w.femme(self.moi) { "seule" } else { "seul" }));
            return self.piller(l, Some(c));
        }
        if self.betes.is_empty() && self.alea.pct(35) {
            if let Some(m) = self.w.meutes.iter().find(|m| m.lieu == entre.0 || m.lieu == entre.1).cloned() { self.noter("Une odeur de fauve. C'est une tanière, maintenant.".into()); return self.lacher(&m, c); }
        }
        self.noter(match self.w.ruines[r].quoi { Vestige::Tombeau => "L'air ne bouge pas. Tu entends ton propre sang.", Vestige::Tertre => "Les pierres sont tièdes. On a laissé une fleur, il y a longtemps.", Vestige::Fort(_) => "Des corneilles s'envolent d'une cheminée sans toit." }.into());
    }

    /// Ce qu'on lit sur la pierre, et ce qu'on peut y prendre.
    pub(super) fn devant_la_tombe(&mut self) {
        let Some(r) = self.ruine() else { return };
        let (w, q) = (&self.w, &self.w.ruines[r]);
        let pl = Plume::new(w);
        let an = |d: Date| d.div_euclid(12);
        // Celui dont on lit la vie : le dernier à avoir porté ce qui est là, sinon le premier qui repose ici.
        let p = q.relique.and_then(|x| w.reliques[x].passe.last()).map_or(q.gens[0], |x| x.0);
        let mut mots = vec![format!("{}, {} – {}. {}.", w.nom(p), an(w.personnes[p].naissance), an(w.personnes[p].mort.unwrap_or(w.date)), majuscule(&pl.texte(&w.personnes[p].cause_mort, false)))];
        let mut faits: Vec<Eid> = w.personnes[p].evts.iter().copied().filter(|&e| e != q.evt && !matches!(w.evts[e].genre, Genre::Mort | Genre::Naissance)).collect();
        faits.sort_by_key(|&e| (std::cmp::Reverse(w.evts[e].poids), e));
        faits.truncate(3);
        faits.sort_unstable();
        mots.extend(faits.iter().map(|&e| format!("{} : {}.", an(w.evts[e].date), pl.titre(e))));
        if q.vide.is_some() { mots.push("On a fouillé ici avant toi. Il ne reste que les pierres.".into()); }
        let mut v = vec![];
        if q.vide.is_none() { v.push((match q.relique { Some(x) => format!("prendre {}", pl.texte(&w.nom_de_relique(x), false)), None => "retourner les pierres, et prendre ce qu'il y a dessous".into() }, 0, Offre::Relever)); }
        v.push(("dormir entre ces murs".into(), 0, Offre::Dormir));
        let titre = self.ecriteau_de_la_ruine().unwrap();
        self.proposer(titre, mots.join("\n"), v);
    }

    pub(super) fn relever(&mut self) {
        let (moi, Some(r)) = (self.moi, self.ruine()) else { return };
        // La chronique compte par village : on est encore de celui qu'on vient de quitter.
        let quoi = self.w.ruines[r].quoi;
        let (or, relique) = self.w.piller_une_ruine(moi, r);
        let nom = relique.map(|x| Plume::new(&self.w).texte(&self.w.nom_de_relique(x), false));
        self.noter(match (&nom, or) { (Some(n), 0) => format!("Tu prends {n}."), (Some(n), k) => format!("Tu prends {n}, et {}.", pieces(k)), (None, 0) => "De la terre, des clous, un peigne. Rien.".into(), (None, k) => format!("Sous une dalle : {}.", pieces(k)) });
        self.ceindre_les_lames();
        if quoi == Vestige::Tombeau { self.noter("Il fait froid d'un coup. Quelque chose vient de te prendre des années.".into()); }
        else if self.alea.pct(20) { if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(12); self.noter("Un pan de mur vient avec. Tu te dégages, en sang et couvert de poussière.".replace("couvert ", if self.w.femme(moi) { "couverte " } else { "couvert " })); } }
    }

    /// Ceux des nôtres à qui une lame est revenue la portent.
    pub(super) fn ceindre_les_lames(&mut self) {
        for p in self.les_miens() {
            if self.w.relique_de(p, Chose::Lame).is_none_or(|r| self.w.reliques[r].brisee.is_some()) { continue; }
            let Some(i) = self.indice(p) else { continue };
            if self.corps[i].arme != Arme::Epee { let a = std::mem::replace(&mut self.corps[i].arme, Arme::Epee); if p == self.moi { self.ranger(Objet::Arme(a)); } }
        }
    }
}

// ---------- Ce qui se dit autour d'une lame ----------

impl Bulle {
    /// Ce que q et nous avons à nous dire d'une lame qui a un nom.
    pub(super) fn parler_de_la_lame(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || self.guide(q) || self.route.is_some() { return None; }
        let mut v = vec![];
        if let Some(r) = w.relique_de(q, Chose::Lame) {
            let nom = w.nom_de_relique(r);
            if w.ayant_droit(r) == Some(moi) { v.push((format!("réclamer {nom} : elle est à ta famille"), 0, Offre::Reclamer(q))); }
            else if w.relique_de(moi, Chose::Lame).is_none() && w.personnes[q].maison.is_none() && w.opinion(q, moi) >= 0 { v.push((format!("acheter {nom}"), OCCASION, Offre::Marchander(q))); }
        } else if let Some(r) = w.relique_de(moi, Chose::Lame) {
            let nom = w.nom_de_relique(r);
            if w.ayant_droit(r) == Some(q) { v.push((format!("lui rendre {nom}"), 0, Offre::Marchander(q))); }
            else if w.personnes[q].maison.is_some_and(|m| w.decideur(m) == Some(q) && w.maisons[m].or() >= OCCASION) { v.push((format!("lui vendre {nom}, pour {}", pieces(OCCASION)), 0, Offre::Marchander(q))); }
        } else if w.personnes[q].metier == Metier::Artisan && w.savoir(q, Savoir::Forge) >= MAITRE && w.opinion(q, moi) >= 0 {
            v.push(("lui commander une épée qui n'ait pas sa pareille".into(), COMMANDE, Offre::Commander(q)));
        }
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn marchander(&mut self, o: Offre, prix: i64) {
        let (l, moi) = (self.lieu, self.moi);
        let lame = |b: &Bulle, p: Pid| b.w.relique_de(p, Chose::Lame);
        match o {
            Offre::Reclamer(q) => {
                let Some(r) = lame(self, q) else { return };
                let rep = self.w.reclamer(moi, q, r, l);
                self.parole = Some((q, match rep { Reponse::Rend => "« Je savais que quelqu'un viendrait. Tiens. »", Reponse::Vend => "« Pour rien ? Non. Pour ça, oui. »", Reponse::Refuse => "« Viens la prendre. »" }.into(), self.tic));
                if rep != Reponse::Refuse { self.deposer(q); self.ceindre_les_lames(); }
            }
            Offre::Marchander(q) => {
                // Le prix est déjà passé au comptoir : on le rend avant de compter pour de bon.
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), prix);
                if let Some(r) = lame(self, q) {
                    self.w.acheter_la_lame(moi, q, r, l, Bourse::Personne(moi));
                    self.deposer(q);
                    self.ceindre_les_lames();
                    return self.noter(format!("{} est à toi.", self.w.nom_de_relique(r)));
                }
                let Some(r) = lame(self, moi) else { return };
                if self.w.ayant_droit(r) == Some(q) { return self.rendre(q, r); }
                let Some(m) = self.w.personnes[q].maison else { return };
                self.w.acheter_la_lame(q, moi, r, l, Bourse::Maison(m));
                self.deposer(moi);
                self.ceindre(q);
                self.noter(format!("Tu vends {}. Ta ceinture est légère.", self.w.nom_de_relique(r)));
            }
            Offre::Commander(q) => {
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(q), prix);
                let Some(r) = self.w.forger_une_lame(q, moi, l) else { return };
                self.ceindre_les_lames();
                self.noter(format!("Des jours de marteau. Puis {} te la tend, et te dit son nom : {}.", self.w.nom(q), self.w.nom_de_relique(r)));
            }
            _ => {}
        }
    }

    pub(super) fn rendre(&mut self, a: Pid, r: usize) {
        let (moi, l) = (self.moi, self.lieu);
        self.w.rendre_la_lame(moi, a, r, l, false);
        self.deposer(moi);
        self.ceindre(a);
        self.parole = Some((a, "« Merci. Elle a une place, chez nous, au-dessus du feu. »".into(), self.tic));
        self.noter(format!("Tu rends {}.", self.w.nom_de_relique(r)));
    }
    /// Celui qui l'a donnée reprend ce qu'il avait avant.
    fn deposer(&mut self, p: Pid) { if let Some(i) = self.indice(p) { self.corps[i].arme = if p == self.moi { Arme::Poings } else { Arme::de(self.w.personnes[p].metier) }; } }
    fn ceindre(&mut self, p: Pid) { if let Some(i) = self.indice(p) { self.corps[i].arme = Arme::Epee; } }
}
