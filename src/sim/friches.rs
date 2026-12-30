//! Les terres mortes. Là où un mage a trop brûlé, la route traverse un rond de verre noir. Rien n'y pousse, des bêtes sans couleur en sortent, on y laisse sa raison, et ce qu'on y ramasse vaut cher : un éclat paie le prix du don à la place de celui qui le porte.
//!
//! Ce qui s'y passe sous nos yeux est dans `bulle/friches.rs`.

use super::*;

/// Ce que vaut un éclat, pour qui sait à quoi il sert.
pub(crate) const ECLAT: i64 = 14;
/// Ce qu'une route peut en porter à la fois.
const TAS: i32 = 6;
/// Ce qu'il en coûte de refermer une terre morte.
pub(crate) const REFERMER: (i32, i32) = (10, 18);

impl Monde {
    /// La terre morte qu'on traverse en marchant de a vers b.
    pub fn friche_sur(&self, a: Lid, b: Lid) -> Option<usize> {
        let (a, b) = (a.min(b), a.max(b));
        let entre = match &self.lieux[b].hameau { Some(h) if h.entre.0 == a => h.entre, _ => (a, b) };
        self.friches.iter().position(|f| f.entre == entre)
    }
    pub fn nom_de_friche(&self, k: usize) -> String { format!("le Verre {}", dp(self.friches[k].mage)) }
    /// Combien d'éclats p a sur lui.
    pub fn eclats_de(&self, p: Pid) -> i32 { self.eclats.iter().find(|e| e.0 == p).map_or(0, |e| e.1) }
    pub(crate) fn donner_des_eclats(&mut self, p: Pid, n: i32) {
        match self.eclats.iter_mut().find(|e| e.0 == p) { Some(e) => e.1 += n, None => self.eclats.push((p, n)) }
        self.eclats.retain(|e| e.1 > 0);
    }
    /// Ce qu'on laisse là-bas de sa tête. Les mages seuls peuvent tout y perdre.
    pub(crate) fn user_la_raison(&mut self, p: Pid, n: i32) {
        let fond = if self.personnes[p].don != Don::Aucun || self.joue(p) { 0 } else { 40 };
        let r = &mut self.personnes[p].raison;
        *r = (*r - n).max(fond.min(*r));
    }

    /// p a brûlé quelque chose près de l. Une fois sur cent, n fois, la terre ne s'en remet pas.
    pub(crate) fn bruler_la_terre(&mut self, p: Pid, l: Lid, n: i32, evt: Eid) {
        let l = self.lieux[l].hameau.as_ref().map_or(l, |h| h.entre.0);
        if !self.alea.pct(n) { return; }
        // Ce qui était mort s'étend.
        if let Some(f) = self.friches.iter_mut().find(|f| f.entre.0 == l || f.entre.1 == l) { f.force = (f.force + 30).min(130); f.eclats = (f.eclats + 2).min(TAS); return; }
        let Some(entre) = self.a_l_ecart_de(l) else { return };
        let vers = if entre.0 == l { entre.1 } else { entre.0 };
        let t = self.dire("friche", Scene { a: Some(p), l: Some(vers), ..Default::default() });
        let e = self.evt(Genre::Friche, l, 40, format!("Le Verre {}", dp(p)), t, &[(Role::Evoque, p)], &[evt]);
        self.friches.push(Friche { entre, evt: e, mage: p, force: 100, eclats: 4, depuis: self.date });
    }

