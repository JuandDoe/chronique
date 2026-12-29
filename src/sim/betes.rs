//! Les bêtes : loups et ours. Une meute rôde d'un village à l'autre, tue, se fait un nom, et finit au bout d'une fourche.

use super::{rescapes::Peril, *};

/// À partir de tant de morts, on donne un nom à la bête.
const RENOMMEE: i32 = 2;
/// Ce que verse un seigneur pour la tête d'une bête qui a un nom.
pub(crate) const HURE: i64 = 25;

impl Espece {
    pub fn nom(self) -> &'static str { match self { Espece::Loup => "loup", Espece::Ours => "ours", Espece::Cerf => "cerf", Espece::Bleme => "blême" } }
    /// Ce qu'une bête de plus ajoute à la meute.
    fn force(self) -> i32 { match self { Espece::Loup => 9, Espece::Ours => 45, Espece::Cerf | Espece::Bleme => 0 } }
}

impl Monde {
    pub(crate) fn hiver(&self) -> bool { matches!(self.date.rem_euclid(12), 10 | 11 | 0 | 1) }
    fn sauvage(&self, l: Lid) -> bool { matches!(self.lieux[l].terrain, Terrain::Foret | Terrain::Montagne) }
    pub fn meute(&self, id: usize) -> Option<&Meute> { self.meutes.iter().find(|m| m.id == id) }
    /// « les loups », « l'ours », ou le nom qu'on a fini par leur donner.
    pub fn nom_de_meute(&self, m: &Meute) -> String { m.nom.clone().unwrap_or(match m.espece { Espece::Loup if m.nombre > 1 => "les loups", Espece::Loup => "un loup", _ => "un ours" }.into()) }

    /// Chaque mois : les bêtes naissent, errent, ont faim, et l'on finit par leur répondre.
    pub(super) fn vie_des_betes(&mut self) {
        let hiver = self.hiver();
        for l in 0..self.lieux.len() {
            self.des("vie_des_betes_2", l as u64);
            if self.lieux[l].hameau.is_some() || !self.sauvage(l) || self.meutes.iter().any(|m| m.lieu == l) || !self.alea.sur10k(if hiver { 400 } else { 70 } * self.au_temps(Air::Froid, 2, 1)) { continue; }
            let espece = if self.alea.pct(22) { Espece::Ours } else { Espece::Loup };
            let nombre = if espece == Espece::Ours { 1 } else { self.alea.i32(3, 6) };
            self.meutes.push(Meute { id: self.meutes_vues, espece, nombre, lieu: l, tues: 0, evt: None, nom: None, depuis: self.date });
            self.meutes_vues += 1;
        }
        for id in self.meutes.iter().map(|m| m.id).collect::<Vec<_>>() {
            self.des("vie_des_betes", id as u64);
            let Some(k) = self.meutes.iter().position(|m| m.id == id) else { continue };
            // La faim les pousse vers les étables ; au printemps, elles remontent dans les bois.
            if self.alea.pct(if hiver { 25 } else { 12 }) {
                let v: Vec<Lid> = self.lieux[self.meutes[k].lieu].voisins.iter().copied().filter(|&v| hiver || self.sauvage(v)).collect();
                if !v.is_empty() { self.meutes[k].lieu = *self.alea.elire(&v); }
            }
            let m = &self.meutes[k];
            let faim = match (m.espece, hiver) { (Espece::Loup, true) => 380, (Espece::Loup, false) => 60, (_, true) => 25, (_, false) => 130 };
            let (evt, vieille) = (m.evt, m.nom.is_none() && self.date - m.depuis > 24);
            if self.alea.sur10k(faim) { self.attaquer_un_berger(id); }
            else if evt.is_some_and(|e| self.date - self.evts[e].date < 24) && self.alea.pct(7) { self.battue(id); }
            else if vieille && self.alea.pct(5) { self.meutes.retain(|m| m.id != id); }
        }
        if hiver { self.chasser(); }
    }

