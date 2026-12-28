//! Une vraie bataille, au milieu des autres. Rien n'y est joué d'avance : si la ligne tient, c'est qu'on l'a tenue.

use super::*;
use crate::sim::{Champ, Motif};

/// On se regarde un peu avant de courir.
const SILENCE: u64 = 6 * TICS_PAR_SECONDE;
/// Le joueur qui commande a le temps de dire quelque chose.
const PAROLE: u64 = 15 * TICS_PAR_SECONDE;
/// Personne ne se bat plus longtemps que cela.
const DUREE: u64 = 300 * TICS_PAR_SECONDE;

#[derive(Clone, Debug)]
pub(super) struct Bataille { pub champ: Champ, debut: u64, au_depart: [usize; 2], debout: [usize; 2], pub fini: Option<usize>, lancee: bool }

impl Bulle {
    /// On marche jusqu'au lendemain matin, et la ligne se forme.
    pub(super) fn partir_en_campagne(&mut self) {
        let (Some(m), moi) = (self.mon_camp(), self.moi) else { return };
        self.escorte = None;
        let siens = self.les_miens();
        for &p in &siens { if let Some(i) = self.indice(p) { self.cesser(i); } }
        self.tic += JOUR - self.tic % JOUR + 9 * HEURE;
        self.mois();
        self.rassasier();
        if !self.w.vivant(moi) || self.mon_camp() != Some(m) { return; }
        let siens = self.les_miens();
        let Some(champ) = self.w.livrer_bataille(moi, m, &siens) else { return self.noter("Tu as marché pour rien. Les deux armées se sont manquées.".into()) };
        let date = self.w.date;
        if let Some(k) = self.w.contrats.iter_mut().find(|k| k.chef == moi) { k.vu = date; }
        let l = champ.lieu;
        let (avec, _) = self.quitter();
        // Un champ au bord du village, du côté d'où vient l'ennemi.
        let attaque = champ.maisons[0];
        let v = self.w.lieux[l].voisins.iter().copied().min_by_key(|&v| (self.w.lieux[v].proprietaire != attaque, v)).unwrap();
        for c in &avec { self.w.placer(c.qui, l); }
        (self.lieu, self.route) = (l, Some((l, v)));
        self.plan = Plan::bataille(&self.w, l, v);
        self.scene += 1;
        self.poser(avec, l);
        let (chez, loin) = (self.plan.sorties.iter().find(|s| s.0 == l).unwrap().1, self.plan.sorties.iter().find(|s| s.0 == v).unwrap().1);
        let axe = ((chez.0 - loin.0).signum(), (chez.1 - loin.1).signum());
        let mut camps = champ.camps.clone();
        camps[champ.mien].splice(0..0, self.les_miens());
        for (n, camp) in camps.iter().enumerate() {
            // L'attaque vient de la route, la défense garde le village.
            let sens = if n == 0 { -1 } else { 1 };
            for (k, &p) in camp.iter().enumerate() {
                let (rang, file) = (k as i32 % 2, (k as i32 / 2 + 1) / 2 * if k / 2 % 2 == 0 { 1 } else { -1 } * 2);
                let fond = sens * (17 + 2 * rang);
                let c = (CENTRE.0 + axe.0 * fond + axe.1 * file, CENTRE.1 + axe.1 * fond + axe.0 * file);
                self.placer_sur(p, c);
                let i = self.indice(p).unwrap();
                self.cesser(i);
                let vers = (-axe.0 * sens, -axe.1 * sens);
                let c = &mut self.corps[i];
                (c.fait, c.cap, c.dedans, c.pause) = (Fait::Attend, vers, None, 0);
                if !siens.contains(&p) && c.arme == Arme::Poings { c.arme = Arme::Gourdin; }
                c.degaine = c.arme != Arme::Poings;
            }
        }
        let mut q = Querelle::new(camps[0].clone(), camps[1].clone(), champ.evt);
        q.vue = true;
        self.querelles.push(q);
        let n = [camps[0].len(), camps[1].len()];
        let t = Plume::new(&self.w).texte(&format!("Le champ de bataille {}. Ils sont {} en face, et {} avec toi. Personne ne parle.", crate::sim::dl(l), n[1 - champ.mien], n[champ.mien] - self.les_miens().len()), false);
        self.noter(t);
        self.alerte = self.tic;
        self.ranger_les_lignes(Champ { camps, ..champ });
    }

