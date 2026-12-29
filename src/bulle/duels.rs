//! Se battre à deux, devant témoins : le gant, le premier sang ou la mort, et la lice du Haut-Siège. Ce que la chronique en retient est dans `sim/duels.rs`.
//!
//! Repères : Le gant, le premier sang, la mort dans les règles ; les tournois (`Tournoi`), la triche, les paris. Aussi : `src/sim/duels.rs`.

use super::*;

const PATIENCE: u64 = 25 * TICS_PAR_SECONDE;
const DUREE: u64 = 150 * TICS_PAR_SECONDE;
/// Trois touches, dans la lice, et l'on salue.
const TOUCHES: u8 = 3;
const MISE: i64 = 8;
/// En dessous de cette opinion, on accepte que l'autre n'en revienne pas.
const RANCUNE: i32 = -20;

/// Un duel en cours. `lui` est l'adversaire du joueur, `par` celui qui a lancé le gant.
#[derive(Clone, Debug)]
pub(super) struct Duel { lui: Pid, par: Pid, a_mort: bool, bourse: i64, lice: bool, touches: [u8; 2], causes: Vec<Eid>, motif: String, debut: u64 }

/// Ceux qu'il reste à battre, du plus faible au plus fort.
#[derive(Clone, Debug)]
pub(super) struct Lice { restent: Vec<Pid>, triche: bool }

impl Bulle {
    pub(super) fn duellistes(&self, a: Pid, b: Pid) -> bool { self.duel.as_ref().is_some_and(|d| (a, b) == (self.moi, d.lui) || (b, a) == (self.moi, d.lui)) }
    /// Personne ne se mêle d'un duel.
    pub(super) fn en_duel(&self, p: Pid) -> bool { self.duel.as_ref().is_some_and(|d| p == self.moi || p == d.lui) }
    pub(super) fn en_lice(&self) -> bool { self.duel.as_ref().is_some_and(|d| d.lice) }

    // ---------- Le gant ----------

    pub(super) fn provoquer(&self, q: Pid) -> Option<Choses> {
        let w = &self.w;
        let digne = w.adulte(q) && w.age(q) < 65 && !self.guide(q) && w.personnes[q].traits.armes > 25 && (w.opinion(q, self.moi) < 0 || w.opinion(self.moi, q) < 0 || w.rang(q) > 0);
        (digne && self.route.is_none() && self.duel.is_none() && (6..20).contains(&self.heure().0)).then(|| vec![(format!("défier {} devant tous", if w.femme(q) { "cette femme" } else { "cet homme" }), 0, Offre::Provoquer(q))])
    }

    fn regler_les_termes(&mut self, q: Pid) {
        let mut v: Choses = vec![("au premier sang".into(), 0, Offre::Croiser(q, false, 0))];
        if self.w.personnes[self.moi].or() >= 10 && self.w.personnes[q].or() >= 10 { v.push(("au premier sang, dix pièces au vainqueur".into(), 0, Offre::Croiser(q, false, 10))); }
        // On ne tue pas un inconnu pour passer le temps : il faut un compte à régler, d'un côté ou de l'autre.
        if self.w.opinion(q, self.moi).min(self.w.opinion(self.moi, q)) <= RANCUNE { v.push(("à mort".into(), 0, Offre::Croiser(q, true, 0))); }
        self.proposer(self.w.nom(q), "Les gens s'écartent, et font cercle.".into(), v);
    }

    fn jeter_le_gant(&mut self, q: Pid, a_mort: bool, bourse: i64) {
        let moi = self.moi;
        let (t, rang) = (self.w.personnes[q].traits, self.w.rang(q));
        if rang >= 2 && self.w.rang(moi) == 0 && self.w.personnes[moi].renom != Some(Renom::Brave) && self.w.opinion(q, moi) > -50 {
            self.parole = Some((q, "« On ne croise pas le fer avec n'importe qui. »".into(), self.tic));
            return;
        }
        let envie = t.courage + t.honneur / 3 - self.w.opinion(q, moi) / 5 + (t.armes - self.w.personnes[moi].traits.armes) / 3 + self.alea.i32(-12, 12) - if a_mort { 22 } else { 0 };
        let (motif, causes) = self.w.raison_d_un_duel(moi, q);
        if envie < 50 {
            self.w.refuser_le_duel(moi, q, motif, causes);
            self.parole = Some((q, "« Je n'ai pas le temps pour cela. » Autour, quelqu'un rit.".into(), self.tic));
            return;
        }
        self.croiser_le_fer(Duel { lui: q, par: moi, a_mort, bourse, lice: false, touches: [0; 2], causes, motif, debut: self.tic });
    }

