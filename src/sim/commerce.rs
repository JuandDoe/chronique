//! Acheter ici, vendre là-bas. Aucun prix n'est inventé : il vient de ce qui reste dans les greniers et les remises (`matiere.rs`).

use super::*;

/// Un sac de grain, en mesures de grenier.
pub(crate) const SAC_DE_GRAIN: i64 = 20;

impl Denree {
    pub const TOUTES: [Denree; 5] = [Denree::Grain, Denree::Sel, Denree::Fer, Denree::Drap, Denree::Fourrures];
    pub fn nom(self) -> &'static str { match self { Denree::Grain => "grain", Denree::Sel => "sel", Denree::Fer => "fer", Denree::Drap => "drap", Denree::Fourrures => "fourrures" } }
    pub(crate) fn du(self) -> &'static str { match self { Denree::Fourrures => "des", _ => "du" } }
    pub(crate) fn base(self) -> i64 { match self { Denree::Grain => 4, Denree::Sel => 7, Denree::Fer => 10, Denree::Drap => 12, Denree::Fourrures => 14 } }
    pub(crate) fn de(t: Terrain) -> Denree { Denree::TOUTES.into_iter().find(|d| d.pays() == t).unwrap_or(Denree::Grain) }
    /// Là où on le trouve.
    fn pays(self) -> Terrain { match self { Denree::Grain => Terrain::Plaine, Denree::Sel => Terrain::Cote, Denree::Fer => Terrain::Montagne, Denree::Drap => Terrain::Vallee, Denree::Fourrures => Terrain::Foret } }
}

impl Monde {
    /// Ce que vaut un ballot ici, aujourd'hui.
    pub fn cours(&self, l: Lid, d: Denree) -> i64 {
        let x = &self.lieux[l];
        let recent = |g: Genre, mois: i32| x.malheur.is_some_and(|e| self.evts[e].genre == g && self.date - self.evts[e].date < mois);
        let p = if d == Denree::Grain {
            // Les greniers décident.
            let plein = x.grenier * 100 / x.peuple.max(1);
            let p = (8 - plein.clamp(0, 100) * 6 / 100).max(2);
            p + if recent(Genre::Famine, 12) { 4 } else { 0 } + if self.isole(l) { 3 } else { 0 }
        } else {
            // Une remise vide vaut plus du double, une remise pleine un peu plus de la moitié.
            let mois = self.avance(l, d);
            d.base() * if mois < 60 { 240 - mois * 130 / 60 } else { 110 - (mois.min(180) - 60) * 50 / 120 } / 100
        };
        // Au grenier d'un village entier, un sac ne se voit pas : on se souvient seulement qu'on vient d'en vendre.
        (p - if d == Denree::Grain { self.cours.get(&(l, d)).copied().unwrap_or(0) / 3 } else { 0 }).max(1)
    }
    pub(crate) fn a_faim(&self, l: Lid) -> bool {
        let x = &self.lieux[l];
        x.grenier * 4 < x.peuple || x.malheur.is_some_and(|e| self.evts[e].genre == Genre::Famine && self.date - self.evts[e].date < 12)
    }

