//! Ce qu'on a sur le dos, pièce par pièce, et ce qu'il en reste. Un coup abîme ce qu'il touche, une lame s'émousse, et tout se répare avec du fer, du cuir et du temps. Ce que la chronique en fait est dans `sim/forge.rs`.
//!
//! Repères : Ce qu'on porte : dans la bulle, quatre pièces (`Harnois`, `Morceau`) et le fil de l'arme, qui s'usent (`encaisser()`, `emousser()`) et se réparent ; dans la chronique, une `Cotte` par combattant et les
//! commandes en cours (`Facon`). Minerai et charbon du joueur : `Commerce`. Aussi : `src/sim/forge.rs`.

use super::*;
use crate::sim::forge::REFONTE;

/// Où se porte une pièce d'armure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Morceau { Tete, Torse, Bras, Jambes }

impl Morceau {
    pub const TOUS: [Morceau; 4] = [Morceau::Torse, Morceau::Tete, Morceau::Bras, Morceau::Jambes];
    fn sur(m: Membre) -> Morceau { match m { Membre::Tete => Morceau::Tete, Membre::Torse => Morceau::Torse, Membre::BrasG | Membre::BrasD => Morceau::Bras, _ => Morceau::Jambes } }
    /// La part du corps qu'il couvre, et celle du prix, sur cent.
    fn part(self) -> i32 { match self { Morceau::Torse => 50, Morceau::Jambes => 18, _ => 16 } }
    pub(super) fn nom(self, a: Armure) -> &'static str {
        match (self, a) {
            (_, Armure::Rien) => "rien",
            (Morceau::Torse, Armure::Cuir) => "gilet de cuir", (Morceau::Torse, _) => "cotte de mailles", (Morceau::Tete, Armure::Cuir) => "bonnet de cuir", (Morceau::Tete, _) => "casque",
            (Morceau::Bras, Armure::Cuir) => "manches de cuir", (Morceau::Bras, _) => "brassards de fer", (Morceau::Jambes, Armure::Cuir) => "guêtres de cuir", (Morceau::Jambes, _) => "jambières de fer",
        }
    }
    /// « Ton casque », « ta cotte », « tes brassards ».
    fn ton(self, a: Armure) -> &'static str { match self { Morceau::Bras | Morceau::Jambes => "tes", Morceau::Torse if a == Armure::Mailles => "ta", _ => "ton" } }
    pub(super) fn prix(self, a: Armure) -> i64 { match a { Armure::Rien => 0, Armure::Cuir => 24 * self.part() as i64 / 100, Armure::Mailles => 80 * self.part() as i64 / 100 } }
    /// Le fer ou le cuir qu'il y faut, en dixièmes de ballot.
    pub(super) fn matiere(self, a: Armure) -> i64 { match a { Armure::Rien => 0, Armure::Cuir => 16 * self.part() as i64 / 100, Armure::Mailles => 40 * self.part() as i64 / 100 } }
}

/// Une armure entière. `etat` : ce qui reste de chaque pièce, sur cent. `fil` : celui de l'arme.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Harnois { quoi: [Armure; 4], etat: [i32; 4], pub(super) fil: i32 }

impl Harnois {
    /// Tout de la même matière, et neuf.
    pub fn plein(a: Armure) -> Harnois { Harnois { quoi: [a; 4], etat: [100; 4], fil: 100 } }
    /// Le même, déjà bien servi.
    pub fn use_(a: Armure, etat: i32) -> Harnois { Harnois { quoi: [a; 4], etat: [etat; 4], fil: etat } }
    pub fn piece(&self, m: Morceau) -> Armure { self.quoi[m as usize] }
    /// Ce qui reste d'une pièce, sur cent.
    pub fn etat(&self, m: Morceau) -> i32 { self.etat[m as usize] }
    pub fn fil(&self) -> i32 { self.fil }
    pub(super) fn mettre(&mut self, m: Morceau, a: Armure, etat: i32) -> (Armure, i32) { (std::mem::replace(&mut self.quoi[m as usize], a), std::mem::replace(&mut self.etat[m as usize], etat)) }
    /// Remplace ce qui vaut moins que cela, pièce par pièce.
    pub(super) fn au_moins(&mut self, a: Armure) { for m in Morceau::TOUS { if self.piece(m).vaut() < a.vaut() { self.mettre(m, a, 100); } } }
    /// Ce que cela pèse et protège, sur cent, tout compris.
    pub(super) fn poids(&self) -> i32 { Morceau::TOUS.iter().map(|&m| self.piece(m).vaut() * m.part()).sum::<i32>() / 100 }
    /// Une pièce fatiguée protège encore, mais moins.
    fn couvre(a: Armure, etat: i32) -> i32 { a.vaut() * (40 + etat * 6 / 10) / 100 }
    pub(super) fn gagnerait(&self, m: Morceau, a: Armure, etat: i32) -> bool { Harnois::couvre(a, etat) > Harnois::couvre(self.piece(m), self.etat(m)) }
    /// Ce qui se voit d'abord : l'état de la pire pièce.
    fn pire(&self) -> i32 { Morceau::TOUS.iter().filter(|&&m| self.piece(m) != Armure::Rien).map(|&m| self.etat(m)).min().unwrap_or(100) }
}

