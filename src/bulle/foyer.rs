//! Un toit, des terres, quelqu'un qui attend, et ceux qui continueront après nous. Et le récit de tout cela.

use super::*;
use std::collections::BTreeSet;

const MAISON: i64 = 40;
const TERRE: i64 = 30;

/// La maison du joueur, et les champs qui vont avec.
#[derive(Clone, Copy, Debug)]
pub struct Foyer { pub lieu: Lid, toit: usize, pub terres: i64 }

impl Foyer {
    /// La première cabane d'un hameau.
    pub(super) fn new(lieu: Lid) -> Foyer { Foyer { lieu, toit: 0, terres: 0 } }
    /// La maison où quelqu'un vivait déjà.
    pub(super) fn de(lieu: Lid, toit: usize, terres: i64) -> Foyer { Foyer { lieu, toit, terres } }
    pub(super) fn valeur(&self) -> i64 { MAISON + TERRE * self.terres }
}

/// Une des vies jouées dans ce monde.
#[derive(Clone, Copy, Debug)]
pub struct Vie { pub qui: Pid, pub debut: Date }

impl Bulle {
    // ---------- Le toit ----------

    /// Le bâtiment où l'on vit, si l'on est dans ce village. Un plan peut changer quand un seigneur s'y installe.
    pub fn chez_nous(&self) -> Option<usize> {
        let f = self.foyer.filter(|f| f.lieu == self.lieu && self.route.is_none())?;
        self.plan.batiments.get(f.toit).filter(|b| b.usage == Usage::Logis).map(|_| f.toit).or(self.plan.premier(Usage::Logis))
    }
    /// Ceux qui vivent sous ce toit : le joueur, son conjoint, leurs enfants encore petits.
    pub(super) fn sous_notre_toit(&self, p: Pid) -> Option<usize> {
        let w = &self.w;
        let q = &w.personnes[p];
        let nous = p == self.moi || self.maisonnee.restes.contains(&p) || q.conjoint == Some(self.moi) || !w.adulte(p) && (q.pere == Some(self.moi) || q.mere == Some(self.moi));
        if nous { self.chez_nous().filter(|&b| !self.brule(b)) } else { None }
    }

    /// Deux des maisons où personne ne dort sont à vendre, à qui n'en a pas.
    pub fn a_vendre(&self, b: usize) -> bool {
        if self.foyer.is_some() || self.route.is_some() { return false; }
        let pris: BTreeSet<usize> = self.w.par_lieu[self.lieu].iter().map(|&p| self.logis(p)).collect();
        (0..self.plan.batiments.len()).filter(|k| self.plan.batiments[*k].usage == Usage::Logis && !pris.contains(k)).take(2).any(|k| k == b)
    }

    pub(super) fn choix_du_logis(&self, b: usize) -> Option<(String, Choses)> {
        if self.chez_nous() == Some(b) {
            let f = self.foyer?;
            let grain = self.w.lieux[f.lieu].hameau.as_ref().map(|_| self.w.lieux[f.lieu].grenier);
            let mut v = vec![("dormir dans ton lit, et te remettre".to_string(), 0, Offre::Dormir)];
            v.push(if f.terres > 0 || grain.is_some_and(|n| n > 0) { ("manger ce que donne ta terre".into(), 0, Offre::Manger) } else { ("cuisiner".into(), 1, Offre::Manger) });
            v.extend(self.choix_de_la_reserve());
            if grain.is_some() { v.extend(self.choix_du_maitre()); return Some((self.etat_de_siege(), v)); }
            if f.terres < 4 { v.push(("acheter un champ : huit pièces par moisson".into(), self.w.prix(self.lieu, Bien::Champ), Offre::Defricher)); }
            return Some((match f.terres { 0 => "Quatre murs, et ils sont à toi.".into(), 1 => "Un champ porte ton nom.".into(), n => format!("{n} champs portent ton nom.") }, v));
        }
        if self.a_vendre(b) { return Some(("Des volets clos, de la poussière. Personne ne vit ici.".into(), vec![("acheter cette maison".into(), MAISON, Offre::Acquerir(b))])); }
        None
    }

