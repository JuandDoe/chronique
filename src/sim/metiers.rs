//! Ce qu'on fait de sa vie, et comment on vous appelle : un métier se prend parce qu'il manque, un nom se donne parce que trop de gens portent le même.
//!
//! Repères : Qui fait quoi (`voulus()`, `metier_pour()`), qui prend la suite, les cadets sans terre, les noms de famille qui naissent (`nom_du_foyer()`).

use super::*;
use crate::noms;

/// Les métiers du commun, dans l'ordre où on les préfère à besoin égal.
const COMMUNS: [Metier; 5] = [Metier::Paysan, Metier::Artisan, Metier::Marchand, Metier::Pretre, Metier::Chevalier];
/// L'âge où l'on quitte la table pour l'établi, en mois.
const TABLIER: Date = 15 * 12;
/// Combien une maison noble en garde à sa table.
const TABLEE: usize = 18;

impl Monde {
    /// Combien il faudrait de chacun à l, sur cent personnes du commun.
    fn voulus(&self, l: Lid) -> [i32; 5] {
        let (x, siege) = (&self.lieux[l], self.maisons[self.lieux[l].proprietaire].siege == l);
        let (outils, lames) = (if x.mine { 6 } else { 0 }, if siege { 6 } else { 0 });
        [60 - outils - lames, 19 + outils, 9, 6, 6 + lames]
    }

    /// Ce qui manque de chacun à l, en centièmes de personne. Sous zéro, il y en a trop.
    fn manques(&self, l: Lid) -> [i32; 5] {
        let mut la = [0; 5];
        for &p in &self.par_lieu[l] {
            let q = &self.personnes[p];
            if q.maison.is_some() || self.date - q.naissance <= TABLIER { continue; }
            if let Some(k) = COMMUNS.iter().position(|&m| m == q.metier) { la[k] += 1; }
        }
        let n: i32 = la.iter().sum::<i32>() + 1;
        let v = self.voulus(l);
        std::array::from_fn(|k| v[k] * n - 100 * la[k])
    }

    /// Le métier que p prendrait à l : ce qui manque d'abord, puis ce que faisait la famille, puis ce qu'on a dans le sang.
    pub(super) fn metier_pour(&self, p: Pid, l: Lid, jamais: Option<Metier>) -> Metier {
        let (q, manques) = (&self.personnes[p], self.manques(l));
        let t = q.traits;
        let gouts = [0, 0, t.ruse - 50, t.piete - 50, (t.armes + t.courage) / 2 - 50];
        let k = (0..5).filter(|&k| Some(COMMUNS[k]) != jamais).max_by_key(|&k| (manques[k] + gouts[k] + if COMMUNS[k] == q.metier { 60 } else { 0 }, std::cmp::Reverse(k))).unwrap();
        COMMUNS[k]
    }

    /// Quinze ans : on entre au métier. Les enfants du joueur attendent qu'il leur en montre un.
    pub(super) fn vie_des_metiers(&mut self) {
        for p in self.vivants.clone() {
            let q = &self.personnes[p];
            if self.date - q.naissance != TABLIER || q.maison.is_some() || self.joue(p) || self.parents(p).iter().any(|&x| self.joue(x)) { continue; }
            let (l, avant) = (q.lieu, q.metier);
            let m = self.metier_pour(p, l, None);
            self.personnes[p].metier = m;
            if m != avant && m != Metier::Paysan { self.prendre_la_suite(p, m, l); }
        }
        if self.date.rem_euclid(12) == 10 { for l in 0..self.lieux.len() { self.manquer_de_bras(l); } }
        if self.date.rem_euclid(12) == 4 { for m in 0..self.maisons.len() { self.cadet_sans_terre(m); } }
    }

    /// Le dernier qui savait est mort il y a peu, et personne d'autre ne sait : cela se raconte.
    fn prendre_la_suite(&mut self, p: Pid, m: Metier, l: Lid) {
        if self.par_lieu[l].iter().any(|&x| x != p && self.personnes[x].metier == m && self.adulte(x)) { return; }
        let mort = self.lieux[l].evts.iter().rev().take_while(|&&e| self.date - self.evts[e].date < 120).copied()
            .find_map(|e| self.evts[e].acteurs.iter().find(|a| self.personnes[a.1].evt_mort == Some(e) && self.personnes[a.1].metier == m && self.adulte(a.1)).map(|a| (a.1, e)));
        let Some((v, e)) = mort else { return };
        let cle = match m { Metier::Artisan => "suite_artisan", Metier::Marchand => "suite_marchand", Metier::Pretre => "suite_pretre", _ => "suite_chevalier" };
        let t = self.dire(cle, Scene { a: Some(p), b: Some(v), l: Some(l), ..Default::default() });
        self.evt(Genre::Age, l, 8, format!("{} prend la suite {}", tp(p), dp(v)), t, &[(Role::Acteur, p), (Role::Evoque, v)], &[e]);
    }

