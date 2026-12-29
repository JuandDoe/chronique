//! Crier un ordre : aux siens, qui tiennent un passage, passent derrière ou se replient ; à toute une ligne, quand c'est la nôtre.
//! Celui d'en face en crie aussi. Rien ne dit lequel était le bon.
//!
//! Repères : Les ordres : aux siens (`Consigne`), à une ligne (`Tactique`, `Rangs`) ; ce que choisit un meneur (`Plans`) et la défaite dont il se souvient (`Monde.revers`). À l'étroit (`a_l_etroit()`), on ne vient qu'un par un. Aussi : `src/sim/tactique.rs`, `jeu/src/fanions.rs`.

use super::mains::Cote;
use super::*;

/// Ce qu'on entend d'un cri, dans le bruit : au-delà, on ne quitte plus sa place pour l'autre.
const GARDE: i32 = 4 * CASE;
const LAISSE: i32 = 5 * CASE;
/// Une ligne ne va pas chercher l'ennemi plus loin que cela.
const PORTEE: i32 = 5 * CASE;
/// Deux lignes qui se regardent finissent par se lasser.
const PATIENCE: u64 = 25;

/// Ce qu'un compagnon a compris.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Consigne {
    /// Rester là, et n'aller chercher personne. La place, puis le passage qu'on garde ensemble.
    Tenir(Case, Case),
    /// Passer derrière celui-là avant de frapper, tant qu'il en est temps.
    Contourner(Pid, u64),
    /// Revenir près de nous, et ne se battre que là.
    Replier,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cri { Tenir(Case), Contourner(Pid), Replier, Suivre }

/// L'ordre que suit chaque ligne en ce moment, depuis quand, qui passe par le côté, et où l'on a planté les talons.
#[derive(Clone, Debug)]
pub(super) struct Rangs { pub plans: crate::sim::Plans, pub suit: [Tactique; 2], depuis: [u64; 2], ailes: Vec<Pid>, pied: [Option<Case>; 2], pub crie: bool }

impl Rangs { pub(super) fn neufs(plans: crate::sim::Plans, t: u64) -> Rangs { Rangs { suit: plans.ordres, plans, depuis: [t; 2], ailes: vec![], pied: [None; 2], crie: false } } }

fn dit(t: Tactique) -> &'static str { match t { Tactique::Charge => "foncer, tous ensemble", Tactique::Ligne => "serrer les rangs, et les attendre", Tactique::Flanc => "en envoyer un tiers par le côté", Tactique::Feinte => "reculer, puis se retourner" } }

impl Bulle {
    // ---------- L'étroit et le coude à coude ----------

    /// Une case où l'on ne passe qu'un par un : une porte, un pont, une ruelle.
    pub(super) fn a_l_etroit(&self, (x, y): Case) -> bool {
        let clos = |dx: i32, dy: i32| !self.plan.sol((x + dx, y + dy)).passe();
        self.plan.sol((x, y)).passe() && (clos(-1, 0) && clos(1, 0) || clos(0, -1) && clos(0, 1))
    }
    fn passage_pres(&self, c: Case) -> Option<Case> {
        let z = Zone { x: c.0 - 4, y: c.1 - 4, l: 9, h: 9 };
        z.cases().filter(|&k| self.a_l_etroit(k) && self.plan.dans(k).is_none_or(|b| self.acces(b))).min_by_key(|&k| (carre(k, c), k))
    }
    /// Quelqu'un de sa ligne tient l'épaule contre la sienne.
    pub(super) fn serre_les_rangs(&self, j: usize) -> bool {
        let q = self.corps[j].qui;
        let Some(k) = self.en_ligne(q).filter(|&k| self.rangs.as_ref().is_some_and(|r| r.suit[k] == Tactique::Ligne)) else { return false };
        let ici = self.ou(j);
        self.corps.iter().enumerate().any(|(n, c)| n != j && c.sante.sonne == 0 && self.ecart(n, ici) <= 250 && self.en_ligne(c.qui) == Some(k))
    }
    /// D'où vient vraiment le coup : dans une porte ou dans un rang, on n'est pas pris de côté.
    pub(super) fn abrite(&self, j: usize, c: Cote) -> Cote { if c == Cote::Flanc && (self.a_l_etroit(self.case(j)) || self.serre_les_rangs(j)) { Cote::Face } else { c } }

