//! Ce que montrent les écrans du jeu — le sac, l'étal, la bande — et ce qu'on peut y faire. L'image les dessine, et ne décide de rien.
//!
//! Repères : Ce que montrent le sac, les tiens et l'étal (`Article`, `Rayon`), et ce qu'on y fait (`Mettre`, `Jeter`, `Confier`, `Troquer`) ; l'image les dit en lignes de cases (`Vue`), comme toutes les listes d'un comptoir. Aussi : `jeu/src/ecrans.rs`.

use super::*;

/// Une chose qu'on porte, ou qu'on a dans le sac : son nom, ce qu'elle vaut, son état sur cent.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Article { pub nom: String, pub vertu: String, pub etat: i32 }
/// Une ligne de l'étal. `place` : la denrée ne manque pas ici ; `mien` : ce qu'on en porte.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rayon { pub quoi: Denree, pub achat: i64, pub vente: i64, pub place: bool, pub mien: i64 }

fn vertu(o: Objet) -> String {
    match o {
        Objet::Arme(a) => { let (min, max, allonge, repos) = a.coup(); format!("frappe {min} à {max}, {}, {}{}", match repos { ..=22 => "vite", 23..=28 => "sans se presser", _ => "lentement" }, match allonge { ..=155 => "de près", 156..=180 => "à longueur de bras", _ => "de loin" }, if a.tranche() { ", et fait saigner" } else { "" }) }
        Objet::Armure(_, a) => format!("arrête {} % d'un coup", a.vaut()),
        Objet::Jet(Jet::Arbalete) => "passe la maille, lente à tendre".into(),
        Objet::Jet(_) => "tire de loin".into(),
        Objet::Manteau => "tient chaud".into(),
    }
}

impl Bulle {
    /// Ceux qu'on peut équiper : soi, puis les siens qui sont là.
    pub fn a_equiper(&self) -> Vec<Pid> { [self.moi].into_iter().chain(self.bande.iter().copied()).filter(|&q| self.indice(q).is_some()).collect() }

    /// Ce que q porte, chose par chose : l'arme, l'armure, l'arc, le manteau.
    pub fn porte(&self, q: Pid) -> Vec<Article> {
        let Some(c) = self.corps_de(q) else { return vec![] };
        let x = &self.w.personnes[q];
        let arme = if c.arme == Arme::Poings { "mains nues".into() } else { Plume::new(&self.w).texte(&self.nom_de_l_arme(q, c.arme), false) };
        let mut v = vec![Article { nom: arme, vertu: vertu(Objet::Arme(c.arme)), etat: if c.arme == Arme::Poings { 100 } else { c.harnois.fil() } }];
        for m in Morceau::TOUS { let a = c.harnois.piece(m); if a != Armure::Rien { v.push(Article { nom: Objet::Armure(m, a).nom().into(), vertu: vertu(Objet::Armure(m, a)), etat: c.harnois.etat(m) }); } }
        if x.jet != Jet::Rien { v.push(Article { nom: format!("{}, {} flèches", x.jet.nom(), self.fleches_de(q)), vertu: vertu(Objet::Jet(x.jet)), etat: 100 }); }
        if x.manteau { v.push(Article { nom: Objet::Manteau.nom().into(), vertu: vertu(Objet::Manteau), etat: 100 }); }
        v
    }
    /// Ce qu'il y a dans le sac, dans l'ordre où `Mettre` et `Jeter` le comptent.
    pub fn dans_le_sac(&self) -> Vec<Article> { self.sac.iter().map(|t| Article { nom: t.quoi.nom().into(), vertu: vertu(t.quoi), etat: t.etat }).collect() }
    /// La tâche de l'un des nôtres.
    pub fn tache_de(&self, q: Pid) -> Option<Emploi> { self.maisonnee.emplois.get(&q).copied() }

    /// L'étal devant nous, s'il y en a un.
    pub fn etal(&self) -> Option<Vec<Rayon>> {
        if !self.comptoir.as_ref()?.marche { return None; }
        let l = self.lieu;
        Some(Denree::TOUTES.into_iter().map(|d| Rayon { quoi: d, achat: self.cours(l, d) + 1, vente: self.cours(l, d), place: self.en_vente(d), mien: self.commerce.cargaison.get(&d).copied().unwrap_or(0) }).collect())
    }

    // ---------- Ce qu'on y fait ----------

    /// Met la chose n du sac sur q, qu'elle vaille mieux ou non : c'est nous qui choisissons. Ce qu'il portait va dans le sac.
    pub(super) fn mettre(&mut self, n: usize, q: Pid) {
        if self.a_terre(self.moi) { return; }
        let Some(i) = self.indice(q).filter(|&i| self.a_equiper().contains(&q) && self.tranquille(i)) else { return };
        let Some(&t) = self.sac.get(n) else { return };
        let vieux = match t.quoi {
            Objet::Manteau if self.w.personnes[q].manteau => return self.noter("Un manteau suffit.".into()),
            Objet::Manteau => { self.w.personnes[q].manteau = true; None }
            Objet::Jet(j) => Some(EnSac { quoi: Objet::Jet(self.prendre_un_jet(q, j)), etat: 100 }),
            Objet::Arme(a) => { let c = &mut self.corps[i]; let v = EnSac { quoi: Objet::Arme(c.arme), etat: c.harnois.fil }; (c.arme, c.harnois.fil) = (a, t.etat); Some(v) }
            Objet::Armure(m, a) => { let (b, etat) = self.corps[i].harnois.mettre(m, a, t.etat); Some(EnSac { quoi: Objet::Armure(m, b), etat }) }
        };
        self.sac.remove(n);
        // À la même place : on compare en allant et venant.
        if let Some(v) = vieux.filter(|v| v.quoi.prix() > 0) { self.sac.insert(n, v); }
        self.noter(if q == self.moi { format!("Tu portes maintenant : {}.", t.quoi.nom()) } else { format!("{} porte maintenant : {}.", self.w.nom(q), t.quoi.nom()) });
    }
    pub(super) fn jeter(&mut self, n: usize) {
        if n >= self.sac.len() { return; }
        let t = self.sac.remove(n);
        self.noter(format!("Tu laisses derrière toi : {}.", t.quoi.nom()));
    }
    /// Dire à l'un des nôtres ce qu'il a à faire, sans aller le trouver.
    pub(super) fn confier(&mut self, q: Pid, e: Option<Emploi>) {
        if self.tache_de(q) != e { self.organiser(Offre::Confier(q, e)); }
    }
    /// Un ballot de plus, ou un de moins, sans quitter l'étal des yeux.
    pub(super) fn troquer(&mut self, d: Denree, achete: bool) {
        let Some(x) = self.etal().and_then(|v| v.into_iter().find(|x| x.quoi == d)) else { return };
        let (moi, l) = (self.moi, self.lieu);
        if achete {
            if !x.place { return self.noter("Il n'y en a plus à vendre ici, à aucun prix.".into()); }
            if self.w.personnes[moi].or() < x.achat { return self.noter(format!("Il te faudrait {}.", pieces(x.achat))); }
            self.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), x.achat);
            self.commercer(Offre::Charger(d), x.achat);
        } else if x.mien > 0 { self.commercer(Offre::Ceder(d), 0); }
        self.tenir_marche(false);
    }
}