    /// Quelqu'un est venu jusqu'à nous avec son gant.
    pub(super) fn recevoir_le_gant(&mut self, q: Pid, evt: Eid) {
        self.gant = Some((q, evt, self.tic + PATIENCE));
        let mots = match self.w.pire_contre(q, self.moi) { Some(s) => format!("« {}. Je pourrais te prendre dans le noir. Je préfère ici. »", majuscule(&Plume::new(&self.w).texte(&s.motif, false))), None => "« Ici, maintenant, et devant eux. »".into() };
        self.proposer(format!("{} te jette son gant", self.w.nom(q)), mots, vec![("le ramasser : à mort".into(), 0, Offre::Ramasser(q, true)), ("le ramasser : au premier sang".into(), 0, Offre::Ramasser(q, false)), ("le laisser par terre".into(), 0, Offre::Decliner)]);
    }
    fn relever_le_gant(&mut self, q: Pid, a_mort: bool) {
        let Some((_, evt, _)) = self.gant.take() else { return };
        if self.indice(q).is_none() { return; }
        let (motif, _) = self.w.raison_d_un_duel(q, self.moi);
        self.croiser_le_fer(Duel { lui: q, par: q, a_mort, bourse: 0, lice: false, touches: [0; 2], causes: vec![evt], motif, debut: self.tic });
    }
    fn laisser_le_gant(&mut self) {
        let Some((q, evt, _)) = self.gant.take() else { return };
        if !self.w.vivant(q) { return; }
        self.w.refuser_le_duel(q, self.moi, String::new(), vec![evt]);
        self.noter(format!("Le gant reste dans la boue. {} le ramasse sans te quitter des yeux.", self.w.nom(q)));
    }

    // ---------- Le combat ----------

    fn croiser_le_fer(&mut self, d: Duel) {
        let (moi, q) = (self.moi, d.lui);
        let (Some(i), Some(j)) = (self.indice(moi), self.indice(q)) else { return };
        let evt = d.causes.last().copied().unwrap_or(0);
        for k in [i, j] { self.corps[k].dedans = None; if self.corps[k].arme == Arme::Poings { self.corps[k].arme = Arme::Gourdin; } self.corps[k].degaine = true; }
        // Les autres regardent.
        for k in self.proches(i, 18 * CASE) { if k != j && self.tranquille(k) && !self.guide(self.corps[k].qui) { let ici = self.ou(i); self.corps[k].chemin.clear(); self.corps[k].pause = self.tic + 20 * TICS_PAR_SECONDE; self.tourner(k, ici); } }
        self.querelles.retain(|x| !(x.a.contains(&moi) && x.b.contains(&q) || x.a.contains(&q) && x.b.contains(&moi)));
        let mut x = Querelle::new(vec![d.par], vec![if d.par == moi { q } else { moi }], evt);
        x.vue = true;
        self.querelles.push(x);
        self.duel = Some(d);
        self.engager(i, q, false);
        self.engager(j, moi, false);
        self.alerte = self.tic;
    }

    /// Le jugement par le fer : à mort, contre celui qui accuse.
    pub(super) fn se_battre_pour_sa_tete(&mut self, q: Pid, evt: Eid) { self.croiser_le_fer(Duel { lui: q, par: self.moi, a_mort: true, bourse: 0, lice: false, touches: [0; 2], causes: vec![evt], motif: String::new(), debut: self.tic }); }

