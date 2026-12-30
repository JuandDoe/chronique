//! Des compagnies qui se louent aux maisons en guerre : la solde, le butin, et celui qui paie mieux. En temps de paix, il faut bien manger.

use super::*;

/// Ce que vaut une lame, par mois.
const SOLDE: i64 = 2;
/// On ne paie pas longtemps des gens qui regardent les autres se battre.
const OISIF: i32 = 6;

/// « une pièce », « 12 pièces »
pub(super) fn or(n: i64) -> String { if n == 1 { "une pièce".into() } else { format!("{n} pièces") } }

impl Monde {
    pub fn contrat_de(&self, chef: Pid) -> Option<&Contrat> { self.contrats.iter().find(|c| c.chef == chef) }
    /// La maison dont p porte l'écharpe, le temps d'une guerre.
    pub fn employeur(&self, p: Pid) -> Option<Mid> {
        self.contrats.iter().find(|c| c.chef == p || c.compagnie.is_some_and(|e| self.compagnie_de(p).is_some_and(|x| x.evt == e)) || self.joue(c.chef) && self.suite.contains(&p)).map(|c| c.pour)
    }
    /// La guerre où se bat m, et de quel côté.
    pub(crate) fn guerre_de(&self, m: Mid) -> Option<(usize, usize)> { self.guerres.iter().enumerate().filter(|g| !g.1.finie).find_map(|(n, g)| if g.attaque.contains(&m) { Some((n, 0)) } else if g.defense.contains(&m) { Some((n, 1)) } else { None }) }
    /// Celle qui mène en face de m.
    pub(crate) fn ennemie_de(&self, m: Mid) -> Option<Mid> { self.guerre_de(m).map(|(n, cote)| if cote == 0 { self.guerres[n].defense[0] } else { self.guerres[n].attaque[0] }) }

    /// Ceux d'une compagnie qui peuvent se battre, le chef d'abord.
    fn lames_de(&self, chef: Pid) -> Vec<Pid> { self.compagnie_de(chef).map_or(vec![], |c| c.gens.iter().map(|g| g.0).filter(|&p| self.disponible(p)).collect()) }
    /// Ceux qui se battent pour ce camp parce qu'on les paie. Le joueur et les siens n'y sont pas : ils vont se battre eux-mêmes.
    pub(super) fn lames_louees(&self, camp: &[Mid]) -> Vec<Pid> { self.contrats.iter().filter(|c| camp.contains(&c.pour) && !self.joue(c.chef)).flat_map(|c| self.lames_de(c.chef)).collect() }
    pub(super) fn renfort(&self, camp: &[Mid]) -> i32 { self.lames_louees(camp).into_iter().map(|p| 20 + self.vigueur(p)).sum::<i32>() / 4 }

    pub(super) fn vie_des_mercenaires(&mut self) {
        for k in self.contrats.clone() { self.des_de("contrats", k.chef); self.tenir_un_contrat(k); }
        for g in 0..self.guerres.len() {
            self.des_sur("vie_des_mercenaires", self.guerres[g].evt);
            if self.guerres[g].finie { continue; }
            for m in [self.guerres[g].attaque[0], self.guerres[g].defense[0]] { if self.alea.pct(22) && !self.decideur(m).is_some_and(|d| self.joue(d)) { self.chercher_des_lames(m, self.guerres[g].evt); } }
        }
        for evt in self.compagnies.iter().filter(|c| c.lames).map(|c| c.evt).collect::<Vec<_>>() { self.des_sur("vivre_sur_le_pays", evt); self.vivre_sur_le_pays(evt); }
    }

    // ---------- Le contrat ----------

