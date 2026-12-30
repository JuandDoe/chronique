//! Les hameaux : des lieux nés d'une bourse et de quelques bras, au bord d'une route.

use super::*;
use crate::bulle::plan::{Plan, Zone, CENTRE};
use crate::noms;

/// Ce qu'une famille trouve dans une maison.
const LITS: usize = 4;
/// Les heures d'ouvrage que quelqu'un donne en un mois, une fois son travail fait.
const CORVEE: i32 = 6;
/// Ce que coûte un hameau, et ce qu'il en reste dans la caisse le premier jour.
pub(crate) const FONDER: i64 = 60;
pub(crate) const CAISSE: i64 = 10;
/// Un hameau pour tant de villages, au plus : il faut bien des routes désertes.
const VILLAGES_PAR_HAMEAU: usize = 5;
/// En dessous, un village garde les siens.
const DEPEUPLE: usize = 12;
/// Au-dessous, on ne va pas vivre chez quelqu'un. Un inconnu vaut entre -10 et 10.
pub(crate) const MEFIANCE: i32 = -12;

impl Edifice {
    pub const TOUS: [Edifice; 8] = [Edifice::Maison, Edifice::Champ, Edifice::Grenier, Edifice::Forge, Edifice::Atelier, Edifice::Taverne, Edifice::Chapelle, Edifice::Palissade];
    pub fn nom(self) -> &'static str {
        match self {
            Edifice::Maison => "une maison",
            Edifice::Champ => "un champ",
            Edifice::Grenier => "un grenier",
            Edifice::Forge => "une forge",
            Edifice::Atelier => "un atelier",
            Edifice::Taverne => "une taverne",
            Edifice::Chapelle => "une chapelle",
            Edifice::Palissade => "une palissade",
        }
    }
    /// Le bois, la pierre, les outils : tout vient du village d'à côté.
    pub fn prix(self) -> i64 { match self { Edifice::Maison => 20, Edifice::Champ => 8, Edifice::Grenier => 15, Edifice::Forge => 35, Edifice::Atelier => 30, Edifice::Taverne => 35, Edifice::Chapelle => 40, Edifice::Palissade => 25 } }
    /// En heures d'ouvrage.
    pub fn travail(self) -> i32 { match self { Edifice::Maison => 24, Edifice::Champ => 12, Edifice::Grenier => 18, Edifice::Forge | Edifice::Atelier | Edifice::Taverne => 30, Edifice::Chapelle => 40, Edifice::Palissade => 36 } }
    /// En cases. La palissade fait le tour.
    pub fn taille(self) -> (i32, i32) { match self { Edifice::Maison => (7, 6), Edifice::Champ => (16, 12), Edifice::Grenier => (7, 7), Edifice::Forge => (8, 6), Edifice::Atelier => (8, 7), Edifice::Taverne => (11, 8), Edifice::Chapelle => (8, 12), Edifice::Palissade => (0, 0) } }
}

impl Hameau {
    pub fn compte(&self, q: Edifice) -> usize { self.batis.iter().filter(|b| b.quoi == q).count() }
    pub fn lits(&self) -> usize { self.compte(Edifice::Maison) * LITS }
}

impl Monde {
    // ---------- Où l'on est ----------

    /// Un hameau coupe la route en deux : le premier endroit où l'on arrive en allant de l'un vers l'autre.
    pub fn etape(&self, de: Lid, vers: Lid) -> Lid {
        let k = (de.min(vers), de.max(vers));
        self.lieux.iter().position(|l| l.hameau.as_ref().is_some_and(|h| h.entre == k)).unwrap_or(vers)
    }
    /// L'autre bout de la route, vu de l, quand on arrive d'un hameau.
    pub fn au_dela(&self, l: Lid, hameau: Lid) -> Lid { self.lieux[hameau].hameau.as_ref().map_or(hameau, |h| if h.entre.0 == l { h.entre.1 } else { h.entre.0 }) }
    pub fn hameau_de(&self, p: Pid) -> Option<Lid> { self.lieux.iter().rposition(|l| l.hameau.is_some() && l.maitre() == Some(p)) }

