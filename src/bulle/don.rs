//! Le don, vu de près : le feu, les plaies qui se ferment, la terre qui meurt. Et ce qu'il prend à celui qui s'en sert.

use super::*;

/// La foudre porte jusqu'à quinze mètres.
const PORTEE_DU_FEU: i32 = 15 * CASE;
/// Sous cette raison, une nuit peut mal finir.
const TROUBLE: i32 = 35;

impl Bulle {
    fn mage(&self, p: Pid) -> bool { self.w.personnes[p].don != Don::Aucun }
    /// Le joueur sait-il que q porte le don ?
    pub fn sait_mage(&self, q: Pid) -> bool {
        let w = &self.w;
        self.mage(q) && (q == self.moi || w.personnes[q].don == Don::Connu || w.personnes[self.moi].croyances.keys().any(|&c| w.rumeurs[c].sujet == Sujet::Mage { qui: q }))
    }
    /// Ce que le don a déjà pris, pour la fiche.
    pub(super) fn etat_du_don(&self, q: Pid) -> Option<String> {
        if !self.sait_mage(q) { return None; }
        let x = &self.w.personnes[q];
        if q != self.moi { return Some("Porte le don".into()); }
        let esprit = match x.raison { 70.. => "l'esprit clair", TROUBLE..70 => "des voix, parfois", _ => "l'esprit au bord du feu" };
        Some(match x.usure { 0 => format!("Le don dort en toi, {esprit}"), n => format!("Le don t'a pris {n} an{}, {esprit}", if n > 1 { "s" } else { "" }) })
    }

    // ---------- Ce que peut le joueur ----------

    /// Appelle le don, sur quelqu'un ou sur soi. Même au milieu des coups.
    pub(super) fn invoquer(&mut self, q: Option<Pid>) {
        let moi = self.moi;
        let Some(i) = self.indice(moi).filter(|&i| !self.sonne(i)) else { return };
        if !self.mage(moi) { return self.noter("Tu tends la main. Rien ne vient. Rien n'est jamais venu.".into()); }
        if self.corps[i].dedans.is_some() { return; }
        let mut v = vec![];
        let q = q.filter(|&q| q != moi).and_then(|q| self.indice(q));
        if let Some(j) = q.filter(|&j| self.debout(j) && !self.guide(self.corps[j].qui) && self.w.adulte(self.corps[j].qui)) {
            v.push((format!("appeler le feu sur {} : deux ans de ta vie", self.w.nom(self.corps[j].qui)), 0, Offre::Foudroyer(self.corps[j].qui)));
        }
        for j in q.into_iter().chain([i]) {
            let (p, s) = (self.corps[j].qui, &self.corps[j].sante);
            if s.saigne > 0 || s.mal_en_point() || s.sonne != 0 || self.w.malade(p) { v.push((format!("refermer {} : quatre ans de ta vie", if p == moi { "tes plaies".into() } else { format!("les plaies {}", de(&self.w.nom(p))) }), 0, Offre::Refermer(p))); }
            if let Some(m) = MEMBRES.into_iter().find(|&m| s.perdu(m) || s.greffe(m)) {
                v.push((
                    format!(
                        "rendre {} {} {} : huit ans de ta vie",
                        if m.jambe() { "la" } else { "le" },
                        m.nom(),
                        if p == moi {
                            "que tu as perdu".to_string() + if m.jambe() { "e" } else { "" }
                        } else {
                            format!("perdu{} {}", if m.jambe() { "e" } else { "" }, de(&self.w.nom(p)))
                        }
                    ),
                    0,
                    Offre::Rendre(p, m),
                ));
            }
        }
        if self.route.is_none() { v.push(("maudire cette terre : cinq ans de ta vie, et ta raison avec".into(), 0, Offre::Maudire)); }
        v.extend(self.refermer_ici(i));
        self.proposer("Ce qui dort en toi se retourne".into(), String::new(), v);
        if let Some(c) = &mut self.comptoir { c.don = true; }
    }