    /// p achète un ballot en l. Faux s'il n'y en a pas, ou s'il n'a pas de quoi.
    fn charger(&mut self, p: Pid, l: Lid, d: Denree) -> bool {
        let prix = self.cours(l, d) + 1;
        // On ne vide pas le grenier de son propre village.
        if self.personnes[p].or() < prix || d == Denree::Grain && self.lieux[l].grenier < SAC_DE_GRAIN + self.lieux[l].peuple / 2 { return false; }
        if d != Denree::Grain && !self.puiser(l, d, matiere::BALLOT) { return false; }
        self.payer(Bourse::Personne(p), Bourse::Lieu(l), prix);
        if d == Denree::Grain { self.lieux[l].grenier -= SAC_DE_GRAIN; }
        *self.cours.entry((l, d)).or_insert(0) -= 1;
        true
    }
    /// Qui paie un ballot à ce prix ? Le village, ou l'intendant du seigneur quand le village est à sec.
    pub(crate) fn acheteur(&self, l: Lid, prix: i64) -> Option<Bourse> {
        let m = self.lieux[l].proprietaire;
        if self.lieux[l].or() >= prix + 5 { Some(Bourse::Lieu(l)) } else if self.lieux[l].hameau.is_none() && self.maisons[m].or() >= prix + 20 { Some(Bourse::Maison(m)) } else { None }
    }
    pub(crate) fn ceder_un_ballot(&mut self, p: Pid, l: Lid, d: Denree) -> bool {
        let prix = self.cours(l, d);
        // Un colporteur de passage n'intéresse l'intendant que si les coffres débordent.
        let assez = self.joue(p) || self.maisons[self.lieux[l].proprietaire].or() >= 200;
        let Some(b) = self.acheteur(l, prix).filter(|b| assez || matches!(b, Bourse::Lieu(_))) else { return false };
        self.payer(b, Bourse::Personne(p), prix);
        if d == Denree::Grain { self.lieux[l].grenier += SAC_DE_GRAIN; } else { self.remiser(l, d, matiere::BALLOT); self.soulager(p, l, d); }
        *self.cours.entry((l, d)).or_insert(0) += 1;
        true
    }

    /// Chaque mois : les prix oublient un peu, et les marchands prennent la route.
    pub(super) fn vie_des_marches(&mut self) {
        self.cours.retain(|_, n| { *n = *n * 2 / 3; *n != 0 });
        if !(2..=10).contains(&self.date.rem_euclid(12)) { return; }
        for p in self.vivants.clone() {
            self.des_de("vie_des_marches", p);
            if self.personnes[p].metier != Metier::Marchand || self.personnes[p].maison.is_some() || self.personnes[p].or() < 5 || self.age(p) > 65 || !self.disponible(p) || !self.a_le_temps(p) || !self.alea.pct(16) { continue; }
            self.faire_la_route(p);
        }
    }