    /// Le temps des regards et des cris est-il passé ?
    pub(super) fn la_course_est_lancee(&self) -> bool { self.bataille.as_ref().is_some_and(|b| b.lancee) }
    fn silence(&self) -> u64 { if self.je_commande() && self.rangs.as_ref().is_some_and(|r| !r.crie) { PAROLE } else { SILENCE } }

    /// Un assaut commence : même ordre, mais chez nous.
    pub(super) fn ranger_les_lignes(&mut self, champ: Champ) {
        let n = [champ.camps[0].len(), champ.camps[1].len()];
        self.bataille = Some(Bataille { champ, debut: self.tic, au_depart: n, debout: n, fini: None, lancee: false });
        self.former_les_rangs();
    }

    /// Dans quel camp est p, si la bataille n'est pas finie ?
    pub(super) fn en_ligne(&self, p: Pid) -> Option<usize> {
        let b = self.bataille.as_ref().filter(|b| b.fini.is_none())?;
        if self.guide(p) { return Some(b.champ.mien); }
        b.champ.camps.iter().position(|c| c.contains(&p))
    }
    /// 1 : un ennemi. 0 : quelqu'un de notre ligne.
    pub fn camp_adverse(&self, p: Pid) -> Option<bool> { Some(self.en_ligne(p)? != self.bataille.as_ref()?.champ.mien) }
    /// Combien tiennent encore : les nôtres, les leurs.
    pub fn forces(&self) -> Option<(usize, usize)> { let b = self.bataille.as_ref().filter(|b| b.fini.is_none())?; Some((b.debout[b.champ.mien], b.debout[1 - b.champ.mien])) }

    /// Une fois par seconde : chacun cherche quelqu'un en face, jusqu'à ce qu'une ligne casse.
    pub(super) fn mener_bataille(&mut self) {
        self.lever_le_siege();
        let Some(b) = self.bataille.as_ref().filter(|b| b.fini.is_none()) else { return };
        let (debut, depart) = (b.debut, b.au_depart);
        let tient = |s: &Bulle, i: usize| !s.sonne(i) && s.corps[i].fait != Fait::Fuit;
        let mut lignes: [Vec<usize>; 2] = [vec![], vec![]];
        for i in 0..self.corps.len() { if tient(self, i) { if let Some(n) = self.en_ligne(self.corps[i].qui) { lignes[n].push(i); } } }
        let n = [lignes[0].len(), lignes[1].len()];
        self.bataille.as_mut().unwrap().debout = n;
        // Une ligne réduite au quart ne tient plus.
        let part = |k: usize| n[k] * 100 / depart[k].max(1);
        let casse = (0..2).filter(|&k| part(k) <= 26).min_by_key(|&k| (part(k), k)).or((self.tic > debut + DUREE).then(|| if part(0) <= part(1) { 0 } else { 1 }));
        if let Some(k) = casse { return self.conclure_bataille(1 - k); }
        if self.tic < debut + self.silence() { return; }
        if !std::mem::replace(&mut self.bataille.as_mut().unwrap().lancee, true) {
            if self.rangs.as_ref().is_none_or(|r| r.suit.contains(&Tactique::Charge)) { self.noter("Quelqu'un crie. Tout le monde court.".into()); }
            self.sonner_la_charge(&[0, 1]);
        }
        self.suivre_les_ordres();
        if self.assiege() && (self.tic / TICS_PAR_SECONDE).is_multiple_of(8) && self.mettre_le_feu(&lignes[0]) { return; }
        if self.forcer_les_murs(&lignes) { return; }
        for k in 0..2 {
            for &i in &lignes[k] {
                let p = self.corps[i].qui;
                if self.guide(p) || self.garder_le_rang(k, i) || !self.tranquille(i) { continue; }
                // Le plus proche, en évitant de s'y mettre à cinq.
                let ici = self.ou(i);
                let but = lignes[1 - k].iter().copied().filter(|&j| self.debout(j)).min_by_key(|&j| {
                    let q = self.corps[j].qui;
                    (self.ecart(j, ici) + 250 * self.corps.iter().filter(|c| c.combat.contre == Some(q)).count() as i32, q)
                });
                if let Some(j) = but { let q = self.corps[j].qui; self.engager(i, q, false); }
            }
        }
    }

