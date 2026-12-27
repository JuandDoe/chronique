//! Une bataille où se tient le joueur : la chronique dit où, qui et pourquoi ; la bulle décide de l'issue ; la chronique en tire les suites.

use super::*;

/// Le plus d'hommes par camp, sans compter le joueur et les siens.
const LIGNE: usize = 18;

/// Pourquoi l'on se bat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motif { Guerre(usize),
    /// Une maison vient punir qui ne paie plus.
    Punir,
    /// Un village se lève contre son seigneur, derrière quelqu'un.
    Emeute(Pid),
    /// Quelqu'un vient prendre un village à la maison.
    Prise(Pid),
    /// Des gens de la mer sur le quai, derrière leur chef.
    Voiles(Pid),
    /// Une charrette d'impôt, arrêtée par une guilde.
    Convoi(Eid),
    /// Des échelles contre les murs d'un manoir.
    Siege(Eid) }

#[derive(Clone, Debug)]
pub struct Champ {
    pub(crate) motif: Motif,
    pub evt: Eid,
    pub lieu: Lid,
    /// Les maisons qui mènent, l'attaque d'abord.
    pub maisons: [Mid; 2],
    /// Ceux qui sont là, l'attaque d'abord.
    pub camps: [Vec<Pid>; 2],
    /// Le camp du joueur.
    pub mien: usize,
}

impl Monde {
    /// Où l'on se battra. La même règle que pour les batailles sans joueur.
    fn champ_de_bataille(&mut self, g: usize) -> Option<Lid> {
        let w = &self.guerres[g];
        let (hote, autre) = if w.score >= 0 { (w.defense[0], &w.attaque) } else { (w.attaque[0], &w.defense) };
        let mut lieux: Vec<Lid> = self.terres(hote).into_iter().filter(|&l| self.lieux[l].voisins.iter().any(|&v| autre.contains(&self.lieux[v].proprietaire))).collect();
        if lieux.is_empty() { lieux = self.terres(hote); }
        if lieux.is_empty() { None } else { Some(*self.alea.choix(&lieux)) }
    }

    /// Les nobles et les chevaliers, puis autant de paysans qu'il en faut pour faire une ligne.
    pub(super) fn lever(&mut self, camp: &[Mid], hommes: usize, sauf: &[Pid]) -> Vec<Pid> {
        let mut v = self.combattants(camp);
        v.retain(|p| !sauf.contains(p));
        v.sort_by_key(|&p| (-self.rang(p), -self.personnes[p].traits.armes, p));
        v.truncate(hommes);
        let mut levee: Vec<(i32, Pid)> = vec![];
        for l in (0..self.lieux.len()).filter(|&l| camp.contains(&self.lieux[l].proprietaire)).collect::<Vec<_>>() {
            for p in self.par_lieu[l].clone() {
                let q = &self.personnes[p];
                if q.maison.is_some() || !matches!(q.metier, Metier::Paysan | Metier::Artisan) || !(18..50).contains(&self.age(p)) || self.joue(p) || sauf.contains(&p) { continue; }
                let n = q.traits.courage + q.traits.armes;
                levee.push((-n - self.alea.i32(0, 60), p));
            }
        }
        levee.sort_unstable();
        v.extend(levee.into_iter().map(|x| x.1).take(hommes.saturating_sub(v.len())));
        v
    }

