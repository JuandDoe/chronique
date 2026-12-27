//! La matière vue de près : ce que la forge et l'atelier ont vraiment, et la route qu'on coupe. Les règles sont dans `sim/matiere.rs`.

use super::*;
use crate::sim::matiere::BALLOT;

impl Objet {
    /// De quoi il est fait, et combien il en faut, en dixièmes de ballot.
    fn etoffe(self) -> Option<(Denree, i64)> {
        match self {
            Objet::Arme(Arme::Couteau) => Some((Denree::Fer, 5)),
            Objet::Arme(Arme::Marteau) | Objet::Jet(Jet::Arbalete) => Some((Denree::Fer, 10)),
            Objet::Arme(Arme::Epee) => Some((Denree::Fer, 20)),
            Objet::Armure(m, a) if a != Armure::Rien => Some((if a == Armure::Mailles { Denree::Fer } else { Denree::Fourrures }, m.matiere(a))),
            Objet::Manteau => Some((Denree::Fourrures, 10)),
            _ => None,
        }
    }
}

impl Bulle {
    /// Ce qu'on en demande ici : le travail ne change pas de prix, la matière si.
    pub(super) fn prix_ici(&self, o: Objet) -> i64 {
        // Un étranger paie selon l'accueil qu'on fait aux étrangers, tant qu'il n'a pas de toit ici.
        let accueil = if self.w.etranger(self.moi) && self.foyer.as_ref().is_none_or(|f| f.lieu != self.lieu) { 100 - 15 * self.w.coutume(self.lieu, Usance::Etranger) as i64 } else { 100 };
        let Some((d, _)) = o.etoffe() else { return (o.prix() * accueil / 100).max(1) };
        (o.prix() * (50 + self.cours(self.lieu, d) * 50 / d.base()) / 100 * accueil / 100).max(1)
    }
    /// Y a-t-il de quoi en faire un ? Un hameau se débrouille avec ce qui passe.
    pub(super) fn en_reste_t_il(&self, o: Objet) -> bool { o.etoffe().is_none_or(|(d, n)| self.w.lieux[self.lieu].hameau.is_some() || self.w.lieux[self.lieu].matiere.reserves[d as usize] >= n) }
    pub(super) fn entamer(&mut self, o: Objet) { if let Some((d, n)) = o.etoffe() { let r = self.w.lieux[self.lieu].matiere.reserves[d as usize]; self.w.puiser(self.lieu, d, n.min(r)); } }
    /// Une vieille lame se refond, à moitié.
    pub(super) fn refondre(&mut self, o: Objet) { if let Some((d, n)) = o.etoffe() { self.w.remiser(self.lieu, d, n / 2); } }

    /// Ce qui manque ici, ce qu'on en dit, et à la taverne, comment on vit.
    pub(super) fn parler_du_manque(&self, usage: Usage) -> String {
        let quoi: &[Denree] = match usage { Usage::Forge => &[Denree::Fer], Usage::Atelier => &[Denree::Fourrures, Denree::Drap], Usage::Taverne => &[Denree::Sel], _ => return String::new() };
        let pl = Plume::new(&self.w);
        let us: Vec<&str> = Usance::TOUTES.into_iter().map(|u| (u, self.w.coutume(self.lieu, u))).filter(|x| x.1 != 0).map(|(u, c)| u.dit(c)).collect();
        let usages = if usage == Usage::Taverne && !us.is_empty() { format!("Ici, {}.", us.join(" ; ")) } else { String::new() };
        let manque = quoi.iter().filter_map(|&d| self.w.penurie(self.lieu, d).map(|e| (d, e))).map(|(d, e)| {
            let cause = self.w.evts[e].causes.first().map_or(String::new(), |&c| format!(" On dit que tout vient de là : {}.", pl.titre(c)));
            format!("Plus {} depuis l'an {}.{cause}", match d { Denree::Fourrures => "de fourrures".into(), d => format!("de {}", d.nom()) }, an(self.w.evts[e].date))
        }).collect::<Vec<_>>().join(" ");
        [usages, manque].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    }

    // ---------- Couper une route ----------

    pub(super) fn choix_du_barrage(&self) -> Vec<(String, i64, Offre)> {
        match self.w.barrage.as_ref().filter(|k| k.par == self.moi) {
            Some(k) => {
                let n: i64 = k.pris.iter().map(|n| n / BALLOT).sum();
                let mut v = vec![("laisser repasser les charrettes".to_string(), 0, Offre::Debarrer)];
                if n > 0 { v.insert(0, (format!("prendre ce que vous avez arrêté : {n} ballot{}", if n > 1 { "s" } else { "" }), 0, Offre::Prelever)); }
                v
            }
            None if self.bande.is_empty() || self.w.barrage.is_some() => vec![],
            None => vec![("arrêter toutes les charrettes de cette route, et garder ce qu'elles portent".into(), 0, Offre::Barrer)],
        }
    }

    pub(super) fn tenir_la_route(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Barrer => {
                let Some((a, b)) = self.route else { return };
                self.w.barrer_la_route(moi, a, b);
                self.noter("Un tronc en travers, des pierres derrière, et le bruit que vous êtes là. Ce qui passait ici va manquer quelque part.".into());
            }
            Offre::Debarrer => { self.w.barrage = None; self.noter("Vous roulez le tronc dans le fossé.".into()); }
            Offre::Prelever => {
                let mut place = self.portage() - self.commerce.charge();
                let Some(k) = self.w.barrage.as_mut() else { return };
                let mut n = 0;
                for d in Denree::MATIERES { while place > 0 && k.pris[d as usize] >= BALLOT { k.pris[d as usize] -= BALLOT; *self.commerce.cargaison.entry(d).or_insert(0) += 1; place -= 1; n += 1; } }
                self.noter(match n { 0 => "Vous ne pouvez rien porter de plus.".into(), 1 => "Un ballot de plus sur ton dos.".into(), n => format!("Vous chargez {n} ballots. Quelqu'un les attendait.") });
            }
            _ => {}
        }
    }
}