/// Un objet dans le sac, et ce qu'il en reste.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EnSac { pub quoi: Objet, pub etat: i32 }

fn mine(etat: i32) -> &'static str { match etat { 70.. => "", 40..=69 => ", usé", _ => ", presque en morceaux" } }

impl Bulle {
    /// Ce que p porte quand on le voit pour la première fois. Ceux qui vont à la guerre ont l'armure que leur connaît la chronique.
    pub(super) fn harnois_de(&self, p: Pid) -> Harnois {
        let mut h = Harnois::plein(Armure::Rien);
        let q = &self.w.personnes[p];
        let (torse, reste) = match q.metier { Metier::Chevalier => (Armure::Mailles, Armure::Cuir), Metier::Noble => (Armure::Cuir, Armure::Rien), _ => return h };
        let cotte = self.w.cotte_de(p);
        let etat = cotte.map_or(80, |c| c.etat.max(15));
        for m in Morceau::TOUS { h.mettre(m, if m == Morceau::Torse { torse } else { reste }, etat); }
        if q.metier == Metier::Chevalier { h.mettre(Morceau::Tete, Armure::Mailles, etat); }
        if cotte.is_some_and(|c| c.mailles) { h.au_moins(Armure::Mailles); for m in Morceau::TOUS { h.etat[m as usize] = etat; } }
        h.fil = self.w.relique_de(p, Chose::Lame).map_or(etat.max(50), |r| self.w.reliques[r].etat.max(20));
        h
    }

    /// Le coup tombe sur une pièce, ou à côté. Rend ce qui passe ; la pièce, elle, garde la marque.
    pub(super) fn encaisser(&mut self, j: usize, m: Membre, n: i32, perce: bool) -> i32 {
        let k = Morceau::sur(m);
        let h = &mut self.corps[j].harnois;
        let a = h.piece(k);
        if a == Armure::Rien { return n.max(1); }
        // Un carreau passe la maille à moitié comme si elle n'était pas là.
        let couvre = Harnois::couvre(a, h.etat(k)) / if perce { 2 } else { 1 };
        h.etat[k as usize] -= if a == Armure::Cuir { 3 + n / 6 } else { 2 + n / 9 };
        if h.etat(k) <= 0 {
            h.mettre(k, Armure::Rien, 100);
            let q = self.corps[j].qui;
            if q == self.moi { self.noter(format!("{} {} n'en {} plus. Tu l'entends tomber.", majuscule(k.ton(a)), k.nom(a), if k.ton(a) == "tes" { "peuvent" } else { "peut" }).replace("Tu l'entends", if k.ton(a) == "tes" { "Tu les entends" } else { "Tu l'entends" })); }
            else if self.bande.contains(&q) { let t = format!("{} perd son armure : {}.", self.w.nom(q), k.nom(a)); self.noter(t); }
        }
        (n * (100 - couvre) / 100).max(1)
    }

    /// Ce que le fil perdu enlève à une lame.
    pub(super) fn mord(&self, i: usize, arme: Arme) -> i32 { if arme.tranche() { 65 + self.corps[i].harnois.fil * 35 / 100 } else { 100 } }