    /// Un coup a porté dans un duel. Est-ce fini ?
    pub(super) fn compter_les_touches(&mut self, a: Pid, b: Pid, n: i32) {
        let par_terre = self.a_terre(b);
        let moi = self.moi;
        let d = self.duel.as_mut().unwrap();
        d.touches[(a != moi) as usize] += 1;
        let (lice, a_mort, t) = (d.lice, d.a_mort, d.touches[(a != moi) as usize]);
        if a_mort {
            let Some(i) = self.indice(a).filter(|&i| par_terre && !self.corps[i].combat.acharne) else { return };
            if b == moi {
                let t = self.w.personnes[a].traits;
                if t.compassion + t.honneur > 105 { return self.finir_le_duel(a, false); }
                // Ni saint ni boucher : il te laisse la vie, et une marque, ou garde la main qui tenait l'arme.
                if t.compassion + t.honneur > 55 { self.finir_le_duel(a, false); return self.payer_sa_defaite(a); }
                return self.engager(i, moi, true);
            }
            let q = b;
            self.cesser(i);
            return self.proposer(self.w.nom(q), "À tes pieds. Personne ne bouge.".into(), vec![("lui laisser la vie".into(), 0, Offre::Epargner(q)), ("finir ce qui est commencé".into(), 0, Offre::Achever(q))]);
        }
        if if lice { t >= TOUCHES || par_terre } else { n >= 4 || par_terre } { self.finir_le_duel(a, false); }
    }

    /// v meurt dans les règles : ce n'est pas un meurtre.
    pub(super) fn mourir_en_duel(&mut self, v: Pid, x: Pid) -> bool {
        if !self.duellistes(v, x) { return false; }
        self.finir_le_duel(x, true);
        self.noter(if v == self.moi { format!("{} ne t'a pas laissé{} te relever. C'était dit.", self.w.nom(x), self.w.e(v)) } else { format!("{} est mort{}. C'était dit, et tous l'ont entendu.", self.w.nom(v), self.w.e(v)) });
        true
    }

    pub(super) fn duel_a_mort(&self) -> bool { self.duel.as_ref().is_some_and(|d| d.a_mort) }
    /// Le sang a trop coulé pour un duel qui devait s'arrêter avant : on sépare tout le monde.
    pub(super) fn arreter_le_duel(&mut self) { if let Some(d) = &self.duel { let q = d.lui; self.finir_le_duel(q, false); } }
    fn payer_sa_defaite(&mut self, a: Pid) {
        let (moi, e, nom) = (self.moi, self.w.evts.len() - 1, self.w.nom(a));
        if self.w.laisser_une_marque(a, moi, e) { self.noter(format!("{nom} pose sa botte sur ton poignet. « Tu vivras. Mais tu ne lèveras plus rien contre moi. »")); }
        else { self.noter(format!("{nom} te tourne le visage vers la foule, et y passe sa lame, sans se presser. « Pour qu'on sache. »")); }
        let Monde { personnes, .. } = &self.w;
        let (membres, balafres) = (personnes[moi].membres, personnes[moi].balafres);
        if let Some(i) = self.indice(moi) { self.corps[i].sante = self.corps[i].sante.clone().selon(&membres, balafres); }
    }

