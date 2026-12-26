//! Les lieux perdus vus de près : un vieux fort, un tombeau, un tertre, à l'écart de la route. Et ceux qui y dorment.

use super::*;

/// Ce qu'une lame qui a un nom ajoute à chaque coup.
const FIL: i32 = 5;

impl Bulle {
    /// La ruine de la route où l'on marche.
    pub fn ruine(&self) -> Option<usize> { let (a, b) = self.route?; self.w.ruine_sur(a, b) }
    pub fn ecriteau_de_la_ruine(&self) -> Option<String> { self.ruine().map(|r| majuscule(&Plume::new(&self.w).texte(&self.w.nom_de_ruine(r), false))) }
    /// Un hameau que tout le monde a quitté : plus un toit, plus une serrure.
    pub fn desert(&self) -> bool { self.route.is_none() && self.w.lieux[self.lieu].hameau.as_ref().is_some_and(|h| h.desert.is_some()) }

    /// Les dégâts de p, l'arme à la main.
    pub(super) fn mordant(&self, p: Pid, a: Arme) -> (i32, i32) {
        let (min, max, ..) = a.coup();
        let n = if a == Arme::Epee && self.w.relique_de(p, Chose::Lame).is_some() { FIL } else { 0 };
        (min + n, max + n)
    }
    pub(super) fn nom_de_l_arme(&self, p: Pid, a: Arme) -> String {
        match self.w.relique_de(p, Chose::Lame).filter(|_| a == Arme::Epee) { Some(r) => self.w.nom_de_relique(r), None => a.nom().into() }
    }

    /// En arrivant sur la route : on devine des murs, si l'on regarde.
    pub(super) fn deviner_la_ruine(&mut self) {
        let Some(r) = self.ruine() else { return };
        if !self.ruines_vues.insert(self.w.ruines[r].evt) { return; }
        self.noter(match self.w.ruines[r].quoi { Vestige::Tertre => "À l'écart de la route, un cercle de pierres dans l'herbe haute.", Vestige::Tombeau => "Loin du chemin, quelque chose de gris entre les arbres.", Vestige::Fort(_) => "Au-dessus des fourrés, un pan de mur. Plus personne n'y allume de feu." }.into());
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
            if self.w.relique_de(p, Chose::Lame).is_none() { continue; }
            let Some(i) = self.indice(p) else { continue };
            if self.corps[i].arme != Arme::Epee { let a = std::mem::replace(&mut self.corps[i].arme, Arme::Epee); if p == self.moi { self.ranger(Objet::Arme(a)); } }
        }
    }
}