    // ---------- Crier ----------

    /// Est-ce notre bataille ? On ne commande pas la ligne d'un autre.
    pub fn je_commande(&self) -> bool {
        let Some(b) = self.bataille.as_ref().filter(|b| b.fini.is_none()) else { return false };
        let (c, moi) = (&b.champ, self.moi);
        match c.motif {
            Motif::Guerre(_) => self.w.decideur(c.maisons[c.mien]) == Some(moi) || self.w.contrat_de(moi).is_some(),
            Motif::Punir => c.mien == 1,
            Motif::Emeute(q) | Motif::Prise(q) => if c.mien == 0 { q == moi } else { self.w.lieux[c.lieu].maitre() == Some(moi) },
            Motif::Voiles(_) => c.mien == 1,
            Motif::Convoi(_) | Motif::Siege(_) => false,
        }
    }

    /// Ceux à qui l'on parle : celui qu'on dirige, ou tous.
    fn qui_ecoute(&self) -> Vec<Pid> {
        let debout = |q: &Pid| self.indice(*q).is_some_and(|i| !self.sonne(i));
        if self.mene != self.moi { return Some(self.mene).filter(debout).into_iter().collect(); }
        self.bande.iter().copied().filter(debout).collect()
    }

    pub(super) fn crier(&mut self, vers: Option<Pid>) {
        let Some(i) = self.indice(self.moi).filter(|&i| !self.sonne(i)) else { return };
        let mut v: Choses = vec![];
        if self.je_commande() { v.extend(Tactique::TOUTES.map(|t| (format!("la ligne : {}", dit(t)), 0, Offre::Ranger(t)))); }
        let miens = self.qui_ecoute();
        if !miens.is_empty() {
            let ici = self.case(i);
            let (mots, c) = match self.passage_pres(ici) { Some(c) if self.plan.batiments.iter().any(|b| b.porte == c) || self.plan.sol(c) == Sol::Porte => ("tenir cette porte", c), Some(c) => ("tenir ce passage", c), None => ("tenir ici", ici) };
            v.push((mots.into(), 0, Offre::Crier(Cri::Tenir(c))));
            let contre = vers.or(self.corps[i].combat.contre).or(self.menace());
            if let Some(q) = contre.filter(|&q| !self.guide(q) && self.w.adulte(q) && self.indice(q).is_some_and(|j| self.debout(j)) && self.camp_adverse(q) != Some(false)) { v.push((format!("prendre {} par-derrière", self.w.nom(q)), 0, Offre::Crier(Cri::Contourner(q)))); }
            v.push(("vous replier sur moi".into(), 0, Offre::Crier(Cri::Replier)));
            v.push(("me suivre".into(), 0, Offre::Crier(Cri::Suivre)));
        }
        if v.is_empty() { return self.noter("Tu cries. Personne ici n'attend tes ordres.".into()); }
        let a = match miens[..] { [q] => format!("Crier à {}", self.w.personnes[q].prenom), _ => "Crier un ordre".into() };
        self.proposer(a, String::new(), v);
        // Les coups n'empêchent pas de crier.
        if let Some(c) = &mut self.comptoir { c.don = true; }
    }

    pub(super) fn faire_passer(&mut self, o: Offre) {
        match o {
            Offre::Ranger(t) => self.crier_a_la_ligne(t),
            Offre::Crier(c) => self.donner_la_consigne(c),
            _ => {}
        }
    }