    /// q, son conjoint, et leurs enfants encore jeunes : ils partent ensemble ou pas du tout.
    pub fn maisonnee(&self, q: Pid) -> Vec<Pid> {
        let mut v = vec![q];
        v.extend(self.personnes[q].conjoint.filter(|&c| self.vivant(c)));
        for p in v.clone() { for &e in &self.personnes[p].enfants { if self.vivant(e) && self.age(e) < 16 && !v.contains(&e) { v.push(e); } } }
        v
    }
    pub fn lits_libres(&self, l: Lid) -> usize { self.lieux[l].hameau.as_ref().map_or(0, |h| h.lits().saturating_sub(self.par_lieu[l].len())) }

    /// Ceux qui ont des bras pour les champs et les chantiers.
    fn bras(&self, l: Lid) -> usize {
        self.par_lieu[l].iter().filter(|&&p| (18..65).contains(&self.age(p)) && matches!(self.personnes[p].metier, Metier::Paysan | Metier::Artisan | Metier::Marchand) && !self.est_garde(p)).count()
    }

    // ---------- Fonder, bâtir, peupler ----------

    pub(crate) fn fonder_hameau(&mut self, p: Pid, de: Lid, vers: Lid, terrain: Terrain) -> Lid {
        let entre = (de.min(vers), de.max(vers));
        let nom = loop {
            let n = format!("{}{}", self.alea.choix(noms::DEBUTS), self.alea.choix(noms::FINS));
            if !self.lieux.iter().any(|l| l.nom == n) { break n; }
        };
        let (a, b) = (&self.lieux[de], &self.lieux[vers]);
        let fertilite = (a.fertilite_base + b.fertilite_base) / 2;
        let (x, y, proprietaire) = ((a.x + b.x) / 2, (a.y + b.y) / 2, a.proprietaire);
        let l = self.lieux.len();
        self.par_lieu.push(vec![]);
        self.lieux.push(Lieu::neuf(nom, terrain, (x, y), fertilite, 1, 6));
        (self.lieux[l].voisins, self.lieux[l].proprietaire) = (vec![de, vers], proprietaire);
        let t = self.dire("hameau_fonde", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(proprietaire))], ..Default::default() });
        let causes: Vec<Eid> = self.dernier_evt(p, Genre::Fondation).into_iter().collect();
        let fondation = self.evt(Genre::Fondation, l, 40, format!("{} fonde {}", tp(p), tl(l)), t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(fondation, proprietaire);
        // La première cabane, au bord de la place.
        let toit = Bati { quoi: Edifice::Maison, zone: (50, 50, 7, 6), reste: 0 };
        self.lieux[l].hameau = Some(Hameau { entre, fondation, desert: None, batis: vec![toit], chantiers: vec![] });
        self.lieux[l].tenure = Some(Tenure::new(p, fondation, 0));
        l
    }

    /// Donne des heures à un chantier. Rend vrai s'il est fini : il rejoint alors les bâtiments, à la suite des autres.
    pub(crate) fn ouvrager(&mut self, l: Lid, k: usize, heures: i32) -> bool {
        let Some(h) = &mut self.lieux[l].hameau else { return false };
        let Some(c) = h.chantiers.get_mut(k) else { return false };
        c.reste -= heures;
        if c.reste > 0 { return false; }
        let mut b = h.chantiers.remove(k);
        b.reste = 0;
        let (quoi, e) = (b.quoi, h.fondation);
        h.batis.push(b);
        let maitre = self.ten(l).maitre;
        let t = self.dire("bati", Scene { l: Some(l), mots: &[("quoi", quoi.nom().into()), ("Quoi", crate::export::majuscule(quoi.nom()))], ..Default::default() });
        let gens: Vec<(Role, Pid)> = Some(maitre).filter(|&p| self.vivant(p)).map(|p| (Role::Evoque, p)).into_iter().collect();
        self.evt(Genre::Fondation, l, 14, format!("{} de plus {}", crate::export::majuscule(quoi.nom()), al(l)), t, &gens, &[e]);
        true
    }

    /// Toute une maisonnée vient vivre au hameau.
    pub(crate) fn accueillir(&mut self, q: Pid, l: Lid) {
        let (maitre, e) = (self.ten(l).maitre, self.ten(l).origine);
        let t = self.dire("accueillir", Scene { a: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fondation, l, 14, format!("{} s'installe {}", tp(q), al(l)), t, &[(Role::Acteur, q)], &[e]);
        for p in self.maisonnee(q) { let de = self.personnes[p].lieu; self.placer(p, l); if de != l { self.personnes[p].venu = Some((de, e)); } }
        if self.vivant(maitre) && maitre != q { self.retenir(q, maitre, 20, e, format!("un toit {}", al(l))); }
    }

    /// Le hameau et l'or enterré passent à celui qui reprend une vie.
    pub(crate) fn transmettre(&mut self, de: Pid, a: Pid) {
        for l in &mut self.lieux { if let Some(t) = l.tenure.as_mut().filter(|t| t.maitre == de) { t.maitre = a; } }
        let n = self.personnes[de].cache();
        self.payer(Bourse::Cache(de), Bourse::Cache(a), n);
        for e in [Betail::Cheval, Betail::Chien] { if self.bete_de(a, e).is_none() { if let Some(k) = self.bete_de(de, e) { self.animaux[k].maitre = Some(a); } } }
    }

    /// La place libre la plus proche de `pres`, d'où l'on n'enferme personne. `vu` : le hameau tel qu'il est.
    pub(crate) fn emplacement(&mut self, l: Lid, e: Edifice, pres: (i32, i32), vu: &Plan) -> Option<(i32, i32, i32, i32)> {
        let (large, haut) = e.taille();
        let marge = if e == Edifice::Champ { 1 } else { 2 };
        let mut v = vec![];
        if e == Edifice::Palissade { v.push((0, (0, 0, 0, 0))); } else {
            for dx in -12..=12 { for dy in -12..=12 { for (l, h) in [(large, haut), (haut, large)] { v.push((dx * dx + dy * dy, (pres.0 + dx - l / 2, pres.1 + dy - h / 2, l, h))); } } }
            v.sort_unstable();
        }
        // On imagine tout fini : chaque porte doit encore mener au puits. La première place convient presque toujours : on ne regarde les autres qu'au besoin.
        v.into_iter().filter(|&(_, (x, y, l, h))| e == Edifice::Palissade || vu.constructible(Zone { x, y, l, h }, marge)).step_by(6).take(8).map(|x| x.1).find(|&zone| {
            self.lieux[l].hameau.as_mut().unwrap().chantiers.push(Bati { quoi: e, zone, reste: 1 });
            let bon = Plan::hameau(self, l, true).ouvert();
            self.lieux[l].hameau.as_mut().unwrap().chantiers.pop();
            bon
        })
    }

    // ---------- Quand personne ne joue ----------

    /// Au printemps, des gens que leur village n'a pas su garder partent planter un piquet ailleurs.
    pub(super) fn essaimer(&mut self) {
        let villages = self.lieux.iter().filter(|x| x.hameau.is_none()).count();
        for l in 0..self.lieux.len() {
            self.des("essaimer", l as u64);
            // Un bourg n'est plus un hameau : il laisse la place au suivant.
            let habites = (0..self.lieux.len()).filter(|&k| self.lieux[k].hameau.is_some() && self.lieux[k].visage.bourg.is_none() && !self.par_lieu[k].is_empty()).count();
            if habites >= villages / VILLAGES_PAR_HAMEAU { return; }
            if self.lieux[l].hameau.is_some() || self.par_lieu[l].len() < DEPEUPLE + 5 { continue; }
            let peine = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 36);
            if !self.alea.pct(if peine.is_some() || self.lieux[l].colere > 40 { 5 } else { 2 } * self.au_temps(Air::Or, 2, 1)) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| {
                let q = &self.personnes[p];
                self.disponible(p) && (22..50).contains(&self.age(p)) && q.maison.is_none() && !matches!(q.metier, Metier::Chevalier | Metier::Pretre)
                    && q.traits.ambition > 48 && q.traits.courage > 45 && self.hameau_de(p).is_none() && self.tete_de(p).is_none()
                    && self.maisonnee(p).iter().all(|&x| self.personnes[x].maison.is_none() && !self.joue(x) && !self.suite.contains(&x) && !self.a_l_ecart(x))
            }).collect();
            let routes: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.etape(l, v) == v && self.bande_sur(l, v).is_none()).collect();
            // Celui qui l'a juré part le premier.
            let jure = v.iter().copied().find(|&p| self.a_jure(p, Envie::Hameau));
            let (Some(p), Some(vers)) = (jure.or_else(|| self.tirer(&v)), self.elire(&routes)) else { continue };
            // Ses économies d'abord ; le seigneur avance le reste, car un hameau de plus, c'est un impôt de plus.
            let (m, sien) = (self.lieux[l].proprietaire, self.personnes[p].or().min(FONDER));
            if self.maisons[m].or() < FONDER - sien { continue; }
            self.payer(Bourse::Personne(p), Bourse::Lieu(l), sien);
            self.payer(Bourse::Maison(m), Bourse::Lieu(l), FONDER - sien);
            let t = |x: Lid| self.lieux[x].terrain;
            let terrain = if matches!(t(l), Terrain::Foret | Terrain::Montagne) { t(l) } else { t(vers) };
            let h = self.fonder_hameau(p, l, vers, terrain);
            if let Some(e) = peine { let f = self.evts.len() - 1; self.evts[f].causes.push(e); self.evts[f].causes.sort_unstable(); self.evts[f].causes.dedup(); }
            self.payer(Bourse::Lieu(l), Bourse::Lieu(h), CAISSE + 25);
            for x in self.maisonnee(p) { self.placer(x, h); }
            self.lieux[h].peuple = self.par_lieu[h].len().max(1) as i64;
        }
    }

    /// Ce que décide le maître d'un hameau quand ce n'est pas le joueur : bâtir, poster des gardes, payer ou non.
    fn gerer_le_hameau(&mut self, l: Lid) {
        let p = self.ten(l).maitre;
        if self.joue(p) { return; }
        if !self.vivant(p) || self.personnes[p].lieu != l && self.captif(p).is_none() { return self.changer_de_maitre(l); }
        if self.captif(p).is_some() || self.par_lieu[l].is_empty() { return; }
        let h = self.lieux[l].hameau.as_ref().unwrap();
        let (village, t) = (h.entre.0, self.personnes[p].traits);
        let maisons = if self.lieux[l].visage.bourg.is_some() { 9 } else { 5 };
        if h.chantiers.is_empty() && h.batis.len() < 13 + maisons && self.alea.pct(30) {
            let h = self.lieux[l].hameau.as_ref().unwrap();
            let manque = [Edifice::Grenier, Edifice::Palissade, Edifice::Taverne, Edifice::Atelier, Edifice::Forge, Edifice::Chapelle].into_iter().find(|&e| h.compte(e) == 0);
            let voulu = if h.compte(Edifice::Champ) == 0 || h.compte(Edifice::Champ) * 2 < self.bras(l) { Some(Edifice::Champ) } else if self.lits_libres(l) < 2 && h.compte(Edifice::Maison) < maisons { Some(Edifice::Maison) } else { manque };
            // Ce qui manque à la caisse, le maître le met de sa poche, s'il l'a.
            if let Some(e) = voulu {
                let manque = e.prix() + 3 - self.lieux[l].or();
                if manque > 0 && self.personnes[p].or() >= manque + 5 { self.payer(Bourse::Personne(p), Bourse::Lieu(l), manque); }
                if self.lieux[l].or() >= e.prix() + 3 {
                    let vu = Plan::hameau(self, l, false);
                    let n = self.alea.i32(0, 7);
                    let zone = [12, 20, 28].into_iter().flat_map(|r| (0..8).map(move |k| (r, (k + n) % 8))).find_map(|(r, k)| {
                        let (dx, dy) = [(1, 1), (-1, -1), (1, -1), (-1, 1), (2, 1), (-2, -1), (1, -2), (-1, 2)][k as usize];
                        self.emplacement(l, e, (CENTRE.0 + dx * r * 2 / 3, CENTRE.1 + dy * r * 2 / 3), &vu)
                    });
                    if let Some(zone) = zone {
                        self.payer(Bourse::Lieu(l), Bourse::Lieu(village), e.prix());
                        self.lieux[l].hameau.as_mut().unwrap().chantiers.push(Bati { quoi: e, zone, reste: e.travail() });
                    }
                }
            }
        }
        let h = self.lieux[l].hameau.as_ref().unwrap();
        let mur = h.compte(Edifice::Palissade) > 0;
        let x = self.ten(l);
        let (gardes, insoumis, menace, libre) = (x.gardes.len(), x.insoumis.is_some(), x.menace.is_some(), x.repousses >= 2);
        if gardes < 1 + self.par_lieu[l].len() / 6 && self.lieux[l].or() > 12 && self.alea.pct(if insoumis { 40 } else { 8 }) {
            self.poster_un_garde(l, p);
        }
        if libre { return; }
        let d = self.decideur(self.lieux[l].proprietaire);
        // Refuser demande du cran, des bras, et de bonnes raisons d'en vouloir au seigneur.
        if !insoumis && gardes >= 1 && mur && t.courage > 52 {
            let humeur = t.courage / 4 + t.ambition / 5 + self.lieux[l].colere / 4 - d.map_or(0, |d| self.opinion(p, d)) / 2;
            if humeur > 28 && self.alea.sur10k(20 * (humeur - 28).min(25)) { self.refuser_l_impot(l); }
        } else if menace && t.courage < 68 && self.lieux[l].or() >= 25 && self.alea.pct(30) {
            self.payer(Bourse::Lieu(l), Bourse::Maison(self.lieux[l].proprietaire), 25);
            self.se_soumettre(l);
        }
        if self.date.rem_euclid(12) == 8 { let n = (self.lieux[l].or() - CAISSE - 2 * self.lieux[l].peuple) / 3; self.payer(Bourse::Lieu(l), Bourse::Personne(p), n); }
    }

    /// Le maître est mort, ou parti. Un des siens reprend la clé, sinon quelqu'un d'ici.
    fn changer_de_maitre(&mut self, l: Lid) {
        let avant = self.ten(l).maitre;
        let d_ici: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != avant && self.adulte(q) && !self.joue(q) && self.captif(q).is_none() && self.personnes[q].maison.is_none()).collect();
        let Some(q) = d_ici.into_iter().max_by_key(|&q| (self.proche(q, avant), self.personnes[q].traits.ambition, q)) else { return };
        let fondation = self.lieux[l].hameau.as_ref().unwrap().fondation;
        self.ten_mut(l).maitre = q;
        let causes: Vec<Eid> = self.personnes[avant].evt_mort.into_iter().chain([fondation]).collect();
        let t = self.dire("hameau_herite", Scene { a: Some(q), b: Some(avant), l: Some(l), ..Default::default() });
        self.evt(Genre::Succession, l, 18, format!("{} à la tête {}", tp(q), dl(l)), t, &[(Role::Acteur, q), (Role::Evoque, avant)], &causes);
    }

    // ---------- L'année ----------

    /// Ce que donnent les champs qu'on a les bras de tenir : deux personnes par champ.
    pub(super) fn moisson_du_hameau(&self, l: Lid) -> i64 {
        let x = &self.lieux[l];
        let Some(h) = &x.hameau else { return 0 };
        // Un bourg a son marché : une partie du grain y vient sur des charrettes.
        h.compte(Edifice::Champ).min(self.bras(l).div_ceil(2)) as i64 * x.fertilite as i64 / if x.visage.bourg.is_some() { 3 } else { 5 } * (100 + self.savoir(self.ten(l).maitre, Savoir::Champs) as i64 * 3 / 10) / 100
    }

    /// Avant l'hiver : le grain en trop part au village, et l'on compte ce qu'ont laissé les voyageurs et les clients.
    pub(super) fn vendre_le_surplus(&mut self, l: Lid) {
        let x = &self.lieux[l];
        let Some(h) = &x.hameau else { return };
        let (a, b) = h.entre;
        let (garde, taverne) = (x.peuple * if h.compte(Edifice::Grenier) > 0 { 3 } else { 2 }, h.compte(Edifice::Taverne) as i64);
        let gardes = self.ten(l).gardes.clone();
        let ateliers = if self.par_lieu[l].iter().any(|&p| self.personnes[p].metier == Metier::Artisan) { h.compte(Edifice::Forge) + h.compte(Edifice::Atelier) } else { 0 } as i64;
        let riche = if self.lieux[a].or() >= self.lieux[b].or() { a } else { b };
        let n = self.payer(Bourse::Lieu(riche), Bourse::Lieu(l), self.lieux[l].grenier - garde);
        self.lieux[l].grenier -= n;
        self.lieux[riche].grenier += n;
        for p in gardes { self.payer(Bourse::Lieu(l), Bourse::Personne(p), 3); }
        for v in [a, b] { self.payer(Bourse::Lieu(v), Bourse::Lieu(l), taverne * 5 + ateliers * 3); }
    }

    /// Chaque mois : on bâtit, on arrive, on s'en va, et parfois on se fait voler.
    pub(super) fn vie_des_hameaux(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("vie_des_hameaux", l as u64);
            if self.lieux[l].hameau.is_none() { continue; }
            self.gerer_le_hameau(l);
            self.tenir_tete(l);
            let mut heures = self.bras(l) as i32 * CORVEE;
            while let Some(r) = self.lieux[l].hameau.as_ref().and_then(|h| h.chantiers.first()).map(|c| c.reste) {
                if heures <= 0 { break; }
                self.ouvrager(l, 0, heures);
                heures -= r;
            }
            let faim = self.lieux[l].malheur.filter(|&e| self.evts[e].genre == Genre::Famine && self.date - self.evts[e].date < 4);
            if faim.is_some() || self.lieux[l].colere > 70 { if self.alea.pct(15) { self.quitter_le_hameau(l, faim); } }
            else if self.par_lieu[l].len() > self.lieux[l].hameau.as_ref().unwrap().lits() { if self.alea.pct(12) { self.quitter_le_hameau(l, None); } } else if self.moisson_du_hameau(l) >= self.lieux[l].peuple && self.alea.pct(12) { self.venir_au_hameau(l); }
            match self.date.rem_euclid(12) {
                6 => if self.alea.pct(25) { self.piller_le_hameau(l); },
                9 if self.lieux[l].hameau.as_ref().unwrap().compte(Edifice::Chapelle) > 0 => { self.lieux[l].colere = (self.lieux[l].colere - 10).max(0); },
                _ => {}
            }
            self.lieux[l].peuple = self.par_lieu[l].len().max(1) as i64;
        }
    }

    /// Un roturier des villages voisins, à qui le maître des lieux ne déplaît pas, tente sa chance.
    fn venir_au_hameau(&mut self, l: Lid) {
        let libres = self.lits_libres(l);
        let h = self.lieux[l].hameau.as_ref().unwrap();
        let ((a, b), maitre) = (h.entre, self.ten(l).maitre);
        // Un hameau du joueur prend qui veut venir ; les autres n'assèchent pas le pays.
        let assez = |l: Lid| self.joue(maitre) || self.par_lieu[l].len() >= DEPEUPLE;
        let v: Vec<Pid> = [a, b].into_iter().filter(|&l| assez(l)).flat_map(|l| &self.par_lieu[l]).copied().filter(|&p| {
            let q = &self.personnes[p];
            (18..55).contains(&self.age(p)) && q.or() < 8 && q.metier != Metier::Chevalier && self.disponible(p) && self.opinion(p, maitre) > MEFIANCE && self.promis(p).is_none()
                && { let m = self.maisonnee(p); m.len() <= libres && m.iter().all(|&x| self.personnes[x].maison.is_none() && !self.joue(x) && !self.suite.contains(&x) && !self.a_l_ecart(x)) }
        }).collect();
        if !v.is_empty() { let q = self.tirer(&v).unwrap(); self.accueillir(q, l); }
    }

    fn quitter_le_hameau(&mut self, l: Lid, faim: Option<Eid>) {
        let h = self.lieux[l].hameau.as_ref().unwrap();
        // Vers le moins peuplé des deux villages : il y reste des toits.
        let ((a, b), maitre) = (h.entre, self.ten(l).maitre);
        let vers = if self.par_lieu[b].len() < self.par_lieu[a].len() { b } else { a };
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.adulte(p) && self.maisonnee(p).iter().all(|&x| x != maitre && !self.joue(x) && !self.suite.contains(&x) && !self.a_l_ecart(x) && self.personnes[x].maison.is_none())).collect();
        if v.is_empty() { return; }
        let q = self.tirer(&v).unwrap();
        let t = self.dire("hameau_quitte", Scene { a: Some(q), l: Some(l), ..Default::default() });
        self.evt(Genre::Affront, l, 14, format!("{} s'en va {}", tp(q), dl(l)), t, &[(Role::Acteur, q)], &faim.into_iter().collect::<Vec<_>>());
        for p in self.maisonnee(q) { self.placer(p, vers); }
    }

    /// Un hameau sans murs, et de l'or dedans : quelqu'un finit par le savoir.
    fn piller_le_hameau(&mut self, l: Lid) {
        let x = &self.lieux[l];
        let h = x.hameau.as_ref().unwrap();
        let mur = h.compte(Edifice::Palissade) as i64 + self.ten(l).gardes.len() as i64;
        // Un mur et des gardes découragent. Un coffre plein encourage davantage.
        if x.or() < 20 + 60 * mur || self.par_lieu[l].is_empty() { return; }
        let ((a, b), e, or) = (h.entre, h.fondation, x.or() / 3);
        let mut v: Vec<Pid> = self.par_lieu[a].iter().chain(&self.par_lieu[b]).copied().filter(|&p| self.disponible(p) && self.age(p) < 50 && self.personnes[p].maison.is_none() && self.personnes[p].metier != Metier::Pretre && self.personnes[p].traits.honneur < 48).collect();
        v.sort_by_key(|&p| (self.personnes[p].traits.honneur, p));
        v.truncate(4);
        if v.is_empty() { return; }
        let q = self.tirer(&v).unwrap();
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(q), or);
        let t = self.dire("hameau_pille", Scene { a: Some(q), l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
        let e = self.evt(Genre::Affront, l, 24, format!("{} pille {}", tp(q), tl(l)), t, &[(Role::Acteur, q)], &[e]);
        for p in self.par_lieu[l].clone() { if self.adulte(p) && !self.joue(p) { self.retenir(p, q, -30, e, format!("le pillage {}", dl(l))); } }
    }
}
