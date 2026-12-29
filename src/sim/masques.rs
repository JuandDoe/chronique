//! Changer d'habit et de nom. Ce qu'on fait sous un faux nom reste au faux nom, jusqu'à ce que quelqu'un nous reconnaisse.

use super::*;
use crate::noms;

/// Un habit de pèlerin et un peu d'aplomb ; les couleurs d'une maison coûtent plus cher, et le tailleur ne demande rien.
pub(crate) const HABIT: i64 = 5;
pub(crate) const LIVREE: i64 = 14;

impl Monde {
    pub fn masque_de(&self, p: Pid) -> Option<&Masque> { self.masques.iter().find(|m| m.qui == p) }
    /// q prend-il p pour quelqu'un d'autre ? Les siens et ses amis ne s'y trompent jamais.
    pub fn dupe(&self, q: Pid, p: Pid) -> bool {
        self.masque_de(p).is_some_and(|m| q != p && !m.connu.contains(&q) && self.proche(q, p) < 2 && !self.lien_avec(q, p).is_some_and(|k| k.ami) && !(self.joue(p) && self.suite.contains(&q)))
    }
    /// Le nom que q lui donne.
    pub fn nom_pour(&self, q: Pid, p: Pid) -> String { if self.dupe(q, p) { self.masque_de(p).unwrap().nom.clone() } else { self.nom(p) } }

