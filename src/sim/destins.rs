//! Les vies déjà commencées, avec leurs dettes, leurs morts et leurs ennemis : celles qu'on peut reprendre au lieu d'arriver en inconnu.
//! La bulle les fait jouer dans `bulle/destins.rs` ; la chronique leur consacre une page.

use super::*;

/// Ce qui pèse sur quelqu'un au moment où on le rencontre.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Destin { Forcat, Ruine, Endette, Mage, Deserteur, Orphelin, Traque }

impl Destin {
    pub const TOUS: [Destin; 7] = [Destin::Forcat, Destin::Ruine, Destin::Endette, Destin::Mage, Destin::Deserteur, Destin::Orphelin, Destin::Traque];
    /// Le mot qu'on tape pour le choisir.
    pub fn cle(self) -> &'static str { match self { Destin::Forcat => "forcat", Destin::Ruine => "ruine", Destin::Endette => "veuf", Destin::Mage => "mage", Destin::Deserteur => "deserteur", Destin::Orphelin => "orphelin", Destin::Traque => "traque" } }
    pub fn nom(self, femme: bool) -> &'static str {
        match self {
            Destin::Forcat => if femme { "La forçate" } else { "Le forçat" }, Destin::Ruine => if femme { "L'héritière ruinée" } else { "L'héritier ruiné" }, Destin::Endette => if femme { "La veuve endettée" } else { "Le veuf endetté" },
            Destin::Mage => if femme { "La mage cachée" } else { "Le mage caché" }, Destin::Deserteur => if femme { "La déserteuse" } else { "Le déserteur" }, Destin::Orphelin => if femme { "La fille du mort" } else { "Le fils du mort" },
            Destin::Traque => if femme { "La traquée" } else { "Le traqué" },
        }
    }
}

/// Une vie qui attend quelqu'un. `evt` : d'où vient ce qui pèse dessus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sort { pub destin: Destin, pub qui: Pid, pub evt: Option<Eid> }

impl Monde {
    /// Rien n'engage p ailleurs qu'au village, ou au fond d'une mine : on peut reprendre sa vie.
    pub fn vie_libre(&self, p: Pid) -> bool {
        self.vivant(p) && self.adulte(p) && !self.joue(p) && !self.suite.contains(&p) && (!self.a_l_ecart(p) || self.captif(p).is_some_and(|k| k.mine)) && self.masque_de(p).is_none() && self.compagnie_de(p).is_none()
            && self.contrat_de(p).is_none() && self.guilde_de(p).is_none() && !self.est_garde(p) && !self.malade(p) && self.personnes[p].otage.is_none() && self.senechal.is_none_or(|s| s.0 != p) && !self.pelerins.iter().any(|k| k.qui == p)
            && !self.menestrels.contains(&p) && !self.asiles.iter().any(|a| a.qui == p) && !self.audiences.iter().any(|a| a.accuse == p) && self.friches.iter().all(|f| f.mage != p)
    }

