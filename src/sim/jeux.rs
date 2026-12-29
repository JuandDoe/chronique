//! Les jeux d'argent : les dés de la taverne, ceux qui trichent, ceux qui ne savent plus se lever de table, et ce qu'ils y laissent. La table du joueur est dans `bulle/jeux.rs`.

use super::*;

impl Monde {
    /// p revient chaque soir à la table.
    pub fn mordu(&self, p: Pid) -> Option<&Mordu> { self.mordus.iter().find(|m| m.qui == p) }
    /// p a-t-il la main légère ?
    pub(crate) fn tricheur(&self, p: Pid) -> bool { let t = self.personnes[p].traits; t.ruse > 55 && t.honneur < 45 }

    pub(super) fn vie_des_jeux(&mut self) {
        let mut v = std::mem::take(&mut self.mordus);
        v.retain(|m| self.vivant(m.qui) && !self.joue(m.qui));
        self.mordus = v;
        for l in 0..self.lieux.len() { self.des("vie_des_jeux_2", l as u64); if self.lieux[l].hameau.is_none() && self.alea.sur10k(self.au_temps(Air::Or, 560, 220)) { self.soir_de_des(l); } }
        for m in self.mordus.clone() {
            self.des_de("vie_des_jeux", m.qui);
            if !self.disponible(m.qui) { continue; }
            if self.alea.sur10k(120 + m.perdu as i32 * 4) { self.lacher_les_des(m); } else if self.alea.pct(50) { self.se_ruiner(m); }
        }
    }

