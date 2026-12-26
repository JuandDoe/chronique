//! Les lieux perdus : ce que laissent les maisons éteintes, les mages et les hameaux déserts, et ceux qui vont y voir.

use super::*;

const LAMES: [&str; 27] = ["Veillenuit", "Dernier-Mot", "Tranchebrume", "Morte-Saison", "Sans-Pardon", "Grisemine", "Longue-Peine", "Brise-Serment", "Crève-Loup", "Fidèle", "Male-Heure", "Belle-Amie", "Taille-Vent", "Soif-Ancienne", "Aubépine", "Porte-Deuil", "Rougegorge", "Froidure", "Tient-Parole", "Claire-Voix", "Fauche-Marée", "Corneille", "Point-du-Jour", "Rouille-Jamais", "Sept-Hivers", "Mal-Aimée", "Vieille-Dette"];
/// Ce qu'une lame qui a un nom ajoute au bras.
const TRANCHANT: i32 = 8;

impl Monde {
    /// La ruine qu'on trouve en marchant de a vers b. Quand un hameau coupe la route, elle est du côté du premier village.
    pub fn ruine_sur(&self, a: Lid, b: Lid) -> Option<usize> {
        let (a, b) = (a.min(b), a.max(b));
        let entre = match &self.lieux[b].hameau { Some(h) if h.entre.0 == a => h.entre, _ => (a, b) };
        self.ruines.iter().position(|r| r.entre == entre)
    }
    /// Ce que p porte, qui a appartenu à d'autres.
    pub fn relique_de(&self, p: Pid, c: Chose) -> Option<usize> { self.reliques.iter().position(|r| r.main == Some(p) && r.chose == c) }
    pub(super) fn tranchant(&self, p: Pid) -> i32 { if self.relique_de(p, Chose::Lame).is_some() { TRANCHANT } else { 0 } }
    /// « Veillenuit », ou « l'anneau d'Untel ».
    pub fn nom_de_relique(&self, r: usize) -> String { let r = &self.reliques[r]; match r.chose { Chose::Lame => r.nom.clone(), Chose::Anneau => format!("l'anneau {}", dp(r.passe[0].0)) } }
    pub fn nom_de_ruine(&self, r: usize) -> String { let r = &self.ruines[r]; match r.quoi { Vestige::Fort(m) => format!("le vieux fort des {}", tm(m)), Vestige::Tombeau => format!("le tombeau {}", dp(r.gens[0])), Vestige::Tertre => format!("le tertre {}", dp(r.gens[0])) } }