    pub(super) fn vie_des_friches(&mut self) {
        // Loin de là, la tête revient.
        for p in self.vivants.clone() { let q = &mut self.personnes[p]; if q.don == Don::Aucun && q.raison < 100 { q.raison += 1; } }
        for k in (0..self.eclats.len()).rev() { let p = self.eclats[k].0; if !self.vivant(p) && !self.joue(p) { self.eclats.remove(k); } }
        for evt in self.friches.iter().map(|f| f.evt).collect::<Vec<_>>() {
            self.des_sur("vie_des_friches", evt);
            let Some(k) = self.friches.iter().position(|f| f.evt == evt) else { continue };
            if self.date % 5 == 0 { self.friches[k].force -= 1; }
            let f = self.friches[k];
            if f.force <= 0 {
                let t = self.dire("friche_verdit", Scene { a: Some(f.mage), l: Some(f.entre.1), ..Default::default() });
                self.evt(Genre::Friche, f.entre.0, 18, "L'herbe est revenue".into(), t, &[(Role::Evoque, f.mage)], &[evt]);
                self.friches.remove(k);
                continue;
            }
            if f.eclats < TAS && self.alea.sur10k(180) { self.friches[k].eclats += 1; }
            if self.alea.sur10k(30 + f.force / 2) { self.sortir_du_verre(f); }
            if f.eclats > 0 && self.alea.sur10k(110) { self.glaner(f); }
            if self.alea.sur10k(90) {
                let v: Vec<Pid> = self.riverains(f).into_iter().filter(|&p| { let q = &self.personnes[p]; q.don != Don::Aucun && q.raison > 50 && q.traits.compassion > 45 && self.age(p) > 30 }).collect();
                if let Some(p) = self.tirer(&v) { self.refermer_la_terre(p, k); }
            }
        }
    }
    pub(super) fn riverains(&self, f: Friche) -> Vec<Pid> { [f.entre.0, f.entre.1].iter().flat_map(|&l| self.par_lieu[l].iter().copied()).filter(|&p| self.disponible(p)).collect() }

    /// Une nuit, quelque chose de blanc est au bout du champ.
    fn sortir_du_verre(&mut self, f: Friche) {
        let v: Vec<Pid> = self.riverains(f).into_iter().filter(|&p| self.personnes[p].maison.is_none()).collect();
        let Some(p) = self.tirer(&v) else { return };
        let l = self.personnes[p].lieu;
        let jet = self.vigueur(p) + self.personnes[p].traits.courage / 3 + self.alea.i32(0, 60);
        if jet < 62 { self.tuer_par_une_bete(p, Espece::Bleme, None, l); return; }
        let tient = jet > 105;
        let t = self.dire(if tient { "bleme_tenu" } else { "bleme_vu" }, Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Friche, l, 14, if tient { format!("{} couche une bête blême", tp(p)) } else { format!("{} a vu une bête blême", tp(p)) }, t, &[(Role::Acteur, p)], &[f.evt]);
        if tient { self.personnes[p].traits.courage = (self.personnes[p].traits.courage + 3).min(100); } else { self.lieux[l].grenier = self.lieux[l].grenier * 9 / 10; self.user_la_raison(p, 15); }
    }

