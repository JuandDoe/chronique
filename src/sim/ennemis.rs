//! L'ennemi juré : quelqu'un qu'on a mis à terre et qui revient, plus fort à chaque fois, jusqu'à ce que l'un des deux meure, se lasse, ou tende la main. Ce que le joueur en voit est dans `bulle/ennemis.rs`.

use super::*;

/// Passé cet âge, on ne court plus après personne.
const FIN: i32 = 60;

impl Monde {
    /// Celui que p a juré de retrouver.
    pub fn ennemi_de(&self, p: Pid) -> Option<&Ennemi> { self.ennemis.iter().find(|k| k.qui == p) }
    /// Celui qui a juré de retrouver p.
    pub fn cherche(&self, p: Pid) -> Option<&Ennemi> { self.ennemis.iter().filter(|k| k.cible == p).max_by_key(|k| (k.retours, k.qui)) }
    fn entre_eux(&self, a: Pid, b: Pid) -> Option<usize> { self.ennemis.iter().position(|k| (k.qui, k.cible) == (a, b) || (k.qui, k.cible) == (b, a)) }

    /// `d` était à terre, devant `g`. Il se relève, et il jure.
    pub(crate) fn jurer(&mut self, d: Pid, g: Pid, cause: Eid) -> bool {
        let bon = |p: Pid| self.vivant(p) && self.adulte(p) && self.age(p) < FIN - 8;
        if d == g || !bon(d) || !bon(g) || self.joue(d) || self.suite.contains(&d) || self.proche(d, g) > 1 || self.ennemi_de(d).is_some() || self.entre_eux(d, g).is_some() || self.personnes[d].metier == Metier::Pretre { return false; }
        let l = self.personnes[d].lieu;
        let t = self.dire("ennemi_jure", Scene { a: Some(d), b: Some(g), l: Some(l), ..Default::default() });
        let evt = self.evt(Genre::Ennemi, l, 16 + self.rang(d).max(self.rang(g)) * 5, format!("{} jure de retrouver {}", tp(d), tp(g)), t, &[(Role::Acteur, d), (Role::Evoque, g)], &[cause]);
        self.retenir(d, g, -40, evt, "un serment fait à genoux dans la boue".into());
        let quand = self.date + self.alea.i32(10, 26);
        self.ennemis.push(Ennemi { qui: d, cible: g, evt, retours: 0, quand, perdu: true });
        true
    }

