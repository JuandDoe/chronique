//! Le joueur vieillit comme les autres : ce qu'il en sent, à qui il transmet, et de qui il apprend encore. Les règles du corps sont dans `sim/age.rs`.
//!
//! Repères : Vieillir : `declin()`, `tremblement()`, les cicatrices (`marquer()`), maîtres et élèves (`Ecole`, `Matiere`). `savoir()` compte la main qui tremble, `su()` non. Aussi : `src/sim/age.rs`.

use super::*;

const PASSE_D_ARMES: i64 = 6;

impl Bulle {
    /// Ce qu'on peut se transmettre avec q, dans un sens ou dans l'autre.
    pub(super) fn parler_de_la_suite(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || !w.adulte(moi) || self.menace().is_some() { return None; }
        let nom = &w.personnes[q].prenom;
        let mut v = vec![];
        match w.ecole_de(moi).map(|k| &w.ecoles[k]) {
            Some(k) if k.eleve == q && k.maitre == moi && self.exercice != Some(w.date) => v.push((format!("faire travailler {nom} : {}", k.quoi.nom()), 0, Offre::Entrainer)),
            Some(_) => {}
            None => if let Some(m) = w.a_transmettre(moi).filter(|&m| w.peut_apprendre(moi, q, m) && w.opinion(q, moi) >= 10 && !w.a_l_ecart(q) && w.compagnie_de(q).is_none()) { v.push((format!("prendre {nom} pour élève : {}", m.nom()), 0, Offre::Former(q, m))); }
        }
        let sien = w.eleve_de(moi) == Some(q);
        if let Some(r) = w.relique_de(moi, Chose::Lame).filter(|_| sien && w.relique_de(q, Chose::Lame).is_none()) { v.push((format!("lui donner {}", w.nom_de_relique(r)), 0, Offre::Leguer(q))); }
        // Un vieux bras sait des choses qu'un jeune n'a pas encore payées.
        let vieux = w.age(q) >= 40 && w.personnes[q].traits.armes >= w.personnes[moi].traits.armes + 8 && w.opinion(q, moi) >= 0;
        if vieux && self.route.is_none() && self.passe != Some(w.date) && (7..17).contains(&self.heure().0) { v.push((format!("apprendre à te battre avec {nom}"), PASSE_D_ARMES, Offre::Escrime(q))); }
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn transmettre_ou_apprendre(&mut self, o: Offre, prix: i64) {
        let moi = self.moi;
        match o {
            Offre::Former(q, m) => {
                self.w.prendre_un_eleve(moi, q, m);
                self.parole = Some((q, "« Je viendrai tous les matins. Même s'il pleut. »".into(), self.tic));
                self.noter(format!("{} apprendra de toi : {}.", self.w.nom(q), m.nom()));
            }
            Offre::Entrainer => {
                let Some(k) = self.w.ecole_de(moi) else { return };
                let (q, m) = (self.w.ecoles[k].eleve, self.w.ecoles[k].quoi);
                self.exercice = Some(self.w.date);
                if !self.s_appliquer(4) { return self.noter("La leçon s'arrête là.".into()); }
                let avant = self.w.niveau(q, m);
                self.w.enseigner_a(k, 30);
                let (n, nom) = (self.w.niveau(q, m), self.w.nom(q));
                self.noter(if self.w.ecoles[k].fin.is_some() { format!("{nom} fait tout ce que tu fais, et plus vite. Tu n'as plus rien à lui montrer.") }
                    else if n > avant { format!("Tu montres, {nom} refait, tu remontres. Ça rentre : {} {n}.", m.nom()) } else { format!("Tu montres, {nom} refait, tu remontres. Demain, peut-être.") });
            }
            Offre::Leguer(q) => {
                let cause = self.w.ecoles.iter().rev().find(|k| k.maitre == moi && k.eleve == q).map(|k| k.evt);
                let nom = self.w.relique_de(moi, Chose::Lame).map(|r| self.w.nom_de_relique(r));
                if cause.and_then(|e| self.w.donner_sa_lame(moi, q, e)).is_none() { return; }
                if let Some(i) = self.indice(moi) { if self.corps[i].arme == Arme::Epee { self.corps[i].arme = Arme::Poings; } }
                self.ceindre_les_lames();
                self.parole = Some((q, "« … » Aucun mot ne vient, et c'est mieux.".into(), self.tic));
                self.noter(format!("{} pend à un autre côté que le tien.", nom.unwrap()));
            }
            Offre::Escrime(q) => {
                self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), prix);
                self.passe = Some(self.w.date);
                if !self.s_appliquer(5) { return self.noter("La leçon s'arrête là.".into()); }
                let ecart = self.w.personnes[q].traits.armes - self.w.personnes[moi].traits.armes;
                self.w.personnes[moi].traits.armes += (1 + ecart / 15).max(1);
                self.noter(format!("{} te met par terre onze fois. La douzième, tu as vu venir : armes {}.", self.w.nom(q), self.w.personnes[moi].traits.armes));
            }
            _ => {}
        }
    }

    /// Chaque année, le mois de sa naissance : ce que le corps ne fait plus.
    pub(super) fn sentir_les_ans(&mut self) {
        let (w, moi) = (&self.w, self.moi);
        if (w.date - w.personnes[moi].naissance).rem_euclid(12) != 0 { return; }
        let t = match w.poids_des_ans(moi) {
            _ if (1..=2).contains(&w.tremblement(moi)) => "Ta main tremble. Tu la caches sous l'autre.",
            33 => "Ce matin, quelque chose a craqué. Ce n'était pas le lit.",
            40 => "Tu te lèves en deux fois, maintenant.",
            48 => "Les jeunes marchent devant, et c'est toi qui dis de ralentir.",
            55 => "L'épée n'a pas changé. Elle pèse plus lourd.",
            65 => "On te laisse la place près du feu, sans que tu demandes.",
            72 => "Tu comptes ceux de ton âge. Une main suffit.",
            _ => return,
        };
        self.noter(t.into());
    }
}
