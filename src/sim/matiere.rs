//! La matière : le sel, le fer, le drap et les fourrures sortent d'un pays, passent par des routes, et s'usent.
//!
//! Rien ici n'est tiré au sort, sauf ce qui arrête un filon. Ce qui manque quelque part manque pour une raison :
//! une route coupée, un puits noyé, une guerre entre les deux. La pénurie cite cette raison, et ses suites citent la pénurie.
//!
//! Repères : Les réserves de chaque lieu (`Remise`, `besoin()`, `avance()`), les routes coupées (`route_coupee()`), les pénuries et leurs suites ; barrer une route. Tout ce qui se fabrique passe par `puiser()`. Aussi : `src/bulle/matiere.rs`.

use super::*;

/// Un ballot, en dixièmes : c'est l'unité des réserves.
pub(crate) const BALLOT: i64 = 10;
/// Une remise vide depuis tant de mois : on le dit, et cela se sent.
const VIDE: i32 = 7;
/// Au-delà de tant de mois d'avance, on ne tire plus rien : personne n'en voudrait.
const COMBLE: i64 = 24;
/// Un village n'achète plus rien une fois couvert pour tant de mois : au-delà, c'est l'affaire des marchands.
const COUVERT: i64 = 5;

impl Remise {
    pub(crate) fn neuve(peuple: i64) -> Remise { Remise { reserves: [0, 1, 1, 1, 1].map(|n| n * 8 * (peuple / 100).max(1)), vides: [0; 5], outils: 80, arret: None } }
}

impl Denree {
    /// Ce qui vient des pays, sans le grain.
    pub const MATIERES: [Denree; 4] = [Denree::Sel, Denree::Fer, Denree::Drap, Denree::Fourrures];
    /// « le sel », « les fourrures ».
    pub(crate) fn le(self) -> String { format!("{} {}", if self == Denree::Fourrures { "les" } else { "le" }, self.nom()) }
    /// Ce qu'il en sort d'un mois à l'autre, sur cent.
    fn saison(self, mois: i32) -> i64 {
        match (self, mois) { (Denree::Sel, 4..=8) => 180, (Denree::Sel, _) => 43, (Denree::Fourrures, 10 | 11 | 0..=2) => 160, (Denree::Fourrures, _) => 57, (Denree::Drap, 3..=6) => 150, (Denree::Drap, _) => 75, _ => 100 }
    }
}

impl Monde {
    /// Ce qu'un lieu use en un mois, en dixièmes de ballot. La guerre mange du fer, la peste du sel.
    pub fn besoin(&self, l: Lid, d: Denree) -> i64 {
        let n = (self.lieux[l].peuple / 100).max(1);
        n * if d == Denree::Fer && self.en_guerre(self.lieux[l].proprietaire) || d == Denree::Sel && self.peste_ici(l).is_some() { 2 } else { 1 }
    }
    /// Combien de mois on tiendrait, en dixièmes de mois.
    pub fn avance(&self, l: Lid, d: Denree) -> i64 { self.lieux[l].matiere.reserves[d as usize] * 10 / self.besoin(l, d) }
    pub fn penurie(&self, l: Lid, d: Denree) -> Option<Eid> { self.penuries.iter().find(|k| k.lieu == l && k.quoi == d).map(|k| k.evt) }
    /// Prend n dixièmes dans la remise. Faux, et rien ne bouge, s'il n'y a pas assez.
    pub(crate) fn puiser(&mut self, l: Lid, d: Denree, n: i64) -> bool {
        let r = &mut self.lieux[l].matiere.reserves[d as usize];
        let assez = *r >= n;
        if assez { *r -= n; }
        assez
    }
    pub(crate) fn remiser(&mut self, l: Lid, d: Denree, n: i64) { self.lieux[l].matiere.reserves[d as usize] += n; }