    /// Quelqu'un y va, un sac sur l'épaule. On en revient riche, ou l'on en revient autre.
    fn glaner(&mut self, f: Friche) {
        let v: Vec<Pid> = self.riverains(f).into_iter().filter(|&p| { let q = &self.personnes[p]; q.maison.is_none() && q.traits.courage > 45 && q.traits.avidite > 45 && self.age(p) < 55 && q.raison > 60 }).collect();
        let Some(p) = self.tirer(&v) else { return };
        let l = self.personnes[p].lieu;
        let jet = self.vigueur(p) / 2 + self.personnes[p].traits.ruse / 3 + self.alea.i32(0, 60);
        if jet < 36 { self.tuer_par_une_bete(p, Espece::Bleme, None, l); return; }
        self.user_la_raison(p, 25);
        if jet < 60 { self.oublier_quelqu_un(p, Some(f.evt)); return; }
        let n = self.alea.i32(1, 3).min(f.eclats);
        if let Some(x) = self.friches.iter_mut().find(|x| x.evt == f.evt) { x.eclats -= n; }
        self.donner_des_eclats(p, n);
        let t = self.dire("glaneur", Scene { a: Some(p), l: Some(l), mots: &[("n", if n == 1 { "un éclat".into() } else { format!("{n} éclats") })], ..Default::default() });
        let e = self.evt(Genre::Friche, l, 16, format!("{} revient du verre", tp(p)), t, &[(Role::Acteur, p)], &[f.evt]);
        // Un mage n'en laisse pas passer un. Les marchands non plus.
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && (self.personnes[q].don != Don::Aucun || self.personnes[q].metier == Metier::Marchand) && self.personnes[q].or() >= ECLAT && self.opinion(p, q) > -20).collect();
        if let Some(q) = v.into_iter().max_by_key(|&q| (self.personnes[q].don != Don::Aucun, self.personnes[q].or(), q)) { self.vendre_des_eclats(p, q, n, &[e]); }
    }
    /// p vend ses éclats à q, autant que q peut en payer. Rend l'or reçu.
    pub(crate) fn vendre_des_eclats(&mut self, p: Pid, q: Pid, n: i32, causes: &[Eid]) -> i64 {
        let n = (n as i64).min(self.eclats_de(p) as i64).min(self.personnes[q].or() / ECLAT);
        if n <= 0 { return 0; }
        let or = self.payer(Bourse::Personne(q), Bourse::Personne(p), n * ECLAT);
        self.donner_des_eclats(p, -n as i32);
        self.donner_des_eclats(q, n as i32);
        let l = self.personnes[q].lieu;
        let t = self.dire(if self.personnes[q].don != Don::Aucun { "eclat_mage" } else { "eclat_marchand" }, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("n", mercenaires::or(or))] });
        self.evt(Genre::Friche, l, 12, format!("{} vend du verre à {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], causes);
        or
    }

    /// p revient, et quelqu'un manque dans sa tête : une haine ou un ami, tout entier.
    pub(crate) fn oublier_quelqu_un(&mut self, p: Pid, cause: Option<Eid>) -> Option<Pid> {
        let q = self.personnes[p].souvenirs.iter().filter(|s| self.vivant(s.cible)).max_by_key(|s| (s.poids.abs(), s.evt)).map(|s| s.cible)?;
        let ami = self.opinion(p, q) >= 0;
        self.personnes[p].souvenirs.retain(|s| s.cible != q);
        // Une amitié oubliée d'un côté ne tient pas de l'autre.
        self.delier(p, q);
        let l = self.personnes[p].lieu;
        let t = self.dire(if ami { "oubli_ami" } else { "oubli_haine" }, Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        self.evt(Genre::Friche, l, 18, format!("{} a oublié {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Evoque, q)], &cause.into_iter().collect::<Vec<_>>());
        Some(q)
    }

    /// p pose les deux mains sur le verre, et donne ce qu'il faut.
    pub(crate) fn refermer_la_terre(&mut self, p: Pid, k: usize) -> Eid {
        let f = self.friches.remove(k);
        // Le verre ne paie pas pour le verre.
        self.personnes[p].usure += REFERMER.0;
        self.personnes[p].raison = (self.personnes[p].raison - REFERMER.1).max(0);
        let l = if self.entre_les_deux(p, f) { self.personnes[p].lieu } else { f.entre.0 };
        let mut causes = vec![f.evt];
        causes.extend(self.dernier_evt(p, Genre::Eveil));
        let t = self.dire("friche_fermee", Scene { a: Some(p), b: Some(f.mage).filter(|&m| m != p), l: Some(l), ..Default::default() });
        let mut ac = vec![(Role::Acteur, p)];
        if f.mage != p { ac.push((Role::Evoque, f.mage)); }
        let e = self.evt(Genre::Friche, l, 40, format!("{} referme la terre", tp(p)), t, &ac, &causes);
        for m in [self.lieux[f.entre.0].proprietaire, self.lieux[f.entre.1].proprietaire] { if let Some(d) = self.decideur(m) { self.retenir(d, p, 35, e, "une terre rendue".into()); } }
        e
    }
    fn entre_les_deux(&self, p: Pid, f: Friche) -> bool { let l = self.personnes[p].lieu; l == f.entre.0 || l == f.entre.1 }
}