    /// Frapper use l'arme, et frapper du fer l'use deux fois. Une lame à bout se rompt.
    pub(super) fn emousser(&mut self, i: usize, j: usize, m: Membre, arme: Arme) {
        if arme == Arme::Poings { return; }
        let fer = self.corps[j].harnois.piece(Morceau::sur(m)) == Armure::Mailles;
        if !arme.tranche() && !fer { return; }
        let (p, q) = (self.corps[i].qui, self.corps[j].qui);
        self.corps[i].harnois.fil -= 1 + fer as i32;
        let fil = self.corps[i].harnois.fil;
        let nommee = self.w.relique_de(p, Chose::Lame).filter(|&r| arme == Arme::Epee && self.w.reliques[r].brisee.is_none());
        if let Some(r) = nommee { self.w.reliques[r].etat = fil.max(1); }
        if fil > 0 { if fil == 25 && p == self.moi { self.noter(format!("{} accroche. Une encoche, puis deux.", if arme == Arme::Epee { "Ta lame" } else { "Ton arme" })); } return; }
        let nom = nommee.map(|r| self.w.nom_de_relique(r));
        match (nommee, self.querelle(p, q).map(|k| self.querelles[k].evt)) {
            (Some(r), Some(e)) => { self.w.briser(r, p, self.lieu, e); }
            (Some(_), None) => { self.corps[i].harnois.fil = 1; return; }
            _ => {}
        }
        (self.corps[i].arme, self.corps[i].harnois.fil) = (Arme::Poings, 100);
        if p == self.moi { self.noter(match nom { Some(n) => format!("{} se rompt net. Il te reste la garde, et le nom.", majuscule(&n)), None => format!("Ton arme se casse ({}). Il te reste un manche.", arme.nom()) }); }
        else if self.en_vue(p) { let t = format!("L'arme {} se casse.", de(&self.w.nom(p))); self.noter(t); }
    }
    fn en_vue(&self, p: Pid) -> bool { let (x, y) = self.ou(self.indice(self.moi).unwrap_or(0)); self.indice(p).is_some_and(|i| self.ecart(i, (x, y)) < 25 * CASE) }

    /// Prend o en main ou sur le dos, si cela vaut mieux que ce que porte q. Rend ce qu'il portait.
    pub(super) fn endosser(&mut self, i: usize, t: EnSac) -> Option<EnSac> {
        let c = &mut self.corps[i];
        match t.quoi {
            Objet::Arme(a) if a.vaut() > c.arme.vaut() => { let vieux = EnSac { quoi: Objet::Arme(c.arme), etat: c.harnois.fil }; (c.arme, c.harnois.fil) = (a, t.etat); Some(vieux) }
            Objet::Armure(m, a) if c.harnois.gagnerait(m, a, t.etat) => { let (b, etat) = c.harnois.mettre(m, a, t.etat); Some(EnSac { quoi: Objet::Armure(m, b), etat }) }
            _ => None,
        }
    }

    /// Ce qu'on prend sur un corps, pièce par pièce. Un habitant ne ramasse que ce qui vaut mieux que le sien.
    pub(super) fn defaire_son_armure(&mut self, a: Pid, q: Pid) -> Vec<String> {
        let mut butin = vec![];
        for m in Morceau::TOUS {
            let (Some(i), Some(j)) = (self.indice(a), self.indice(q)) else { return butin };
            let (x, etat) = (self.corps[j].harnois.piece(m), self.corps[j].harnois.etat(m));
            if x == Armure::Rien { continue; }
            let t = EnSac { quoi: Objet::Armure(m, x), etat };
            let pris = match self.endosser(i, t) { Some(v) => { if a == self.moi { self.ranger_use(v); } true } None => a == self.moi && self.ranger_use(t) };
            if pris { self.corps[j].harnois.mettre(m, Armure::Rien, 100); butin.push(format!("{}{}", m.nom(x), mine(etat))); }
        }
        butin
    }

    /// Ce que l'on voit de l'équipement de quelqu'un.
    pub(super) fn dire_le_harnois(&self, c: &Corps) -> Option<String> {
        let h = &c.harnois;
        let v: Vec<String> = Morceau::TOUS.into_iter().filter(|&m| h.piece(m) != Armure::Rien).map(|m| if h.etat(m) < 70 || c.qui == self.moi { format!("{} {}", m.nom(h.piece(m)), h.etat(m)) } else { m.nom(h.piece(m)).into() }).collect();
        (!v.is_empty()).then(|| majuscule(&v.join(", ")))
    }

    // ---------- À la forge et à l'atelier ----------

