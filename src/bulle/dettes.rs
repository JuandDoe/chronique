//! Ce qu'on doit et ce qu'on nous doit : emprunter, prêter, réclamer, et ceux qui viennent frapper à la porte.
//!
//! Repères : Prêts, gages, recouvreurs, héritages (`Dette`, entre deux `Compte` : quelqu'un, ou une maison et celui qui la mène). Ce que doit le joueur se règle toujours dans une scène. Aussi : `src/sim/dettes.rs`.

use super::*;

/// Ce qu'une maison emprunte à quelqu'un qui n'est personne.
const PRET_DE_MAISON: i64 = 60;

/// « avant mars 361 »
fn avant(d: Date) -> String { format!("avant {} {}", MOIS[d.rem_euclid(12) as usize], d.div_euclid(12)) }

impl Bulle {
    /// Une ligne par dette, dans un sens ou dans l'autre.
    pub(super) fn comptes(&self) -> Vec<String> {
        let (w, moi) = (&self.w, self.moi);
        let ou = |p: Pid| w.lieux[w.personnes[p].lieu].nom.clone();
        w.dettes.iter().filter_map(|d| {
            if d.de.qui == moi && d.de.maison.is_none() { return Some(format!("Rendre {} à {}, à {}, {}", pieces(d.du), w.nom(d.a.qui), ou(d.a.qui), avant(d.quand))); }
            if d.a.qui != moi || d.a.maison.is_some() { return None; }
            let qui = d.de.maison.map_or_else(|| w.nom(d.de.qui), |m| format!("La maison {}", w.nom_maison(m)));
            Some(if d.labeur { format!("{qui} travaille pour toi : encore {}", pieces(d.du)) } else { format!("{qui}, à {}, te doit {}, {}", ou(d.de.qui), pieces(d.du), avant(d.quand)) })
        }).collect()
    }
    /// Sa maison et ses champs valent quelque chose, tant qu'ils ne sont pas déjà promis.
    fn a_un_gage(&self) -> bool { self.foyer.is_some_and(|f| self.w.lieux[f.lieu].hameau.is_none()) && !self.w.dettes_de(self.moi).iter().any(|d| d.gage == Gage::Champs) }

    /// Avec q : lui rendre, lui réclamer, lui emprunter, lui prêter.
    pub(super) fn parler_d_argent(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || self.guide(q) || self.trompe(q) || w.personnes[moi].maison.is_some() { return None; }
        let or = w.personnes[moi].or();
        let mut v: Choses = vec![];
        if let Some(d) = w.dettes.iter().find(|d| d.de.qui == moi && d.de.maison.is_none() && d.a.qui == q) {
            if or >= d.du { v.push((format!("lui rendre ses {}", pieces(d.du)), 0, Offre::Rembourser(d.evt))); }
            else if or > 0 { v.push((format!("lui rendre ce que tu as : {} sur {}", pieces(or), d.du), 0, Offre::Rembourser(d.evt))); }
            if d.relances < 2 && d.quand - w.date <= 2 { v.push(("demander du temps".into(), 0, Offre::Delai(d.evt))); }
            return Some(v);
        }
        if let Some(d) = w.dettes.iter().find(|d| d.a.qui == moi && d.de.qui == q && d.de.maison.is_none()) {
            if d.labeur { return Some(vec![(format!("lui faire grâce des {} qui restent", pieces(d.du)), 0, Offre::Effacer(d.evt))]); }
            v.push((format!("réclamer tes {}", pieces(d.du)), 0, Offre::Exiger(d.evt)));
            if w.date >= d.quand && w.personnes[q].terres > 0 { v.push(("prendre ses champs à la place".into(), 0, Offre::Saisir(d.evt))); }
            v.push(("lui dire que c'est oublié".into(), 0, Offre::Effacer(d.evt)));
            return Some(v);
        }
        let x = &w.personnes[q];
        if x.maison.is_some() { return None; }
        let aise = w.opinion(q, moi);
        if x.or() >= 45 && aise > -10 && w.dettes_de(moi).len() < 2 && (x.metier == Metier::Marchand || x.traits.avidite.max(x.traits.compassion) > 45) {
            // Sur parole, on ne prête qu'à ceux qu'on connaît un peu.
            if x.metier == Metier::Marchand || aise >= 10 { let n = 15; v.push((format!("lui emprunter {}, sur ta parole ({} à rendre)", pieces(n), Monde::interet(n, Gage::Parole)), 0, Offre::Emprunter(q, n, false))); }
            if self.a_un_gage() { let n = (x.or() * 2 / 3).min(90); v.push((format!("lui emprunter {}, ta maison en gage ({} à rendre)", pieces(n), Monde::interet(n, Gage::Champs)), 0, Offre::Emprunter(q, n, true))); }
        }
        if x.or() < 5 && or >= 10 && w.dettes_de(q).is_empty() && aise > -20 && x.metier != Metier::Pretre && w.proche(q, moi) < 3 { v.push((format!("lui prêter {}, contre {} dans un an", pieces(10), Monde::interet(10, Gage::Parole)), 0, Offre::Preter(q, 10))); }
        (!v.is_empty()).then_some(v)
    }