    fn donner_la_consigne(&mut self, c: Cri) {
        let (mut miens, Some(j)) = (self.qui_ecoute(), self.indice(self.moi)) else { return };
        let ici = self.case(j);
        // Le plus solide se met dans la porte.
        miens.sort_by_key(|&q| (std::cmp::Reverse(self.w.personnes[q].traits.armes), q));
        let mut places: Vec<Case> = vec![];
        if let Cri::Tenir(c) = c {
            let mut v: Vec<Case> = Zone { x: c.0 - 2, y: c.1 - 2, l: 5, h: 5 }.cases().filter(|&k| k != c && carre(k, c) > 1 && self.plan.sol(k).passe() && self.plan.dans(k) == self.plan.dans(ici)).collect();
            v.sort_by_key(|&k| (carre(k, ici), k));
            places = std::iter::once(c).chain(v).collect();
        }
        for (n, &q) in miens.iter().enumerate() {
            let Some(i) = self.indice(q) else { continue };
            self.cesser(i);
            self.tiennent.retain(|&p| p != q);
            let k = match c {
                Cri::Tenir(poste) => { self.tiennent.push(q); Consigne::Tenir(places.get(n).copied().unwrap_or(poste), poste) }
                Cri::Contourner(x) => Consigne::Contourner(x, self.tic + 15 * TICS_PAR_SECONDE),
                Cri::Replier => Consigne::Replier,
                Cri::Suivre => { self.consignes.remove(&q); continue; }
            };
            self.consignes.insert(q, k);
        }
        let t = match c { Cri::Tenir(_) => "« Personne ne passe ! »", Cri::Contourner(_) => "« Par-derrière ! »", Cri::Replier => "« Sur moi ! »", Cri::Suivre => "« Avec moi ! »" };
        self.parole = Some((self.moi, t.into(), self.tic));
    }

    /// Un ordre plus récent efface la consigne.
    pub(super) fn oublier_la_consigne(&mut self, q: Pid) { self.consignes.remove(&q); }

    // ---------- Ce qu'en font les nôtres ----------

    /// Même au milieu des coups : celui qui garde une porte n'en court pas après un fuyard, celui qu'on rappelle revient.
    pub(super) fn rappeler(&mut self, i: usize, q: Pid) {
        let (Some(&k), Some(x)) = (self.consignes.get(&q), self.corps[i].combat.contre) else { return };
        let Some(la) = self.indice(x).map(|j| self.ou(j)) else { return };
        let trop = match k {
            Consigne::Tenir(_, c) => self.loin_de(la, c) > LAISSE,
            Consigne::Replier => self.indice(self.moi).is_some_and(|j| self.ecart(i, self.ou(j)) > 3 * CASE),
            Consigne::Contourner(..) => false,
        };
        if trop { self.cesser(i); }
    }
    fn loin_de(&self, (x, y): (i32, i32), c: Case) -> i32 { let (dx, dy) = (c.0 * CASE + CASE / 2 - x, c.1 * CASE + CASE / 2 - y); ((dx * dx + dy * dy) as u32).isqrt() as i32 }