    /// Les pièces qu'on peut acheter ici : le fer à la forge, le cuir à l'atelier.
    fn pieces_a_vendre(&self, a: Armure) -> Choses {
        let Some(c) = self.corps_de(self.moi) else { return vec![] };
        Morceau::TOUS.into_iter().map(|m| (m, Objet::Armure(m, a))).filter(|&(m, o)| c.harnois.gagnerait(m, a, 100) && self.en_reste_t_il(o)).map(|(m, o)| (format!("acheter : {}", m.nom(a)), self.prix_ici(o), Offre::Acheter(o))).collect()
    }
    fn matiere_de(u: Usage) -> Armure { if u == Usage::Forge { Armure::Mailles } else { Armure::Cuir } }

    /// Ce qui manque à l'équipement des nôtres et qu'on sait refaire ici, en points.
    fn a_refaire(&self, u: Usage) -> i32 {
        let a = Bulle::matiere_de(u);
        self.les_miens().iter().filter_map(|&p| self.corps_de(p)).map(|c| Morceau::TOUS.iter().filter(|&&m| c.harnois.piece(m) == a).map(|&m| 100 - c.harnois.etat(m)).sum::<i32>() + if u == Usage::Forge && c.arme.tranche() { 100 - c.harnois.fil } else { 0 }).sum()
    }
    pub(super) fn choix_de_l_armurier(&self, u: Usage) -> Choses {
        let mut v: Choses = vec![];
        let n = self.a_refaire(u);
        let d = if u == Usage::Forge { Denree::Fer } else { Denree::Fourrures };
        let reste = self.w.lieux[self.lieu].hameau.is_some() || self.w.lieux[self.lieu].matiere.reserves[d as usize] >= (n / 40) as i64;
        if n >= 12 && reste { v.push((format!("faire remettre en état {}", if self.bande.is_empty() { "ce que tu portes" } else { "ce que vous portez" }), 1 + n as i64 / 22, Offre::Reparer(u == Usage::Forge))); }
        if u == Usage::Forge {
            if let Some(r) = self.lame_brisee().filter(|_| self.w.forgeron_de(self.lieu, crate::sim::reliques::MAITRE).is_some()) { v.push((format!("faire reforger {}", self.w.nom_de_relique(r)), REFONTE, Offre::Ressouder)); }
            if self.commerce.minerai >= 2 && self.commerce.charbon >= 1 { v.push(("fondre ton minerai avec ton charbon".into(), 0, Offre::Fondre)); }
        }
        if !self.pieces_a_vendre(Bulle::matiere_de(u)).is_empty() { v.push((format!("une armure de {}, pièce par pièce", if u == Usage::Forge { "fer" } else { "cuir" }), 0, Offre::Armures(u == Usage::Forge))); }
        v
    }
    fn lame_brisee(&self) -> Option<usize> { self.w.relique_de(self.moi, Chose::Lame).filter(|&r| self.w.reliques[r].brisee.is_some()) }

    /// Au camp, on fait ce qu'on peut : une couture, une pierre à aiguiser. Qui connaît la forge fait mieux.
    fn mieux_que_rien(&self) -> i32 { 50 + self.w.savoir(self.le_plus_habile(Savoir::Forge), Savoir::Forge) / 3 }
    pub(super) fn choix_de_rapiecer(&self) -> Option<(String, i64, Offre)> {
        let n = self.mieux_que_rien();
        let use_ = |c: &Corps| c.harnois.pire().min(if c.arme.tranche() { c.harnois.fil } else { 100 });
        self.les_miens().iter().filter_map(|&p| self.corps_de(p)).any(|c| use_(c) + 8 < n).then(|| ("recoudre, redresser, affûter".into(), 0, Offre::Rapiecer))
    }