    pub(super) fn user_du_don(&mut self, o: Offre) {
        let moi = self.moi;
        let Some(i) = self.indice(moi) else { return };
        let avant = self.w.eclats_de(moi);
        match o {
            Offre::Foudroyer(q) => match self.indice(q).filter(|&j| self.debout(j) && self.ecart(i, self.ou(j)) <= PORTEE_DU_FEU) {
                Some(j) => self.foudroyer(i, j),
                None => self.noter("Trop loin, ou déjà hors de vue. Le feu te retombe dans la main.".into()),
            },
            Offre::Refermer(q) | Offre::Rendre(q, _) => {
                let Some(j) = self.indice(q).filter(|&j| self.ecart(i, self.ou(j)) <= 3 * CASE) else { return self.noter("Il faut pouvoir le toucher.".into()) };
                let m = if let Offre::Rendre(_, m) = o { Some(m) } else { None };
                self.soigner_par_le_don(i, j, m);
            }
            Offre::Maudire => {
                self.w.maudire(moi, self.lieu);
                self.noter("Tu poses la paume à terre. L'herbe noircit, puis les champs, un à un. Personne ne mangera ici cet hiver.".into());
                self.temoigner(i);
            }
            _ => {}
        }
        if self.w.eclats_de(moi) < avant { self.noter("L'éclat se fend dans ta poche. Cette fois, tu n'as rien payé.".into()); }
    }

    // ---------- Ce que fait le don ----------

    /// Ceux qui sont assez près pour voir, et en état de le raconter.
    fn temoigner(&mut self, i: usize) {
        let a = self.corps[i].qui;
        let vu: Vec<Pid> = self.proches(i, 20 * CASE).into_iter().filter(|&k| !self.sonne(k)).map(|k| self.corps[k].qui).collect();
        self.w.voir_le_don(a, &vu);
    }

    /// Le feu tombe. Il brûle, et ceux qui le voient courent.
    pub(super) fn foudroyer(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        self.declarer(i, j);
        let rixe = self.querelle(a, b).map(|n| self.querelles[n].evt);
        self.w.appeler_le_feu(a, b, self.lieu, rixe);
        let ici = self.ou(j);
        self.tourner(i, ici);
        let t = if a == self.moi { format!("Le feu sort de ta main et prend {}.", self.w.nom(b)) } else if b == self.moi { format!("{} lève la main. L'air se déchire, et tu brûles.", self.w.nom(a)) } else { format!("{} lève la main, et le feu prend {}.", self.w.nom(a), self.w.nom(b)) };
        self.noter(t);
        let m = self.membre_au_hasard();
        let n = self.alea.i32(34, 58);
        self.feux.push((self.tic, ici));
        self.blesser(i, j, m, n, false, false);
        self.temoigner(i);
        for k in self.proches(j, 14 * CASE) {
            let q = self.corps[k].qui;
            if k == i || q == self.moi || !self.debout(k) || self.w.proche(q, a) == 3 { continue; }
            let coeur = self.w.personnes[q].traits.courage + if self.guide(q) { 25 } else { 0 } + self.alea.i32(-15, 15);
            if coeur < 60 { self.fuir(k); }
        }
    }