    /// Ce qui ferme la route entre a et b, et ce qui passe quand même, sur cent. Une route ouverte ne rend rien.
    pub fn route_coupee(&self, a: Lid, b: Lid) -> Option<(Eid, i64)> {
        for l in [a, b] {
            if let Some(n) = self.lieux[l].neige.filter(|n| n.0 > self.date) { return Some((n.1, 0)); }
            if let Some(e) = self.peste_ici(l).and_then(|f| f.barre) { return Some((e, 0)); }
            if let Some(e) = self.planches_parties(l) { return Some((e, 20)); }
        }
        let (x, y) = (self.lieux[a].proprietaire, self.lieux[b].proprietaire);
        let guerre = self.guerres.iter().find(|g| !g.finie && (g.attaque.contains(&x) && g.defense.contains(&y) || g.attaque.contains(&y) && g.defense.contains(&x)));
        if let Some(g) = guerre { return Some((g.evt, 0)); }
        if let Some(k) = self.barrage.as_ref().filter(|k| k.entre == self.grand_route(a, b)) { return Some((k.evt, 0)); }
        let (c, d) = self.grand_route(a, b);
        self.bande_sur(c, d).map(|k| (k.evt, 35))
    }
    /// La route entre deux villages que l'on emprunte, même si un hameau la coupe en deux.
    fn grand_route(&self, a: Lid, b: Lid) -> (Lid, Lid) { [a, b].iter().find_map(|&l| self.lieux[l].hameau.as_ref().map(|h| h.entre)).unwrap_or((a.min(b), a.max(b))) }

    pub(super) fn vie_de_la_matiere(&mut self) {
        self.lever_le_barrage();
        self.tenir_un_col();
        for d in Denree::MATIERES { self.extraire(d); self.transporter(d); self.user(d); }
        for l in 0..self.lieux.len() {
            let manque = self.penurie(l, Denree::Fer).is_some();
            let o = &mut self.lieux[l].matiere.outils;
            *o = (*o + if manque { -4 } else { 3 }).clamp(0, 100);
        }
        // Avant l'hiver on sale les bêtes. Sans sel, la viande tourne, et l'on mange le grain à la place.
        if self.date.rem_euclid(12) == 9 { for l in 0..self.lieux.len() { if self.penurie(l, Denree::Sel).is_some() { let x = &mut self.lieux[l]; x.grenier = (x.grenier - x.peuple / 20).max(0); } } }
    }