    /// La ligne d'en face, ou la nôtre, vient de céder.
    pub(super) fn conclure_bataille(&mut self, vainqueur: usize) {
        let Some(b) = self.bataille.as_mut().filter(|b| b.fini.is_none()) else { return };
        b.fini = Some(vainqueur);
        let (champ, part) = (b.champ.clone(), [0, 1].map(|k| (b.debout[k] * 100 / b.au_depart[k].max(1)) as i32));
        let ecart = part[vainqueur].max(1) * 100 / part[1 - vainqueur].max(20);
        let moi = self.moi;
        let la = self.w.vivant(moi) && self.indice(moi).is_some();
        let or = self.w.personnes[moi].or();
        if let Some(r) = self.rangs.take() { self.w.finir_les_plans(&r.plans, vainqueur, champ.evt); }
        self.w.finir_bataille(&champ, vainqueur, ecart, la.then_some(moi));
        // Les gens de la mer ont pu emmener l'un des nôtres.
        for q in self.bande.clone() { if self.w.en_mer(q) { self.noter(format!("{} n'est plus là. Une rame s'éloigne.", self.w.nom(q))); self.quitter_la_bande(q); } }
        for i in 0..self.corps.len() {
            let p = self.corps[i].qui;
            if self.sonne(i) { continue; }
            self.cesser(i);
            if champ.camps[1 - vainqueur].contains(&p) { self.fuir(i); }
        }
        let gagne = vainqueur == champ.mien;
        self.noter(if gagne { "Ils lâchent. D'abord un, puis tous. Le champ est à vous.".into() } else { "La ligne casse. Chacun pour soi.".into() });
        if let Motif::Voiles(chef) = champ.motif {
            // Ils ne s'attardent pas, et ne repartent pas toujours sans nous.
            if champ.mien == 1 && !gagne && la && self.a_terre(moi) && self.alea.pct(60) { if let Some(c) = self.w.releve(chef) { if self.etre_emporte(c) { return; } } }
            if let Some(c) = self.w.releve(chef).filter(|_| champ.mien == 0 && gagne && la) { self.partager_le_butin(c, champ.evt); }
            let w = &self.w;
            self.corps.retain(|c| w.vivant(c.qui) && !(w.en_mer(c.qui) && c.sante.sonne == 0));
            return;
        }
        if matches!(champ.motif, Motif::Convoi(_)) { return self.fouiller_la_charrette(gagne && la, or); }
        if matches!(champ.motif, Motif::Siege(_)) { self.apres_l_assaut(&champ, gagne && la); }
        if !matches!(champ.motif, Motif::Guerre(_)) { self.remodeler(); return; }
        if !la || self.w.personnes[moi].maison.is_some() { return; }
        let solde = self.w.payer(Bourse::Maison(champ.maisons[champ.mien]), Bourse::Personne(moi), if gagne { 14 } else { 5 });
        if solde > 0 { self.noter(format!("On te compte {} pour cette journée.", pieces(solde))); }
        if gagne { self.voir_le_butin(champ.lieu, champ.evt); }
    }