    /// Vrai si la consigne occupe celui-ci, et qu'il n'a rien d'autre à faire.
    pub(super) fn suivre_la_consigne(&mut self, i: usize, q: Pid, ennemis: &[Pid]) -> bool {
        let (Some(&k), Some(j)) = (self.consignes.get(&q), self.indice(self.moi)) else { return false };
        let ici = self.ou(i);
        let proche = |s: &Bulle, mesure: &dyn Fn((i32, i32)) -> i32, max: i32| ennemis.iter().filter_map(|&e| { let d = mesure(s.ou(s.indice(e)?)); (d <= max).then_some((d, e)) }).min().map(|x| x.1);
        match k {
            Consigne::Tenir(place, poste) => {
                if let Some(e) = proche(self, &|la| self.loin_de(la, poste), GARDE) { self.engager(i, e, false); return true; }
                if carre(self.case(i), place) > 1 { self.corps[i].fait = Fait::Suit; if self.corps[i].chemin.is_empty() { self.diriger(i, place); } return true; }
                self.corps[i].fait = Fait::Garde;
                if let Some(e) = proche(self, &|(x, y)| self.ecart(i, (x, y)), i32::MAX) { let la = self.ou(self.indice(e).unwrap()); self.tourner(i, la); }
                !ennemis.is_empty()
            }
            Consigne::Replier => {
                if ennemis.is_empty() { self.consignes.remove(&q); return false; }
                let nous = self.ou(j);
                if self.ecart(i, nous) <= 3 * CASE { if let Some(e) = proche(self, &|la| self.ecart(i, la), 2 * CASE) { self.engager(i, e, false); return true; } }
                self.corps[i].fait = Fait::Suit;
                if self.ecart(i, nous) > 250 { if self.tic.is_multiple_of(10) || self.corps[i].chemin.is_empty() { let c = self.case(j); self.diriger(i, c); } } else { self.corps[i].chemin.clear(); }
                true
            }
            Consigne::Contourner(x, fin) => {
                let Some(n) = self.indice(x).filter(|&n| self.debout(n)) else { self.consignes.remove(&q); return false };
                let (la, cap, cote) = (self.ou(n), self.corps[n].cap, self.cote(i, n));
                if self.tic > fin || cote == Cote::Dos && self.ecart(i, la) <= 4 * CASE { self.consignes.remove(&q); self.engager(i, x, false); return true; }
                self.corps[i].fait = Fait::SeBat;
                if !self.tic.is_multiple_of(10) && !self.corps[i].chemin.is_empty() { return true; }
                let long = ((cap.0 * cap.0 + cap.1 * cap.1) as u32).isqrt().max(1) as i32;
                let (u, v) = (cap.0 * 100 / long, cap.1 * 100 / long);
                // Du côté où l'on est déjà, au large, puis derrière.
                let sens = if (ici.0 - la.0) * -v + (ici.1 - la.1) * u >= 0 { 1 } else { -1 };
                let but = if cote == Cote::Face { (la.0 - v * sens * 4, la.1 + u * sens * 4) } else { (la.0 - u * 2, la.1 - v * 2) };
                if let Some(c) = self.plan.praticable((but.0.div_euclid(CASE), but.1.div_euclid(CASE))) { self.diriger(i, c); }
                if self.corps[i].chemin.is_empty() { self.consignes.remove(&q); self.engager(i, x, false); }
                true
            }
        }
    }

    // ---------- Toute une ligne ----------

    /// Les deux meneurs ont une idée. Si l'un d'eux est le joueur, on attend qu'il crie.
    pub(super) fn former_les_rangs(&mut self) {
        let Some(b) = self.bataille.as_ref() else { return };
        let c = b.champ.clone();
        let tete = |s: &Bulle, k: usize| c.camps[k].iter().copied().filter(|&p| !s.guide(p)).max_by_key(|&p| (Some(p) == s.w.decideur(c.maisons[k]), s.w.rang(p), s.w.personnes[p].traits.armes, p)).unwrap_or(s.moi);
        let mut chefs = [tete(self, 0), tete(self, 1)];
        if let Motif::Emeute(q) | Motif::Prise(q) | Motif::Voiles(q) = c.motif { chefs[0] = q; }
        if self.je_commande() { chefs[c.mien] = self.moi; }
        let mut plans = self.w.dresser_les_plans(chefs);
        // Autour d'une charrette ou au pied d'un mur, il n'y a pas de place pour une idée.
        if matches!(c.motif, Motif::Convoi(_) | Motif::Siege(_)) { plans.ordres = [Tactique::Charge; 2]; plans.souvenirs = [None; 2]; }
        if self.je_commande() { (plans.ordres[c.mien], plans.souvenirs[c.mien]) = (Tactique::Charge, None); }
        self.rangs = Some(Rangs::neufs(plans, self.tic));
        if self.je_commande() { self.crier(None); }
    }