    fn joueurs_de_des(&self, l: Lid) -> Vec<Pid> { self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.personnes[p].metier != Metier::Pretre && self.personnes[p].or() >= 2).collect() }

    fn soir_de_des(&mut self, l: Lid) {
        let v = self.joueurs_de_des(l);
        let mordus: Vec<Pid> = v.iter().copied().filter(|&p| self.mordu(p).is_some()).collect();
        let Some(a) = (if mordus.is_empty() || self.alea.pct(40) { self.tirer(&v) } else { self.tirer(&mordus) }) else { return };
        let autres: Vec<Pid> = v.into_iter().filter(|&q| q != a && self.proche(a, q) < 3).collect();
        let Some(b) = self.tirer(&autres) else { return };
        if self.alea.pct(6) { return self.poser_les_coudes(a, b, l); }
        self.jeter_les_des(a, b, l);
    }

    /// Un bras de fer finit plus souvent en amitié qu'en dette.
    fn poser_les_coudes(&mut self, a: Pid, b: Pid, l: Lid) {
        let (g, d) = if self.l_emporte(a, b, 0) { (a, b) } else { (b, a) };
        self.payer(Bourse::Personne(d), Bourse::Personne(g), 2);
        if !self.alea.pct(20) { return; }
        let e = self.gagner_au_bras(g, d, l);
        self.nouer(a, b, true, "fraternite", vec![e]);
    }
    pub(crate) fn gagner_au_bras(&mut self, g: Pid, d: Pid, l: Lid) -> Eid {
        let t = self.dire("jeu_bras", Scene { a: Some(g), b: Some(d), l: Some(l), ..Default::default() });
        self.evt(Genre::Jeu, l, 5, format!("{} couche le bras {}", tp(g), dp(d)), t, &[(Role::Acteur, g), (Role::Acteur, d)], &[])
    }

    fn jeter_les_des(&mut self, a: Pid, b: Pid, l: Lid) {
        let mise = self.alea.entre(3, 9).min(self.personnes[a].or()).min(self.personnes[b].or());
        let filou = [(a, b), (b, a)].into_iter().find(|&(x, _)| self.tricheur(x)).filter(|_| self.alea.pct(40));
        if let Some((x, y)) = filou {
            if self.alea.pct(10 + self.personnes[y].traits.ruse / 3) {
                let e = self.prendre_a_tricher(x, y, l, &[]);
                if self.personnes[y].traits.courage > 50 && self.alea.pct(12) { self.completer_rixe(e, "rixe_chute", y, x); self.apres_les_coups(y, x, l, e); }
                return;
            }
        }
        let (g, d) = match filou { Some(f) => f, None => if self.alea.pct(50) { (a, b) } else { (b, a) } };
        let n = self.payer(Bourse::Personne(d), Bourse::Personne(g), mise);
        self.perdre_aux_des(d, g, n, l);
    }

    /// y a retourné les dés de x, et il y avait du plomb dedans.
    pub(crate) fn prendre_a_tricher(&mut self, x: Pid, y: Pid, l: Lid, causes: &[Eid]) -> Eid {
        let t = self.dire("jeu_triche", Scene { a: Some(x), b: Some(y), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Jeu, l, 13, format!("{} triche aux dés contre {}", tp(x), tp(y)), t, &[(Role::Acteur, x), (Role::Acteur, y)], causes);
        self.retenir(y, x, -20, e, "des dés plombés".into());
        self.reputer(x, Renom::Parjure, 35, e);
        e
    }

    /// d a perdu n contre g. La plupart rentrent dormir.
    pub(crate) fn perdre_aux_des(&mut self, d: Pid, g: Pid, n: i64, l: Lid) {
        if self.joue(d) || n == 0 { return; }
        if let Some(m) = self.mordus.iter_mut().find(|m| m.qui == d) { m.perdu += n; m.gagnant = g; return; }
        let t = self.personnes[d].traits;
        if !self.alea.pct(1 + t.avidite / 24 + i32::from(t.piete < 40)) { return; }
        let x = self.dire("jeu_mordu", Scene { a: Some(d), b: Some(g), l: Some(l), ..Default::default() });
        let evt = self.evt(Genre::Jeu, l, 9, format!("{} ne quitte plus la table", tp(d)), x, &[(Role::Acteur, d), (Role::Evoque, g)], &[]);
        self.mordus.push(Mordu { qui: d, perdu: n, gagnant: g, evt });
    }

    /// Ses poches sont vides, et les dés sont encore sur la table.
    fn se_ruiner(&mut self, m: Mordu) {
        let (p, l) = (m.qui, self.personnes[m.qui].lieu);
        // Un cheval se joue avant la dernière pièce.
        if self.personnes[p].or() >= if self.bete_de(p, Betail::Cheval).is_some() { 16 } else { 6 } { return; }
        let g = m.gagnant;
        let la = g != p && self.disponible(g) && self.personnes[g].lieu == l && self.personnes[g].maison.is_none();
        if self.dettes_de(p).is_empty() && self.alea.pct(30) {
            if let Some(a) = self.preteur(l, p, 8) { self.preter(Compte::de(a), Compte::de(p), 8, Self::interet(8, Gage::Parole), Gage::Parole, &[m.evt]); return; }
        }
        if !la { return; }
        if let Some(a) = self.bete_de(p, Betail::Cheval) { self.gagner_un_cheval(g, p, a, l, m.evt); return; }
        if self.personnes[p].terres > 0 && !self.dettes_de(p).iter().any(|d| d.gage == Gage::Champs) { self.gagner_un_champ(g, p, l, m.evt); return; }
        // Plus rien à poser sur la table : on s'en va avant le jour, sans dire au revoir.
        if self.dettes_de(p).is_empty() || !self.alea.pct(12) { return; }
        let v: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none()).collect();
        let Some(v) = self.elire(&v) else { return };
        let causes: Vec<Eid> = [m.evt].into_iter().chain(self.dettes_de(p).iter().map(|d| d.evt).filter(|&e| e != m.evt)).collect();
        let t = self.dire("jeu_parti", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Jeu, l, 14, format!("{} s'en va de nuit", tp(p)), t, &[(Role::Acteur, p)], &causes);
        self.demenager(p, v);
        self.mordus.retain(|x| x.qui != p);
    }

    pub(crate) fn gagner_un_cheval(&mut self, g: Pid, d: Pid, a: usize, l: Lid, cause: Eid) -> Eid {
        let Animal { nom, acquis, .. } = self.animaux[a].clone();
        let causes = if cause == acquis { vec![cause] } else { vec![cause, acquis] };
        let t = self.dire("jeu_cheval", Scene { a: Some(g), b: Some(d), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Jeu, l, 14, format!("{} gagne {nom}, le cheval {}", tp(g), dp(d)), t, &[(Role::Acteur, g), (Role::Acteur, d)], &causes);
        self.retenir(d, g, -20, e, format!("{nom}, perdu sur un coup de dés"));
        self.animaux[a].maitre = if self.bete_de(g, Betail::Cheval).is_some() { None } else { Some(g) };
        self.animaux[a].acquis = e;
        e
    }
    fn gagner_un_champ(&mut self, g: Pid, d: Pid, l: Lid, cause: Eid) {
        let t = self.dire("jeu_champ", Scene { a: Some(g), b: Some(d), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Jeu, l, 16, format!("{} joue son champ et le perd", tp(d)), t, &[(Role::Acteur, d), (Role::Acteur, g)], &[cause]);
        self.personnes[d].terres -= 1;
        self.personnes[g].terres += 1;
        self.attester(l, Disputable::Champ, g, Some(d), e);
        self.retenir(d, g, -34, e, "un champ perdu aux dés".into());
        for q in self.parente(d).into_iter().filter(|&q| self.adulte(q) && self.proche(q, d) == 3).collect::<Vec<_>>() { self.retenir(q, d, -24, e, "notre champ, sur une table de taverne".into()); }
    }
    /// Toute une maison sur un coup de dés. g la gagne.
    pub(crate) fn jouer_sa_maison(&mut self, g: Pid, d: Pid, l: Lid, cause: Option<Eid>) -> Eid {
        let t = self.dire("jeu_maison", Scene { a: Some(g), b: Some(d), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = cause.into_iter().collect();
        self.evt(Genre::Jeu, l, 24, format!("{} joue sa maison et la perd", tp(d)), t, &[(Role::Acteur, d), (Role::Acteur, g)], &causes)
    }

    /// Quelqu'un a jeté les dés au feu, ou c'est lui qui s'est levé.
    fn lacher_les_des(&mut self, m: Mordu) {
        let (p, l) = (m.qui, self.personnes[m.qui].lieu);
        self.mordus.retain(|x| x.qui != p);
        let ami = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.opinion(q, p) > 20).max_by_key(|&q| (self.proche(p, q), self.opinion(q, p), q));
        let t = self.dire(if ami.is_some() { "jeu_fini_ami" } else { "jeu_fini" }, Scene { a: Some(p), b: ami, l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(ami.map(|q| (Role::Acteur, q)));
        let e = self.evt(Genre::Jeu, l, 10, format!("{} ne touche plus un dé", tp(p)), t, &acteurs, &[m.evt]);
        if let Some(q) = ami { self.retenir(p, q, 26, e, "des dés jetés au feu".into()); }
    }
}