    /// Un voyage : charger, passer la route, vendre, et revenir avec ce que cela a rapporté.
    fn faire_la_route(&mut self, p: Pid) {
        let l = self.personnes[p].lieu;
        let affaire = self.lieux[l].voisins.iter().flat_map(|&v| Denree::TOUTES.map(|d| (self.cours(v, d) - self.cours(l, d) - 1, v, d))).max_by_key(|x| (x.0, x.1, x.2)).filter(|x| x.0 >= MARGE);
        let Some((_, v, d)) = affaire else { return };
        let depart = self.personnes[p].or();
        if !self.personnes[p].mule && depart >= self.prix(l, Bien::Mule) + 15 && self.alea.pct(25) {
            self.personnes[p].mule = self.marchander(l, Bien::Mule, p, Bourse::Lieu(l)).is_some();
        }
        // Sur une route qu'on dit mauvaise, on ne part pas seul.
        let garde = self
            .bande_sur(l, v)
            .is_some()
            .then(|| {
                self.par_lieu[l]
                    .iter()
                    .copied()
                    .filter(|&q| {
                        q != p
                            && self.disponible(q)
                            && self.personnes[q].maison.is_none()
                            && self.personnes[q].traits.courage > 55
                            && self.vigueur(q) > 45
                            && self.opinion(q, p) > -10
                    })
                    .max_by_key(|&q| (self.opinion(q, p), q))
            })
            .flatten()
            .filter(|_| self.personnes[p].or() >= 15);
        if let Some(q) = garde { self.payer(Bourse::Personne(p), Bourse::Personne(q), 4); }
        let place = 4 + if self.personnes[p].mule { 12 } else { 0 };
        let mut n = 0;
        while n < place && self.cours(v, d) > self.cours(l, d) + MARGE && self.charger(p, l, d) { n += 1; }
        if n == 0 { return; }
        self.prendre(p, temps::ROUTE);
        self.trajets.push(Trajet { qui: p, de: l, a: v, retour: true });
        if let Some(b) = self.bande_sur(l, v).map(|b| b.evt).filter(|_| self.alea.pct(if self.personnes[p].mule { 40 } else { 25 })) {
            let passe = match garde {
                Some(q) if self.alea.pct(60) => { self.mener_a_bon_port(q, p, v); let e = self.evts.len() - 1; self.evts[e].causes.push(b); true }
                _ => self.tomber_sur(b, p, l),
            };
            // La marchandise reste au bord du chemin, et la mule change de maître.
            if !passe { self.personnes[p].mule = false; return; }
            if !self.vivant(p) { return; }
        }
        let faim = self.a_faim(v);
        let mut vendus = 0;
        while vendus < n && self.ceder_un_ballot(p, v, d) { vendus += 1; }
        // Le reste revient, et se brade.
        for _ in vendus..n { if !self.ceder_un_ballot(p, l, d) { break; } }
        if faim && d == Denree::Grain && vendus >= 2 && self.nourris.get(&v).is_none_or(|&t| self.date - t >= 12) { self.nourrir(p, v); }
        if self.alea.pct(5) { self.confier_une_lettre(p, l, v); }
        // Le péage du seigneur : il protège la route, dit-il.
        let peage = (self.personnes[p].or() - depart) / 3;
        self.payer(Bourse::Personne(p), Bourse::Maison(self.lieux[v].proprietaire), peage);
        let or = self.personnes[p].or();
        if depart < FORTUNE && or >= FORTUNE && !self.personnes[p].evts.iter().any(|&e| self.evts[e].titre.contains("fait fortune")) {
            let t = self.dire("fortune", Scene { a: Some(p), l: Some(v), mots: &[("d", format!("{} {}", if d == Denree::Fourrures { "des" } else { "du" }, d.nom()))], ..Default::default() });
            self.evt(Genre::Fondation, v, 16, format!("{} fait fortune", tp(p)), t, &[(Role::Acteur, p)], &[]);
        }
    }

    /// Une fois l'an : là où plus personne ne vend rien, quelqu'un finit par charger une hotte.
    pub(super) fn devenir_colporteur(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("devenir_colporteur", l as u64);
            if self.lieux[l].hameau.is_some() || self.par_lieu[l].iter().any(|&p| self.personnes[p].metier == Metier::Marchand && self.adulte(p)) || !self.alea.pct(12) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| { let q = &self.personnes[p]; self.disponible(p) && self.age(p) < 40 && q.maison.is_none() && matches!(q.metier, Metier::Paysan | Metier::Artisan) && q.traits.ruse > 48 && q.or() >= 5 && q.serment.is_none() }).collect();
            let Some(p) = self.tirer(&v) else { continue };
            self.personnes[p].metier = Metier::Marchand;
            let t = self.dire("colporteur", Scene { a: Some(p), l: Some(l), ..Default::default() });
            self.evt(Genre::Fondation, l, 8, format!("{} se fait marchand{}", tp(p), self.e(p)), t, &[(Role::Acteur, p)], &[]);
        }
    }

    /// Quelqu'un de l a des nouvelles à donner à quelqu'un de v.
    fn confier_une_lettre(&mut self, p: Pid, l: Lid, v: Lid) {
        let paire = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q)).find_map(|q| self.par_lieu[v].iter().copied().find(|&x| x != p && self.disponible(x) && (self.proche(q, x) >= 2 || self.lien_avec(q, x).is_some_and(|k| k.ami))).map(|x| (q, x)));
        if let Some((q, x)) = paire { self.porter_une_lettre(p, q, x, v, None); }
    }
}

const FORTUNE: i64 = 70;
/// Pour moins que cela, on reste chez soi.
const MARGE: i64 = 3;
