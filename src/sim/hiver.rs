//! Le ciel et le froid. Le même temps tombe sur la chronique et sur le jeu : il se calcule, il ne se tire pas au sort.

use super::{rescapes::Peril, *};

/// Un bon manteau, chez l'artisan.
pub(crate) const MANTEAU: i64 = 9;

impl Ciel {
    pub fn nom(self) -> &'static str { match self { Ciel::Clair => "Ciel clair", Ciel::Pluie => "Pluie", Ciel::Brouillard => "Brouillard", Ciel::Neige => "Neige", Ciel::Tempete => "Tempête de neige" } }
}

impl Monde {
    /// Le temps qu'il fait en l, à ce moment du mois en cours. `quart` compte les quarts de journée.
    pub fn ciel(&self, l: Lid, quart: u64) -> Ciel {
        let mut n = self.cfg.graine ^ (l as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (self.date as u64 * 4 + quart).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        n = (n ^ (n >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        // Une mauvaise année a de mauvais jours.
        let n = ((n ^ (n >> 29)) % 100) as i32 - if self.meteo < 82 { 8 } else { 0 };
        if self.isole(l) { return if n < 55 { Ciel::Tempete } else { Ciel::Neige }; }
        let seuils = match (self.date.rem_euclid(12), self.lieux[l].terrain) {
            (10 | 11 | 0 | 1, Terrain::Montagne) => [15, 55, 68, 68],
            (10 | 11 | 0 | 1, Terrain::Cote) => [0, 10, 30, 55],
            (10 | 11 | 0 | 1, _) => [5, 32, 50, 54],
            (5..=7, _) => [0, 0, 2, 12],
            (8 | 9, _) => [0, 0, 20, 42],
            _ => [0, 0, 6, 28],
        };
        if n < seuils[0] { Ciel::Tempete } else if n < seuils[1] { Ciel::Neige } else if n < seuils[2] { Ciel::Brouillard } else if n < seuils[3] { Ciel::Pluie } else { Ciel::Clair }
    }
    /// La neige tient-elle au sol, ce mois-ci ?
    pub fn enneige(&self, l: Lid) -> bool {
        self.isole(l) || match self.lieux[l].terrain { Terrain::Cote => false, Terrain::Montagne => self.hiver(), _ => matches!(self.date.rem_euclid(12), 11 | 0 | 1) && (self.meteo < 104 || (self.date / 12 + l as i32) % 3 != 0) }
    }
    /// Les cols sont fermés : on n'entre ni ne sort sans risquer sa vie.
    pub fn isole(&self, l: Lid) -> bool { self.lieux[l].neige.is_some_and(|n| n.0 > self.date) }

    pub(super) fn vie_de_l_hiver(&mut self) {
        match self.date.rem_euclid(12) { 8 | 9 => self.se_couvrir(), 10 | 11 | 0 | 1 => self.passer_l_hiver(), 2 => self.degel(), _ => {} }
    }

    /// Avant l'hiver : un manteau, pour qui peut.
    fn se_couvrir(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("se_couvrir", p);
            let q = &self.personnes[p];
            if q.manteau { if self.alea.pct(3) { self.personnes[p].manteau = false; } continue; }
            if q.maison.is_some() || matches!(q.metier, Metier::Chevalier) { self.personnes[p].manteau = true; continue; }
            if !self.disponible(p) || q.or() < MANTEAU + 3 || !self.alea.pct(35) { continue; }
            let l = q.lieu;
            if !self.puiser(l, Denree::Fourrures, 3) && !self.puiser(l, Denree::Drap, 5) { continue; }
            self.payer(Bourse::Personne(p), Bourse::Lieu(l), MANTEAU);
            self.personnes[p].manteau = true;
        }
    }

    fn passer_l_hiver(&mut self) {
        let dur = self.meteo < 88;
        for l in 0..self.lieux.len() {
            self.des("passer_l_hiver", l as u64);
            let montagne = self.lieux[l].terrain == Terrain::Montagne;
            if !self.isole(l) && self.lieux[l].terrain != Terrain::Cote && self.alea.sur10k(match (montagne, dur) { (true, true) => 700, (true, false) => 220, (false, true) => 160, _ => 15 } * self.au_temps(Air::Froid, 3, 2) / 2) { self.fermer_les_cols(l); }
            if self.isole(l) && self.alea.pct(20) { self.forcer_la_neige(l); }
            if self.alea.sur10k(if self.isole(l) { 900 } else if dur { 130 } else { 45 } * if self.sans_rien_sur_le_dos(l).is_some() { 3 } else { 2 } / 2) { self.avoir_froid(l); }
        }
    }

    fn fermer_les_cols(&mut self, l: Lid) {
        let mois = self.alea.i32(2, 4);
        let t = self.dire("neige_ferme", Scene { l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.evt_meteo.into_iter().collect();
        let e = self.evt(Genre::Hiver, l, 16, format!("La neige coupe {} du monde", tl(l)), t, &[], &causes);
        self.lieux[l].neige = Some((self.date + mois, e));
    }

    /// Le froid choisit les vieux, et ceux qui n'ont rien sur le dos. Il se trouve parfois quelqu'un pour ouvrir sa porte.
    fn avoir_froid(&mut self, l: Lid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && !self.personnes[p].manteau && (self.age(p) > 50 || self.personnes[p].or() < 6)).collect();
        let Some(p) = self.tirer(&v) else { return };
        let causes: Vec<Eid> = self.lieux[l].neige.filter(|n| n.0 > self.date).map(|n| n.1).into_iter().chain(self.sans_rien_sur_le_dos(l)).chain(self.evt_meteo).collect();
        let bon = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].traits.compassion > 62 && self.opinion(q, p) > -20).max_by_key(|&q| (self.opinion(q, p), q));
        if let Some(q) = bon.filter(|_| self.alea.pct(50)) {
            let t = self.dire("feu_partage", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Hiver, l, 8, format!("{} ouvre sa porte à {}", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
            self.retenir(p, q, 35, e, "un feu partagé, l'hiver".into());
            self.retenir(q, p, 10, e, "un hiver sous le même toit".into());
            return;
        }
        if !self.en_rechapper(p, l, Peril::Froid, &causes) { self.mourir_de_froid(p, l, &causes); }
    }

    pub(crate) fn mourir_de_froid(&mut self, p: Pid, l: Lid, causes: &[Eid]) -> Eid {
        let t = self.dire("mort_froid", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mort, l, [7, 10, 22, 42, 48][self.rang(p) as usize], format!("Le froid emporte {}", tp(p)), t, &[(Role::Victime, p)], causes);
        let cs = self.accorder(p, "emporté par le froid");
        self.mourir(p, cs, e);
        e
    }

    /// Quelqu'un d'à côté a un parent ou un ami là-haut, et charge un traîneau.
    fn forcer_la_neige(&mut self, l: Lid) {
        let Some((_, cause)) = self.lieux[l].neige else { return };
        let dedans = self.par_lieu[l].clone();
        let paire = self.lieux[l].voisins.iter().flat_map(|&v| &self.par_lieu[v]).copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.age(p) < 55 && self.personnes[p].traits.courage > 55)
            .find_map(|p| dedans.iter().copied().find(|&q| self.adulte(q) && (self.proche(p, q) >= 2 || self.lien_avec(p, q).is_some_and(|k| k.ami))).map(|q| (p, q)));
        let Some((p, q)) = paire else { return };
        let vigueur = self.vigueur(p) / 2 + self.personnes[p].traits.courage / 2 + if self.personnes[p].manteau { 25 } else { 0 };
        let passe = vigueur + self.alea.i32(0, 60) > 75;
        let mots = [("lien", self.lien(p, q).map_or(if self.femme(q) { "son amie" } else { "son ami" }, |x| x).to_string())];
        let t = self.dire(if passe { "neige_forcee" } else { "neige_fatale" }, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &mots });
        let e = self.evt(Genre::Hiver, l, if passe { 22 } else { 14 }, if passe { format!("{} passe la neige pour {}", tp(p), tp(q)) } else { format!("{} s'enfonce dans la neige", tp(p)) }, t, &[(Role::Acteur, p), (Role::Evoque, q)], &[cause]);
        if !passe { if self.en_rechapper(p, l, Peril::Froid, &[e]) { return; } self.mourir_de_froid(p, l, &[e]); return; }
        self.lieux[l].neige = None;
        self.retenir(q, p, 55, e, "un traîneau tiré à bout de bras".into());
        self.reputer(p, Renom::Brave, 35, e);
    }

    fn degel(&mut self) { for l in 0..self.lieux.len() { if !self.isole(l) { self.lieux[l].neige = None; } } }
}
