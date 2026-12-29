//! La foi vue de près : l'autel où l'on ne vous touche pas, les tombes devant lesquelles on s'agenouille, et ce qu'on se dit à voix basse.
//!
//! Repères : L'asile (`Asile`), les tombes et leurs pèlerins (`Saint`, `Pelerin`), les prêches (`Heresie`, `Credo`), les torches contre les mages. Qui a l'asile n'est pas arrêté : `arreter()` le refuse, seul `violer_l_asile()` passe outre. Aussi : `src/sim/foi.rs`.

use super::*;

/// Le temps que des hommes en armes passent devant une chapelle avant de s'en aller.
const DEVANT_LA_PORTE: u64 = 25 * TICS_PAR_SECONDE;

impl Bulle {
    /// Ce qu'on lit au-dessus de la chapelle.
    pub fn nom_de_la_chapelle(&self) -> String { match self.w.saint_de(self.lieu).filter(|_| self.route.is_none()) { Some(s) => format!("Chapelle {}", de(&self.w.personnes[s.qui].prenom)), None => "Chapelle".into() } }
    /// q marche-t-il vers une tombe, ou en revient-il ? À l'écran, il porte la bure.
    pub fn en_pelerinage(&self, q: Pid) -> bool { self.w.pelerins.iter().any(|k| k.qui == q) }
    /// Sommes-nous là où l'on n'entre pas l'épée au poing ?
    pub(super) fn a_l_autel(&self) -> bool {
        self.route.is_none() && self.w.asile_de(self.moi).is_some_and(|a| a.lieu == self.lieu)
            && self.plan.premier(Usage::Chapelle).is_some_and(|b| self.corps_de(self.moi).is_some_and(|c| self.est_dans(c, b) || carre((c.x.div_euclid(CASE), c.y.div_euclid(CASE)), self.plan.batiments[b].porte) <= 4))
    }
    /// Ceux qui venaient nous prendre s'arrêtent au seuil. Vrai s'il faut les laisser attendre.
    pub(super) fn arreter_au_seuil(&mut self, chef: usize, affaire: Affaire, fin: &mut u64) -> bool {
        if affaire == Affaire::Piller || affaire.paisible() || !self.a_l_autel() { return false; }
        self.corps[chef].chemin.clear();
        if *fin > self.tic + DEVANT_LA_PORTE {
            *fin = self.tic + DEVANT_LA_PORTE;
            let q = self.corps[chef].qui;
            self.parole = Some((q, "« Tu finiras bien par sortir. »".into(), self.tic));
            self.noter(format!("{} s'arrête au seuil, et ne le passe pas. Derrière toi, on continue de prier.", self.w.nom(q)));
        }
        true
    }

    // ---------- À la chapelle ----------

    pub(super) fn choix_de_la_chapelle(&self) -> (String, Choses) {
        let (w, moi, l) = (&self.w, self.moi, self.lieu);
        let (mut v, mut mots): (Choses, String) = (vec![], String::new());
        if let Some(q) = w.pretre_de(l).filter(|&q| w.opinion(q, moi) > -30) {
            if w.asile_de(moi).is_some() {
                mots = "Ici, personne ne te touchera. Dehors, c'est autre chose.".into();
                v.push(("dormir sur la paille, derrière l'autel".into(), 0, Offre::Dormir));
                // Qui se cache derrière un autel a rarement la bourse pleine : on donne ce qu'on a, et le seigneur compte.
                if let Some(t) = w.tete_de(moi) {
                    let (lui, or, voulu) = (if w.femme(q) { "la prêtresse" } else { "le prêtre" }, w.personnes[moi].or(), (t.somme / 2).max(5));
                    if or > 0 { v.push((format!("payer {lui} pour qu'on plaide ta grâce"), or.min(voulu), Offre::Intercession(voulu))); }
                    else if self.supplie != Some(w.date) { v.push((format!("supplier {lui} de plaider ta grâce, les mains vides"), 0, Offre::Intercession(voulu))); }
                }
            } else if w.prix_de_sa_tete(moi) > 0 && w.lieux[l].hameau.is_none() { v.push(("demander asile".into(), 0, Offre::Asile(q))); }
        }
        if let Some(s) = w.saint_de(l).filter(|_| self.dernier_voeu.is_none_or(|d| w.date - d >= 12)) {
            for (voeu, m) in [(Voeu::Remords, "pour ceux à qui tu as fait du tort"), (Voeu::Rancune, "pour ne plus haïr"), (Voeu::Guerison, "pour que ta tête se taise")] {
                let utile = match voeu { Voeu::Remords => w.vivants.iter().any(|&q| w.pire_contre(q, moi).is_some_and(|s| w.poids_actuel(&s) < -20)), Voeu::Rancune => w.personnes[moi].souvenirs.iter().any(|s| s.poids < -30),
                    Voeu::Guerison => w.personnes[moi].don != Don::Aucun && w.personnes[moi].raison < 90, Voeu::Ferveur => true };
                if utile { v.push((format!("t'agenouiller sur la tombe {}, {m}", de(&w.personnes[s.qui].prenom)), 0, Offre::Prier(voeu))); }
            }
            if mots.is_empty() { mots = format!("Des cierges, des béquilles pendues au mur, et le nom {} usé par les doigts.", de(&w.personnes[s.qui].prenom)); }
        } else if let Some(s) = w.saints.iter().filter(|s| s.lieu != l).min_by_key(|s| ((w.lieux[s.lieu].x - w.lieux[l].x).pow(2) + (w.lieux[s.lieu].y - w.lieux[l].y).pow(2), s.lieu)) {
            if mots.is_empty() { mots = format!("On parle d'une tombe, à {}, où les gens s'agenouillent. Celle {}.", w.lieux[s.lieu].nom, de(&w.nom(s.qui))); }
        }
        if let Some(h) = w.heresie_de(moi) { v.push((format!("renier les {} devant l'autel", h.nom), 0, Offre::Abjurer)); }
        (mots, v)
    }