    /// On s'en va. Si l'on se battait encore, cela s'appelle déserter.
    pub(super) fn quitter_la_bataille(&mut self) {
        let Some(b) = self.bataille.take() else { return };
        let rangs = self.rangs.take();
        if b.fini.is_some() { return; }
        let part = [0, 1].map(|k| b.debout[k] * 100 / b.au_depart[k].max(1));
        let v = if part[0] == part[1] { 1 - b.champ.mien } else { (part[1] > part[0]) as usize };
        if let Some(r) = rangs { self.w.finir_les_plans(&r.plans, v, b.champ.evt); }
        self.w.finir_bataille(&b.champ, v, 110, None);
        if !self.w.vivant(self.moi) { return; }
        match b.champ.motif {
            Motif::Convoi(_) => return self.noter("Tu cours entre les arbres. Derrière toi, quelqu'un appelle, puis plus personne.".into()),
            Motif::Guerre(_) => {}
            Motif::Siege(_) => { self.breche = None; return self.noter("Tu t'éloignes à travers le verger. Sur le mur, on crie encore.".into()); }
            Motif::Prise(_) => return self.noter("Tu t'éloignes. Ceux qui t'ont suivi comprennent trop tard.".into()),
            _ => return self.noter("Derrière toi, on se bat encore pour ce que tu as bâti.".into()),
        }
        let (c, m) = (&b.champ, b.champ.mien);
        let chef = self.w.decideur(c.maisons[m]).unwrap_or(self.moi);
        self.w.deserter(self.moi, c.lieu, c.evt, chef, &c.camps[m]);
        self.serment = None;
        self.w.rompre(self.moi);
        self.noter("Tu tournes le dos à la ligne. On crie ton nom, et ce n'est pas pour t'appeler.".into());
    }

    /// v meurt sur le champ : ce n'est ni un meurtre, ni une rixe.
    pub(super) fn tomber_au_champ(&mut self, v: Pid, x: Pid) -> bool {
        let Some(b) = &self.bataille else { return false };
        let dedans = |p: Pid| self.guide(p) || b.champ.camps.iter().any(|c| c.contains(&p));
        if !dedans(v) || !dedans(x) { return false; }
        let champ = b.champ.clone();
        self.w.mourir_au_combat(v, x, &champ);
        if v == self.moi { self.noter(format!("Tu meurs, dans la boue, au milieu des autres. {} t'a tué{}.", self.w.nom(x), self.w.e(v))); }
        else if x == self.moi || self.bande.contains(&v) || self.w.personnes[v].maison.is_some() { self.noter(format!("{} meurt.", self.w.nom(v))); }
        true
    }

    /// On se réveille du mauvais côté d'une défaite.
    pub(super) fn etre_pris(&mut self) -> bool {
        let Some((v, mien, m)) = self.bataille.as_ref().and_then(|b| Some((b.fini?, b.champ.mien, b.champ.maisons[1 - b.champ.mien]))) else { return self.bataille.is_some() };
        if v == mien { self.noter("Tu rouvres les yeux. Des corbeaux, et vos bannières encore debout.".into()); return true; }
        if matches!(self.coup_de_main(), Some(Motif::Voiles(_))) {
            self.noter("Tu rouvres les yeux. De la fumée, des plumes d'oreiller partout, et une voile qui s'en va.".into());
            return true;
        }
        if matches!(self.coup_de_main(), Some(Motif::Convoi(_))) { self.noter("Tu rouvres les yeux dans l'ornière. La charrette est loin.".into()); if self.alea.pct(75) { self.etre_jete_au_cachot_de(m, None); } return true; }
        if matches!(self.coup_de_main(), Some(Motif::Emeute(_))) { self.noter("Tu rouvres les yeux dans un fossé. Le village fête quelque chose.".into()); return true; }
        if self.w.active(m) && self.w.decideur(m).is_some() && self.alea.pct(65) { self.etre_jete_au_cachot_de(m, None); } else { self.noter("Tu rouvres les yeux. On t'a laissé pour mort, et on a eu presque raison.".into()); }
        true
    }
}