    /// Une vie par destin, la plus chargée de chaque sorte, s'il s'en trouve une.
    pub fn sorts(&self) -> Vec<Sort> { Destin::TOUS.into_iter().filter_map(|d| self.sort(d)).collect() }
    pub fn sort(&self, destin: Destin) -> Option<Sort> {
        // Le poids de ce qu'on porte, et d'où cela vient.
        let pese = |p: Pid| -> Option<(i32, Option<Eid>)> {
            let q = &self.personnes[p];
            let commun = q.maison.is_none() && self.age(p) < 58;
            match destin {
                Destin::Forcat => self.captif(p).filter(|k| k.mine && commun).map(|k| (k.mois, Some(k.evt))),
                Destin::Ruine => q.maison.filter(|&m| self.active(m) && self.maisons[m].chef == Some(p) && self.maisons[m].regent.is_none() && m != self.trone && self.age(p) < 50 && self.maisons[m].or() < 40)
                    .map(|m| (100 - self.maisons[m].or() as i32 + 25 * self.en_guerre(m) as i32, self.maisons[m].evts.iter().rev().copied().find(|&e| matches!(self.evts[e].genre, Genre::Guerre | Genre::Bataille | Genre::Dette | Genre::Succession | Genre::Revolte)))),
                Destin::Endette => { let d: i64 = self.dettes_de(p).iter().map(|d| d.du).sum(); (commun && d > 0 && q.conjoint.is_none() && q.unions.iter().any(|&c| !self.vivant(c))).then(|| (d as i32, self.dettes_de(p).first().map(|d| d.evt))) }
                Destin::Mage => (commun && q.don == Don::Cache && self.age(p) < 45).then(|| (q.usure + 100 - q.raison, q.evts.iter().rev().copied().find(|&e| matches!(self.evts[e].genre, Genre::Eveil | Genre::Magie) && self.evts[e].acteurs.first() == Some(&(Role::Acteur, p))))),
                Destin::Deserteur => { let e = q.evts.iter().rev().copied().find(|&e| self.fuite(e, p))?; commun.then(|| (self.evts[e].date - self.date, Some(e))) }
                Destin::Orphelin => {
                    // Un père ou une mère tués, et l'assassin vit encore.
                    let e = [q.pere, q.mere].into_iter().flatten().filter_map(|v| self.personnes[v].evt_mort.filter(|&e| self.evts[e].genre == Genre::Meurtre && self.evts[e].acteurs.iter().any(|a| a.0 == Role::Acteur && a.1 != p && a.1 != v && self.vivant(a.1)))).max()?;
                    (commun && self.age(p) < 40).then(|| (self.evts[e].date - self.date, Some(e)))
                }
                Destin::Traque => self.cherche(p).filter(|k| commun && self.vivant(k.qui)).map(|k| (k.retours as i32 * 10 + self.evts[k.evt].poids, Some(k.evt))),
            }
        };
        self.vivants.iter().copied().filter(|&p| self.vie_libre(p)).filter_map(|p| pese(p).map(|(n, e)| (n, std::cmp::Reverse(p), e))).max().map(|(_, std::cmp::Reverse(qui), evt)| Sort { destin, qui, evt })
    }
    /// p a-t-il lâché sa ligne, ce jour-là ?
    fn fuite(&self, e: Eid, p: Pid) -> bool {
        let v = &self.evts[e];
        v.genre == Genre::Trahison && v.acteurs.first() == Some(&(Role::Acteur, p)) && v.causes.iter().any(|&c| self.evts[c].genre == Genre::Bataille) && self.personnes[p].actes.iter().any(|a| a.0 == Renom::Lache && a.2 == e)
    }

    /// Deux phrases, avec leurs jetons : qui c'est, et ce qui l'attend.
    pub fn conter(&self, s: Sort) -> String {
        let (p, q) = (s.qui, &self.personnes[s.qui]);
        let (e, l) = (self.e(p), q.lieu);
        let ans = self.age(p);
        match s.destin {
            Destin::Forcat => { let k = self.captif(p); let mois = k.map_or(0, |k| k.mois);
                format!("{ans} ans, un fer à la cheville, au fond de la mine {}. Encore {mois} mois.", dl(k.map_or(l, |k| k.lieu))) }
            Destin::Ruine => { let m = q.maison.unwrap_or(0);
                format!("{ans} ans, à la tête de la maison {}. {} dans le coffre, et des gens qui attendent leur solde.", tm(m), match self.maisons[m].or() { 0 => "Pas une pièce".into(), 1 => "Une pièce".into(), n => format!("{n} pièces") }) }
            Destin::Endette => { let d = self.dettes_de(p); let n: i64 = d.iter().map(|d| d.du).sum(); let a = d.first().map_or(p, |d| d.a.qui);
                format!("{ans} ans, {}, seul{e} {}. {} à rendre à {}.", if e.is_empty() { "veuf" } else { "veuve" }, al(l), if n > 1 { format!("{n} pièces") } else { "Une pièce".into() }, tp(a)) }
            Destin::Mage => format!("{ans} ans, {}. Le don, et des chandelles qui se couchent au passage. Personne ne le sait encore.", al(l)),
            Destin::Deserteur => format!("{ans} ans, {}. Ce jour-là, les autres ont tenu la ligne. Ils sont encore quelques-uns à pouvoir le raconter.", al(l)),
            Destin::Orphelin => { let v = s.evt.and_then(|e| self.evts[e].acteurs.iter().find(|a| a.0 != Role::Acteur && (q.pere == Some(a.1) || q.mere == Some(a.1)))).map_or(p, |a| a.1);
                format!("{ans} ans, {}. On a enterré {}{}, et l'assassin court toujours.", al(l), tp(v), if q.pere == Some(v) { ", le père" } else { ", la mère" }) }
            Destin::Traque => { let k = self.cherche(p).map_or(p, |k| k.qui); format!("{ans} ans, {}. Quelque part, {} s'entraîne tous les matins, et ce n'est pas pour la fête du village.", al(l), tp(k)) }
        }
    }

    /// Le joueur entre dans la vie de p, telle qu'elle est.
    pub(crate) fn reprendre_la_vie(&mut self, p: Pid) {
        self.devenir(p);
        self.captifs.retain(|k| k.qui != p);
        self.fugues.retain(|f| f.qui != p);
    }
}
