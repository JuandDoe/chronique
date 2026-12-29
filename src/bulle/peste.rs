//! La peste vue de près : des croix sur les portes, des lits pleins, une route barrée, et une fièvre qu'on peut attraper.
//!
//! Repères : La peste, malade par malade (`Malade`, `Fleau`) : contagion, veilles, fuites, routes barrées, la fièvre du joueur. Aussi : `src/sim/peste.rs`.

use super::*;

/// Au-dessous, les jambes ne suivent plus.
const FAIBLE: i32 = 25;
/// Ce qu'on demande pour regarder ailleurs, à la barrière.
const PASSAGE: i64 = 8;

impl Bulle {
    pub fn malade(&self, p: Pid) -> bool { self.w.malade(p) }
    /// La peste est-elle dans ce village ?
    pub fn peste(&self) -> bool { self.route.is_none() && self.w.peste_ici(self.lieu).is_some() }
    /// La route est-elle barrée, à cette heure ?
    pub fn barree(&self) -> bool { self.route.is_none() && self.w.barre(self.lieu) }

    /// Ceux qui sont couchés dans ce bâtiment.
    fn alites(&self, b: usize) -> Vec<Pid> { self.w.malades.iter().map(|m| m.qui).filter(|&p| !self.guide(p) && self.habite_ici(p) && self.w.vivant(p) && self.logis(p) == b).collect() }
    /// Une croix à la chaux sur la porte.
    pub fn marquee(&self, b: usize) -> bool { self.route.is_none() && self.plan.batiments[b].usage == Usage::Logis && !self.alites(b).is_empty() }

    // ---------- Devant la porte ----------

    /// Ce qu'on peut faire devant une croix. Passer son chemin ne coûte rien.
    pub(super) fn devant_la_croix(&mut self, b: usize) {
        let gens = self.alites(b);
        let noms: Vec<String> = gens.iter().map(|&p| self.w.nom(p)).collect();
        let mots = format!("Une croix à la chaux. Derrière la porte, on tousse. {} {} le lit.", noms.join(" et "), if gens.len() > 1 { "gardent" } else { "garde" });
        let mut v: Choses = gens.iter().take(4).map(|&p| (format!("entrer, et veiller {} jusqu'au soir", self.w.personnes[p].prenom), 0, Offre::Veiller(p))).collect();
        v.push(("laisser du pain et de l'eau sur le seuil".into(), 2, Offre::Seuil(b)));
        if let Some((m, c)) = self.choix_du_logis(b).filter(|_| self.chez_nous() == Some(b)) { v.extend(c); return self.proposer("Ta maison".into(), format!("{m} {mots}"), v); }
        self.proposer("Une maison marquée".into(), mots, v);
    }

