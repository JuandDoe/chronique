//! Ce qu'il y a entre les routes : des bois, des marais, des cols, sans maître ni poteau. Certains coupent à travers, et tous n'en reviennent pas.
//! Le joueur les traverse à pied : `bulle/sauvage.rs`.

use super::*;

/// Le côté d'un pan de pays, à l'échelle de la carte.
pub const PAN: i32 = 32;
const SURNOMS: [&str; 24] = [
    "du Pendu", "des Trois Sœurs", "sans Fond", "de la Louve", "du Dernier Soir", "aux Corneilles", "du Vieux Roi", "de la Mariée", "du Colporteur", "aux Noyés", "de l'Aveugle", "du Premier Gel",
    "des Moines", "de la Sourde", "du Déserteur", "aux Chandelles", "de Personne", "du Bossu", "des Amants", "du Loup Blanc", "de la Dent", "aux Cent Pas", "du Silence", "de l'Orpheline",
];

pub fn centre((x, y): Pan) -> (i32, i32) { (x * PAN + PAN / 2, y * PAN + PAN / 2) }
pub fn pan(x: i32, y: i32) -> Pan { (x.div_euclid(PAN), y.div_euclid(PAN)) }

impl Monde {
    /// Un nombre toujours le même pour ce pan de pays. Il ne tire rien : regarder ne change pas l'histoire.
    fn lot(&self, (x, y): Pan, n: u64) -> i32 {
        let mut h = self.cfg.graine ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ n.wrapping_mul(0x1656_67B1_9E37_79F9);
        h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((h ^ (h >> 29)) % 100) as i32
    }
    /// Le village le plus proche. Les hameaux ne comptent pas : ils vont et viennent, le pays reste.
    pub fn plus_proche(&self, p: Pan) -> Lid { let (x, y) = centre(p); (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none()).min_by_key(|&l| ((self.lieux[l].x - x).pow(2) + (self.lieux[l].y - y).pow(2), l)).unwrap() }
    pub fn nature(&self, p: Pan) -> Nature {
        let n = self.lot(p, 1);
        match self.lieux[self.plus_proche(p)].terrain {
            Terrain::Foret => if n < 82 { Nature::Bois } else { Nature::Marais },
            Terrain::Montagne => if n < 74 { Nature::Col } else { Nature::Bois },
            Terrain::Vallee => match n { 0..38 => Nature::Marais, 38..72 => Nature::Bois, _ => Nature::Lande },
            Terrain::Cote => if n < 42 { Nature::Marais } else { Nature::Lande },
            Terrain::Plaine => match n { 0..34 => Nature::Bois, 34..46 => Nature::Marais, _ => Nature::Lande },
        }
    }
    /// Un pan sur quatre cache quelque chose, qu'on l'ait trouvé ou non.
    pub fn merveille(&self, p: Pan) -> Option<Merveille> {
        if self.lot(p, 2) >= 26 { return None; }
        let n = self.lot(p, 3);
        Some(match self.nature(p) {
            Nature::Col => if n < 60 { Merveille::Grotte } else { Merveille::Source },
            Nature::Bois => match n { 0..45 => Merveille::Arbre, 45..70 => Merveille::Source, _ => Merveille::Pierres },
            Nature::Marais => if n < 65 { Merveille::Epave } else { Merveille::Arbre },
            Nature::Lande => match n { 0..60 => Merveille::Pierres, 60..80 => Merveille::Source, _ => Merveille::Epave },
        })
    }
    /// La route qui passe par ce pan, s'il y en a une.
    pub fn route_dans(&self, p: Pan) -> Option<(Lid, Lid)> {
        let (x, y) = centre(p);
        (0..self.lieux.len()).filter(|&a| self.lieux[a].hameau.is_none()).flat_map(|a| self.lieux[a].voisins.iter().map(move |&b| (a, b))).find(|&(a, b)| a < b && self.lieux[b].hameau.is_none() && {
            let (a, b) = (&self.lieux[a], &self.lieux[b]);
            let (ux, uy, vx, vy) = ((b.x - a.x) as i64, (b.y - a.y) as i64, (x - a.x) as i64, (y - a.y) as i64);
            let long = ux * ux + uy * uy;
            let t = ux * vx + uy * vy;
            let travers = ux * vy - uy * vx;
            // À moins d'un demi-pan du trait.
            (0..=long).contains(&t) && travers * travers <= long * (PAN as i64 / 2).pow(2)
        })
    }
    pub fn lieu_dans(&self, p: Pan) -> Option<Lid> { (0..self.lieux.len()).find(|&l| pan(self.lieux[l].x, self.lieux[l].y) == p) }
    /// Ni village, ni route : personne n'y passe par hasard.
    pub fn sans_chemin(&self, p: Pan) -> bool { self.lieu_dans(p).is_none() && self.route_dans(p).is_none() }
    /// Au-delà, le pays n'a plus de nom.
    pub fn au_bout_du_monde(&self, p: Pan) -> bool {
        let (x, y) = centre(p);
        let v = |f: fn(&Lieu) -> i32| (self.lieux.iter().map(f).min().unwrap() - 2 * PAN, self.lieux.iter().map(f).max().unwrap() + 2 * PAN);
        let ((x0, x1), (y0, y1)) = (v(|l| l.x), v(|l| l.y));
        !(x0..=x1).contains(&x) || !(y0..=y1).contains(&y)
    }
    pub fn trouvaille(&self, p: Pan) -> Option<&Trouvaille> { self.trouvailles.iter().find(|t| t.ou == p) }

