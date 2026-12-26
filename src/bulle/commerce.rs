//! Acheter ici, vendre là-bas. Aucun prix n'est inventé : il vient du terrain, de la distance, des greniers, des guerres et des pestes.

use super::*;
use std::collections::VecDeque;

/// Un sac de grain, en mesures de grenier.
const SAC_DE_GRAIN: i64 = 20;
const MULE: i64 = 30;
/// La mule marche dans nos pas, à quelques tics derrière.
const LONGE: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Denree { Grain, Sel, Fer, Drap, Fourrures }

impl Denree {
    pub const TOUTES: [Denree; 5] = [Denree::Grain, Denree::Sel, Denree::Fer, Denree::Drap, Denree::Fourrures];
    pub fn nom(self) -> &'static str { match self { Denree::Grain => "grain", Denree::Sel => "sel", Denree::Fer => "fer", Denree::Drap => "drap", Denree::Fourrures => "fourrures" } }
    fn du(self) -> &'static str { match self { Denree::Fourrures => "des", _ => "du" } }
    fn base(self) -> i64 { match self { Denree::Grain => 4, Denree::Sel => 7, Denree::Fer => 10, Denree::Drap => 12, Denree::Fourrures => 14 } }
    pub(super) fn de(t: Terrain) -> Denree { Denree::TOUTES.into_iter().find(|d| d.pays() == t).unwrap_or(Denree::Grain) }
    /// Là où on le trouve.
    fn pays(self) -> Terrain { match self { Denree::Grain => Terrain::Plaine, Denree::Sel => Terrain::Cote, Denree::Fer => Terrain::Montagne, Denree::Drap => Terrain::Vallee, Denree::Fourrures => Terrain::Foret } }
}

/// Ce qu'on transporte, et ce que nos ventes ont fait aux prix.
#[derive(Clone, Debug, Default)]
pub struct Commerce {
    pub cargaison: BTreeMap<Denree, i64>,
    pub mule: bool,
    trace: VecDeque<(i32, i32)>,
    /// Ce qu'on a vendu, moins ce qu'on a acheté, il y a peu.
    cours: BTreeMap<(Lid, Denree), i64>,
    /// Les villages nourris cette année.
    nourris: BTreeMap<Lid, Date>,
}

impl Commerce {
    pub fn charge(&self) -> i64 { self.cargaison.values().sum() }
    /// Où dessiner la mule.
    pub fn ou_est_la_mule(&self) -> Option<(i32, i32)> { self.trace.front().copied().filter(|_| self.mule) }
    pub(super) fn perdre(&mut self) { self.cargaison.clear(); self.mule = false; }
}

impl Bulle {
    /// Sur le dos : quatre ballots chacun, ou presque. Une mule en porte douze.
    pub fn portage(&self) -> i64 { 4 + 3 * self.bande.len() as i64 + if self.commerce.mule { 12 } else { 0 } }

    /// Ce que vaut un ballot ici, aujourd'hui.
    pub fn cours(&self, l: Lid, d: Denree) -> i64 {
        let w = &self.w;
        let x = &w.lieux[l];
        let recent = |g: Genre, mois: i32| x.malheur.is_some_and(|e| w.evts[e].genre == g && w.date - w.evts[e].date < mois);
        let mut p = if d == Denree::Grain {
            // Les greniers décident.
            let plein = x.grenier * 100 / x.peuple.max(1);
            let p = (8 - plein.clamp(0, 100) * 6 / 100).max(2);
            if recent(Genre::Famine, 12) { p + 4 } else { p }
        } else {
            let loin = w.lieux.iter().filter(|y| y.hameau.is_none() && y.terrain == d.pays()).map(|y| (((y.x - x.x).pow(2) + (y.y - x.y).pow(2)) as u32).isqrt() as i64).min().unwrap_or(300);
            // Les saisons et les modes : chaque lieu, chaque année, un peu autrement.
            let mode = ((w.date / 12) as i64 * 7 + l as i64 * 13 + d as i64 * 5) % 5 * 5 - 10;
            d.base() * (60 + (loin / 4).min(80) + mode) / 100
        };
        if d == Denree::Fer && w.en_guerre(x.proprietaire) { p += 4; }
        if d == Denree::Sel && recent(Genre::Peste, 18) { p += 4; }
        (p - self.commerce.cours.get(&(l, d)).copied().unwrap_or(0) / 3).max(1)
    }

