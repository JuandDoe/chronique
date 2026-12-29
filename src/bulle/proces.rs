//! Être jugé, ou se mêler du procès d'un autre : les témoins qu'on achète, ce qu'on dit au juge, et la corde. Les règles sont dans `sim/proces.rs`.
//!
//! Repères : Les audiences (`Audience`) : témoins, faux témoins, plaidoiries, sentences ; l'exil et l'échafaud du joueur. Aussi : `src/sim/proces.rs`.

use super::*;

const SILENCE: i64 = 12;
const EPICES: i64 = 25;
/// Combien de mois on reste chassé d'une terre.
const EXIL: i32 = 36;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Defense { Sang, Nier, Avouer, Renier, Accuser(Pid), Acheter, Fer }

impl Bulle {
    /// Les affaires qui se jugeront ici, la nôtre d'abord.
    fn affaires_d_ici(&self) -> Vec<&Audience> {
        let mut v: Vec<&Audience> = self.w.audiences.iter().filter(|a| a.lieu == self.lieu && self.route.is_none() && self.w.vivant(a.accuse)).collect();
        v.sort_by_key(|a| (a.accuse != self.moi, a.accuse));
        v
    }

    // ---------- Avant ----------

    pub(super) fn recevoir_la_convocation(&mut self, q: Pid) {
        let Some(a) = self.w.audiences.iter().find(|a| a.accuse == self.moi) else { return };
        let t = Plume::new(&self.w).texte(&format!("On te juge {}, {}. Tu as jusqu'à la fin du mois prochain pour te présenter au manoir.", crate::sim::al(a.lieu), a.pourquoi), false);
        self.noter(t);
        self.parole = Some((q, "« Viens parler devant lui. Ou cours. »".into(), self.tic));
    }

    /// Même celui qui nous hait doit nous entendre.
    pub(super) fn attendu_au_tribunal(&self) -> bool { self.w.audiences.iter().any(|a| a.accuse == self.moi && a.lieu == self.lieu) }