    /// Le joueur p rejoint la ligne de la maison m, avec les siens.
    pub(crate) fn livrer_bataille(&mut self, p: Pid, m: Mid, siens: &[Pid]) -> Option<Champ> {
        let g = self.guerres.iter().position(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m)))?;
        let (att, def) = (self.guerres[g].attaque.clone(), self.guerres[g].defense.clone());
        let (da, dd) = (self.decideur(att[0])?, self.decideur(def[0])?);
        let l = self.champ_de_bataille(g)?;
        let force = |w: &Monde, c: &[Mid]| c.iter().map(|&m| w.force(m)).sum::<i32>().max(1);
        let (fa, fd) = (force(self, &att), force(self, &def));
        let hommes = |f: i32| (LIGNE as i32 * f / fa.max(fd)).clamp(LIGNE as i32 * 2 / 3, LIGNE as i32) as usize;
        let camps = [self.lever(&att, hommes(fa), siens), self.lever(&def, hommes(fd), siens)];
        if camps.iter().any(|c| c.len() < 3) { return None; }
        let tete = |w: &Monde, c: &[Pid], d: Pid| if c.contains(&d) { d } else { c.iter().copied().max_by_key(|&x| (w.rang(x), w.personnes[x].traits.armes, x)).unwrap() };
        let (x, y) = (tete(self, &camps[0], da), tete(self, &camps[1], dd));
        let mut t = self.ambiance(l);
        t.push_str(&self.dire("bataille", Scene { a: Some(x), b: Some(y), l: Some(l), ..Default::default() }));
        t.push_str(&format!(" {}", self.dire("dans_la_ligne", Scene { a: Some(p), mots: &[("m", tm(m))], ..Default::default() })));
        let nom = self.guerres[g].nom.clone();
        let mut causes = vec![self.guerres[g].evt];
        causes.extend(self.guerres[g].batailles.last());
        let e = self.evt(Genre::Bataille, l, 52, format!("Bataille {}", dl(l)), format!("{t} *({nom})*"), &[(Role::Acteur, x), (Role::Acteur, y), (Role::Acteur, p)], &causes);
        for &m in att.iter().chain(&def) { self.lier_maison(e, m); }
        self.guerres[g].batailles.push(e);
        Some(Champ { motif: Motif::Guerre(g), evt: e, lieu: l, maisons: [att[0], def[0]], camps, mien: def.contains(&m) as usize })
    }

    /// v tombe, de la main de k.
    pub(crate) fn mourir_au_combat(&mut self, v: Pid, k: Pid, c: &Champ) {
        let adverse = if c.camps[0].contains(&v) || c.mien == 0 && !c.camps[1].contains(&v) { 1 } else { 0 };
        let maison = self.decideur(c.maisons[adverse]);
        let ennemi = match c.motif {
            Motif::Convoi(g) => if adverse == 0 { self.guilde(g).map(|g| g.gens[0]) } else { maison },
            Motif::Guerre(_) | Motif::Siege(_) => maison, Motif::Punir => maison.filter(|_| adverse == 0), Motif::Emeute(q) => if adverse == 0 { Some(q) } else { self.lieux[c.lieu].maitre() }, Motif::Prise(q) | Motif::Voiles(q) => if adverse == 0 { Some(q) } else { maison } };
        let ennemi = ennemi.filter(|&x| x != v).unwrap_or(k);
        self.tomber_a_la_bataille(v, k, ennemi, c.lieu, c.evt);
        self.regler_successions();
    }

    /// Le camp `vainqueur` tient le terrain. `p` : le joueur, s'il y était encore à la fin.
    pub(crate) fn finir_bataille(&mut self, c: &Champ, vainqueur: usize, ecart: i32, p: Option<Pid>) {
        let Motif::Guerre(g) = c.motif else { return self.finir_l_assaut(c, vainqueur) };
        let issue = self.dire(if ecart > 170 { "massacre" } else if ecart > 125 { "nette" } else { "serree" }, Scene::default());
        let champ = self.dire("champ", Scene { mots: &[("m", tm(c.maisons[vainqueur]))], ..Default::default() });
        self.evts[c.evt].texte.push_str(&format!(" {issue} {champ}"));
        let g = &mut self.guerres[g];
        let (gc, pc) = if vainqueur == 0 { (g.attaque.clone(), g.defense.clone()) } else { (g.defense.clone(), g.attaque.clone()) };
        if !g.finie { g.score += if vainqueur == 0 { 1 } else { -1 } * if ecart > 170 { 2 } else { 1 }; }
        self.ravager(c.lieu, c.evt, &gc, &pc);
        let Some(p) = p else { return };
        self.reputer(p, Renom::Brave, if vainqueur == c.mien { 35 } else { 20 }, c.evt);
        let m = c.maisons[c.mien];
        if let Some(d) = self.decideur(m) { self.retenir(d, p, if vainqueur == c.mien { 28 } else { 12 }, c.evt, "une bataille côte à côte".into()); }
    }

    /// p quitte la ligne avant la fin, et tout le monde l'a vu.
    pub(crate) fn deserter(&mut self, p: Pid, l: Lid, bataille: Eid, chef: Pid, ligne: &[Pid]) {
        let t = self.dire("deserter", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Trahison, l, 22, format!("{} quitte le champ de bataille", tp(p)), t, &[(Role::Acteur, p)], &[bataille]);
        self.reputer(p, Renom::Lache, 60, e);
        self.personnes[p].serment = None;
        self.retenir(chef, p, -50, e, "une désertion".into());
        for &q in ligne { self.retenir(q, p, -20, e, "une place vide dans la ligne".into()); }
    }
}