    /// Ce que p portait passe à h, ou reste avec lui.
    pub(super) fn leguer(&mut self, p: Pid, h: Option<Pid>, e: Eid) { if let Some(h) = h { self.passer(p, h, e, None); } }
    /// a n'a plus ce que b porte désormais.
    pub(crate) fn passer(&mut self, a: Pid, b: Pid, e: Eid, quoi: Option<Chose>) {
        for r in &mut self.reliques { if r.main == Some(a) && quoi.is_none_or(|c| c == r.chose) { r.main = Some(b); r.passe.push((b, e)); } }
    }
    /// La lame de p entre dans la mémoire des gens. Rien si p ne savait pas s'en servir.
    fn donner_un_nom(&mut self, p: Pid, e: Eid) -> Option<usize> {
        if self.personnes[p].traits.armes < 40 { return None; }
        let v: Vec<&str> = LAMES.into_iter().filter(|n| !self.reliques.iter().any(|r| r.nom == *n)).collect();
        if v.is_empty() { return None; }
        let nom = self.alea.choix(&v).to_string();
        self.reliques.push(Relique { chose: Chose::Lame, nom, main: None, passe: vec![(p, e)] });
        Some(self.reliques.len() - 1)
    }
    /// Une route de l où rien n'est encore tombé.
    fn a_l_ecart_de(&mut self, l: Lid) -> Option<(Lid, Lid)> {
        let l = self.lieux[l].hameau.as_ref().map_or(l, |h| h.entre.0);
        let v: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.ruine_sur(l, v).is_none()).collect();
        self.tirer(&v).map(|v| (l.min(v), l.max(v)))
    }

    /// m a perdu l : ses murs y restent, et personne ne veut y dormir.
    pub(super) fn laisser_un_fort(&mut self, m: Mid, l: Lid, fin: Eid) {
        let gens: Vec<Pid> = self.maisons[m].chefs.iter().rev().map(|c| c.0).filter(|&p| !self.vivant(p) && !self.joue(p)).take(4).collect();
        if gens.is_empty() { return; }
        let Some(entre) = self.a_l_ecart_de(l) else { return };
        // Dans la hâte, on n'a pas tout emporté.
        let or = (self.maisons[m].or / 4).min(90);
        self.payer(Bourse::Maison(m), Bourse::Cache(gens[0]), or);
        let brave = gens.iter().copied().max_by_key(|&p| (self.personnes[p].traits.armes, p)).unwrap();
        let autre = if entre.0 == l { entre.1 } else { entre.0 };
        let t = self.dire("fort_perdu", Scene { a: Some(gens[0]), l: Some(autre), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Ruine, l, 32, format!("Le vieux fort des {}", tm(m)), t, &[(Role::Evoque, gens[0])], &[fin]);
        self.lier_maison(e, m);
        let relique = match gens.iter().find_map(|&p| self.relique_de(p, Chose::Lame)) {
            Some(r) => { self.reliques[r].main = None; Some(r) }
            None => self.donner_un_nom(brave, e),
        };
        self.ruines.push(Ruine { quoi: Vestige::Fort(m), entre, evt: e, gens, relique, depuis: self.date, vide: None });
    }

    /// On n'a pas ramené son corps : on l'a couvert de terre au bord du champ, et sa lame avec lui.
    fn dresser_un_tertre(&mut self, p: Pid, mort: Eid) {
        if !self.alea.pct(12) { return; }
        let l = self.evts[mort].lieu;
        let Some(entre) = self.a_l_ecart_de(l) else { return };
        let t = self.dire("tertre", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Ruine, l, 30, format!("Le tertre {}", dp(p)), t, &[(Role::Evoque, p)], &[mort]);
        let relique = self.donner_un_nom(p, e);
        self.ruines.push(Ruine { quoi: Vestige::Tertre, entre, evt: e, gens: vec![p], relique, depuis: self.date, vide: None });
    }

    /// Un mage n'a pas sa place au cimetière.
    fn enterrer_un_mage(&mut self, p: Pid, mort: Eid) {
        let l = self.personnes[p].lieu;
        if !self.alea.pct(45) { return; }
        let Some(entre) = self.a_l_ecart_de(l) else { return };
        let t = self.dire("tombeau", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Ruine, l, 30, format!("Le tombeau {}", dp(p)), t, &[(Role::Evoque, p)], &[mort]);
        let relique = match self.relique_de(p, Chose::Anneau) {
            Some(r) => { self.reliques[r].main = None; r }
            None => { self.reliques.push(Relique { chose: Chose::Anneau, nom: String::new(), main: None, passe: vec![(p, e)] }); self.reliques.len() - 1 }
        };
        self.ruines.push(Ruine { quoi: Vestige::Tombeau, entre, evt: e, gens: vec![p], relique: Some(relique), depuis: self.date, vide: None });
    }

    pub(super) fn vie_des_ruines(&mut self) {
        for (p, e) in std::mem::take(&mut self.a_enterrer) { if self.personnes[p].don == Don::Connu { self.enterrer_un_mage(p, e); } else { self.dresser_un_tertre(p, e); } }
        self.hameaux_deserts();
        // Une ruine qu'on a vidée finit par n'être plus qu'un tas de pierres.
        let date = self.date;
        self.ruines.retain(|r| r.vide.is_none_or(|(d, _)| date - d < 180));
        for r in 0..self.ruines.len() {
            if self.ruines[r].vide.is_some() || !self.alea.sur10k(28) { continue; }
            let (a, b) = self.ruines[r].entre;
            let v: Vec<Pid> = [a, b].iter().flat_map(|&l| self.par_lieu[l].iter().copied()).filter(|&p| { let t = self.personnes[p].traits; self.disponible(p) && self.age(p) < 55 && t.courage > 50 && (t.avidite > 50 || t.ambition > 55) }).collect();
            if let Some(p) = self.tirer(&v) { self.aller_y_voir(r, p); }
        }
    }

    /// p pousse la porte. Beaucoup rentrent les mains vides, d'autres ne rentrent pas.
    fn aller_y_voir(&mut self, r: usize, p: Pid) {
        let (l, evt, (a, b)) = (self.personnes[p].lieu, self.ruines[r].evt, self.ruines[r].entre);
        let nom = self.nom_de_ruine(r);
        let bande = self.bande_sur(a, b).map(|k| (k.gens[0], k.evt));
        let jet = self.vigueur(p) / 2 + self.personnes[p].traits.ruse / 4 + self.alea.i32(0, 60) - if bande.is_some() { 20 } else { 0 };
        if jet >= 58 { self.piller_une_ruine(p, r); return; }
        if jet >= 42 { return; }
        let (cle, causes) = match bande { Some((_, e)) => ("ruine_bande", vec![evt, e]), None => ("ruine_mort", vec![evt]) };
        let t = self.dire(cle, Scene { a: Some(p), b: bande.map(|k| k.0), l: Some(l), mots: &[("r", nom.clone())] });
        let mut ac = vec![(Role::Victime, p)];
        if let Some((k, _)) = bande { ac.push((Role::Acteur, k)); }
        let e = self.evt(Genre::Ruine, l, 26 + self.rang(p) * 8, format!("{} ne revient pas des ruines", tp(p)), t, &ac, &causes);
        if let Some((k, _)) = bande { for q in self.parente(p) { if self.proche(q, p) >= 2 { self.retenir(q, k, -50, e, format!("la mort {} dans les ruines", dp(p))); } } }
        let cs = self.accorder(p, if bande.is_some() { "tué" } else { "écrasé" });
        self.mourir(p, format!("{cs} dans les ruines : {nom}"), e);
    }

    /// p prend ce qu'il y a à prendre. Rend l'or et la relique trouvés.
    pub(crate) fn piller_une_ruine(&mut self, p: Pid, r: usize) -> (i64, Option<usize>) {
        if self.ruines[r].vide.is_some() { return (0, None); }
        let (l, evt, mort, relique) = (self.personnes[p].lieu, self.ruines[r].evt, self.ruines[r].gens[0], self.ruines[r].relique.take());
        let n = self.solde(Bourse::Cache(mort));
        let or = self.payer(Bourse::Cache(mort), Bourse::Personne(p), n);
        let tombeau = self.ruines[r].quoi == Vestige::Tombeau;
        let mots = [("r", self.nom_de_ruine(r)), ("x", relique.map_or(String::new(), |x| self.nom_de_relique(x)))];
        let cle = match (tombeau, relique) { (true, _) => "tombeau_ouvert", (_, Some(_)) => "ruine_lame", _ => "ruine_or" };
        let t = self.dire(cle, Scene { a: Some(p), b: Some(mort), l: Some(l), mots: &mots });
        let titre = match relique { Some(x) => format!("{} rapporte {}", tp(p), self.nom_de_relique(x)), None => format!("{} fouille {}", tp(p), self.nom_de_ruine(r)) };
        let e = self.evt(Genre::Ruine, l, 34, titre, t, &[(Role::Acteur, p), (Role::Evoque, mort)], &[evt]);
        if let Some(x) = relique { let k = &mut self.reliques[x]; k.main = Some(p); k.passe.push((p, e)); }
        // Les mages gardent quelque chose, même morts.
        if tombeau { self.personnes[p].usure += 3; if self.personnes[p].don != Don::Aucun { self.personnes[p].raison = (self.personnes[p].raison - 12).max(0); } }
        self.ruines[r].vide = Some((self.date, e));
        (or, relique)
    }

    /// Un hameau où il n'y a plus personne ne garde pas longtemps ses toits.
    fn hameaux_deserts(&mut self) {
        for l in 0..self.lieux.len() {
            let Some(h) = &self.lieux[l].hameau else { continue };
            let vide = !self.joue(h.maitre) && self.par_lieu[l].iter().all(|&p| self.joue(p) || self.suite.contains(&p));
            if h.desert.is_some() == vide { continue; }
            if !vide { self.lieux[l].hameau.as_mut().unwrap().desert = None; continue; }
            let (maitre, fondation) = (h.maitre, h.fondation);
            let causes: Vec<Eid> = self.personnes[maitre].evt_mort.into_iter().chain([fondation]).collect();
            let t = self.dire("hameau_desert", Scene { a: Some(maitre), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Ruine, l, 34, format!("Plus personne {}", al(l)), t, &[(Role::Evoque, maitre)], &causes);
            self.lieux[l].hameau.as_mut().unwrap().desert = Some(e);
        }
    }
}

impl Monde {
    /// La lame que portait q, même si un héritier la réclame déjà de loin.
    pub(crate) fn lame_au_cote(&self, q: Pid) -> Option<usize> {
        self.relique_de(q, Chose::Lame).or_else(|| { let e = self.personnes[q].evt_mort?; self.reliques.iter().position(|r| r.chose == Chose::Lame && r.passe.last().is_some_and(|x| x.1 == e) && r.passe.iter().rev().nth(1).is_some_and(|x| x.0 == q)) })
    }
    /// a prend à q, à terre ou mort, la lame qu'il portait. Les siens l'apprendront.
    pub(crate) fn arracher_la_lame(&mut self, a: Pid, q: Pid, l: Lid, r: usize) {
        let nom = self.nom_de_relique(r);
        let causes: Vec<Eid> = self.personnes[q].evt_mort.into_iter().chain(self.reliques[r].passe.last().map(|x| x.1)).collect();
        let t = self.dire("lame_prise", Scene { a: Some(a), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Affront, l, 24, format!("{} prend {nom} à {}", tp(a), tp(q)), t, &[(Role::Acteur, a), (if self.vivant(q) { Role::Victime } else { Role::Evoque }, q)], &causes);
        self.retenir(q, a, -40, e, format!("{nom}, qu'on lui a prise"));
        for x in self.parente(q) { if x != a && self.proche(x, q) >= 2 { self.retenir(x, a, -28, e, format!("{nom}, volée {}", dp(q))); } }
        let k = &mut self.reliques[r];
        k.main = Some(a);
        k.passe.push((a, e));
    }
}