    fn finir_le_duel(&mut self, g: Pid, mortel: bool) {
        let Some(d) = self.duel.take() else { return };
        let (moi, q) = (self.moi, d.lui);
        self.querelles.retain(|x| !((x.a.contains(&moi) || x.b.contains(&moi)) && (x.a.contains(&q) || x.b.contains(&q))));
        for p in [moi, q] { if let Some(i) = self.indice(p) { let garde = self.sonne(i); self.cesser(i); self.corps[i].sante.saigne = self.corps[i].sante.saigne.min(1); if !garde { self.corps[i].pause = self.tic + 6 * TICS_PAR_SECONDE; self.corps[i].fait = Fait::Attend; } } }
        self.corps.iter_mut().filter(|c| c.qui == moi).for_each(|c| c.pause = 0);
        self.defaite = None;
        if d.lice { return self.finir_la_joute(g == moi, q); }
        let v = if g == moi { q } else { moi };
        let jugement = self.jugement.take();
        if d.bourse > 0 { self.w.payer(Bourse::Personne(v), Bourse::Personne(g), d.bourse); }
        let e = self.w.conclure_le_duel(d.par, if d.par == moi { q } else { moi }, g, mortel, d.motif, d.causes);
        if g == moi {
            self.accomplir(q);
            if d.a_mort && !mortel { self.w.reputer(moi, Renom::Juste, 40, e); self.w.retenir(q, moi, 40, e, "une vie laissée".into()); }
        }
        if let Some((a, j)) = jugement.filter(|_| self.w.vivant(moi)) { return self.entendre_la_sentence(&a, j, if g == moi { Verdict::Grace } else { Verdict::Exil }); }
        if !mortel { self.noter(if g == moi { "On crie ton nom. C'est fini.".into() } else { format!("{} baisse sa lame. C'est fini, et ce n'est pas toi qu'on applaudit.", self.w.nom(q)) }); }
    }

    /// Une fois par seconde : qui recule, qui attend, qui a trop attendu.
    pub(super) fn arbitrer_le_duel(&mut self) {
        if let Some((q, _, t)) = self.gant { if self.tic >= t || self.comptoir.is_none() || self.indice(q).is_none() { self.laisser_le_gant(); } }
        let Some(d) = self.duel.clone() else { return self.tenir_la_lice() };
        let moi = self.moi;
        let (Some(i), Some(j)) = (self.indice(moi), self.indice(d.lui)) else { self.duel = None; return };
        if self.ecart(i, self.ou(j)) > 14 * CASE { return self.quitter_le_cercle(!self.corps[i].en_combat()); }
        if self.tic > d.debut + DUREE { self.noter("On vous sépare. Personne n'a gagné, et personne n'est content.".into()); self.lice = None; self.duel = None; self.cesser(i); self.cesser(j); self.querelles.clear(); return; }
        // Celui qu'on tenait à sa merci s'est relevé : on ne recommence pas.
        if d.a_mort && self.comptoir.is_none() && self.sonne(j) && !self.corps[i].en_combat() { return self.finir_le_duel(moi, false); }
        if self.debout(i) && self.debout(j) && self.corps[j].combat.contre.is_none() { self.engager(j, moi, false); }
    }

    /// L'un des deux est parti.
    pub(super) fn quitter_le_cercle(&mut self, moi_qui_fuis: bool) {
        let Some(d) = self.duel.take() else { return };
        let (v, g) = if moi_qui_fuis { (self.moi, d.lui) } else { (d.lui, self.moi) };
        self.querelles.retain(|x| !(x.a.contains(&v) && x.b.contains(&g) || x.a.contains(&g) && x.b.contains(&v)));
        for p in [v, g] { if let Some(i) = self.indice(p) { if p != v || p != self.moi { self.cesser(i); } } }
        if let Some((a, j)) = self.jugement.take() { if !moi_qui_fuis { self.entendre_la_sentence(&a, j, Verdict::Grace); } }
        self.lice = None;
        if self.w.vivant(v) && self.w.vivant(g) { self.w.fuir_un_duel(v, g, &d.causes); }
        self.noter(if moi_qui_fuis { "Le cercle s'ouvre pour te laisser passer. Personne ne dit rien, et c'est pire.".into() } else { format!("{} s'enfuit. On siffle.", self.w.nom(v)) });
    }

    // ---------- La lice ----------

    fn lice_ouverte(&self) -> bool { self.w.tournoi.is_some_and(|k| k.lieu == self.lieu && k.quand == self.w.date && self.exclu != Some(k.evt)) && self.route.is_none() && (7..19).contains(&self.heure().0) }

    pub(super) fn choix_de_la_lice(&self) -> Choses { if self.lice_ouverte() && self.lice.is_none() { vec![("entrer en lice".into(), 5, Offre::Lice)] } else { vec![] } }