    /// Les plaies se ferment. Avec un membre, il repousse.
    pub(super) fn soigner_par_le_don(&mut self, i: usize, j: usize, m: Option<Membre>) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let s = &mut self.corps[j].sante;
        s.ranimer(m);
        // Remis debout sur place : personne n'a eu le temps de nous emporter.
        if b == self.moi { self.defaite = None; }
        if self.w.malade(b) { self.w.veiller(a, b, 40); self.w.sortir_du_lit(b); }
        self.w.refermer_les_plaies(a, b, self.lieu, m.map(|m| m.nom()));
        let quoi = match m { Some(m) => format!("{} {} revient, os après os", if m.jambe() { "La" } else { "Le" }, m.nom()), None => "Les plaies se ferment".into() };
        let nom = self.w.nom(a);
        self.noter(if a == self.moi { format!("{quoi}. Tu as des cheveux gris que tu n'avais pas ce matin.") } else { format!("{nom} pose les mains {}. {quoi}.", if b == self.moi { "sur toi".into() } else { format!("sur {}", self.w.nom(b)) }) });
        self.temoigner(i);
    }

    /// Un mage qui se bat finit par s'en servir, surtout s'il n'a plus rien à cacher.
    pub(super) fn tenter_le_don(&mut self, i: usize) {
        let (a, Some(q)) = (self.corps[i].qui, self.corps[i].combat.contre) else { return };
        if !self.mage(a) || a == self.moi || self.en_lice() || !self.w.adulte(a) || self.w.personnes[a].raison < 25 || self.sonne(i) { return; }
        let connu = self.w.personnes[a].don == Don::Connu;
        if !connu && !self.corps[i].sante.mal_en_point() || !self.alea.pct(if connu { 7 } else { 12 }) { return; }
        let Some(j) = self.indice(q).filter(|&j| self.debout(j) && self.ecart(i, self.ou(j)) <= PORTEE_DU_FEU) else { return };
        self.foudroyer(i, j);
    }

    // ---------- Parler à un mage ----------

    pub(super) fn parler_du_don(&self, q: Pid) -> Option<Vec<(String, i64, Offre)>> {
        if !self.sait_mage(q) || !self.w.adulte(q) || self.w.personnes[q].raison < 25 { return None; }
        let (o, s) = (self.w.opinion(q, self.moi), &self.corps_de(self.moi)?.sante);
        let mut v = vec![];
        if o >= 25 && s.mal_en_point() { v.push(("lui demander de refermer tes plaies".into(), 0, Offre::Implorer(q, None))); }
        if o >= 50 { if let Some(m) = MEMBRES.into_iter().find(|&m| s.perdu(m) || s.greffe(m)) { v.push((format!("l'implorer de te rendre {} {}", if m.jambe() { "ta" } else { "ton" }, m.nom()), 0, Offre::Implorer(q, Some(m)))); } }
        if self.mage(self.moi) && o >= 15 && self.lecon.is_none_or(|d| self.w.date - d >= 6) { v.push(("lui dire ce que tu es, et apprendre à te tenir".into(), 0, Offre::Apprendre(q))); }
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn implorer(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Implorer(q, m) => {
                let (Some(j), Some(i)) = (self.indice(q), self.indice(moi)) else { return };
                self.soigner_par_le_don(j, i, m);
                self.parole = Some((q, if m.is_some() { "« Huit ans. Ne les gâche pas. »" } else { "« Ne me le demande pas deux fois. »" }.into(), self.tic));
            }
            Offre::Apprendre(q) => {
                self.lecon = Some(self.w.date);
                self.w.enseigner_le_don(q, moi, self.lieu);
                self.parole = Some((q, "« Compte tes souffles. Quand les voix parlent, ne réponds pas. Surtout, ne réponds pas. »".into(), self.tic));
            }
            _ => {}
        }
    }

    // ---------- Chaque mois ----------

    /// Le don vient d'apparaître : on le sent.
    pub(super) fn sentir_le_don(&mut self, avant: Don) {
        if avant == Don::Aucun && self.mage(self.moi) { self.noter("Quelque chose s'est réveillé en toi. Les chandelles te suivent des yeux. Mieux vaut n'en rien dire.".into()); }
    }

    /// La raison revient lentement. Trop basse, elle peut céder d'un coup.
    pub(super) fn garder_sa_raison(&mut self) {
        let moi = self.moi;
        if !self.w.vivant(moi) || !self.mage(moi) { return; }
        if self.w.personnes[moi].raison < TROUBLE && self.alea.pct(25) {
            match self.w.nuit_de_folie(moi) {
                Some(v) => { let t = format!("Tu te réveilles dans la cendre. {} était là, hier soir. Tu ne te souviens de rien.", self.w.nom(v)); self.noter(t); }
                None => self.noter("Tu te réveilles loin de tout, les mains noires de suie.".into()),
            }
        }
        let r = &mut self.w.personnes[moi].raison;
        *r = (*r + 1).min(100);
    }
}