    pub(super) fn tenir_marche(&mut self, vendre: bool) {
        let l = self.lieu;
        let (charge, place) = (self.commerce.charge(), self.portage());
        let mut mots = format!("Tu portes {charge} ballot{} sur {place}.", if charge > 1 { "s" } else { "" });
        let mut v = vec![];
        if vendre {
            for (&d, &n) in &self.commerce.cargaison { v.push((format!("vendre {} {} : {} le ballot, il t'en reste {n}", d.du(), d.nom(), pieces(self.cours(l, d))), 0, Offre::Ceder(d))); }
            v.push(("voir ce qui s'achète".into(), 0, Offre::Marche(false)));
        } else {
            for d in Denree::TOUTES { v.push((format!("acheter {} {}", d.du(), d.nom()), self.cours(l, d) + 1, Offre::Charger(d))); }
            if !self.commerce.mule { v.push(("acheter une mule, qui porte douze ballots".into(), MULE, Offre::Mule)); }
            if charge > 0 { v.push(("vendre ce que tu portes".into(), 0, Offre::Marche(true))); }
            // Un bruit de marché, toujours vrai le jour où on le dit.
            let bruit = self.plan.sorties.iter().map(|s| s.0).flat_map(|m| Denree::TOUTES.map(|d| (self.cours(m, d) - self.cours(l, d) - 1, m, d))).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 3);
            if let Some((_, m, d)) = bruit { mots += &Plume::new(&self.w).texte(&format!(" On dit que {} {} manque{} {}.", if d == Denree::Fourrures { "les" } else { "le" }, d.nom(), if d == Denree::Fourrures { "nt" } else { "" }, crate::sim::al(m)), false); }
        }
        let t = format!("Le marché {}", de(&self.w.lieux[l].nom));
        self.proposer(t, mots, v);
    }

    /// Le prix d'un achat est déjà dans la caisse du village.
    pub(super) fn commercer(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Marche(vendre) => self.tenir_marche(vendre),
            Offre::Charger(d) => {
                let refus = if self.commerce.charge() >= self.portage() { Some("Tu ne peux rien porter de plus.") } else if d == Denree::Grain && self.w.lieux[l].grenier < SAC_DE_GRAIN { Some("Il n'y a plus de grain à vendre ici, à aucun prix.") } else { None };
                if let Some(t) = refus { self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), prix); self.noter(t.into()); return self.tenir_marche(false); }
                if d == Denree::Grain { self.w.lieux[l].grenier -= SAC_DE_GRAIN; }
                *self.commerce.cargaison.entry(d).or_insert(0) += 1;
                *self.commerce.cours.entry((l, d)).or_insert(0) -= 1;
                self.tenir_marche(false);
            }
            Offre::Ceder(d) => {
                let p = self.cours(l, d);
                // Quand le village est à sec, l'intendant du seigneur achète.
                let m = self.w.lieux[l].proprietaire;
                let bourse = if self.w.lieux[l].or >= p + 5 { Bourse::Lieu(l) } else if self.w.lieux[l].hameau.is_none() && self.w.maisons[m].or >= p + 20 { Bourse::Maison(m) } else { self.noter("Plus personne ici n'a de quoi payer.".into()); self.comptoir = None; return; };
                let n = self.commerce.cargaison.get_mut(&d).map_or(0, |n| { *n -= 1; *n });
                if n <= 0 { self.commerce.cargaison.remove(&d); }
                self.w.payer(bourse, Bourse::Personne(moi), p);
                *self.commerce.cours.entry((l, d)).or_insert(0) += 1;
                if d == Denree::Grain {
                    let x = &self.w.lieux[l];
                    let faim = x.grenier * 4 < x.peuple || x.malheur.is_some_and(|e| self.w.evts[e].genre == Genre::Famine && self.w.date - self.w.evts[e].date < 12);
                    self.w.lieux[l].grenier += SAC_DE_GRAIN;
                    // Trois sacs dans l'année à un village qui a faim, et l'on s'en souvient.
                    let vendus = self.commerce.cours[&(l, d)];
                    if faim && vendus >= 3 && self.commerce.nourris.get(&l).is_none_or(|&t| self.w.date - t >= 12) {
                        self.commerce.nourris.insert(l, self.w.date);
                        self.w.nourrir(moi, l);
                        self.noter("On décharge tes sacs en silence. Une vieille t'embrasse la main.".into());
                    }
                }
                if self.commerce.cargaison.is_empty() { self.comptoir = None; } else { self.tenir_marche(true); }
            }
            Offre::Mule => { self.commerce.mule = true; self.noter("Elle mord, dit le vendeur. Mais elle marche.".into()); }
            _ => {}
        }
    }

    /// Chaque mois, les prix oublient un peu ce qu'on a vendu.
    pub(super) fn oublier_les_cours(&mut self) {
        self.commerce.cours.retain(|_, n| { *n = *n * 2 / 3; *n != 0 });
    }

    pub(super) fn mener_la_mule(&mut self) {
        if !self.commerce.mule { return; }
        let Some(i) = self.indice(self.moi) else { return };
        let ici = self.ou(i);
        let t = &mut self.commerce.trace;
        if t.back().is_some_and(|b| (b.0 - ici.0).abs() + (b.1 - ici.1).abs() > 5 * CASE) { t.clear(); }
        if t.back() != Some(&ici) { t.push_back(ici); }
        while t.len() > LONGE { t.pop_front(); }
    }

    /// a met la main sur ce qu'on transporte. Rend ce qu'il a pris, en toutes lettres.
    pub(super) fn piller_la_cargaison(&mut self) -> Option<String> {
        if self.commerce.cargaison.is_empty() { return None; }
        let n = self.commerce.charge();
        self.commerce.cargaison.clear();
        Some(format!("tes {n} ballot{}", if n > 1 { "s" } else { "" }).replace("tes 1 ballot", "ton ballot"))
    }
}