    /// Quelqu'un rentre tard, ou cherche une brebis.
    pub(super) fn attaquer_un_berger(&mut self, id: usize) {
        let Some(m) = self.meute(id).cloned() else { return };
        let l = m.lieu;
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none()).collect();
        let Some(p) = self.tirer(&v) else { return };
        let causes: Vec<Eid> = m.evt.into_iter().collect();
        let mots = [("bete", self.nom_de_meute(&m))];
        let (tient, sort) = (self.vigueur(p) + self.alea.i32(0, 60) >= 22 + m.nombre * m.espece.force() / 2 + self.alea.i32(0, 60), self.alea.i32(0, 99));
        if !tient && sort < 40 && self.bete_de(p, Betail::Chien).is_none() {
            // Un estropié fait autant parler d'elle qu'un mort.
            if self.en_rechapper(p, l, Peril::Crocs, &causes) { if let Some(m) = self.meutes.iter_mut().find(|m| m.id == id) { m.tues += 1; } return; }
            self.tuer_par_une_bete(p, m.espece, Some(id), l);
            return;
        }
        // Le chien s'est jeté devant. Il n'est pas toujours revenu.
        let chien = self.bete_de(p, Betail::Chien).filter(|_| !tient);
        if let Some(a) = chien {
            let e = self.perdre_la_bete(a, None, l, "chien_loups", &causes);
            if let Some(m) = self.meutes.iter_mut().find(|m| m.id == id) { m.evt = Some(e); }
            return;
        }
        let cle = match (m.espece, tient) { (Espece::Loup, true) => "loups_tenus", (Espece::Loup, false) => "loups_mordent", (_, true) => "ours_tenu", (_, false) => "ours_griffe" };
        let mut t = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &mots, ..Default::default() });
        let entiers: Vec<usize> = (0..4).filter(|&k| self.personnes[p].membres[k] == Moignon::Entier).collect();
        if !tient && sort > 78 && entiers.len() > 2 {
            let k = *self.alea.choix(&entiers);
            self.personnes[p].membres[k] = Moignon::Perdu;
            t.push_str(&format!(" {} y laisse {} {}.", pp(p), if k > 1 { "sa" } else { "son" }, MEMBRES_PERDABLES[k]));
        }
        let titre = if tient { format!("{} tient tête à {}", tp(p), mots[0].1) } else { format!("{} échappe à {}", tp(p), mots[0].1) };
        let titre = titre.replace(" à les ", " aux ").replace(" à le ", " au ");
        let e = self.evt(Genre::Betes, l, if m.nom.is_some() { 14 } else { 8 }, titre, t, &[(Role::Acteur, p)], &causes);
        if tient { self.personnes[p].traits.armes = (self.personnes[p].traits.armes + 1).min(100); }
        if let Some(m) = self.meutes.iter_mut().find(|m| m.id == id) { m.evt = Some(e); }
        if tient && m.espece == Espece::Loup { self.eclaircir(id); }
    }

    /// Une bête de moins. Vrai si c'était la dernière.
    fn eclaircir(&mut self, id: usize) -> bool {
        let Some(m) = self.meutes.iter_mut().find(|m| m.id == id) else { return false };
        m.nombre -= 1;
        let finie = m.nombre <= 0;
        if finie { self.meutes.retain(|m| m.id != id); }
        finie
    }

    /// v meurt sous les crocs. À force, la bête gagne un nom.
    pub(crate) fn tuer_par_une_bete(&mut self, v: Pid, espece: Espece, id: Option<usize>, l: Lid) -> Eid {
        if espece == Espece::Bleme {
            let causes: Vec<Eid> = self.friches.iter().find(|f| f.entre.0 == l || f.entre.1 == l).map(|f| f.evt).into_iter().collect();
            let t = self.dire("bleme_tue", Scene { a: Some(v), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Mort, l, [12, 14, 26, 44, 50][self.rang(v) as usize], format!("Une bête blême tue {}", tp(v)), t, &[(Role::Victime, v)], &causes);
            let cs = self.accorder(v, "tué par une bête blême");
            self.mourir(v, cs, e);
            return e;
        }
        let m = id.and_then(|i| self.meute(i)).cloned();
        let causes: Vec<Eid> = m.as_ref().and_then(|m| m.evt).into_iter().collect();
        let nom = m.as_ref().map_or(match espece { Espece::Loup => "les loups", _ => "un ours" }.into(), |m| self.nom_de_meute(m));
        let t = self.dire(if espece == Espece::Loup { "loups_tuent" } else { "ours_tue" }, Scene { a: Some(v), l: Some(l), mots: &[("bete", nom)], ..Default::default() });
        let cs = self.accorder(v, if espece == Espece::Loup { "tué par les loups" } else { "tué par un ours" });
        let e = self.evt(Genre::Mort, l, [9, 11, 24, 44, 50][self.rang(v) as usize], if espece == Espece::Loup { format!("Les loups tuent {}", tp(v)) } else { format!("Un ours tue {}", tp(v)) }, t, &[(Role::Victime, v)], &causes);
        self.mourir(v, cs, e);
        let Some(k) = self.meutes.iter().position(|m| Some(m.id) == id) else { return e };
        self.meutes[k].tues += 1;
        self.meutes[k].evt = Some(e);
        if self.meutes[k].tues < RENOMMEE || self.meutes[k].nom.is_some() { return e; }
        let noms: &[&str] = match espece { Espece::Loup => &["la Grise", "la Boiteuse", "la Borgne", "la Veuve", "la Faucheuse", "la Pâle"], _ => &["Brise-Porte", "le Vieux", "Trois-Griffes", "le Fendu", "Croque-Berger"] };
        let nom = (*self.alea.choix(noms)).to_string();
        let t = self.dire("bete_nommee", Scene { l: Some(l), mots: &[("nom", nom.clone()), ("bete", if espece == Espece::Loup { "la louve" } else { "l'ours" }.into())], ..Default::default() });
        let n = self.evt(Genre::Betes, l, 26, format!("On l'appelle {nom}"), t, &[], &[e]);
        (self.meutes[k].nom, self.meutes[k].evt) = (Some(nom), Some(n));
        e
    }

    /// Le village prend les fourches. Celui qui a perdu quelqu'un marche devant.
    fn battue(&mut self, id: usize) {
        let Some(m) = self.meute(id).cloned() else { return };
        let (l, Some(cause)) = (m.lieu, m.evt) else { return };
        let mut v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 60 && self.personnes[p].traits.courage > 42 && self.personnes[p].metier != Metier::Pretre).collect();
        // Le mort est parfois plus haut dans l'histoire : la bête a reçu son nom entre-temps.
        let mut e = cause;
        let mort = loop {
            if let Some(x) = self.evts[e].acteurs.iter().find(|a| a.0 == Role::Victime) { break Some(x.1); }
            match self.evts[e].causes.first() { Some(&c) => e = c, None => break None }
        };
        v.sort_by_key(|&p| (std::cmp::Reverse(mort.map_or(0, |x| self.proche(p, x)) * 100 + self.vigueur(p)), p));
        v.truncate(6);
        if v.len() < 2 { return; }
        let (chef, nom) = (v[0], self.nom_de_meute(&m));
        let force = v.iter().map(|&p| self.vigueur(p)).sum::<i32>() / 3 + self.alea.i32(0, 70);
        let gagne = force >= 30 + m.nombre * m.espece.force() + if m.nom.is_some() { 25 } else { 0 } + self.alea.i32(0, 60);
        let deuil = mort.and_then(|x| self.lien(chef, x).map(|k| (x, k)));
        let cle = match (gagne, deuil.is_some()) { (true, true) => "battue_deuil", (true, false) => "battue", _ => "battue_vaine" };
        let mots = [("bete", nom.clone()), ("lien", deuil.map_or(String::new(), |d| d.1.into())), ("n", v.len().to_string())];
        let t = self.dire(cle, Scene { a: Some(chef), b: deuil.map(|d| d.0), l: Some(l), mots: &mots });
        let acteurs: Vec<(Role, Pid)> = v.iter().map(|&p| (Role::Acteur, p)).collect();
        let poids = if m.nom.is_some() { 30 } else { 12 };
        let titre = if gagne { format!("{} abat {nom}", tp(chef)) } else { format!("La battue {} revient bredouille", dl(l)) };
        let e = self.evt(Genre::Betes, l, if gagne { poids } else { 9 }, titre, t, &acteurs, &[cause]);
        if gagne { self.meutes.retain(|m| m.id != id); self.recompenser(chef, l, m.nom.is_some(), e); }
        else if let Some(m) = self.meutes.iter_mut().find(|m| m.id == id) { m.evt = Some(e); }
        if self.alea.pct(if gagne { 6 } else { 14 }) { let x = v[v.len() - 1]; if !self.en_rechapper(x, l, Peril::Crocs, &[e]) { self.tuer_par_une_bete(x, m.espece, Some(id), l); } }
    }

    /// Une bête qui avait un nom vaut de l'or et de l'estime.
    fn recompenser(&mut self, p: Pid, l: Lid, nommee: bool, e: Eid) {
        if !nommee { return; }
        self.payer(Bourse::Maison(self.lieux[l].proprietaire), Bourse::Personne(p), HURE);
        self.reputer(p, Renom::Brave, 45, e);
    }

    /// Le joueur, ou quelqu'un sous ses yeux, vient d'abattre une bête. Rend l'événement si la meute n'existe plus.
    pub(crate) fn abattre(&mut self, p: Pid, id: usize, l: Lid) -> Option<Eid> {
        let m = self.meute(id).cloned()?;
        if !self.eclaircir(id) { return None; }
        let nom = self.nom_de_meute(&m);
        let t = self.dire("bete_abattue", Scene { a: Some(p), l: Some(l), mots: &[("bete", nom.clone())], ..Default::default() });
        let causes: Vec<Eid> = m.evt.into_iter().collect();
        let e = self.evt(Genre::Betes, l, if m.nom.is_some() { 30 } else { 10 }, format!("{} abat {nom}", tp(p)), t, &[(Role::Acteur, p)], &causes);
        if m.nom.is_some() { self.reputer(p, Renom::Brave, 45, e); }
        Some(e)
    }

    /// L'hiver, on tend des collets et l'on vend les peaux.
    fn chasser(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("chasser", l as u64);
            if !self.sauvage(l) || !self.alea.pct(30) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 60 && self.personnes[p].maison.is_none() && self.personnes[p].metier == Metier::Paysan).collect();
            let Some(p) = self.tirer(&v) else { continue };
            let belle = self.vigueur(p) + self.alea.i32(0, 100) > 158;
            if !self.ceder_un_ballot(p, l, Denree::Fourrures) || !belle { continue; }
            self.ceder_un_ballot(p, l, Denree::Fourrures);
            let t = self.dire("belle_chasse", Scene { a: Some(p), l: Some(l), ..Default::default() });
            self.evt(Genre::Betes, l, 6, format!("{} fait belle chasse", tp(p)), t, &[(Role::Acteur, p)], &[]);
        }
    }
}