    // ---------- Se plaire ----------

    /// Ce qu'on peut dire à quelqu'un qui est libre, adulte, et qui nous regarde sans déplaisir.
    pub(super) fn courtiser(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        let x = &w.personnes[q];
        if !w.adulte(q) || !w.adulte(moi) || w.personnes[moi].conjoint.is_some() || x.conjoint.is_some() || x.maison.is_some() || w.proche(q, moi) > 0 || w.promis(q).is_some() { return None; }
        if (w.age(q) - w.age(moi)).abs() > 20 || w.opinion(q, moi) < 0 { return None; }
        let mut v = vec![];
        if self.soirees.get(&q) != Some(&w.date) { v.push((format!("proposer à {} de passer la soirée ensemble", x.prenom), 1, Offre::Soiree(q))); }
        if w.opinion(q, moi) >= 35 && (self.foyer.is_some() || w.personnes[moi].maison.is_some()) { v.push((format!("demander {} en mariage", x.prenom), 0, Offre::Epouser(q))); }
        (!v.is_empty()).then_some(v)
    }

    pub(super) fn s_etablir(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Acquerir(b) => {
                self.foyer = Some(Foyer { lieu: l, toit: b, terres: 0 });
                self.w.s_installer(moi, l);
                // Le décor change : une enseigne de moins.
                self.scene += 1;
                self.noter("La clé est lourde. C'est chez toi.".into());
            }
            Offre::Defricher => { let (l, n) = (self.lieu, self.w.prix(self.lieu, Bien::Champ)); self.w.retenir_le_prix(l, Bien::Champ, n * 105 / 100); if let Some(f) = &mut self.foyer { f.terres += 1; } self.noter("Un champ de plus. À la moisson, il paiera.".into()); }
            Offre::Soiree(q) => {
                self.soirees.insert(q, self.w.date);
                let e = self.w.passer_la_soiree(moi, q, l);
                let t = if e { "« On pourrait recommencer. »" } else { "« C'était… une soirée. »" };
                self.parole = Some((q, t.into(), self.tic));
            }
            Offre::Epouser(q) => {
                let maison = self.w.personnes[moi].maison.map(|m| self.w.maisons[m].siege);
                let Some(chez) = maison.or(self.foyer.map(|f| f.lieu)) else { return };
                self.w.epouser(moi, q);
                self.w.placer(q, chez);
                self.noter(format!("{} dit oui. Tout le village est venu, même ceux qui ne t'aiment pas.", self.w.nom(q)));
            }
            _ => {}
        }
    }

    /// Chaque mois : la moisson, et ceux qui rentrent à la maison.
    pub(super) fn tenir_le_foyer(&mut self) {
        let Some(f) = self.foyer else { return };
        if let Some(q) = self.w.personnes[self.moi].conjoint.filter(|&q| self.w.personnes[q].maison.is_none() && self.w.vivant(q) && !self.bande.contains(&q) && self.w.personnes[q].lieu != f.lieu) { self.w.demenager(q, f.lieu); }
        if self.w.date.rem_euclid(12) == 8 && f.terres > 0 {
            let n = self.w.payer(Bourse::Lieu(f.lieu), Bourse::Personne(self.moi), 8 * f.terres);
            self.noter(format!("La moisson de tes champs : {}.", pieces(n)));
        }
    }

    // ---------- Après nous ----------

    /// Quelqu'un de notre sang, ou qui partageait notre toit. À défaut, celui à qui l'on a tout appris.
    pub fn heritier(&self) -> Option<Pid> {
        let w = &self.w;
        let x = &w.personnes[self.moi];
        // Qui menait une maison laisse la place à celui qui l'a prise, même s'il l'a volée.
        if let Some(m) = x.maison.filter(|&m| w.active(m) && w.maisons[m].chefs.iter().any(|c| c.0 == self.moi)) {
            let suivant = w.maisons[m].chef.filter(|&c| c != self.moi).or_else(|| w.heritiers(m).first().copied()).filter(|&c| w.vivant(c));
            if suivant.is_some() { return suivant; }
        }
        let des_notres = |e: Pid| w.personnes[e].maison.is_none() || w.personnes[e].maison == x.maison;
        let promis = w.prefere(self.moi).filter(|&e| w.testaments.contains(&(self.moi, e)) && des_notres(e));
        if promis.is_some() { return promis; }
        let aine = x.enfants.iter().copied().filter(|&e| w.vivant(e) && des_notres(e)).max_by_key(|&e| (w.age(e), std::cmp::Reverse(e)));
        aine.filter(|&e| w.adulte(e)).or_else(|| x.unions.iter().rev().copied().find(|&c| w.vivant(c) && w.adulte(c) && des_notres(c))).or(aine).or_else(|| w.eleve_de(self.moi).filter(|&q| w.personnes[q].maison.is_none() && !w.a_l_ecart(q)))
    }

    /// Reprendre la vie de l'héritier. S'il est trop jeune, on attend qu'il ait dix-huit ans.
    pub(super) fn heriter(&mut self) -> bool {
        self.w.regler_successions();
        if self.heritier().is_none() { return false; }
        for c in std::mem::take(&mut self.corps) { self.se_souvenir(&c); }
        self.oublier_la_scene();
        let depuis = self.w.date;
        let don = self.heritier().map_or(Don::Aucun, |q| self.w.personnes[q].don);
        // Un enfant peut mourir avant d'être grand : le suivant prend sa place.
        let mut tenant = self.moi;
        let q = loop {
            let Some(q) = self.heritier() else { self.peupler(); return false };
            self.w.devenir(q);
            self.w.transmettre(tenant, q);
            tenant = q;
            while !self.w.adulte(q) && self.w.vivant(q) { self.w.avancer(1); self.tic += JOUR; }
            if self.w.vivant(q) { break q; }
        };
        let ancien = self.w.nom(self.moi);
        let lien = self.w.lien(q, self.moi).map(str::to_string).or_else(|| (self.w.maitre_de(q) == Some(self.moi)).then(|| "ton maître".into())).map_or(ancien.clone(), |l| format!("{ancien}, {l},"));
        let siege = self.w.maison_de(q).map(|m| self.w.maisons[m].siege);
        if siege.is_none() { self.renier(q, self.moi); }
        self.moi = q;
        let ans = (self.w.date - depuis) / 12;
        self.lieu = siege.or(self.foyer.map(|f| f.lieu)).unwrap_or(self.w.personnes[q].lieu);
        self.w.placer(q, self.lieu);
        self.mene = q;
        (self.missions, self.serment, self.harangue, self.prime, self.escorte) = (vec![], None, None, None, None);
        (self.captif, self.defaite, self.reveil) = (None, None, false);
        self.bande.clear();
        self.sac.clear();
        self.des_plombes = false;
        self.fioles = 0;
        self.commerce.perdre();
        self.repas = BTreeMap::from([(q, self.tic)]);
        self.peupler();
        self.entrer(q, true);
        self.arriver_en_ville(false);
        let sien = if ans > 0 { format!("{ans} an{} passent. ", if ans > 1 { "s" } else { "" }) } else { String::new() }.replace("1 an passent", "Un an passe");
        self.noter(format!("{sien}Tu es {}. {lien} t'a laissé ce qui restait : un nom, des dettes, des ennemis.", self.w.nom(q)));
        if std::mem::take(&mut self.renie) { self.noter("Tu n'es pas venu pour la clé. Qu'on la jette dans le puits.".replace("venu", if self.w.femme(q) { "venue" } else { "venu" })); }
        if don != Don::Aucun { self.noter("Tu portes le don, et tu le sais depuis longtemps.".into()); }
        self.sentir_le_don(don);
        true
    }

    // ---------- Le récit ----------

    /// Ce que fut la n-ième vie jouée ici, et ce qui en est né depuis.
    pub fn recit(&self, n: usize) -> String {
        let Some(&v) = self.vies.get(n) else { return String::new() };
        let (w, pl) = (&self.w, Plume::new(&self.w));
        let x = &w.personnes[v.qui];
        let fin = x.mort.unwrap_or(w.date);
        let ligne = |e: Eid| format!("{} : {}", date_txt(w.evts[e].date), pl.titre(e));
        // Les plus marquants, dans l'ordre où ils sont arrivés.
        let choisir = |mut v: Vec<Eid>, n: usize| { v.sort_by_key(|&e| (std::cmp::Reverse(w.evts[e].poids), e)); v.truncate(n); v.sort_unstable(); v };
        let siens: Vec<Eid> = x.evts.iter().copied().filter(|&e| w.evts[e].date >= v.debut && Some(e) != x.evt_mort).collect();
        let mut suites: BTreeSet<Eid> = siens.iter().copied().chain(x.evt_mort).collect();
        let debut = suites.first().copied().unwrap_or(w.evts.len());
        for (e, ev) in w.evts.iter().enumerate().skip(debut) { if ev.causes.iter().any(|c| suites.contains(c)) { suites.insert(e); } }
        let nes: Vec<Eid> = suites.into_iter().filter(|e| !x.evts.contains(e)).collect();
        let mut t = format!(
            "LA VIE {}{}\n{} – {}, {}\n",
            de(&w.nom(v.qui)).to_uppercase(),
            x.renom.map_or(String::new(), |r| format!(", {}", r.surnom(w.femme(v.qui)))),
            majuscule(pl.metier(v.qui)),
            match w.age(v.qui) {
                1 => "1 an".into(),
                a => format!("{a} ans"),
            },
            if an(v.debut) == an(fin) { format!("en l'an {}", an(fin)) } else { format!("de l'an {} à l'an {}", an(v.debut), an(fin)) }
        );
        // Ce qu'on voulait, et qu'on n'a pas eu le temps de faire.
        if let Some(j) = w.jure_de(v.qui) { t += &pl.texte(&format!("\n{} de {}.{}\n", if x.mort.is_some() { "Avait juré" } else { "A juré" }, crate::sim::serments::envie(j.quoi), if x.mort.is_some() { " Quelqu'un peut encore le faire." } else { "" }), false); }
        let faits = choisir(siens, 10);
        if faits.is_empty() { t += "\nPersonne n'a rien retenu de cette vie. Pas encore.\n"; } else { t += "\n"; for e in faits { t += &(ligne(e) + "\n"); } }
        if let Some(e) = x.evt_mort {
            let par = w.evts[e].acteurs.iter().find(|a| a.0 == Role::Acteur && a.1 != v.qui).map_or(String::new(), |a| format!(", par {}", w.nom(a.1)));
            t += &format!("\nMort{}, {}{par}.\n", w.e(v.qui), pl.texte(&x.cause_mort, false));
            // Remonter le fil : cette mort vient de quelque part.
            let mut c = e;
            for _ in 0..4 { let Some(&k) = w.evts[c].causes.iter().max_by_key(|&&k| (w.evts[k].poids, k)) else { break }; t += &format!("   parce que : {}\n", ligne(k)); c = k; }
        }
        if !nes.is_empty() { t += &format!("\nCe qui en est né ({} fait{}) :\n", nes.len(), if nes.len() > 1 { "s" } else { "" }); for e in choisir(nes, 7) { t += &(ligne(e) + "\n"); } }
        t
    }
}