    pub(super) fn s_equiper(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Armures(fer) => { let v = self.pieces_a_vendre(if fer { Armure::Mailles } else { Armure::Cuir }); self.proposer(if fer { "Du fer sur mesure" } else { "Du cuir sur mesure" }.into(), "On te tend chaque pièce, et l'on serre.".into(), v); }
            Offre::Reparer(fer) => {
                let u = if fer { Usage::Forge } else { Usage::Atelier };
                let (n, a) = (self.a_refaire(u), Bulle::matiere_de(u));
                if self.w.lieux[l].hameau.is_none() { self.w.puiser(l, if fer { Denree::Fer } else { Denree::Fourrures }, (n / 40) as i64); }
                if let Some(f) = self.w.forgeron_de(l, 0) { self.w.payer(Bourse::Lieu(l), Bourse::Personne(f), prix); }
                for p in self.les_miens() {
                    let Some(i) = self.indice(p) else { continue };
                    let c = &mut self.corps[i];
                    for m in Morceau::TOUS { if c.harnois.piece(m) == a { c.harnois.etat[m as usize] = 100; } }
                    if fer { c.harnois.fil = 100; if let Some(r) = self.w.relique_de(p, Chose::Lame).filter(|&r| self.w.reliques[r].brisee.is_none()) { self.w.reliques[r].etat = 100; } }
                }
                self.noter(if fer { "Le marteau, la meule, trois rivets. On te rend le tout encore chaud." } else { "Du fil ciré, une pièce de cuir plus claire que le reste. Cela tiendra." }.into());
            }
            Offre::Rapiecer => {
                if !self.s_appliquer(2) { return self.noter("Tu laisses l'aiguille dans la couture.".into()); }
                let n = self.mieux_que_rien();
                for p in self.les_miens() {
                    let Some(i) = self.indice(p) else { continue };
                    let c = &mut self.corps[i];
                    for e in c.harnois.etat.iter_mut().chain([&mut c.harnois.fil]) { *e = (*e).max(n); }
                    let fil = c.harnois.fil;
                    if let Some(r) = self.w.relique_de(p, Chose::Lame).filter(|&r| self.w.reliques[r].brisee.is_none()) { self.w.reliques[r].etat = fil; }
                }
                let q = self.le_plus_habile(Savoir::Forge);
                self.pratiquer(q, Savoir::Forge, 60);
                self.noter("Deux heures près du feu, du fil et une pierre. Ce n'est pas beau. Cela tient.".into());
            }
            Offre::Ressouder => {
                let (Some(r), Some(f)) = (self.lame_brisee(), self.w.forgeron_de(l, crate::sim::reliques::MAITRE)) else { return };
                if !self.w.refaire_la_lame(r, moi, f) { self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), prix); return self.noter("« Je veux bien. Avec quel fer ? »".into()); }
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(f), prix);
                self.ceindre_les_lames();
                if let Some(i) = self.indice(moi) { self.corps[i].harnois.fil = 100; }
                self.noter(format!("Une ligne sombre dit où cela s'était rompu. C'est encore {}.", self.w.nom_de_relique(r)));
            }
            Offre::Veine => {
                if self.commerce.charge() >= self.portage() { return self.noter("Tu ne pourrais pas en porter davantage.".into()); }
                if !self.s_appliquer(3) { return self.noter("Tu lâches la pierre avant qu'elle cède.".into()); }
                self.commerce.minerai += 1;
                self.noter("Une veine couleur de rouille. Trois heures, deux ongles, un ballot de minerai.".into());
            }
            Offre::Meule => {
                if self.commerce.charge() >= self.portage() { return self.noter("Tu ne pourrais pas en porter davantage.".into()); }
                if !self.s_appliquer(7) { return self.noter("La meule prend feu d'un coup, dès que tu tournes le dos. Il n'en reste rien.".into()); }
                self.commerce.charbon += 1;
                self.noter("Tu as bouché chaque trou avec de la terre, jusqu'à ce que la fumée devienne bleue. Un ballot de charbon.".into());
            }
            Offre::Fondre => {
                if self.commerce.minerai < 2 || self.commerce.charbon < 1 { return; }
                let q = self.le_plus_habile(Savoir::Forge);
                if !self.s_appliquer(4) { return self.noter("Le feu retombe. Il faudra tout recommencer.".into()); }
                (self.commerce.minerai, self.commerce.charbon) = (self.commerce.minerai - 2, self.commerce.charbon - 1);
                self.pratiquer(q, Savoir::Forge, 200);
                // Qui n'y connaît rien laisse la moitié du fer dans la scorie.
                if self.alea.pct((45 - self.w.savoir(q, Savoir::Forge)).max(4)) { return self.noter("Ce qui sort du four est noir, cassant, plein de trous. On ne fera rien de cela.".into()); }
                *self.commerce.cargaison.entry(Denree::Fer).or_default() += 1;
                self.noter("Le lingot est laid, et il est à toi : de la montagne au feu, personne d'autre n'y a touché.".into());
            }
            _ => {}
        }
    }
}