    /// À la taverne, on en parle, et l'on parie.
    pub(super) fn paris_ouverts(&self) -> Choses {
        if self.pari.is_some() || self.w.tournoi.is_none_or(|k| k.lieu != self.lieu) { return vec![]; }
        // On mise selon sa bourse, et l'on gagne à proportion.
        let mise = self.w.personnes[self.moi].or().clamp(2, MISE);
        self.w.jouteurs().into_iter().rev().take(3).enumerate().map(|(n, p)| (format!("{} sur {}, à {} contre un", pieces(mise), self.w.nom(p), n + 2), mise, Offre::Parier(p, mise * (n as i64 + 2)))).collect()
    }
    pub(super) fn parler_du_tournoi(&self) -> String {
        let Some(k) = self.w.tournoi else { return String::new() };
        let quand = match k.quand - self.w.date { ..=0 => "ce mois-ci".to_string(), 1 => "le mois prochain".into(), n => format!("dans {n} mois") };
        Plume::new(&self.w).texte(&format!("On ne parle que du tournoi, {}, {quand}.", crate::sim::al(k.lieu)), false)
    }

    fn entrer_en_lice(&mut self) {
        let mut v: Vec<Pid> = self.w.jouteurs().into_iter().filter(|&p| !self.guide(p) && self.indice(p).is_none_or(|i| self.tranquille(i) && !self.corps[i].sante.mal_en_point())).collect();
        while v.len() > 3 { let n = v.len(); v.remove(if n.is_multiple_of(2) { n / 2 } else { 0 }); }
        if v.is_empty() { return self.noter("Personne en face. On te rend tes pièces, et l'on démonte les barrières.".into()); }
        self.lice = Some(Lice { restent: v, triche: false });
        if let Some(i) = self.indice(self.moi) { self.cesser(i); self.corps[i].dedans = None; (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, (CENTRE.0 - 3, CENTRE.1 + 2)); }
        self.noter("On t'amène jusqu'aux barrières. Les tribunes sont pleines.".into());
        self.appeler_le_suivant();
    }

    fn appeler_le_suivant(&mut self) {
        let Some(&q) = self.lice.as_ref().and_then(|l| l.restent.first()) else { return };
        if !self.w.vivant(q) { self.lice.as_mut().unwrap().restent.remove(0); if self.lice.as_ref().unwrap().restent.is_empty() { self.lice = None; } return self.appeler_le_suivant(); }
        let t = self.w.personnes[q].traits;
        let mots = format!("Trois touches, armes rabattues. En face : armes {}.", t.armes);
        self.proposer(format!("La lice : {}", self.w.nom(q)), mots, vec![("saluer, et baisser ta visière".into(), 0, Offre::Jouter(false)), ("payer d'abord son écuyer, pour une sangle".into(), 6, Offre::Jouter(true)), ("quitter la lice".into(), 0, Offre::Sortir)]);
    }

    fn jouter(&mut self, triche: bool) {
        let Some(q) = self.lice.as_ref().and_then(|l| l.restent.first().copied()) else { return };
        if triche { self.lice.as_mut().unwrap().triche = true; }
        let Some(i) = self.indice(self.moi) else { return };
        let c = self.case(i);
        self.placer_sur(q, (c.0 + 6, c.1));
        let j = self.indice(q).unwrap();
        self.corps[j].arme = Arme::Epee;
        self.corps[j].fait = Fait::Attend;
        if triche { self.corps[j].sante.meurtrir(18); }
        let causes = self.w.tournoi.map(|k| k.evt).into_iter().collect();
        self.croiser_le_fer(Duel { lui: q, par: self.moi, a_mort: false, bourse: 0, lice: true, touches: [if triche { 1 } else { 0 }, 0], causes, motif: String::new(), debut: self.tic });
    }