    // ---------- À voix basse ----------

    pub(super) fn parler_de_foi(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || self.trompe(q) { return None; }
        let (sien, mien) = (w.heresie_de(q), w.heresie_de(moi));
        let mut v: Choses = vec![];
        match (sien, mien) {
            (Some(h), None) if w.opinion(q, moi) > -10 => v.push((format!("écouter ce que disent les {}, et les suivre", h.nom), 0, Offre::Croire(q))),
            (None, Some(h)) if !self.preches.iter().any(|x| x.0 == q && w.date - x.1 < 6) => v.push((format!("lui parler des {}", h.nom), 0, Offre::Precher(q))),
            _ => {}
        }
        if let Some(h) = sien { if !self.guide(q) && mien.is_none() && w.personnes[q].maison.is_none() && self.route.is_none() && w.lieux[self.lieu].hameau.is_none() && !w.audiences.iter().any(|a| a.accuse == q) { v.push((format!("l'accuser de suivre les {}", h.nom), 0, Offre::Livrer(q))); } }
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn vivre_sa_foi(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Asile(q) => {
                self.w.donner_asile(moi, q);
                self.parole = Some((q, "« Pose ton arme là. Ici, tu es à eux, et à personne d'autre. »".into(), self.tic));
                self.noter("Tant que tu restes dans la chapelle, on ne te prendra pas.".into());
            }
            Offre::Intercession(voulu) => {
                let Some(q) = self.w.pretre_de(l) else { return };
                if prix == 0 { self.supplie = Some(self.w.date); }
                // Une bourse aide, mais c'est le seigneur qui décide.
                let d = self.w.decideur(self.w.lieux[l].proprietaire);
                let n = 45 - (30 * (voulu - prix).max(0) / voulu) as i32 + d.map_or(0, |d| self.w.personnes[d].traits.piete / 4 + self.w.opinion(d, moi) / 4);
                if self.alea.pct(n.clamp(8, 85)) && self.w.gracier_sur_l_autel(moi).is_some() { self.parole = Some((q, "« C'est fait. Il n'a pas souri, mais il a signé. »".into(), self.tic)); }
                else { self.parole = Some((q, if prix > 0 { "« Il a pris l'or pour les pauvres, et gardé ton nom sur sa liste. »" } else { "« Il m'a écouté jusqu'au bout. Puis il a demandé ce que tu donnais. »" }.into(), self.tic)); }
            }
            Offre::Prier(voeu) => {
                let Some(s) = self.w.saint_de(l).copied() else { return };
                self.dernier_voeu = Some(self.w.date);
                self.w.exaucer(moi, l, voeu, s.evt);
                if voeu == Voeu::Remords { self.w.se_repentir(moi); }
                self.noter(match voeu { Voeu::Remords => "Tu dis leurs noms, un par un. Il se trouvera quelqu'un pour raconter que tu l'as fait.",
                    Voeu::Rancune => "Tu cherches ta colère, et tu en trouves un peu moins.", _ => "Un moment, il n'y a que le bruit de la cire. Cela faisait longtemps." }.into());
            }
            Offre::Abjurer => { self.w.abjurer(moi); self.noter("Tu répètes les mots qu'on te souffle. Certains, dans le fond, ont baissé les yeux.".into()); }
            Offre::Croire(q) => {
                let Some(k) = self.w.heresies.iter().position(|h| h.gens.contains(&q)) else { return };
                self.w.convertir(moi, q, k);
                let mots = match self.w.heresies[k].credo { Credo::Pauvrete => "« L'or n'a jamais nourri personne. Il faut quelqu'un pour le dire. »",
                    Credo::Flammes => "« Il y a des mains qui font ce que les mains ne font pas. Tu sais de quoi je parle. »", Credo::Don => "« Ceux qu'on brûle sont ceux qu'on devrait écouter. »" };
                self.parole = Some((q, mots.into(), self.tic));
            }
            Offre::Precher(q) => {
                self.preches.push((q, self.w.date));
                let Some(k) = self.w.heresies.iter().position(|h| h.gens.contains(&moi)) else { return };
                if self.w.ecouterait(q, moi, k) && self.alea.pct(60) { self.w.convertir(q, moi, k); self.parole = Some((q, "Un long silence. « Et vous vous retrouvez où ? »".into(), self.tic)); }
                else {
                    self.parole = Some((q, "« Parle moins fort. Et parles-en à quelqu'un d'autre. »".into(), self.tic));
                    // Un prêtre n'entend pas cela sans rien faire.
                    if self.w.personnes[q].metier == Metier::Pretre && self.w.opinion(q, moi) < 30 { self.w.accuser_d_heresie(q, moi); self.noter(format!("{} te suit des yeux jusqu'au bout de la place.", self.w.nom(q))); }
                }
            }
            Offre::Livrer(q) => {
                if !self.w.accuser_d_heresie(moi, q) { return; }
                self.parole = Some((q, "« Toi, tu me vends ? Toi ? »".into(), self.tic));
                self.noter(if self.w.heresie_de(q).is_some() { format!("On jugera {} le mois prochain.", self.w.nom(q)) } else { format!("{} s'est renié{} avant qu'on le lui demande.", self.w.nom(q), self.w.e(q)) });
            }
            _ => {}
        }
    }
}