    /// Le joueur crie à sa ligne, avant ou pendant.
    fn crier_a_la_ligne(&mut self, t: Tactique) {
        let (true, Some(k)) = (self.je_commande(), self.bataille.as_ref().map(|b| b.champ.mien)) else { return };
        let Some(r) = self.rangs.as_mut() else { return };
        (r.plans.ordres[k], r.suit[k], r.depuis[k], r.pied[k], r.crie) = (t, t, self.tic, None, true);
        self.lacher_les_ailes(k);
        self.parole = Some((self.moi, match t { Tactique::Charge => "« Sur eux ! »", Tactique::Ligne => "« Serrez ! Personne ne bouge ! »", Tactique::Flanc => "« Vous, par la haie ! Les autres, avec moi ! »", Tactique::Feinte => "« Reculez ! Reculez ! »" }.into(), self.tic));
        if self.la_course_est_lancee() { self.sonner_la_charge(&[k]); }
    }

    /// Le silence d'avant est fini : chaque ligne commence ce qu'on lui a dit.
    pub(super) fn sonner_la_charge(&mut self, camps: &[usize]) {
        let Some(mien) = self.bataille.as_ref().map(|b| b.champ.mien) else { return };
        for &k in camps {
            // Le fanion se plante devant les pieds, du côté où l'on regarde.
            let pied = self.milieu(k).zip(self.milieu(1 - k)).map(|((x, y), (u, v))| { let d = (u - x).abs().max((v - y).abs()).max(1); ((x + (u - x) * 450 / d).div_euclid(CASE), (y + (v - y) * 450 / d).div_euclid(CASE)) });
            let ligne: Vec<Pid> = self.corps.iter().map(|c| c.qui).filter(|&p| self.en_ligne(p) == Some(k) && !self.guide(p)).collect();
            let Some(r) = self.rangs.as_mut() else { return };
            r.depuis[k] = self.tic;
            match r.suit[k] {
                Tactique::Ligne => r.pied[k] = pied,
                Tactique::Flanc => r.ailes.extend(ligne.into_iter().skip(1).step_by(3)),
                _ => {}
            }
            let t = match (r.suit[k], k == mien) {
                (Tactique::Charge, _) => continue,
                (Tactique::Ligne, true) => "Vos rangs se serrent. On sent l'épaule du voisin trembler.",
                (Tactique::Ligne, false) => "En face, ils plantent les talons, et ils attendent.",
                (Tactique::Flanc, true) => "Un tiers des vôtres part en courant par le côté.",
                (Tactique::Flanc, false) => "En face, il y a moins de monde que tout à l'heure.",
                (Tactique::Feinte, true) => "Les vôtres avancent, sans trop y croire.",
                (Tactique::Feinte, false) => "Ils viennent, mais ils regardent derrière eux.",
            };
            self.noter(t.into());
        }
    }

    /// Le milieu de ceux qui tiennent encore, dans ce camp.
    fn milieu(&self, k: usize) -> Option<(i32, i32)> {
        let v: Vec<(i32, i32)> = (0..self.corps.len()).filter(|&i| !self.sonne(i) && self.corps[i].fait != Fait::Fuit && self.en_ligne(self.corps[i].qui) == Some(k)).map(|i| self.ou(i)).collect();
        if v.is_empty() { return None; }
        let n = v.len() as i32;
        Some((v.iter().map(|c| c.0).sum::<i32>() / n, v.iter().map(|c| c.1).sum::<i32>() / n))
    }