    /// Une maison en guerre cherche des bras. Celle qu'on n'a pas choisie s'en souvient.
    pub(super) fn chercher_des_lames(&mut self, m: Mid, guerre: Eid) {
        let Some(d) = self.decideur(m) else { return };
        if self.maisons[m].or() < 45 || self.contrats.iter().filter(|c| c.pour == m).count() >= 2 { return; }
        // La guerre fait sortir du bois ceux qui n'ont rien à perdre.
        if self.compagnies.iter().all(|c| self.contrat_de(c.gens[0].0).is_some()) { let n = self.compagnies.len(); for _ in 0..25 { if self.compagnies.len() == n { self.fonder_une_compagnie(); } } }
        let mut v: Vec<(i32, Pid)> = self.compagnies.iter().map(|c| c.gens[0].0).filter(|&p| self.disponible(p) && self.contrat_de(p).is_none() && self.opinion(p, d) > -25 && self.opinion(d, p) > -25 && self.personnes[p].renom != Some(Renom::Parjure))
            .map(|p| (self.lames_de(p).iter().map(|&q| self.vigueur(q)).sum::<i32>(), p)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        let Some(&(_, chef)) = v.first() else { return };
        let n = self.lames_de(chef).len() as i64;
        let e = self.louer_ses_lames(chef, m, n, guerre);
        if let Some(&(_, autre)) = v.get(1) { if self.alea.pct(60) { self.nouer(autre, chef, false, "rival_contrat", vec![e]); } }
    }

    /// Ce qu'une maison donne chaque mois pour n lames.
    pub(crate) fn solde_pour(n: i64) -> i64 { SOLDE * n }
    /// Le chef et ses n lames se battront pour m tant que la guerre dure, et tant qu'on les paie.
    pub(crate) fn louer_ses_lames(&mut self, chef: Pid, m: Mid, n: i64, guerre: Eid) -> Eid {
        let (solde, l) = (Self::solde_pour(n), self.maisons[m].siege);
        self.payer(Bourse::Maison(m), Bourse::Personne(chef), solde);
        let t = self.dire("contrat", Scene { a: Some(chef), b: self.decideur(m), l: Some(l), mots: &[("m", tm(m)), ("n", or(solde))] });
        let e = self.evt(Genre::Mercenaire, l, 24, format!("{} se bat pour l'or des {}", tp(chef), tm(m)), t, &[(Role::Acteur, chef)], &[guerre]);
        self.lier_maison(e, m);
        let compagnie = self.compagnie_de(chef).map(|c| c.evt).filter(|_| !self.joue(chef));
        if let Some(c) = compagnie {
            for p in self.lames_de(chef) { self.placer(p, l); }
            self.compagnies.iter_mut().find(|x| x.evt == c).unwrap().lames = true;
        }
        self.contrats.push(Contrat { chef, compagnie, pour: m, solde, evt: e, vu: self.date, impayes: 0 });
        e
    }

    pub(crate) fn rompre(&mut self, chef: Pid) { self.contrats.retain(|c| c.chef != chef); }
    fn contrat_mut(&mut self, chef: Pid) -> &mut Contrat { self.contrats.iter_mut().find(|c| c.chef == chef).unwrap() }

    /// Un mois de solde, ou un mois sans.
    fn tenir_un_contrat(&mut self, k: Contrat) {
        // La compagnie a pu changer de chef. Le contrat reste.
        let chef = match k.compagnie { Some(c) => self.compagnies.iter().find(|x| x.evt == c).map(|x| x.gens[0].0), None => Some(k.chef).filter(|&p| self.joue(p) && self.vivant(p)) };
        let (Some(chef), Some(d)) = (chef.filter(|&p| self.vivant(p) && self.captif(p).is_none()), self.decideur(k.pour).filter(|_| self.active(k.pour))) else { return self.rompre(k.chef) };
        self.contrat_mut(k.chef).chef = chef;
        let (m, l) = (k.pour, self.personnes[chef].lieu);
        if !self.en_guerre(m) { return self.congedier_les_lames(chef, d, &k, "contrat_fini"); }
        let recu = self.payer(Bourse::Maison(m), Bourse::Personne(chef), k.solde);
        if k.compagnie.is_some() { for p in self.lames_de(chef).into_iter().skip(1) { self.payer(Bourse::Personne(chef), Bourse::Personne(p), recu / (k.solde / SOLDE).max(1)); } }
        let impayes = if recu < k.solde { k.impayes + 1 } else { 0 };
        self.contrat_mut(chef).impayes = impayes;
        if self.joue(chef) {
            if self.date - k.vu > OISIF { return self.congedier_les_lames(chef, d, &k, "contrat_oisif"); }
        } else if impayes >= 2 {
            // Pas d'or ? Il y a bien un village.
            let l = if self.lieux[l].proprietaire == m { l } else { self.maisons[m].siege };
            self.rompre(chef);
            self.mettre_a_sac(chef, l, Some(k.evt));
            return;
        }
        self.surencherir(chef, m, d, k.evt);
    }

    fn congedier_les_lames(&mut self, chef: Pid, d: Pid, k: &Contrat, cle: &'static str) {
        let l = self.personnes[chef].lieu;
        self.rompre(chef);
        let t = self.dire(cle, Scene { a: Some(chef), b: Some(d), l: Some(l), mots: &[("m", tm(k.pour))] });
        let e = self.evt(Genre::Mercenaire, l, 16, format!("{} ne sert plus les {}", tp(chef), tm(k.pour)), t, &[(Role::Acteur, chef), (Role::Evoque, d)], &[k.evt]);
        self.lier_maison(e, k.pour);
    }

    // ---------- Celui qui paie mieux ----------

    fn surencherir(&mut self, chef: Pid, m: Mid, d: Pid, contrat: Eid) {
        let Some(vers) = self.ennemie_de(m).filter(|&x| self.maisons[x].or() >= 70 && self.decideur(x).is_some()) else { return };
        if self.joue(chef) {
            if self.visites.iter().any(|v| v.affaire == Affaire::Debaucher) || !self.alea.pct(16) { return; }
            // Pas un prince : quelqu'un de discret.
            let s = self.maisons[vers].siege;
            let q = self.par_lieu[s].iter().copied().filter(|&q| self.disponible(q) && self.personnes[q].maison.is_none() && self.age(q) < 60).max_by_key(|&q| (self.personnes[q].traits.ruse, q));
            if let Some(q) = q { self.aller_trouver(q, Affaire::Debaucher, contrat); }
            return;
        }
        let t = self.personnes[chef].traits;
        let tente = t.avidite / 2 - t.honneur * 2 / 3 - self.opinion(chef, d) / 2;
        if tente > -12 && self.alea.pct(16 + tente.max(0) / 4) { self.changer_de_camp(chef, vers); }
    }
    /// Ce que l'on offre pour qu'une compagnie se retourne.
    pub(crate) fn prix_du_retour(&self, chef: Pid) -> i64 { self.contrat_de(chef).map_or(0, |c| c.solde * 4) }

    /// La même compagnie, l'autre écharpe.
    pub(crate) fn changer_de_camp(&mut self, chef: Pid, vers: Mid) -> i64 {
        let Some(k) = self.contrat_de(chef).copied().filter(|k| self.decideur(k.pour).is_some()) else { return 0 };
        let (l, prime) = (self.personnes[chef].lieu, self.prix_du_retour(chef));
        let prime = self.payer(Bourse::Maison(vers), Bourse::Personne(chef), prime);
        let t = self.dire("lames_vendues", Scene { a: Some(chef), b: self.decideur(k.pour), l: Some(l), mots: &[("m", tm(vers)), ("n", or(prime))] });
        let mut acteurs = vec![(Role::Acteur, chef)];
        acteurs.extend(self.decideur(k.pour).map(|d| (Role::Evoque, d)));
        let e = self.evt(Genre::Mercenaire, l, 42, format!("{} change de camp", tp(chef)), t, &acteurs, &[k.evt]);
        for m in [k.pour, vers] { self.lier_maison(e, m); }
        if let Some(d) = self.decideur(k.pour) { for q in self.membres(k.pour) { self.retenir(q, chef, if q == d { -68 } else { -40 }, e, "une compagnie passée à l'ennemi".into()); } }
        self.reputer(chef, Renom::Parjure, 55, e);
        let date = self.date;
        let c = self.contrat_mut(chef);
        (c.pour, c.evt, c.impayes, c.vu) = (vers, e, 0, date);
        if !self.joue(chef) { let s = self.maisons[vers].siege; for p in self.lames_de(chef) { self.placer(p, s); } }
        prime
    }

    // ---------- Le butin ----------

    /// Après la bataille, ceux qu'on paie se paient encore.
    pub(super) fn piller_le_champ(&mut self, l: Lid, bataille: Eid, gagnants: &[Mid]) {
        for chef in self.contrats.iter().filter(|c| gagnants.contains(&c.pour) && !self.joue(c.chef)).map(|c| c.chef).collect::<Vec<_>>() { if self.disponible(chef) && self.alea.pct(65) { self.prendre_le_butin(chef, l, bataille); } }
    }
    pub(crate) fn prendre_le_butin(&mut self, chef: Pid, l: Lid, bataille: Eid) -> i64 {
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(chef), (self.lieux[l].or() / 4).min(24));
        if n == 0 { return 0; }
        let t = self.dire("butin", Scene { a: Some(chef), l: Some(l), mots: &[("n", or(n))], ..Default::default() });
        let e = self.evt(Genre::Mercenaire, l, 18, format!("{} fait les poches {}", tp(chef), dl(l)), t, &[(Role::Acteur, chef)], &[bataille]);
        for q in self.par_lieu[l].clone() { if self.adulte(q) && self.alea.pct(30) { self.retenir(q, chef, -20, e, "une maison retournée".into()); } }
        self.lieux[l].colere += 6;
        n
    }
    /// Il aurait pu. Il ne l'a pas fait, et les siens ont obéi.
    pub(crate) fn retenir_les_siens(&mut self, chef: Pid, l: Lid, bataille: Eid) {
        let t = self.dire("butin_refuse", Scene { a: Some(chef), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mercenaire, l, 18, format!("{} épargne {}", tp(chef), tl(l)), t, &[(Role::Acteur, chef)], &[bataille]);
        for q in self.par_lieu[l].clone() { if self.adulte(q) && self.alea.pct(40) { self.retenir(q, chef, 18, e, "un village épargné".into()); } }
        self.reputer(chef, Renom::Juste, 18, e);
    }

    /// Plus de guerre, plus de solde. Il reste les villages.
    fn vivre_sur_le_pays(&mut self, evt: Eid) {
        let Some(chef) = self.compagnies.iter().find(|c| c.evt == evt).map(|c| c.gens[0].0) else { return };
        if self.contrat_de(chef).is_some() || !self.disponible(chef) { return; }
        let (t, l) = (self.personnes[chef].traits, self.personnes[chef].lieu);
        let faim = t.avidite / 2 - t.honneur / 3 - t.compassion / 4 + if self.personnes[chef].or() < 4 { 14 } else { 0 };
        if self.lieux[l].hameau.is_some() || faim < 0 || !self.alea.pct(2 + faim / 12) { return; }
        // Le joueur est là : cela se passera sous ses yeux.
        if self.joueur.is_some_and(|j| self.vivant(j) && self.personnes[j].lieu == l && !self.a_l_ecart(j)) { return self.aller_trouver(chef, Affaire::Piller, evt); }
        self.mettre_a_sac(chef, l, Some(evt));
    }

    /// Une compagnie prend un village à la gorge. Il arrive qu'il morde.
    pub(crate) fn mettre_a_sac(&mut self, chef: Pid, l: Lid, cause: Option<Eid>) -> (i64, Eid) {
        let joue = self.joue(chef);
        if !joue {
            let eux = self.lames_de(chef);
            let force = |w: &Monde, v: &[Pid]| v.iter().map(|&p| 20 + w.vigueur(p)).sum::<i32>();
            let mut v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| !eux.contains(&p) && self.disponible(p) && self.age(p) < 56 && self.personnes[p].maison.is_none() && self.personnes[p].traits.courage > 46).collect();
            v.sort_by_key(|&p| (std::cmp::Reverse(self.vigueur(p)), p));
            v.truncate(4);
            if v.len() >= 2 && force(self, &v) * self.alea.i32(65, 145) > force(self, &eux) * self.alea.i32(80, 135) { return self.repousser_les_lames(chef, v[0], &eux, l, cause); }
        }
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(chef), (self.lieux[l].or() / 2).min(45));
        self.lieux[l].grenier = (self.lieux[l].grenier - 3).max(0);
        self.lieux[l].colere += 10;
        let t = self.dire("sac", Scene { a: Some(chef), l: Some(l), mots: &[("n", or(n))], ..Default::default() });
        let e = self.evt(Genre::Mercenaire, l, 40, format!("{} met {} à sac", tp(chef), tl(l)), t, &[(Role::Acteur, chef)], &cause.into_iter().collect::<Vec<_>>());
        self.lier_maison(e, self.lieux[l].proprietaire);
        self.lieux[l].malheur = Some(e);
        for q in self.par_lieu[l].clone() { if q != chef && self.adulte(q) && self.compagnie_de(q).is_none() && self.alea.pct(45) { self.retenir(q, chef, -42, e, format!("le sac {}", dl(l))); } }
        self.reputer(chef, Renom::Cruel, 45, e);
        if !joue {
            self.mettre_a_prix(chef, e, 35);
            for p in self.lames_de(chef).into_iter().skip(1) { self.payer(Bourse::Personne(chef), Bourse::Personne(p), n / 6); }
            // On ne reste pas là où l'on vient de faire cela.
            let v = self.lieux[l].voisins.clone();
            if let Some(vers) = self.elire(&v) { for p in self.lames_de(chef) { self.placer(p, vers); } }
        }
        (n, e)
    }

    fn repousser_les_lames(&mut self, chef: Pid, q: Pid, eux: &[Pid], l: Lid, cause: Option<Eid>) -> (i64, Eid) {
        let cause: Vec<Eid> = cause.into_iter().collect();
        let t = self.dire("sac_repousse", Scene { a: Some(q), b: Some(chef), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mercenaire, l, 36, format!("{} ne se laisse pas piller", tl(l)), t, &[(Role::Acteur, q), (Role::Evoque, chef)], &cause);
        self.lier_maison(e, self.lieux[l].proprietaire);
        self.reputer(q, Renom::Brave, 45, e);
        for x in self.par_lieu[l].clone() { if x != q && self.adulte(x) && !eux.contains(&x) && self.alea.pct(35) { self.retenir(x, q, 24, e, "le jour où l'on a tenu bon".into()); } }
        let v = self.lieux[l].voisins.clone();
        let vers = self.elire(&v);
        if let Some(x) = self.tirer(eux) { if self.alea.pct(60) { self.tuer_en_rixe(q, x, e, false, &[]); } }
        if let Some(vers) = vers { for &p in eux { if self.vivant(p) { self.placer(p, vers); } } }
        if self.vivant(chef) { self.mettre_a_prix(chef, e, 25); }
        (0, e)
    }
}