    fn finir_la_joute(&mut self, gagne: bool, q: Pid) {
        let moi = self.moi;
        if let Some(i) = self.indice(moi) { self.corps[i].sante.guerir(12); self.corps[i].sante.saigne = 0; }
        if !gagne {
            self.lice = None;
            return self.noter(format!("Trois touches. {} salue la foule, et l'on t'aide à sortir.", self.w.nom(q)));
        }
        let l = self.lice.as_mut().unwrap();
        l.restent.retain(|&p| p != q);
        let (triche, fini) = (std::mem::take(&mut l.triche), l.restent.is_empty());
        if triche && self.alea.pct((52 - self.w.personnes[moi].traits.ruse / 3 - self.w.savoir(moi, Savoir::Discretion) / 4).max(8)) {
            self.lice = None;
            self.exclu = self.w.tournoi.map(|k| k.evt);
            self.w.finir_en_lice(moi, q, true);
            return self.noter("Un écuyer lève la sangle, coupée net. On te pousse dehors sous les épluchures.".into());
        }
        let e = if fini { self.lice = None; let e = self.w.finir_en_lice(moi, q, false); self.noter("Plus personne en face. On te tend une bourse, et ton nom fait le tour des tribunes.".into()); e } else { self.w.tournoi.map_or(0, |k| k.evt) };
        self.noter(format!("{} est dans la boue.", self.w.nom(q)));
        self.proposer(self.w.nom(q), "Toute la cour regarde.".into(), vec![("tendre la main".into(), 0, Offre::Saluer(q, e, false)), ("le laisser là, et saluer les tribunes".replace("le laisser", if self.w.femme(q) { "la laisser" } else { "le laisser" }), 0, Offre::Saluer(q, e, true))]);
    }

    /// Entre deux joutes : si l'on s'éloigne, on a renoncé.
    fn tenir_la_lice(&mut self) {
        if self.lice.is_none() || self.comptoir.is_some() { return; }
        let loin = self.indice(self.moi).is_none_or(|i| carre(self.case(i), CENTRE) > 150);
        if loin || !self.lice_ouverte() { self.lice = None; return self.noter("On appelle ton nom trois fois, puis un autre.".into()); }
        if self.indice(self.moi).is_some_and(|i| self.tranquille(i)) { self.appeler_le_suivant(); }
    }

    /// Le mois a passé : a-t-on misé sur le bon ?
    pub(super) fn toucher_son_pari(&mut self) {
        let Some((p, gain)) = self.pari else { return };
        if self.w.tournoi.is_some_and(|k| self.w.date <= k.quand) { return; }
        self.pari = None;
        if self.w.palmares.is_some_and(|(d, g, _)| g == p && self.w.date - d <= 1) {
            let l = self.w.maisons[self.w.trone].siege;
            let n = self.w.payer(Bourse::Lieu(l), Bourse::Personne(self.moi), gain);
            self.noter(format!("{} a gagné, et toi aussi : {}.", self.w.nom(p), pieces(n)));
        } else { self.noter(format!("{} n'a pas gagné. Tes pièces non plus.", self.w.nom(p))); }
    }

    pub(super) fn tenir_son_rang(&mut self, o: Offre) {
        match o {
            Offre::Provoquer(q) => self.regler_les_termes(q),
            Offre::Croiser(q, mort, n) => self.jeter_le_gant(q, mort, n),
            Offre::Ramasser(q, mort) => self.relever_le_gant(q, mort),
            Offre::Decliner => self.laisser_le_gant(),
            Offre::Epargner(q) => if self.duellistes(self.moi, q) { self.finir_le_duel(self.moi, false); },
            Offre::Achever(q) => if let (true, Some(i)) = (self.duellistes(self.moi, q), self.indice(self.moi)) { self.engager(i, q, true); },
            Offre::Lice => self.entrer_en_lice(),
            Offre::Jouter(triche) => self.jouter(triche),
            Offre::Sortir => { self.lice = None; self.noter("Tu passes sous la barrière. Quelqu'un prend déjà ta place.".into()); }
            Offre::Saluer(q, e, humilie) => { self.w.quitter_la_lice(self.moi, q, humilie, e); self.noter(if humilie { "On rit dans les tribunes. Pas tout le monde.".into() } else { format!("{} prend ta main, et se relève.", self.w.nom(q)) }); }
            Offre::Parier(p, gain) => { self.pari = Some((p, gain)); self.noter(format!("Tout sur {}. On te donne un bout de bois entaillé.", self.w.nom(p))); }
            _ => {}
        }
    }
}
