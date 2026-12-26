//! Les hameaux : des lieux nés d'une bourse et de quelques bras, au bord d'une route. Sans joueur, il n'y en a pas.

use super::*;
use crate::noms;

/// Ce qu'une famille trouve dans une maison.
const LITS: usize = 4;
/// Les heures d'ouvrage que quelqu'un donne en un mois, une fois son travail fait.
const CORVEE: i32 = 6;
/// Au-dessous, on ne va pas vivre chez quelqu'un. Un inconnu vaut entre -10 et 10.
pub(crate) const MEFIANCE: i32 = -12;

impl Edifice {
    pub const TOUS: [Edifice; 8] = [Edifice::Maison, Edifice::Champ, Edifice::Grenier, Edifice::Forge, Edifice::Atelier, Edifice::Taverne, Edifice::Chapelle, Edifice::Palissade];
    pub fn nom(self) -> &'static str { match self { Edifice::Maison => "une maison", Edifice::Champ => "un champ", Edifice::Grenier => "un grenier", Edifice::Forge => "une forge", Edifice::Atelier => "un atelier", Edifice::Taverne => "une taverne", Edifice::Chapelle => "une chapelle", Edifice::Palissade => "une palissade" } }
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
    pub fn hameau_de(&self, p: Pid) -> Option<Lid> { self.lieux.iter().rposition(|l| l.hameau.as_ref().is_some_and(|h| h.maitre == p)) }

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
            let n = format!("{}{}", self.alea.choix(&noms::DEBUTS), self.alea.choix(&noms::FINS));
            if !self.lieux.iter().any(|l| l.nom == n) { break n; }
        };
        let (a, b) = (&self.lieux[de], &self.lieux[vers]);
        let fertilite = (a.fertilite_base + b.fertilite_base) / 2;
        let (x, y, proprietaire) = ((a.x + b.x) / 2, (a.y + b.y) / 2, a.proprietaire);
        let l = self.lieux.len();
        self.par_lieu.push(vec![]);
        self.lieux.push(Lieu {
            nom, terrain, x, y, voisins: vec![de, vers], proprietaire, fertilite, fertilite_base: fertilite, peuple: 1, grenier: 6, or: 0,
            mine: false, colere: 0, malheur: None, ancien: None, ouvrages: vec![], evts: vec![], hameau: None,
        });
        let t = self.dire("hameau_fonde", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(proprietaire))], ..Default::default() });
        let causes: Vec<Eid> = self.dernier_evt(p, Genre::Fondation).into_iter().collect();
        let fondation = self.evt(Genre::Fondation, l, 40, format!("{} fonde {}", tp(p), tl(l)), t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(fondation, proprietaire);
        // La première cabane, au bord de la place.
        let toit = Bati { quoi: Edifice::Maison, zone: (50, 50, 7, 6), reste: 0 };
        self.lieux[l].hameau = Some(Hameau { entre, maitre: p, fondation, batis: vec![toit], chantiers: vec![], gardes: vec![], insoumis: None, menace: None, repousses: 0 });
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
        let (quoi, maitre, e) = (b.quoi, h.maitre, h.fondation);
        h.batis.push(b);
        let t = self.dire("bati", Scene { l: Some(l), mots: &[("quoi", quoi.nom().into()), ("Quoi", crate::export::majuscule(quoi.nom()))], ..Default::default() });
        let gens: Vec<(Role, Pid)> = Some(maitre).filter(|&p| self.vivant(p)).map(|p| (Role::Evoque, p)).into_iter().collect();
        self.evt(Genre::Fondation, l, 14, format!("{} de plus {}", crate::export::majuscule(quoi.nom()), al(l)), t, &gens, &[e]);
        true
    }

    /// Toute une maisonnée vient vivre au hameau.
    pub(crate) fn accueillir(&mut self, q: Pid, l: Lid) {
        let (maitre, e) = { let h = self.lieux[l].hameau.as_ref().unwrap(); (h.maitre, h.fondation) };
        let t = self.dire("accueillir", Scene { a: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Fondation, l, 14, format!("{} s'installe {}", tp(q), al(l)), t, &[(Role::Acteur, q)], &[e]);
        for p in self.maisonnee(q) { self.placer(p, l); }
        if self.vivant(maitre) && maitre != q { self.retenir(q, maitre, 20, e, format!("un toit {}", al(l))); }
    }

    /// Le hameau passe à celui qui reprend la vie de son maître.
    pub(crate) fn transmettre(&mut self, de: Pid, a: Pid) {
        for l in &mut self.lieux { if let Some(h) = l.hameau.as_mut().filter(|h| h.maitre == de) { h.maitre = a; } }
    }

    // ---------- L'année ----------

    /// Ce que donnent les champs qu'on a les bras de tenir : deux personnes par champ.
    pub(super) fn moisson_du_hameau(&self, l: Lid) -> i64 {
        let x = &self.lieux[l];
        let Some(h) = &x.hameau else { return 0 };
        h.compte(Edifice::Champ).min(self.bras(l).div_ceil(2)) as i64 * x.fertilite as i64 / 5 * (100 + self.savoir(h.maitre, Savoir::Champs) as i64 * 3 / 10) / 100
    }

    /// Avant l'hiver : le grain en trop part au village, et l'on compte ce qu'ont laissé les voyageurs et les clients.
    pub(super) fn vendre_le_surplus(&mut self, l: Lid) {
        let x = &self.lieux[l];
        let Some(h) = &x.hameau else { return };
        let (a, b) = h.entre;
        let (garde, taverne) = (x.peuple * if h.compte(Edifice::Grenier) > 0 { 3 } else { 2 }, h.compte(Edifice::Taverne) as i64);
        let gardes = h.gardes.clone();
        let ateliers = if self.par_lieu[l].iter().any(|&p| self.personnes[p].metier == Metier::Artisan) { h.compte(Edifice::Forge) + h.compte(Edifice::Atelier) } else { 0 } as i64;
        let riche = if self.lieux[a].or >= self.lieux[b].or { a } else { b };
        let n = self.payer(Bourse::Lieu(riche), Bourse::Lieu(l), self.lieux[l].grenier - garde);
        self.lieux[l].grenier -= n;
        self.lieux[riche].grenier += n;
        for p in gardes { self.payer(Bourse::Lieu(l), Bourse::Personne(p), 3); }
        for v in [a, b] { self.payer(Bourse::Lieu(v), Bourse::Lieu(l), taverne * 5 + ateliers * 3); }
    }

    /// Chaque mois : on bâtit, on arrive, on s'en va, et parfois on se fait voler.
    pub(super) fn vie_des_hameaux(&mut self) {
        for l in 0..self.lieux.len() {
            if self.lieux[l].hameau.is_none() { continue; }
            self.tenir_tete(l);
            let mut heures = self.bras(l) as i32 * CORVEE;
            while let Some(r) = self.lieux[l].hameau.as_ref().and_then(|h| h.chantiers.first()).map(|c| c.reste) {
                if heures <= 0 { break; }
                self.ouvrager(l, 0, heures);
                heures -= r;
            }
            let faim = self.lieux[l].malheur.filter(|&e| self.evts[e].genre == Genre::Famine && self.date - self.evts[e].date < 4);
            if faim.is_some() || self.lieux[l].colere > 70 { if self.alea.pct(15) { self.quitter_le_hameau(l, faim); } } else if self.alea.pct(12) { self.venir_au_hameau(l); }
            match self.date.rem_euclid(12) {
                6 => if self.alea.pct(25) { self.piller_le_hameau(l); },
                9 => if self.lieux[l].hameau.as_ref().unwrap().compte(Edifice::Chapelle) > 0 { self.lieux[l].colere = (self.lieux[l].colere - 10).max(0); },
                _ => {}
            }
            self.lieux[l].peuple = self.par_lieu[l].len().max(1) as i64;
        }
    }

    /// Un roturier des villages voisins, à qui le maître des lieux ne déplaît pas, tente sa chance.
    fn venir_au_hameau(&mut self, l: Lid) {
        let libres = self.lits_libres(l);
        let h = self.lieux[l].hameau.as_ref().unwrap();
        let ((a, b), maitre) = (h.entre, h.maitre);
        let v: Vec<Pid> = self.par_lieu[a].iter().chain(&self.par_lieu[b]).copied().filter(|&p| {
            let q = &self.personnes[p];
            (18..55).contains(&self.age(p)) && q.or < 8 && q.metier != Metier::Chevalier && self.opinion(p, maitre) > MEFIANCE && self.promis(p).is_none()
                && { let m = self.maisonnee(p); m.len() <= libres && m.iter().all(|&x| self.personnes[x].maison.is_none() && !self.joue(x)) }
        }).collect();
        if !v.is_empty() { let q = *self.alea.choix(&v); self.accueillir(q, l); }
    }

    fn quitter_le_hameau(&mut self, l: Lid, faim: Option<Eid>) {
        let h = self.lieux[l].hameau.as_ref().unwrap();
        let (vers, maitre) = (h.entre.0, h.maitre);
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.adulte(p) && self.maisonnee(p).iter().all(|&x| x != maitre && !self.joue(x) && self.personnes[x].maison.is_none())).collect();
        if v.is_empty() { return; }
        let q = *self.alea.choix(&v);
        let t = self.dire("hameau_quitte", Scene { a: Some(q), l: Some(l), ..Default::default() });
        self.evt(Genre::Affront, l, 14, format!("{} s'en va {}", tp(q), dl(l)), t, &[(Role::Acteur, q)], &faim.into_iter().collect::<Vec<_>>());
        for p in self.maisonnee(q) { self.placer(p, vers); }
    }

    /// Un hameau sans murs, et de l'or dedans : quelqu'un finit par le savoir.
    fn piller_le_hameau(&mut self, l: Lid) {
        let x = &self.lieux[l];
        let h = x.hameau.as_ref().unwrap();
        if h.compte(Edifice::Palissade) > 0 || h.gardes.len() >= 2 || x.or < 20 || self.par_lieu[l].is_empty() { return; }
        let ((a, b), e, or) = (h.entre, h.fondation, x.or / 3);
        let mut v: Vec<Pid> = self.par_lieu[a].iter().chain(&self.par_lieu[b]).copied().filter(|&p| self.adulte(p) && self.age(p) < 50 && self.personnes[p].maison.is_none() && !self.joue(p) && self.personnes[p].metier != Metier::Pretre && self.personnes[p].traits.honneur < 48).collect();
        v.sort_by_key(|&p| (self.personnes[p].traits.honneur, p));
        v.truncate(4);
        if v.is_empty() { return; }
        let q = *self.alea.choix(&v);
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(q), or);
        let t = self.dire("hameau_pille", Scene { a: Some(q), l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
        let e = self.evt(Genre::Affront, l, 24, format!("{} pille {}", tp(q), tl(l)), t, &[(Role::Acteur, q)], &[e]);
        for p in self.par_lieu[l].clone() { if self.adulte(p) && !self.joue(p) { self.retenir(p, q, -30, e, format!("le pillage {}", dl(l))); } }
    }
}