    pub(super) fn affronter_la_peste(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Veiller(p) => {
                if !self.w.malade(p) { return self.noter("La paillasse est vide.".into()); }
                let fini = self.s_appliquer(5);
                if self.w.vivant(moi) && self.alea.pct((16 - self.w.savoir(moi, Savoir::Soins) / 8).max(4)) { self.attraper(moi, "Tu te réveilles en sueur, et ce n'est pas le feu. Tu l'as."); }
                if !fini { return self.noter("Tu dois laisser le lit avant la fin.".into()); }
                if !self.w.vivant(p) || !self.w.malade(p) { return; }
                self.w.veiller(moi, p, 8);
                self.pratiquer(moi, Savoir::Soins, 160);
                let (nom, forces) = (self.w.nom(p), self.w.forces_de(p));
                let e = self.w.e(p);
                self.noter(match forces {
                    100.. => format!("La fièvre tombe pendant que tu changes l'eau. {nom} te regarde comme s'il faisait jour."),
                    60.. => format!("{nom} a bu un peu de bouillon. C'est mieux qu'hier."),
                    _ => format!(
                        "{nom} ne t'a pas reconnu{}. Tu as changé les linges, et ouvert la fenêtre.",
                        if e.is_empty() && !self.w.femme(moi) {
                            ""
                        } else if self.w.femme(moi) {
                            "e"
                        } else {
                            ""
                        }
                    ),
                });
                if forces >= 100 { self.w.sortir_du_lit(p); }
            }
            Offre::Seuil(b) => {
                let gens = self.alites(b);
                self.w.laisser_au_seuil(moi, &gens, l);
                self.noter("Tu frappes trois fois, tu poses la cruche, et tu recules jusqu'au milieu de la rue.".into());
            }
            Offre::Passer => {
                self.passage = Some(self.scene);
                self.noter("La charrette recule juste assez. « On ne t'a pas vu. »".replace("vu.", if self.w.femme(moi) { "vue." } else { "vu." }));
            }
            _ => {}
        }
    }

    // ---------- La barrière ----------

    /// Peut-on sortir d'ici ? La nuit, ceux qui gardent la charrette dorment. Un seigneur ne se barre pas lui-même.
    pub(super) fn retenu_a_la_barriere(&mut self, i: usize) -> bool {
        if !self.barree() || !(6..22).contains(&self.heure().0) || self.passage == Some(self.scene) || self.menace().is_some() { return false; }
        if self.aux_couleurs_d_ici() { self.passage = Some(self.scene); self.noter("On écarte la charrette sans un mot. Ce manteau-là ne fait pas la queue.".into()); return false; }
        self.corps[i].chemin.clear();
        if self.comptoir.is_none() { self.proposer("La route est barrée".into(), "Une charrette en travers, trois hommes, un foulard sur la bouche. « Personne ne sort. Ordre du manoir. »".into(), vec![("leur donner de quoi regarder ailleurs".into(), PASSAGE, Offre::Passer)]); }
        true
    }

    // ---------- Dans le sang ----------

    pub(super) fn attraper(&mut self, p: Pid, mots: &str) {
        if self.w.malade(p) || self.w.peste_ici(self.lieu).is_none_or(|f| self.w.remis.get(&p) == Some(&f.source)) { return; }
        self.w.tomber_malade(p, self.lieu);
        self.noter(mots.into());
    }

    /// À chaque heure : la fièvre de ceux qu'on dirige, et l'air qu'on respire.
    pub(super) fn avoir_la_fievre(&mut self) {
        if self.captif.is_some() { return; }
        for p in self.les_miens() {
            let Some(i) = self.indice(p) else { continue };
            let (moi, nom) = (p == self.moi, self.w.personnes[p].prenom.clone());
            if !self.w.malade(p) {
                if !self.peste() { continue; }
                // Le même toit, ou trois pas.
                let (ou, toit) = (self.ou(i), self.corps[i].dedans.or(self.plan.dans(self.case(i))));
                let pres = self.corps.iter().enumerate().any(|(k, c)| k != i && self.w.malade(c.qui) && (toit.is_some() && c.dedans.or(self.plan.dans(self.case(k))) == toit || toit.is_none() && c.dedans.is_none() && self.ecart(k, ou) < 3 * CASE));
                if pres && self.alea.pct(5) { self.attraper(p, &if moi { "Un frisson, en plein soleil. Tu as la peste.".into() } else { format!("{nom} frissonne, et regarde ses mains. C'est la peste.") }); }
                continue;
            }
            // Un lit et du pain font la moitié du travail.
            let couche = (self.corps[i].dedans.is_some() || self.plan.dans(self.case(i)).is_some()) && self.corps[i].chemin.is_empty();
            let n = if couche { 1 + (self.faim(p) == 0) as i32 } else if self.sonne(i) { 0 } else { -2 } + self.alea.i32(-5, 5);
            self.fievre(p, n);
        }
    }

    fn fievre(&mut self, p: Pid, n: i32) {
        let (moi, nom) = (p == self.moi, self.w.personnes[p].prenom.clone());
        let Some(m) = self.w.malades.iter_mut().find(|m| m.qui == p) else { return };
        let avant = m.forces;
        m.forces += n;
        let apres = m.forces;
        if apres >= 100 { self.w.sortir_du_lit(p); return self.noter(if moi { "La fièvre est tombée. Tu as une faim de loup, et tu es en vie.".into() } else { format!("{nom} est sur pied, et réclame à manger.") }); }
        if apres <= 0 { return self.mourir_de_fievre(p); }
        if avant >= FAIBLE && apres < FAIBLE { self.noter(if moi { "Les murs bougent. Il te faut un lit, tout de suite.".into() } else { format!("{nom} ne tient plus debout. Il lui faut un lit.") }); }
        if apres < FAIBLE && n < 0 { if let Some(i) = self.indice(p).filter(|&i| self.tranquille(i)) { if self.alea.pct(25) { self.s_evanouir(i, &if moi { "Tes jambes te lâchent au milieu de la rue. On fait un détour pour t'éviter.".into() } else { format!("{nom} s'écroule.") }); } } }
    }

    fn mourir_de_fievre(&mut self, p: Pid) {
        let Some(i) = self.indice(p) else { return };
        let c = self.corps.remove(i);
        self.depouilles.push(Depouille { qui: p, x: c.x, y: c.y, cap: c.cap, arme: c.arme });
        self.w.mourir_de_la_peste(p);
        let t = if p == self.moi { format!("La fièvre ne t'a pas rendu{}. On brûlera la paille.", self.w.e(p)) } else { format!("{} est mort{} de la peste.", self.w.nom(p), self.w.e(p)) };
        self.noter(t);
    }

    /// En arrivant quelque part : ce qu'on y voit, et ce qu'on y apporte.
    pub(super) fn entrer_dans_la_peste(&mut self) {
        let l = self.lieu;
        if self.peste() { return self.noter(if self.barree() { "Des hommes te laissent entrer en reculant. « Dans l'autre sens, ce ne sera pas pareil. » Il y a des croix à la chaux sur les portes." } else { "Pas un chien dans la rue. Il y a des croix à la chaux sur les portes." }.into()); }
        for p in self.les_miens() {
            if !self.w.malade(p) || !self.alea.pct(60) { continue; }
            if self.w.apporter_la_peste(p, l, true) {
                self.noter(if p == self.moi {
                    "Tu tousses en passant la première maison. Une femme te regarde, et rappelle ses enfants. C'est toi qui l'as amenée ici.".into()
                } else {
                    format!("{} tousse en passant la première maison. On sait déjà qui l'aura amenée ici.", self.w.nom(p))
                });
            }
            return;
        }
    }

    /// Ce que les gens ont à en dire.
    pub(super) fn propos_de_peste(&self, q: Pid) -> Option<String> {
        if !self.peste() { return None; }
        let w = &self.w;
        let sien = w.malades.iter().map(|m| m.qui).find(|&p| p != q && (w.personnes[q].conjoint == Some(p) || w.proche(q, p) >= 2) && w.personnes[p].lieu == self.lieu);
        Some(match sien {
            Some(p) => format!("« Ne t'approche pas. {} tousse depuis des jours, et personne ne veut entrer. »", w.personnes[p].prenom),
            None if self.w.malade(self.moi) => "« Recule. Recule, je te dis ! »".into(),
            None if self.barree() => "« Ils ont barré la route. On est tous dans le même sac, maintenant. »".into(),
            None => "« Parle de là où tu es. Je t'entends très bien. »".into(),
        })
    }
}