    /// Une fois par seconde, avant que chacun cherche quelqu'un en face : les ordres changent, ou s'épuisent.
    pub(super) fn suivre_les_ordres(&mut self) {
        let Some(r) = self.rangs.as_ref() else { return };
        let (suit, depuis) = (r.suit, r.depuis);
        let coups = self.corps.iter().any(|c| c.combat.contre.is_some() && self.en_ligne(c.qui).is_some());
        for k in 0..2 {
            let s = (self.tic - depuis[k]) / TICS_PAR_SECONDE;
            match suit[k] {
                Tactique::Ligne if s >= PATIENCE && !coups => { self.lancer_la_ligne(k); self.noter("On s'est assez regardés. Quelqu'un court, puis tout le monde.".into()); }
                Tactique::Feinte if s >= 9 => {
                    self.lancer_la_ligne(k);
                    // Ceux qui couraient derrière arrivent sans souffle ni rangs.
                    let pris = self.surprendre(1 - k, true);
                    self.noter(if pris > 2 { "D'un coup, ceux qui fuyaient se retournent." } else { "Ceux qui reculaient s'arrêtent. Personne ne les avait suivis." }.into());
                }
                Tactique::Flanc if s > 1 && !self.rangs.as_ref().is_some_and(|r| r.ailes.iter().any(|&q| self.en_ligne(q) == Some(k) && !self.a_terre(q))) => {
                    self.lancer_la_ligne(k);
                    // Une ligne prise par-derrière se retourne, et n'est plus une ligne.
                    if suit[1 - k] == Tactique::Ligne { self.lancer_la_ligne(1 - k); self.surprendre(1 - k, false); self.noter("« Derrière ! » Une ligne se retourne, et ce n'est plus une ligne.".into()); }
                }
                _ => {}
            }
        }
    }
    /// Tout un camp perd l'équilibre et la moitié de son souffle, ou seulement ceux qui couraient. Rend combien.
    fn surprendre(&mut self, k: usize, coureurs: bool) -> usize {
        let v: Vec<usize> = (0..self.corps.len()).filter(|&i| self.en_ligne(self.corps[i].qui) == Some(k) && (!coureurs || self.corps[i].combat.contre.is_some_and(|q| self.en_ligne(q) == Some(1 - k)))).collect();
        for &i in &v { let m = &mut self.corps[i].main; (m.souffle, m.ouvert) = (m.souffle / 2, self.tic + if coureurs { 1 } else { 4 } * TICS_PAR_SECONDE); }
        v.len()
    }
    fn lancer_la_ligne(&mut self, k: usize) { let t = self.tic; if let Some(r) = self.rangs.as_mut() { (r.suit[k], r.depuis[k], r.pied[k]) = (Tactique::Charge, t, None); } }