    pub(super) fn vie_des_ennemis(&mut self) {
        let mut v = std::mem::take(&mut self.ennemis);
        v.retain(|k| self.vivant(k.qui) && self.vivant(k.cible) && !self.joue(k.qui) && !self.suite.contains(&k.qui));
        self.ennemis = v;
        for k in self.ennemis.clone() {
            self.des_de("vie_des_ennemis", k.qui);
            if self.age(k.qui) >= FIN { self.lacher(k.qui, "ennemi_vieux"); continue; }
            // Des bûches, un sac de sable, et toujours le même visage dessus.
            let a = &mut self.personnes[k.qui].traits.armes;
            if *a < 88 && self.alea.pct(22) { *a += 1; }
            if self.date < k.quand || !self.disponible(k.qui) || !self.vivant(k.cible) || self.isole(self.personnes[k.qui].lieu) || self.isole(self.personnes[k.cible].lieu) { continue; }
            if self.joue(k.cible) {
                if !self.visites.iter().any(|v| v.affaire == Affaire::Retour) { self.aller_trouver(k.qui, Affaire::Retour, k.evt); self.remettre_a_plus_tard(k.qui, 4); }
            } else if self.disponible(k.cible) { self.se_retrouver(k); }
        }
    }
    fn remettre_a_plus_tard(&mut self, p: Pid, mois: i32) { let quand = self.date + mois; if let Some(k) = self.ennemis.iter_mut().find(|k| k.qui == p) { k.quand = quand; } }
    fn lacher(&mut self, p: Pid, cle: &'static str) {
        let Some(n) = self.ennemis.iter().position(|k| k.qui == p) else { return };
        let k = self.ennemis.remove(n);
        let l = self.personnes[p].lieu;
        let t = self.dire(cle, Scene { a: Some(p), b: Some(k.cible), l: Some(l), ..Default::default() });
        self.evt(Genre::Ennemi, l, 10, format!("{} ne cherche plus {}", tp(p), tp(k.cible)), t, &[(Role::Acteur, p), (Role::Evoque, k.cible)], &[k.evt]);
        for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == k.cible && s.poids < 0) { s.poids /= 2; }
    }

    /// Le compte se règle sans le joueur.
    fn se_retrouver(&mut self, k: Ennemi) {
        let (a, b, l) = (k.qui, k.cible, self.personnes[k.cible].lieu);
        let e = self.se_presenter(&[a], b, l, Affaire::Retour, Some(k.evt));
        // Chaque défaite lui a appris quelque chose, et amené quelqu'un.
        let (g, d) = if self.l_emporte(a, b, (4 * k.retours as i32).min(16)) { (a, b) } else { (b, a) };
        self.completer_rixe(e, "rixe_chute", g, d);
        let t = self.personnes[g].traits;
        if self.opinion(g, d) < -60 && t.compassion < 55 && self.alea.pct(16) {
            let t = self.dire("ennemi_fin", Scene { a: Some(g), b: Some(d), l: Some(l), ..Default::default() });
            let f = self.evt(Genre::Ennemi, l, 30 + self.rang(d) * 10, format!("{} en finit avec {}", tp(g), tp(d)), t, &[(Role::Acteur, g), (Role::Victime, d)], &[e]);
            for q in self.parente(d) { let n = match self.proche(q, d) { 3 => -60, 2 => -40, _ => continue }; self.retenir(q, g, n, f, format!("la mort {}", dp(d))); }
            let mort = self.accorder(d, "tué par quelqu'un qui n'avait pas oublié");
            self.ensanglanter(g, d, f);
            self.mourir(d, mort, f);
            return self.prendre_sa_lame(g, d, l);
        }
        if self.alea.pct(40) { let k = self.alea.i32(0, 1) as usize; self.marquer(d, k, e); }
        if g == a {
            let or = self.personnes[d].or() / 2;
            self.payer(Bourse::Personne(d), Bourse::Personne(g), or);
            self.prendre_sa_lame(g, d, l);
        }
        self.croiser(g, d, e);
    }

    /// Une rencontre de plus : `g` est resté debout, `d` non, et les deux vivent.
    pub(crate) fn croiser(&mut self, g: Pid, d: Pid, e: Eid) {
        let Some(n) = self.entre_eux(g, d) else { return };
        let quand = self.date + self.alea.i32(12, 34);
        let k = &mut self.ennemis[n];
        (k.retours, k.evt, k.quand, k.perdu) = (k.retours + 1, e, quand, k.qui == d);
        let k = *k;
        self.retenir(d, g, -30, e, "des coups, encore".into());
        // À force de se battre, on finit par connaître l'autre mieux que ses amis.
        let coeur = (self.personnes[g].traits.honneur + self.personnes[d].traits.honneur) / 2;
        if k.retours >= 2 && !self.joue(k.cible) && self.alea.pct((coeur - 25).clamp(4, 40)) { self.s_estimer(k.qui, k.cible, e); return; }
        if !k.perdu && self.alea.pct(45) {
            // Il a eu ce qu'il voulait. L'autre, maintenant, y pense la nuit.
            self.ennemis.remove(n);
            if self.personnes[d].traits.courage > 50 && self.alea.pct(50) { self.jurer(d, g, e); }
        } else if k.perdu && self.personnes[d].traits.courage < 48 && self.alea.pct(40) { self.lacher(d, "ennemi_las"); }
    }

    /// La haine a trop duré. Il n'en reste que du respect.
    pub(crate) fn s_estimer(&mut self, a: Pid, b: Pid, cause: Eid) -> Eid {
        let l = self.personnes[b].lieu;
        self.ennemis.retain(|k| (k.qui, k.cible) != (a, b) && (k.qui, k.cible) != (b, a));
        let t = self.dire("ennemi_estime", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Ennemi, l, 22 + self.rang(a).max(self.rang(b)) * 5, format!("{} et {} se serrent la main", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[cause]);
        for (x, y) in [(a, b), (b, a)] {
            for s in self.personnes[x].souvenirs.iter_mut().filter(|s| s.cible == y && s.poids < 0) { s.poids /= 5; }
            self.retenir(x, y, 45, e, "le seul adversaire qui valait la peine".into());
        }
        self.nouer(a, b, true, "ami_duel", vec![e]);
        e
    }
}