    /// Le pays donne. Ceux qui tirent la même chose se partagent ce que tout le monde use.
    fn extraire(&mut self, d: Denree) {
        let mut pays: Vec<Lid> = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none() && Denree::de(self.lieux[l].terrain) == d).collect();
        // Aucun pays n'en a ? Des marchands de loin en apportent au Haut-Siège.
        if pays.is_empty() { pays.push(self.maisons[self.trone].siege); }
        let total: i64 = self.lieux.iter().map(|x| (x.peuple / 100).max(1)).sum();
        let chacun = total * 130 / 100 / pays.len() as i64 + 1;
        for l in pays {
            if self.lieux[l].matiere.arret.is_some_and(|a| a.0 <= self.date) { self.lieux[l].matiere.arret = None; }
            if self.lieux[l].matiere.arret.is_none() && self.alea.sur10k(22) { self.tarir(l, d); }
            if self.lieux[l].matiere.arret.is_some() || self.avance(l, d) > COMBLE * 10 { continue; }
            let malade = if self.peste_ici(l).is_some() || self.a_faim(l) { 40 } else { 100 };
            // Moins de bois, moins de bêtes à écorcher.
            let chacun = if d == Denree::Fourrures { chacun * (50 + self.bois(l) as i64 / 2) / 100 } else { chacun };
            self.remiser(l, d, chacun * d.saison(self.date.rem_euclid(12)) / 100 * malade / 100);
        }
    }

    /// Le filon s'arrête, pour un an ou presque.
    fn tarir(&mut self, l: Lid, d: Denree) {
        let mois = self.alea.i32(9, 20);
        let (cle, titre) = match d {
            Denree::Fer => ("filon_perdu", format!("Le puits de fer {} s'effondre", dl(l))),
            Denree::Sel => ("salines_noyees", format!("La mer reprend les salines {}", dl(l))),
            Denree::Drap => ("moutons_morts", format!("Les moutons {} meurent", dl(l))),
            _ => ("bois_vides", format!("Les bois {} se taisent", dl(l))),
        };
        let t = self.dire(cle, Scene { l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Matiere, l, 24, titre, t, &[], &[]);
        let m = self.lieux[l].proprietaire;
        self.lier_maison(e, m);
        self.lieux[l].matiere.arret = Some((self.date + mois, e));
    }

    /// Les charrettes vont de ceux qui en ont vers ceux qui en manquent, de voisin en voisin.
    fn transporter(&mut self, d: Denree) {
        let mut routes: Vec<(Lid, Lid)> = vec![];
        for (l, x) in self.lieux.iter().enumerate() { for &v in &x.voisins { if x.hameau.is_some() || l < v { routes.push((l, v)); } } }
        // Deux étapes par mois : le fer des montagnes met une saison à voir la mer.
        for _ in 0..2 {
            for &(a, b) in &routes {
                let (ea, eb) = (self.avance(a, d), self.avance(b, d));
                let (de, vers) = if ea > eb { (a, b) } else { (b, a) };
                let q = ((ea - eb).abs() * self.besoin(vers, d) / 30).min(self.lieux[de].matiere.reserves[d as usize] / 3);
                if q <= 0 || self.avance(vers, d) >= COUVERT * 10 { continue; }
                let coupee = self.route_coupee(a, b);
                let passe = coupee.map_or(q, |c| q * c.1 / 100);
                if let Some(k) = self.barrage.as_mut().filter(|k| coupee.is_some_and(|c| c.0 == k.evt)) { k.pris[d as usize] += q; self.lieux[de].matiere.reserves[d as usize] -= q; continue; }
                if passe == 0 { continue; }
                // Le plus gros se paie en grain, en journées et en promesses. Le reste, en pièces.
                let prix = passe * self.cours(vers, d) / 400;
                let passe = if prix > 0 && self.payer(Bourse::Lieu(vers), Bourse::Lieu(de), prix) < prix { passe / 2 } else { passe };
                if passe == 0 { continue; }
                // Ce que les brigands gardent ne se revoit plus.
                self.lieux[de].matiere.reserves[d as usize] -= if coupee.is_some() { q } else { passe };
                self.lieux[vers].matiere.reserves[d as usize] += passe;
            }
        }
    }

    /// Chacun use sa part. Une remise vide trop longtemps finit par se dire.
    fn user(&mut self, d: Denree) {
        for l in 0..self.lieux.len() {
            let n = self.besoin(l, d);
            let m = &mut self.lieux[l].matiere;
            let r = &mut m.reserves[d as usize];
            let assez = *r >= n;
            *r = (*r - n).max(0);
            m.vides[d as usize] = if assez { 0 } else { m.vides[d as usize] + 1 };
            let vide = m.vides[d as usize];
            // Dans un hameau, on emprunte au voisin sans en faire une histoire.
            if vide == VIDE && self.lieux[l].hameau.is_none() && self.penurie(l, d).is_none() { self.signaler(l, d); }
            else if self.penurie(l, d).is_some() && self.avance(l, d) >= 40 { self.penuries.retain(|k| (k.lieu, k.quoi) != (l, d)); }
        }
    }

    fn signaler(&mut self, l: Lid, d: Denree) {
        let cause = self.pourquoi_manque(l, d);
        let cle = match d { Denree::Sel => "sans_sel", Denree::Fer => "sans_fer", Denree::Drap => "sans_drap", _ => "sans_fourrures" };
        let t = self.dire(cle, Scene { l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = cause.into_iter().collect();
        let e = self.evt(Genre::Matiere, l, 20, format!("Plus {} {}", match d { Denree::Fourrures => "de fourrures".into(), d => format!("de {}", d.nom()) }, al(l)), t, &[], &causes);
        let m = self.lieux[l].proprietaire;
        self.lier_maison(e, m);
        self.lieux[l].colere = (self.lieux[l].colere + 8).min(150);
        self.penuries.push(Penurie { lieu: l, quoi: d, evt: e });
    }

    /// On remonte les routes, de village vide en village vide, jusqu'à ce qui les a coupées ou au pays qui ne donne plus.
    fn pourquoi_manque(&self, l: Lid, d: Denree) -> Option<Eid> {
        let (mut vus, mut file) = (vec![l], std::collections::VecDeque::from([l]));
        while let Some(x) = file.pop_front() {
            if let Some(a) = self.lieux[x].matiere.arret.filter(|_| Denree::de(self.lieux[x].terrain) == d) { return Some(a.1); }
            for &v in &self.lieux[x].voisins {
                if let Some(c) = self.route_coupee(x, v) { return Some(c.0); }
                if !vus.contains(&v) { vus.push(v); if self.avance(v, d) < 30 || Denree::de(self.lieux[v].terrain) == d { file.push_back(v); } }
            }
            if vus.len() > 14 { break; }
        }
        // Personne n'a coupé la route : le village n'a pas eu de quoi payer, et cela aussi vient de quelque part.
        self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 36)
    }

    /// p vient de vendre ici ce qui manquait. Tout le monde sait qui a fait la route.
    pub(super) fn soulager(&mut self, p: Pid, l: Lid, d: Denree) {
        let Some(k) = self.penuries.iter().position(|k| (k.lieu, k.quoi) == (l, d)) else { return };
        if self.avance(l, d) < 20 { return; }
        let cause = self.penuries.remove(k).evt;
        let t = self.dire("matiere_revient", Scene { a: Some(p), l: Some(l), mots: &[("d", format!("{} {}", d.du(), d.nom())), ("led", d.le())], ..Default::default() });
        let e = self.evt(Genre::Matiere, l, 16, format!("{} rapporte {} {} {}", tp(p), d.du(), d.nom(), al(l)), t, &[(Role::Acteur, p)], &[cause]);
        self.reputer(p, Renom::Juste, 12, e);
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.adulte(q)).take(8).collect();
        for q in v { self.retenir(q, p, 12, e, "une charrette arrivée quand on n'y croyait plus".into()); }
    }

    // ---------- Couper une route ----------

    /// p arrête tout ce qui passe entre a et b, pour quelques mois.
    pub(crate) fn barrer_la_route(&mut self, p: Pid, a: Lid, b: Lid) -> Eid {
        let entre = self.grand_route(a, b);
        // Une bande qui tenait déjà la route ne fait que serrer le poing.
        let causes: Vec<Eid> = self.bande_de(p).map(|k| k.evt).into_iter().collect();
        let t = self.dire("barrage", Scene { a: Some(p), l: Some(a), mots: &[("vers", dl(entre.1)), ("de", dl(entre.0))], ..Default::default() });
        let e = self.evt(Genre::Matiere, entre.0, 26, format!("{} arrête les charrettes entre {} et {}", tp(p), tl(entre.0), tl(entre.1)), t, &[(Role::Acteur, p)], &causes);
        self.barrage = Some(Barrage { par: p, entre, evt: e, jusque: self.date + 6, pris: [0; 5] });
        self.mettre_a_prix(p, e, 14);
        e
    }
    fn lever_le_barrage(&mut self) {
        let Some(k) = self.barrage.take_if(|k| k.jusque <= self.date || !self.vivants.contains(&k.par)) else { return };
        // Ce qu'on a pris sur la route se revend au bout de la route, sans dire d'où cela vient.
        if !self.joue(k.par) { for d in Denree::MATIERES { self.remiser(k.entre.0, d, k.pris[d as usize] / 2); } }
    }

    /// À deux déjà, une bande ne se contente plus de sa part : plus rien ne passe.
    fn tenir_un_col(&mut self) {
        if self.barrage.is_some() || !self.alea.pct(28) { return; }
        // Un mort du mois est encore compté parmi eux.
        let fortes = self.bandes.iter().map(|b| (b.gens.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none()).collect::<Vec<_>>(), b)).filter(|(v, _)| v.len() >= 2 && !v.iter().any(|&p| self.joue(p)));
        if let Some((chef, (a, b))) = fortes.max_by_key(|(v, b)| (v.len(), b.evt)).map(|(v, b)| (v[0], b.entre)) {
            self.barrer_la_route(chef, a, b);
            // Sans camp ni provisions, ils tiennent moins longtemps.
            if let Some(k) = self.barrage.as_mut() { k.jusque = self.date + 4; }
        }
    }

    // ---------- Ce que la pénurie fait aux gens ----------

    /// Ce que vaut une armée selon le fer qu'on a chez soi, sur cent, et la pénurie la plus lourde.
    pub(crate) fn armement(&self, m: Mid) -> (i32, Option<Eid>) {
        let t = self.terres(m);
        if t.is_empty() { return (100, None); }
        let n = t.iter().map(|&l| self.lieux[l].matiere.outils).sum::<i32>() / t.len() as i32;
        (70 + 30 * n / 100, t.iter().filter(|&&l| self.lieux[l].matiere.outils < 60).find_map(|&l| self.penurie(l, Denree::Fer)))
    }
    /// Sans laine ni peaux, on a froid.
    pub(super) fn sans_rien_sur_le_dos(&self, l: Lid) -> Option<Eid> { self.penurie(l, Denree::Fourrures).or(self.penurie(l, Denree::Drap)) }
}