    /// À quel point on se perd là-dedans, sur cent.
    pub fn egarement(&self, q: Pid, p: Pan) -> i32 {
        let n = match self.nature(p) { Nature::Bois => 34, Nature::Marais => 28, Nature::Col => 18, Nature::Lande => 8 };
        (n - self.savoir(q, Savoir::Tir) / 6 - self.savoir(q, Savoir::Discretion) / 6 - if self.trouvaille(p).is_some() { 8 } else { 0 }).max(2)
    }

    /// p est le premier à en parler. Rien si l'endroit a déjà un nom.
    pub(crate) fn trouver(&mut self, p: Pid, ou: Pan, causes: &[Eid]) -> Option<Eid> {
        let quoi = self.merveille(ou).filter(|_| self.trouvaille(ou).is_none())?;
        // Deux grottes ne portent pas le même nom, tant qu'il reste des noms.
        let k = self.lot(ou, 5) as usize;
        let nom = (0..SURNOMS.len()).map(|i| format!("{} {}", quoi.nom(), SURNOMS[(k + i) % SURNOMS.len()])).find(|n| self.trouvailles.iter().all(|t| t.nom != *n)).unwrap_or_else(|| format!("{} de {}", quoi.nom(), self.personnes[p].prenom));
        let l = self.plus_proche(ou);
        let cle = match quoi { Merveille::Source => "trouve_source", Merveille::Grotte => "trouve_grotte", Merveille::Pierres => "trouve_pierres", Merveille::Arbre => "trouve_arbre", Merveille::Epave => "trouve_epave" };
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &[("x", nom.clone())], ..Default::default() });
        let evt = self.evt(Genre::Voyage, l, 15, format!("{} trouve {}", tp(p), minuscule(&nom)), t, &[(Role::Acteur, p)], causes);
        self.trouvailles.push(Trouvaille { ou, quoi, nom, par: p, evt });
        Some(evt)
    }
    /// q tombe sur ce qui reste de quelqu'un, et le ramène chez lui.
    pub(crate) fn ramener_un_mort(&mut self, q: Pid, k: usize) -> i64 {
        let (v, evt) = (self.perdus[k].qui, self.perdus[k].evt);
        let l = self.personnes[v].lieu;
        let siens: Vec<Pid> = self.vivants.iter().copied().filter(|&x| x != q && self.proche(x, v) >= 2).collect();
        let or = self.solde(Bourse::Cache(v));
        let a_lui = siens.first().copied().filter(|_| self.personnes[q].traits.honneur >= 45 && !self.joue(q));
        let n = self.payer(Bourse::Cache(v), Bourse::Personne(a_lui.unwrap_or(q)), or);
        let ans = (self.date - self.evts[evt].date) / 12;
        let depuis = match ans { 0 => "quelques mois".into(), 1 => "un an".into(), n => format!("{n} ans") };
        let t = self.dire("perdu_trouve", Scene { a: Some(q), b: Some(v), l: Some(l), mots: &[("n", depuis)] });
        let mut acteurs = vec![(Role::Acteur, q), (Role::Evoque, v)];
        acteurs.extend(siens.iter().take(3).filter(|&&x| self.adulte(x)).map(|&x| (Role::Temoin, x)));
        let e = self.evt(Genre::Voyage, l, 20, format!("{} retrouve {}", tp(q), tp(v)), t, &acteurs, &[evt]);
        self.perdus[k].trouve = Some(e);
        for x in siens { self.retenir(x, q, 30, e, format!("{} ramené{} à la maison", tp(v), self.e(v))); }
        n
    }

    pub(super) fn vie_sauvage(&mut self) {
        if self.alea.sur10k(260) { self.couper_a_travers(); }
        // On cherche ceux qui manquent. Passé quelques années, on tombe dessus par hasard.
        for k in 0..self.perdus.len() {
            self.des_de("vie_sauvage", self.perdus[k].qui);
            let x = self.perdus[k];
            let age = self.date - self.evts[x.evt].date;
            if x.trouve.is_some() || age < 1 || !self.alea.sur10k(if age < 24 { 320 } else { 25 }) { continue; }
            let l = self.personnes[x.qui].lieu;
            let gens: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.disponible(q) && self.age(q) < 65).collect();
            let siens: Vec<Pid> = gens.iter().copied().filter(|&q| self.proche(q, x.qui) >= 2).collect();
            let Some(q) = self.tirer(if siens.is_empty() { &gens } else { &siens }) else { continue };
            self.ramener_un_mort(q, k);
        }
    }

    /// Par la route, il y a deux jours. Par les bois, on dit qu'il n'y en a qu'un.
    fn couper_a_travers(&mut self) {
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 65 && self.personnes[p].maison.is_none() && self.personnes[p].traits.courage > 40).collect();
        let Some(p) = self.tirer(&v) else { return };
        let l = self.personnes[p].lieu;
        let (x, y) = (self.lieux[l].x, self.lieux[l].y);
        let ici = pan(x, y);
        let pres: Vec<Pan> = (-3..=3).flat_map(|i| (-3..=3).map(move |j| (ici.0 + i, ici.1 + j))).filter(|&o| self.sans_chemin(o) && !self.au_bout_du_monde(o)).collect();
        if pres.is_empty() { return; }
        let ou = *self.alea.choix(&pres);
        let hiver = self.hiver();
        // Pourquoi si vite ? Ce qui vient de lui arriver, le plus souvent.
        let causes: Vec<Eid> = self.personnes[p].evts.last().copied().filter(|&e| self.date - self.evts[e].date < 36).into_iter().collect();
        let pays = self.nature(ou).nom().to_string();
        if !self.alea.pct(self.egarement(p, ou) + if hiver { 18 } else { 0 }) { self.trouver(p, ou, &causes); return; }
        let jours = self.alea.entre(3, 9);
        let guide = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.savoir(q, Savoir::Tir) >= 25).min();
        if self.alea.pct(match (hiver, self.nature(ou)) { (true, _) => 46, (_, Nature::Marais) => 34, _ => 18 }) {
            // Sa bourse reste avec lui, jusqu'à ce qu'on le trouve.
            let n = self.personnes[p].or();
            self.payer(Bourse::Personne(p), Bourse::Cache(p), n);
            let t = self.dire(if hiver { "perdu_neige" } else { "perdu_mort" }, Scene { a: Some(p), l: Some(l), mots: &[("x", pays)], ..Default::default() });
            let evt = self.evt(Genre::Mort, l, [9, 12, 22, 42, 48][self.rang(p) as usize], format!("{} ne revient pas", tp(p)), t, &[(Role::Victime, p)], &causes);
            let c = self.accorder(p, "perdu hors des routes");
            self.mourir(p, c, evt);
            self.perdus.push(Perdu { qui: p, ou, evt, trouve: None });
        } else if let Some(q) = guide.filter(|_| self.alea.pct(45)) {
            let t = self.dire("perdu_guide", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", pays), ("n", format!("{jours} jours"))] });
            let e = self.evt(Genre::Voyage, l, 14, format!("{} ramène {}", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Victime, p)], &causes);
            self.retenir(p, q, 45, e, "la vie, dans les bois".into());
        } else {
            let t = self.dire("perdu_revient", Scene { a: Some(p), l: Some(l), mots: &[("x", pays), ("n", format!("{jours} jours"))], ..Default::default() });
            let e = self.evt(Genre::Voyage, l, 10, format!("{} se perd {jours} jours", tp(p)), t, &[(Role::Acteur, p)], &causes);
            self.trouver(p, ou, &[e]);
        }
    }
}
fn minuscule(t: &str) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |a| a.to_lowercase().collect::<String>() + c.as_str()) }