    /// Ce que fait celui-ci de l'ordre donné à sa ligne. Vrai : il a sa place, il n'engage personne de lui-même.
    pub(super) fn garder_le_rang(&mut self, k: usize, i: usize) -> bool {
        let Some(r) = self.rangs.as_ref() else { return false };
        let p = self.corps[i].qui;
        let (t, s, aile) = (r.suit[k], (self.tic - r.depuis[k]) / TICS_PAR_SECONDE, r.ailes.contains(&p));
        let ici = self.ou(i);
        let contre = self.corps[i].combat.contre.and_then(|q| self.indice(q)).map(|j| self.ecart(j, ici));
        match t {
            Tactique::Charge => false,
            Tactique::Ligne => {
                let tire = self.jet_de(p) != Jet::Rien;
                if let Some(d) = contre { if d > PORTEE + 2 * CASE && !tire { self.cesser(i); } return true; }
                let bon = |j: usize| self.debout(j) && self.en_ligne(self.corps[j].qui) == Some(1 - k) && (self.ecart(j, ici) <= PORTEE || tire && self.a_portee(i, self.ou(j)));
                !(0..self.corps.len()).any(bon)
            }
            // Ceux du milieu s'approchent, juste assez pour qu'on les regarde, et attendent que les autres soient derrière.
            Tactique::Flanc if !aile => {
                if contre.is_some() || s >= 20 || !r.ailes.iter().any(|&q| self.en_ligne(q) == Some(k) && !self.a_terre(q)) { return false; }
                let pres = (0..self.corps.len()).filter(|&j| self.debout(j) && self.en_ligne(self.corps[j].qui) == Some(1 - k)).map(|j| (self.ecart(j, ici), j)).min();
                match pres { Some((d, _)) if d <= PORTEE => return false, Some((d, _)) if d <= PORTEE + 3 * CASE => self.corps[i].chemin.clear(), Some((_, j)) => { let la = self.ou(j); self.courir_vers(i, la); } None => return false }
                true
            }
            Tactique::Flanc => {
                // Le premier qui arrive, ou qui se fait prendre, donne le signal à tous.
                if contre.is_some() { self.lacher_les_ailes(k); return true; }
                let (Some(m), Some(e)) = (self.milieu(k), self.milieu(1 - k)) else { return false };
                let (dx, dy) = (e.0 - m.0, e.1 - m.1);
                let d = ((dx * dx + dy * dy) as u32).isqrt().max(1) as i32;
                let sens = if (ici.0 - m.0) * -dy + (ici.1 - m.1) * dx >= 0 { 1 } else { -1 };
                let but = (e.0 - dy * sens * 900 / d + dx * 300 / d, e.1 + dx * sens * 900 / d + dy * 300 / d);
                if s >= 20 || self.ecart(i, but) < 3 * CASE { self.lacher_les_ailes(k); return false; }
                self.courir_vers(i, but);
                true
            }
            Tactique::Feinte => {
                let (Some(m), Some(e)) = (self.milieu(k), self.milieu(1 - k)) else { return false };
                let (dx, dy) = (e.0 - m.0, e.1 - m.1);
                let d = ((dx * dx + dy * dy) as u32).isqrt().max(1) as i32;
                if s < 4 { if contre.is_none() && self.corps[i].chemin.is_empty() { self.courir_vers(i, (ici.0 + dx * 400 / d, ici.1 + dy * 400 / d)); } return true; }
                if contre.is_some() { self.cesser(i); }
                if self.corps[i].chemin.is_empty() || s == 4 { self.courir_vers(i, (ici.0 - dx * 800 / d, ici.1 - dy * 800 / d)); }
                true
            }
        }
    }
    fn lacher_les_ailes(&mut self, k: usize) {
        let ailes = self.rangs.as_mut().map_or(vec![], |r| std::mem::take(&mut r.ailes));
        let reste = ailes.into_iter().filter(|&q| self.en_ligne(q) != Some(k)).collect();
        if let Some(r) = self.rangs.as_mut() { r.ailes = reste; }
    }
    fn courir_vers(&mut self, i: usize, (x, y): (i32, i32)) {
        (self.corps[i].pause, self.corps[i].fait) = (0, Fait::SeBat);
        if let Some(c) = self.plan.praticable((x.div_euclid(CASE), y.div_euclid(CASE))) { self.diriger(i, c); }
    }

    /// Là où quelqu'un a dit de tenir : un bâton, un chiffon. Vrai, c'est le nôtre.
    pub fn fanions(&self) -> Vec<(Case, bool)> {
        let mut v: Vec<(Case, bool)> = self.consignes.values().filter_map(|k| if let Consigne::Tenir(_, c) = k { Some((*c, true)) } else { None }).collect();
        if let (Some(r), Some(b)) = (&self.rangs, self.bataille.as_ref().filter(|b| b.fini.is_none())) { v.extend(r.pied.iter().enumerate().filter_map(|(k, c)| Some(((*c)?, k == b.champ.mien)))); }
        v.sort_unstable();
        v.dedup();
        v
    }
    /// Ce qu'on a crié à celui-ci.
    pub fn consigne(&self, q: Pid) -> Option<&'static str> { Some(match self.consignes.get(&q)? { Consigne::Tenir(..) => "tient sa place", Consigne::Contourner(..) => "passe derrière", Consigne::Replier => "se replie" }) }
}