    /// p change de peau. Ceux qui le regardent faire savent.
    pub(crate) fn se_masquer(&mut self, p: Pid, tenue: Tenue, temoins: &[Pid], causes: &[Eid]) -> Eid {
        let l = self.personnes[p].lieu;
        // Un faux nom qui serait le vrai ne cacherait pas grand-chose.
        let nom = loop {
            let n = format!("{} {}", self.alea.choix(if self.femme(p) { noms::FEMMES } else { noms::HOMMES }), self.alea.choix(noms::FAMILLES));
            if n != self.nom(p) { break n; }
        };
        let (cle, titre) = match tenue { Tenue::Pelerin => ("masque_pelerin", format!("{} devient {nom}", tp(p))), Tenue::Couleurs(m) => ("masque_couleurs", format!("{} prend les couleurs des {}", tp(p), tm(m))) };
        let mots = [("nom", nom.clone()), ("m", if let Tenue::Couleurs(m) = tenue { tm(m) } else { String::new() })];
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &mots, ..Default::default() });
        let e = self.evt(Genre::Masque, l, 13, titre, t, &[(Role::Acteur, p)], causes);
        self.masques.retain(|m| m.qui != p);
        self.masques.push(Masque { qui: p, tenue, nom, evt: e, somme: 0, connu: temoins.to_vec(), dettes: vec![] });
        e
    }

    /// q regarde mieux, et sait. Rend vrai s'il le crie : alors tout le monde sait.
    pub(crate) fn reconnaitre(&mut self, q: Pid, p: Pid) -> bool {
        let Some(somme) = self.masque_de(p).map(|m| m.somme) else { return false };
        let crie = self.opinion(q, p) < -8 || self.personnes[q].traits.honneur > 58 && self.opinion(q, p) < 20 && somme + self.prix_de_sa_tete(p) >= 6;
        self.nommer(q, p, crie);
        crie
    }
    /// q sait qui est p, et le crie ou se tait.
    pub(crate) fn nommer(&mut self, q: Pid, p: Pid, crie: bool) -> Eid {
        let k = self.masques.iter().position(|m| m.qui == p).unwrap();
        let (l, nom, evt) = (self.personnes[q].lieu, self.masques[k].nom.clone(), self.masques[k].evt);
        self.masques[k].connu.push(q);
        let t = self.dire(if crie { "masque_tombe" } else { "masque_tu" }, Scene { a: Some(q), b: Some(p), l: Some(l), mots: &[("nom", nom.clone())] });
        let mut causes = vec![evt];
        if let Some(s) = self.pire_contre(q, p) { if s.evt != evt { causes.push(s.evt); } }
        let titre = if crie { format!("{} démasque {}", tp(q), tp(p)) } else { format!("{} reconnaît {}, et se tait", tp(q), tp(p)) };
        let e = self.evt(Genre::Masque, l, if crie { 24 } else { 14 } + self.rang(p) * 5, titre, t, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
        if crie { self.oter_le_masque(p, Some(e)); self.retenir(p, q, -30, e, "un nom crié sur la place".into()); } else {
            self.retenir(p, q, 32, e, "un silence, au bon moment".into());
            for (x, n, s, m) in self.masque_de(p).map_or(vec![], |m| m.dettes.clone()) { if x == q { self.retenir(q, p, n, s, m); } }
        }
        e
    }

    /// `par` : on l'a démasqué, et tout ce qu'a fait le faux nom retombe sur le vrai. Sans quoi, le faux nom s'en va avec ses crimes.
    pub(crate) fn oter_le_masque(&mut self, p: Pid, par: Option<Eid>) {
        let Some(k) = self.masques.iter().position(|m| m.qui == p) else { return };
        let m = self.masques.remove(k);
        let Some(e) = par else { return };
        for (x, n, s, motif) in m.dettes { self.retenir(x, p, n, s, motif); }
        if m.somme > 0 { self.mettre_a_prix(p, e, m.somme); }
    }

    /// Le crime est au compte du faux nom, si personne ne sait.
    pub(super) fn endosser(&mut self, p: Pid, n: i64) -> bool {
        let Some(m) = self.masques.iter_mut().find(|m| m.qui == p) else { return false };
        m.somme = (m.somme + n).min(150);
        true
    }
    /// q en veut à quelqu'un, mais à un nom qui n'existe pas.
    pub(super) fn en_vouloir_au_faux_nom(&mut self, q: Pid, p: Pid, poids: i32, evt: Eid, motif: &str) -> bool {
        if poids >= 0 || self.masques.is_empty() || !self.dupe(q, p) { return false; }
        let m = self.masques.iter_mut().find(|m| m.qui == p).unwrap();
        if evt <= m.evt { return false; }
        if !m.dettes.iter().any(|d| d.0 == q && d.2 == evt) { m.dettes.push((q, poids, evt, motif.into())); }
        true
    }

    /// v est mort, et l'on a vu les couleurs de la maison m : on accuse celui qui la mène.
    pub(super) fn accuser_les_couleurs(&mut self, p: Pid, v: Pid, m: Mid, e: Eid) -> bool {
        let Some(d) = self.decideur(m).filter(|&d| d != p && d != v && self.proche(d, v) < 2 && self.adulte(d)) else { return false };
        let t = self.dire("masque_accuse", Scene { a: Some(d), b: Some(v), mots: &[("m", tm(m))], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        let c = self.rumeur(Sujet::Meurtre { tueur: d, victime: v }, false, e, Some(p), format!("soufflée par un manteau aux couleurs des {}", tm(m)));
        for q in self.parente(v) { if q != p && q != d && self.adulte(q) && self.proche(q, v) >= 2 && self.alea.pct(65) { self.apprendre(q, c, None); } }
        true
    }
    /// Un assassin rusé s'habille en ennemi. Vrai si quelqu'un d'autre portera le mort.
    pub(super) fn frapper_sous_d_autres_couleurs(&mut self, p: Pid, v: Pid, e: Eid) -> bool {
        if self.joue(p) || self.personnes[p].traits.ruse < 50 || !self.alea.pct(45) { return false; }
        let m = (0..self.maisons.len()).filter(|&m| self.active(m) && self.personnes[p].maison != Some(m) && self.personnes[v].maison != Some(m)).filter_map(|m| Some((self.opinion(p, self.decideur(m)?), m))).min();
        m.is_some_and(|(_, m)| self.accuser_les_couleurs(p, v, m, e))
    }

    /// p, dont la tête a un prix, s'en va refaire sa vie ailleurs sous un autre nom.
    pub(super) fn disparaitre(&mut self, p: Pid, cause: Eid) -> bool {
        let q = &self.personnes[p];
        if q.maison.is_some() || q.traits.ruse < 42 || q.conjoint.is_some() || q.enfants.iter().any(|&x| self.vivant(x) && !self.adulte(x)) || self.lieux[q.lieu].hameau.is_some() { return false; }
        let l = q.lieu;
        let v: Vec<Lid> = (0..self.lieux.len()).filter(|&x| x != l && self.lieux[x].hameau.is_none() && !self.lieux[l].voisins.contains(&x)).collect();
        let Some(&vers) = (!v.is_empty()).then(|| self.alea.elire(&v)) else { return false };
        let n = self.personnes[p].or().min(HABIT);
        self.payer(Bourse::Personne(p), Bourse::Lieu(l), n);
        self.se_masquer(p, Tenue::Pelerin, &[], &[cause]);
        self.placer(p, vers);
        true
    }

    /// Chaque mois : on se méfie, on reconnaît une démarche, ou l'on oublie de mentir.
    pub(super) fn vie_des_masques(&mut self) {
        for p in self.masques.iter().map(|m| m.qui).collect::<Vec<_>>() {
            self.des_de("vie_des_masques", p);
            if !self.vivant(p) { self.masques.retain(|m| m.qui != p); continue; }
            if self.joue(p) || self.suite.contains(&p) { continue; }
            if self.a_l_ecart(p) { self.oter_le_masque(p, None); continue; }
            let l = self.personnes[p].lieu;
            // Ceux d'ici qui l'ont connu ailleurs, ou à qui il a fait du tort. Le joueur s'en charge lui-même.
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.disponible(q) && self.dupe(q, p) && self.l_a_connu(q, p)).collect();
            // Une balafre au visage ne se laisse pas au vestiaire.
            let vu = if self.personnes[p].balafres[0] { 12 } else { 6 };
            if let Some(q) = self.tirer(&v).filter(|_| self.alea.pct(vu)) {
                if self.reconnaitre(q, p) { if let Some(t) = self.tete_de(p).copied() { if self.alea.pct(50) { self.arreter(p, t.par, Some(self.evts.len() - 1)); } } }
                continue;
            }
            let m = self.masque_de(p).unwrap();
            let (nom, evt) = (m.nom.clone(), m.evt);
            if self.tete_de(p).is_none() && m.somme == 0 && self.date - self.evts[evt].date > 24 && self.alea.pct(5) {
                self.oter_le_masque(p, None);
                let t = self.dire("masque_pose", Scene { a: Some(p), l: Some(l), mots: &[("nom", nom)], ..Default::default() });
                self.evt(Genre::Masque, l, 10, format!("{} reprend son nom", tp(p)), t, &[(Role::Acteur, p)], &[evt]);
            }
        }
    }
    /// q a-t-il de quoi reconnaître p ?
    pub(crate) fn l_a_connu(&self, q: Pid, p: Pid) -> bool {
        // Un marchand voit passer tous les visages.
        self.personnes[q].metier == Metier::Marchand || self.personnes[q].souvenirs.iter().any(|s| s.cible == p) || self.personnes[p].souvenirs.iter().any(|s| s.cible == q) || self.lien_avec(q, p).is_some()
            || self.personnes[q].venu.is_some_and(|v| self.personnes[p].venu.is_some_and(|w| w.0 == v.0))
            || self.masque_de(p).is_some_and(|m| self.personnes[q].venu.is_some_and(|v| v.0 == self.evts[m.evt].lieu))
    }
}