    /// Au manoir : prêter aux puissants, et s'en souvenir devant eux.
    pub(super) fn choix_du_creancier(&self, m: Mid) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        if w.personnes[moi].maison.is_some() || w.decideur(m).is_none() { return vec![]; }
        if let Some(d) = w.dettes.iter().find(|d| d.de.maison == Some(m) && d.a.qui == moi) {
            let mut v = vec![];
            if w.maisons[m].or() >= 10 { v.push((format!("réclamer ton or : {}", pieces(d.du)), 0, Offre::Exiger(d.evt))); }
            if w.date < d.quand { return v; }
            if self.mon_fief().is_none() { if let Some(l) = w.terre_a_ceder(m) { v.push((format!("demander {} à la place", w.lieux[l].nom), 0, Offre::Saisir(d.evt))); } }
            if w.tete_de(moi).is_some_and(|t| t.par == m) { v.push(("demander qu'on oublie tes crimes à la place".into(), 0, Offre::Absoudre(d.evt))); }
            return v;
        }
        let gene = w.maisons[m].or() < if w.en_guerre(m) { 140 } else { 80 };
        if gene && w.personnes[moi].or() >= PRET_DE_MAISON && !w.dettes.iter().any(|d| d.de.maison == Some(m)) { vec![(format!("prêter {} à la maison, qui en rendra {}", pieces(PRET_DE_MAISON), Monde::interet(PRET_DE_MAISON, Gage::Parole)), 0, Offre::Financer(m))] } else { vec![] }
    }

    pub(super) fn compter(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Emprunter(q, n, gage) => {
                let gage = if gage { Gage::Champs } else { Gage::Parole };
                self.w.preter(Compte::de(q), Compte::de(moi), n, Monde::interet(n, gage), gage, &[]);
                self.parole = Some((q, if gage == Gage::Champs { "« Une belle maison. Prends-en soin pour moi. »" } else { "« Dans un an. Je n'aime pas marcher pour rien. »" }.into(), self.tic));
            }
            Offre::Preter(q, n) => {
                self.w.preter(Compte::de(moi), Compte::de(q), n, Monde::interet(n, Gage::Parole), Gage::Parole, &[]);
                self.parole = Some((q, "« Tu l'auras. Tu l'auras, je te jure. »".into(), self.tic));
            }
            Offre::Financer(m) => {
                let Some(d) = self.w.decideur(m) else { return };
                self.w.preter(Compte::de(moi), Compte { qui: d, maison: Some(m) }, PRET_DE_MAISON, Monde::interet(PRET_DE_MAISON, Gage::Parole), Gage::Parole, &[]);
                self.noter("On compte ton or sur une table plus grande que ta maison. Personne ne dit merci, mais tout le monde a retenu ton nom.".into());
            }
            Offre::Rembourser(e) => {
                let Some(d) = self.w.creance(e).cloned() else { return };
                let n = self.w.personnes[moi].or().min(d.du);
                let fini = self.w.rendre_l_argent(e, n);
                self.parole = Some((d.a.qui, if fini { "Il recompte, et range tout. « Quand tu veux. »".replace("Il", if self.w.femme(d.a.qui) { "Elle" } else { "Il" }) } else { "« C'est un début. »".into() }, self.tic));
            }
            Offre::Delai(e) => {
                let Some(d) = self.w.creance(e).cloned() else { return };
                let t = self.w.personnes[d.a.qui].traits;
                if t.compassion + self.w.opinion(d.a.qui, moi) / 2 - t.avidite / 3 > 25 { self.w.repousser(e, 4); self.parole = Some((d.a.qui, "« Quatre mois. Après, ce n'est plus moi qui viendrai. »".into(), self.tic)); }
                else { self.parole = Some((d.a.qui, "« Du temps, j'en ai déjà vendu. Tu n'as pas fini de payer le premier. »".into(), self.tic)); }
            }
            Offre::Effacer(e) => { let q = self.w.creance(e).map(|d| d.de.qui); self.w.effacer(e); if let Some(q) = q { self.parole = Some((q, "« Pourquoi ? » Puis, plus bas : « Merci. »".into(), self.tic)); } }
            Offre::Exiger(e) => self.exiger(e),
            Offre::Saisir(e) => {
                let Some(d) = self.w.creance(e).cloned() else { return };
                let terres = self.w.personnes[d.de.qui].terres;
                if self.w.saisir(e).is_none() { return; }
                if d.de.maison.is_some() { return self.noter("Le sceau tremble un peu en tombant sur la cire. Un village vaut mieux qu'une promesse.".into()); }
                let l = self.w.personnes[d.de.qui].lieu;
                // Des champs près de chez soi se gardent. Les autres se vendent.
                match &mut self.foyer { Some(f) if f.lieu == l && f.terres < 4 => { f.terres = (f.terres + terres).min(4); self.noter("Les bornes portent ton nom, maintenant. La moisson aussi.".into()); }
                    _ => { let n = self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), 20 * terres); self.noter(format!("Tu n'en as que faire, si loin. Le village les reprend : {}.", pieces(n))); } }
                self.parole = Some((d.de.qui, "« Mon père a retourné cette terre. Souviens-toi de mon visage. »".into(), self.tic));
            }
            Offre::Absoudre(e) => {
                let Some(d) = self.w.creance(e).cloned() else { return };
                self.w.absoudre(&d);
                self.noter("On biffe ton nom d'un registre, et ta créance d'un autre.".into());
            }
            _ => {}
        }
    }

    /// Il paie, il donne ce qu'il a, ou il nous rit au nez.
    fn exiger(&mut self, e: Eid) {
        let Some(d) = self.w.creance(e).cloned() else { return };
        let (q, moi) = (d.de.qui, self.moi);
        if let Some(m) = d.de.maison {
            let n = (self.w.maisons[m].or() - 10).min(d.du);
            let fini = self.w.rendre_l_argent(e, n);
            return self.noter(if fini { format!("L'intendant pose {} sur la table, pièce par pièce.", pieces(n)) } else { format!("« Voici {}. Le reste viendra. » On n'ose pas te regarder.", pieces(n.max(0))) });
        }
        let t = self.w.personnes[q].traits;
        let tot = self.w.date < d.quand;
        if t.courage > 62 && t.honneur < 50 && self.w.opinion(q, moi) < 20 { self.w.repousser(e, 0); self.parole = Some((q, "« Viens les prendre. »".into(), self.tic)); return; }
        let or = self.w.personnes[q].or();
        let n = if or >= d.du { d.du } else { or * 2 / 3 };
        let fini = self.w.rendre_l_argent(e, n);
        if !fini { self.w.retenir(q, moi, if tot { -16 } else { -8 }, e, "une dette réclamée".into()); }
        self.parole = Some((q, if fini { "« Voilà. On est quittes. »".into() } else if n > 0 { format!("Tu repars avec {}. « C'est tout. Fouille-moi, si tu veux. »", pieces(n)) } else { "Des poches retournées, des mains ouvertes. « Je n'ai rien. »".into() }, self.tic));
    }

    // ---------- Ceux qui viennent ----------

    /// Quelqu'un d'ici, sans le sou, a pris son courage à deux mains.
    pub(super) fn ecouter_une_demande(&mut self, q: Pid) {
        let n = 10;
        let mots = match self.w.dettes_de(q).len() { 0 => "« On dit que tu as de quoi. Moi, je n'ai plus de quoi. Dix pièces, et je te les rends dans l'année. »", _ => "« Je sais ce que je dois déjà. C'est pour cela que je viens. »" };
        let mut v = vec![];
        if self.w.personnes[self.moi].or() >= n { v.push((format!("lui prêter {}, contre {} dans un an", pieces(n), Monde::interet(n, Gage::Parole)), 0, Offre::Preter(q, n))); }
        self.noter(format!("{} t'attend, son bonnet à la main.", self.w.nom(q)));
        if v.is_empty() { self.parole = Some((q, "« On m'avait dit que tu avais de quoi. Tant pis. »".into(), self.tic)); } else { v.push(("le laisser repartir les mains vides".into(), 0, Offre::Ignorer(q))); self.proposer(self.w.nom(q), mots.into(), v); }
    }

    /// La dette pour laquelle on est venu nous trouver.
    pub(super) fn dette_reclamee(&self, visite: Eid) -> Option<Dette> {
        let causes = self.w.evts.get(visite).map(|e| e.causes.clone()).unwrap_or_default();
        self.w.dettes_de(self.moi).into_iter().find(|d| d.evt == visite || causes.contains(&d.evt)).cloned()
    }
    /// q vient prendre le gage, et ne discute plus.
    pub(super) fn perdre_sa_maison(&mut self, d: &Dette, q: Pid) -> bool {
        if d.gage != Gage::Champs || d.relances < 2 || self.foyer.is_none() || self.w.personnes[self.moi].or() >= d.du { return false; }
        self.foyer = None;
        self.w.prendre_la_maison(d);
        self.parole = Some((q, "« Tu as eu le temps. La clé. »".into(), self.tic));
        self.noter(format!("Ta maison est à {}, maintenant. Tu ressors avec ce que tu portes.", self.w.nom(d.a.qui)));
        true
    }
    /// On a payé celui qui venait réclamer.
    pub(super) fn payer_le_recouvreur(&mut self, d: &Dette, q: Pid, n: i64) {
        if n > 0 && self.w.rendre_l_argent(d.evt, n) { return self.noter(format!("{} comptées, et le compte est bon. {} s'en va.", majuscule(&pieces(n)), self.w.nom(q))); }
        self.w.repousser(d.evt, 1);
        if n > 0 { return self.noter(format!("{} prend {}, et regarde tes bottes. « On se reverra le mois prochain. »", self.w.nom(q), pieces(n))); }
        if let Some(i) = self.indice(self.moi) { self.corps[i].sante.meurtrir(7); }
        self.noter(format!("{} retourne tes poches, puis te plie en deux d'un coup de poing. « Le mois prochain. »", self.w.nom(q)));
    }

    /// Chaque mois : le jour approche, ou il est passé.
    pub(super) fn tenir_ses_comptes(&mut self) {
        for d in self.w.dettes.clone() {
            if d.de.qui == self.moi && d.de.maison.is_none() && d.quand == self.w.date + 1 { self.noter(format!("Le mois prochain, tu dois {} à {}.", pieces(d.du), self.w.nom(d.a.qui))); }
            if d.a.qui == self.moi && d.a.maison.is_none() && d.quand == self.w.date && !d.labeur { self.noter(format!("{} devait te rendre {} ce mois-ci.", self.w.nom(d.de.qui), pieces(d.du))); }
        }
    }
}