    pub(super) fn choix_du_tribunal(&self) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        let mut v = vec![];
        for a in self.affaires_d_ici().into_iter().take(3) {
            if a.accuse == moi { v.push((format!("comparaître, {}", a.pourquoi), 0, Offre::Comparaitre)); continue; }
            if v.len() > 2 || a.plaignant == moi || a.appuis.iter().any(|&(q, e)| q == moi && w.evts[e].titre.contains("témoigne")) || self.guide(a.accuse) && w.juge_de(a).is_none() { continue; }
            let nom = w.nom(a.accuse);
            v.push((format!("parler au juge pour {nom}, qu'on accuse {}", a.pourquoi), 0, Offre::Temoigner(a.accuse, true)));
            v.push((format!("parler contre {nom}"), 0, Offre::Temoigner(a.accuse, false)));
        }
        v
    }

    /// Quelqu'un d'ici ira parler. Il peut encore changer d'avis.
    pub(super) fn parler_du_proces(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if self.guide(q) || !w.adulte(q) { return None; }
        let a = self.affaires_d_ici().into_iter().find(|a| w.temoins_de(a).contains(&q) || a.accuse == moi && w.opinion(q, moi) >= 12 && a.plaignant != q && !a.appuis.iter().any(|x| x.0 == q))?;
        if !w.temoins_de(a).contains(&q) { return Some(vec![("lui demander de parler pour toi au procès".into(), 0, Offre::Requerir(q))]); }
        let de_qui = if a.accuse == moi { "toi".into() } else { w.nom(a.accuse) };
        Some(vec![(format!("acheter son silence, au procès contre {de_qui}"), SILENCE, Offre::Museler(q, a.accuse, SILENCE)), ("lui faire peur, pour le même silence".into(), 0, Offre::Museler(q, a.accuse, 0))])
    }

    // ---------- L'audience ----------

    fn comparaitre(&mut self) {
        let Some(a) = self.w.audiences.iter().find(|a| a.accuse == self.moi).cloned() else { return };
        let Some(j) = self.w.juge_de(&a) else { return self.noter("Il n'y a plus personne pour te juger.".into()) };
        let (w, moi) = (&self.w, self.moi);
        let n = w.temoins_de(&a).len();
        let ton = match w.balance(&a, j) { ..=-49 => "On a déjà choisi les planches.", -48..=-15 => "Le juge ne te regarde pas.", -14..=20 => "Le juge attend, les mains à plat.", _ => "Le juge a l'air de s'ennuyer. C'est bon signe." };
        let mots = format!("{ton} {}", match n { 0 => "Personne ne s'est levé contre toi.".into(), 1 => "Quelqu'un est venu parler contre toi.".into(), n => format!("Ils sont {n} à attendre leur tour, contre toi.") });
        let mut v: Choses = vec![("tout nier".into(), 0, Offre::Plaider(Defense::Nier)), ("avouer, et demander grâce".into(), 0, Offre::Plaider(Defense::Avouer))];
        if a.pourquoi == "pour hérésie" { v.push(("renier ce que tu crois, devant tout le monde".into(), 0, Offre::Plaider(Defense::Renier))); }
        if w.personnes[moi].or() >= EPICES { v.push(("faire passer une bourse au juge".into(), EPICES, Offre::Plaider(Defense::Acheter))); }
        if let Some(Sujet::Meurtre { victime, .. }) = a.rumeur.map(|r| w.rumeurs[r].sujet) { for x in w.faux_coupables(moi, victime).into_iter().filter(|&x| !self.guide(x) && x != j).take(2) { v.push((format!("dire que c'était {}", w.nom(x)), 0, Offre::Plaider(Defense::Accuser(x)))); } }
        if let Some((_, n)) = w.prix_du_sang(&a) { v.push((format!("payer le prix du sang à {}", w.nom(a.plaignant)), n, Offre::Plaider(Defense::Sang))); }
        let p = a.plaignant;
        if w.vivant(p) && w.adulte(p) && w.age(p) < 60 && p != j && !self.guide(p) { v.push((format!("demander que le fer décide, contre {}", w.nom(p)), 0, Offre::Plaider(Defense::Fer))); }
        self.proposer(format!("Devant {}", w.nom(j)), mots, v);
    }

    fn se_defendre(&mut self, d: Defense) {
        let moi = self.moi;
        let Some(mut a) = self.w.audiences.iter().find(|a| a.accuse == moi).cloned() else { return };
        let Some(j) = self.w.juge_de(&a) else { return };
        let (t, tj) = (self.w.personnes[moi].traits, self.w.personnes[j].traits);
        let mut effet = 6 * self.bande.iter().filter(|&&q| self.w.opinion(q, moi) > 20 && self.indice(q).is_some()).count().min(3) as i32 + self.alea.i32(-12, 12);
        match d {
            Defense::Sang => {
                if !self.w.payer_le_sang(&a, vec![a.evt]) { return; }
                self.comptoir = None;
                if self.captif.is_some() { self.liberer(); }
                return self.noter("On compte les pièces à voix haute. À la dernière, la salle se vide.".into());
            }
            Defense::Nier => effet += if self.alea.pct((45 + t.ruse / 2 - tj.ruse / 3).clamp(10, 90)) { self.noter("Tu ne te coupes pas une seule fois.".into()); 22 } else { self.noter("Une date, un détail, et tout le monde a compris.".into()); -14 },
            Defense::Renier => { self.w.abjurer(moi); effet += 70; self.noter("Tu le dis assez fort pour que le fond de la salle entende.".into()); }
            Defense::Avouer => effet += 5 + tj.compassion / 3 + tj.piete / 6,
            Defense::Acheter => {
                let pris = tj.avidite + self.alea.i32(-15, 15) > tj.honneur;
                if pris { self.w.payer(Bourse::Maison(self.w.suzerain(moi)), Bourse::Personne(j), EPICES); }
                self.noter(if pris { "La bourse disparaît dans une manche." } else { "Le juge pose la bourse au milieu de la table, et demande à qui elle est." }.into());
                effet += if pris { 38 } else { -26 };
            }
            Defense::Accuser(x) => {
                let Some(Sujet::Meurtre { victime, .. }) = a.rumeur.map(|r| self.w.rumeurs[r].sujet) else { return };
                let cru = self.w.mentir(moi, j, x, victime);
                a = match self.w.audiences.iter().find(|a| a.accuse == moi) { Some(a) => a.clone(), None => return };
                effet += if cru { self.noter(format!("Toute la salle se tourne vers la porte. Quelqu'un court déjà chez {}.", self.w.nom(x))); 40 } else { self.noter("« Un nom de plus. C'est facile, un nom. »".into()); -20 };
            }
            Defense::Fer => {
                let q = a.plaignant;
                self.liberer();
                let Some(i) = self.indice(moi) else { return };
                let c = self.case(i);
                self.placer_sur(q, (c.0 + 4, c.1 + 1));
                self.jugement = Some((a.clone(), j));
                return self.se_battre_pour_sa_tete(q, a.evt);
            }
        }
        let s = self.w.balance(&a, j) + effet;
        // On ne pend pas quelqu'un qui vient d'avouer en pleurant. En général.
        let v = if s < self.w.seuil_de_la_corde(a.lieu) && !(d == Defense::Avouer && s > -90) { Verdict::Mort } else if s < 5 { Verdict::Exil } else { Verdict::Grace };
        self.entendre_la_sentence(&a, j, v);
    }

    pub(super) fn entendre_la_sentence(&mut self, a: &Audience, j: Pid, v: Verdict) {
        let moi = self.moi;
        let m = self.w.lieux[a.lieu].proprietaire;
        let e = self.w.condamner(a, j, v);
        self.comptoir = None;
        match v {
            Verdict::Grace => { self.w.solder_sa_tete(moi, self.lieu); if self.captif.is_some() { self.liberer(); } self.noter("« Qu'on le laisse partir. »".replace("le laisse", if self.w.femme(moi) { "la laisse" } else { "le laisse" }) + " Dehors, l'air a un goût."); }
            Verdict::Exil => {
                self.w.solder_sa_tete(moi, self.lieu);
                if self.captif.is_some() { self.liberer(); }
                self.exils.retain(|x| x.0 != m);
                self.exils.push((m, self.w.date + EXIL, e));
                self.noter(format!("Trois ans sans remettre les pieds sur les terres de la maison {}. On te regarde partir.", self.w.nom_maison(m)));
                self.eloigner();
            }
            Verdict::Mort => {
                self.etre_jete_au_cachot_de(m, None);
                // À l'aube : il reste une nuit, ou ce qu'il en reste.
                let aube = (self.tic / JOUR + 1) * JOUR + 6 * HEURE;
                self.echafaud = Some((aube, j, e));
                self.comptoir = None;
                self.noter("Dans la cour, on cloue des planches. Ce sera à l'aube.".into());
            }
        }
    }

    /// Le jour se lève. Rend vrai s'il s'est levé sans nous.
    pub(super) fn monter_a_l_echafaud(&mut self) -> bool {
        let Some((aube, j, e)) = self.echafaud else { return false };
        if self.tic < aube { return false; }
        self.echafaud = None;
        self.captif = None;
        self.comptoir = None;
        if let Some(i) = self.indice(self.moi) { let c = self.corps.remove(i); self.depouilles.push(Depouille { qui: c.qui, x: c.x, y: c.y, cap: c.cap, arme: Arme::Poings }); }
        self.w.executer(self.moi, j, e);
        self.noter("Le ciel est rose. On te demande si tu as quelque chose à dire.".into());
        true
    }

    /// Sur une terre d'où l'on est chassé, quelqu'un finit par nous reconnaître.
    pub(super) fn etre_reconnu_en_exil(&mut self) {
        let date = self.w.date;
        self.exils.retain(|x| x.1 > date);
        if self.route.is_some() || self.captif.is_some() || self.groupe.is_some() || self.w.masque_de(self.moi).is_some() || !(7..21).contains(&self.heure().0) { return; }
        let m = self.w.lieux[self.lieu].proprietaire;
        let Some(&(_, _, e)) = self.exils.iter().find(|x| x.0 == m) else { return };
        if self.indice(self.moi).is_some_and(|i| self.debout(i) && self.tranquille(i)) && self.alea.pct(22) {
            self.noter("Quelqu'un te montre du doigt. Tu n'as plus le droit d'être ici.".into());
            self.donner_l_alarme(e);
        }
    }

    pub(super) fn passer_en_justice(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Comparaitre => {
                if let Some(k) = self.captif { if !self.w.audiences.iter().any(|a| a.accuse == moi) { let m = self.w.lieux[self.lieu].proprietaire; self.w.demander_un_proces(moi, m, k.evt); } }
                self.comparaitre();
            }
            Offre::Plaider(d) => self.se_defendre(d),
            Offre::Temoigner(c, pour) => {
                self.w.temoigner(moi, c, pour);
                self.noter(format!("Le greffier écrit ton nom à côté de celui {}.", de(&self.w.nom(c))));
            }
            Offre::Museler(q, c, or) => {
                // Le prix vient d'être versé au village : il repasse par nous pour aller à q.
                self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(moi), or);
                let ok = self.w.faire_taire(moi, q, c, or);
                self.parole = Some((q, match (ok, or) { (true, 0) => "« D'accord. D'accord. Je n'étais pas là. »", (true, _) => "« De quel procès tu parles ? »",
                    (false, 0) => "« Le juge saura cela aussi. »", (false, _) => "« Je garde ton or, et ma langue. » Le sourire ne te plaît pas." }.into(), self.tic));
            }
            Offre::Requerir(q) => {
                let t = self.w.personnes[q].traits;
                if t.courage + self.w.opinion(q, moi) > 62 { self.w.temoigner(q, moi, true); self.parole = Some((q, "« J'irai. Et je dirai ce que je sais de toi. »".into(), self.tic)); }
                else { self.parole = Some((q, "« J'ai une famille. Tu comprends. »".into(), self.tic)); }
            }
            _ => {}
        }
    }
}