    /// Un malheur a vidé les champs, ou les greniers : le plus pauvre de ceux qui sont de trop pose ses outils et prend la charrue.
    fn manquer_de_bras(&mut self, l: Lid) {
        let manques = self.manques(l);
        let Some(e) = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 36) else { return };
        if manques[0] < 200 { return; }
        let v = self.par_lieu[l].iter().copied().filter(|&p| {
            let q = &self.personnes[p];
            self.disponible(p) && self.age(p) < 45 && q.maison.is_none() && q.serment.is_none() && matches!(q.metier, Metier::Artisan | Metier::Marchand | Metier::Pretre)
                && COMMUNS.iter().position(|&m| m == q.metier).is_some_and(|k| manques[k] < 0)
        }).min_by_key(|&p| (self.personnes[p].or(), p));
        let Some(p) = v else { return };
        self.personnes[p].metier = Metier::Paysan;
        // On sait tenir une charrue bien après l'avoir empoignée.
        self.personnes[p].savoirs[Savoir::Champs as usize] -= 2000;
        let t = self.dire("prendre_la_charrue", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Pays, l, 7, format!("{} prend la charrue", tp(p)), t, &[(Role::Acteur, p)], &[e]);
    }

    /// Une maison trop pleine ne nourrit pas tout le monde : le plus loin de l'héritage part travailler de ses mains, avec les siens.
    fn cadet_sans_terre(&mut self, m: Mid) {
        if !self.active(m) || self.par_maison[m].len() <= TABLEE || !self.alea.pct(60) { return; }
        let elu = self.heritiers(m).into_iter().skip(4).rev().find(|&p| {
            let q = &self.personnes[p];
            let foyer = |x: Pid| self.disponible(x) && self.maisons[m].regent != Some(x) && self.promis(x).is_none() && !self.reserve(x) && self.senechal.is_none_or(|s| s.0 != x) && !self.lieux.iter().any(|l| l.maitre() == Some(x));
            foyer(p) && self.age(p) < 40 && q.serment.is_none() && q.conjoint.is_none_or(|c| foyer(c) && self.maisons[m].chef != Some(c) && !self.heritiers(m).iter().take(4).any(|&h| h == c))
        });
        let Some(p) = elu else { return };
        let (de, vers) = (self.personnes[p].lieu, self.ou_il_y_a_de_la_place());
        let mut foyer = vec![p];
        foyer.extend(self.personnes[p].conjoint);
        for x in foyer.clone() { for &c in &self.personnes[x].enfants { if self.vivant(c) && self.age(c) < 18 && self.personnes[c].maison == Some(m) && self.promis(c).is_none() && !self.a_l_ecart(c) && !foyer.contains(&c) { foyer.push(c); } } }
        // C'est l'aîné qui a tout eu : la dernière succession en est la cause.
        let causes: Vec<Eid> = self.maisons[m].chef.and_then(|c| self.dernier_evt(c, Genre::Succession)).into_iter().collect();
        let metier = if self.personnes[p].traits.armes >= 62 { Metier::Chevalier } else { self.metier_pour(p, vers, None) };
        let t = self.dire("cadet", Scene { a: Some(p), l: Some(vers), mots: &[("maison", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Fondation, de, 15, format!("{} quitte les {}", tp(p), tm(m)), t, &[(Role::Acteur, p)], &causes);
        for &x in &foyer { self.affilier(x, None); self.personnes[x].metier = metier; }
        for x in foyer { if self.personnes[x].lieu != vers { self.arriver(x, vers, e); } }
        if let Some(c) = self.maisons[m].chef { self.retenir(p, c, -16, e, "être parti sans rien".into()); }
    }

    // ---------- Les noms ----------

    /// Le nom du premier enfant de p et h vaudra pour les suivants. S'ils sont trop à porter celui du père, on en trouve un autre, et la phrase qui le dit.
    pub(super) fn nom_du_foyer(&mut self, p: Pid, h: Option<Pid>, f: Fid) -> (Fid, String) {
        if let Some(&c) = self.personnes[p].enfants.iter().find(|&&c| self.personnes[c].pere == h) { return (self.personnes[c].famille, String::new()); }
        let porte = |w: &Monde, f: Fid| w.familles[f].gens.iter().filter(|&&q| w.vivant(q)).count();
        if porte(self, f) <= (self.vivants.len() / 60).max(6) { return (f, String::new()); }
        let x = h.unwrap_or(p);
        let q = &self.personnes[x];
        let mut v: Vec<(&'static str, String)> = vec![("nom_du_pere", q.prenom.clone())];
        if let Some((d, _)) = q.venu { let n = &self.lieux[d].nom; if d != q.lieu && !n.starts_with("Les ") && !n.starts_with("La ") { v.push(("nom_du_pays", de(n))); } }
        v.extend(noms::DE_METIER[COMMUNS.iter().position(|&m| m == q.metier).unwrap_or(0)].iter().map(|n| ("nom_du_metier", n.to_string())));
        v.extend(noms::DE_TERRE[self.lieux[q.lieu].terrain as usize].iter().map(|n| ("nom_du_lieu", n.to_string())));
        v.retain(|(_, n)| self.familles.iter().position(|k| k.nom == *n).is_none_or(|k| porte(self, k) == 0 && !self.maisons.iter().any(|m| m.eteinte.is_none() && m.famille == k)));
        if v.is_empty() { return (f, String::new()); }
        let (cle, nom) = self.alea.choix(&v).clone();
        let t = self.dire(cle, Scene { a: Some(x), l: Some(self.personnes[x].lieu), mots: &[("nom", nom.clone()), ("vieux", self.familles[f].nom.clone())], ..Default::default() });
        (self.famille(&nom), format!(" {t}"))
    }
}
