//! Ceux qui viennent trouver quelqu'un — brigands, vengeurs, justice, vieux débiteurs.

use super::*;

/// Le temps laissé pour répondre à une menace.
const REPONSE: u64 = 14 * TICS_PAR_SECONDE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Etat { Vient, Attend(u64), SeBat }

#[derive(Clone, Debug)]
pub(super) struct Groupe { gens: Vec<Pid>, affaire: Affaire, cible: Pid, evt: Eid, somme: i64, etat: Etat, fin: u64, aide: bool }

/// Ce qu'on exige du joueur, tant qu'il peut encore répondre.
pub struct Exigence { pub qui: Pid, pub mots: String, pub somme: i64, pub secondes: u64,
    /// Ce que céder veut dire, selon ce qu'on a en poche.
    pub cede: String }

impl Bulle {
    pub fn exigence(&self) -> Option<Exigence> {
        let g = self.groupe.as_ref().filter(|g| g.cible == self.moi)?;
        let Etat::Attend(t) = g.etat else { return None };
        let w = &self.w;
        let mots = match g.affaire {
            Affaire::Piller if g.somme == 0 => "« Pas d'or ? Alors les ballots. Pose, et recule. »".into(),
            Affaire::Piller => "« La bourse, et on se quitte bons amis. »".into(),
            Affaire::Reclamer => format!("« {} Elle est à nous. Rends-la. »", w.relique_de(self.moi, Chose::Lame).map_or(String::new(), |r| format!("{}…", w.nom_de_relique(r)))),
            Affaire::Justice if !w.a_du_sang_sur_les_mains(self.moi) => "« On te cherche. Ce que tu dois, ou les coups. »".into(),
            Affaire::Prime => format!("« Ta tête vaut {}. Paie autant, et je ne t'ai jamais vu{}. »", pieces(w.prix_de_sa_tete(self.moi)), w.e(self.moi)),
            Affaire::Recouvrer => match self.dette_reclamee(g.evt) {
                Some(d) if g.somme == 0 => format!("« {} attend {}. Tu n'as rien ? On va voir ça. »", w.nom(d.a.qui), pieces(d.du)),
                Some(d) => format!("« {} attend {}. Tu les as, ou on commence par ce que tu as ? »", w.nom(d.a.qui), pieces(d.du)),
                None => "« On m'a dit que tu devais de l'or. »".into(),
            },
            Affaire::Besogne => "« Rien de personnel. On a payé. Mets autant sur la table, et je te dis qui. »".into(),
            Affaire::Retour => self.mots_de_l_ennemi(g.gens[0]),
            Affaire::Purifier => "« On sait ce que tu es. À genoux, et jure que c'est fini. Ou c'est nous qui finirons. »".into(),
            Affaire::Justice => "« Tu as du sang sur les mains. L'amende, ou les coups. »".into(),
            _ => match w.pire_contre(g.gens[0], self.moi) { Some(s) => format!("« Tu te souviens ? {}. Moi, je n'ai jamais oublié. »", majuscule(&Plume::new(w).texte(&s.motif, false))), None => "« Toi et moi, on a un compte à régler. »".into() },
        };
        let court = w.personnes[self.moi].or() < g.somme;
        let cede = match (g.affaire, g.somme) {
            (Affaire::Justice | Affaire::Prime, _) if court => "tendre les poignets".into(),
            (Affaire::Venger, _) if court => "donner ce que tu as, et devoir le reste".into(),
            (_, 0) => "céder".into(),
            (_, n) => format!("donner {}", pieces(n)),
        };
        Some(Exigence { qui: g.gens[0], mots, cede, somme: g.somme, secondes: t.saturating_sub(self.tic) / TICS_PAR_SECONDE })
    }
    pub(super) fn en_visite(&self, p: Pid) -> bool { self.sollicite(p) || self.groupe.as_ref().is_some_and(|g| g.gens.contains(&p)) }
    /// Vient-il avec de mauvaises intentions ?
    pub fn hostile(&self, p: Pid) -> bool { self.camp_adverse(p) == Some(true) || self.groupe.as_ref().is_some_and(|g| !g.affaire.paisible() && g.gens.contains(&p)) }
    /// Celui qui exige quelque chose du joueur, ou qui le frappe.
    pub fn menace(&self) -> Option<Pid> { self.exigence().map(|x| x.qui).or_else(|| self.corps.iter().find(|c| c.combat.contre.is_some_and(|q| self.guide(q))).map(|c| c.qui)) }
    pub(super) fn visite_hostile(&self) -> bool { self.groupe.as_ref().is_some_and(|g| !g.affaire.paisible()) }
    pub(super) fn affaire_de(&self, p: Pid) -> Option<Affaire> { self.groupe.as_ref().filter(|g| g.gens.contains(&p)).map(|g| g.affaire) }
    /// Les gardes de ce lieu courent après le joueur.
    pub(super) fn donner_l_alarme(&mut self, evt: Eid) {
        let gens: Vec<Pid> = self.w.par_lieu[self.lieu].iter().copied().filter(|&p| self.w.personnes[p].metier == Metier::Chevalier && self.w.adulte(p) && !self.guide(p) && self.libre(p)).take(3).collect();
        // Sans gardes, il reste les gens d'ici qui n'ont pas froid aux yeux.
        let gens = if gens.is_empty() { self.w.par_lieu[self.lieu].iter().copied().filter(|&p| self.w.adulte(p) && self.w.age(p) < 55 && self.w.personnes[p].maison.is_none() && self.w.personnes[p].traits.courage > 62 && !self.guide(p) && self.libre(p)).take(2).collect() } else { gens };
        if gens.is_empty() || self.groupe.is_some() { return; }
        if self.aux_couleurs_d_ici() && self.alea.pct(60) { return self.noter("« Par là ! » cries-tu. Les gardes voient tes couleurs, et courent où tu montres.".into()); }
        let s = self.sortie_vers(self.lieu);
        for &p in &gens { self.faire_venir(p, s); let i = self.indice(p).unwrap(); self.corps[i].dedans = None; }
        self.noter("On crie derrière toi. Les gardes arrivent !".into());
        self.ouvrir(Groupe { gens, affaire: Affaire::Justice, cible: self.moi, evt, somme: self.w.prix_de_sa_tete(self.moi).max(20), etat: Etat::Vient, fin: self.tic + 90 * TICS_PAR_SECONDE, aide: false });
    }
    pub(super) fn guide(&self, p: Pid) -> bool { p == self.moi || self.bande.contains(&p) || self.escorte.is_some_and(|x| x.qui == p) }
    /// p et ceux qui se battent à ses côtés.
    pub(super) fn camp(&self, p: Pid) -> Vec<Pid> {
        if self.guide(p) { return self.les_miens().into_iter().chain(self.escorte.map(|x| x.qui)).collect(); }
        match &self.groupe { Some(g) if g.gens.contains(&p) => g.gens.clone(), _ => vec![p] }
    }
    pub(super) fn vient_se_servir(&self, a: Pid, b: Pid) -> bool { self.groupe.as_ref().is_some_and(|g| matches!(g.affaire, Affaire::Piller | Affaire::Justice | Affaire::Prime | Affaire::Reclamer | Affaire::Recouvrer | Affaire::Retour) && g.cible == b && g.gens.contains(&a)) }

    // ---------- Arriver ----------

    /// Une fois par seconde : quelqu'un vient-il, et où en est-il ?
    pub(super) fn recevoir(&mut self) {
        if let Some(g) = self.groupe.take() { self.groupe = self.mener_visite(g); return; }
        if self.route.is_some() || self.captif.is_some() || self.duel.is_some() || self.lice.is_some() { return; }
        let h = self.heure().0;
        let pret = self.w.vivant(self.moi) && self.indice(self.moi).is_some_and(|i| self.debout(i) && self.tranquille(i));
        if !(9..18).contains(&h) || !pret { return; }
        if !self.w.visites.is_empty() {
            // On ne sait jamais à quelle heure.
            if !self.alea.sur10k(120) { return; }
            let v = self.w.visites.remove(0);
            if self.w.vivant(v.qui) && !self.guide(v.qui) && !self.egarer(&v) { self.annoncer(v); }
        } else if self.tic.is_multiple_of(HEURE) && self.alea.pct(if self.w.lieux[self.lieu].hameau.as_ref().is_some_and(|h| h.compte(Edifice::Palissade) > 0) || self.veilleur().is_some() { 1 } else { 3 }) {
            let s = self.alea.entre(0, self.plan.sorties.len() as i64 - 1) as usize;
            self.piller(self.plan.sorties[s].0, None);
        }
    }

    fn annoncer(&mut self, v: Visite) {
        let mut gens = vec![v.qui];
        if v.affaire == Affaire::Justice {
            let gardes: Vec<Pid> = self.w.par_lieu[self.lieu].iter().copied().filter(|&p| self.w.personnes[p].metier == Metier::Chevalier && self.w.adulte(p) && !self.guide(p) && self.libre(p)).take(3).collect();
            if !gardes.is_empty() { gens = gardes; }
        }
        if v.affaire == Affaire::Voiles { return self.voir_les_voiles(v.qui); }
        if v.affaire == Affaire::Piller { return self.recevoir_des_ecorcheurs(v); }
        if v.affaire == Affaire::Recouvrer && self.dette_reclamee(v.evt).is_none() { return; }
        // Il venait pour une lame qu'on n'a plus.
        if v.affaire == Affaire::Reclamer && self.w.relique_de(self.moi, Chose::Lame).is_none_or(|r| self.w.ayant_droit(r) != Some(v.qui)) { return; }
        if !self.libre(gens[0]) { return self.w.visites.push(v); }
        let l = self.w.personnes[gens[0]].lieu;
        let s = self.sortie_vers(l);
        if !v.affaire.paisible() { if let Some(t) = self.sentinelle().map(|k| format!("{} siffle deux fois.", self.w.nom(k))).or_else(|| self.chien_de_garde().map(|n| format!("{n} grogne, le poil dressé."))) {
            let t = Plume::new(&self.w).texte(&format!("{t} Quelqu'un vient pour toi, par la route {}.", crate::sim::dl(l)), false);
            self.noter(t);
        } }
        for &p in &gens { self.faire_venir(p, s); }
        if v.affaire == Affaire::Prime { self.recruter_des_chasseurs(&mut gens, l, s); }
        if v.affaire == Affaire::Retour { self.armer_l_ennemi(&mut gens, l, s); }
        if v.affaire == Affaire::Purifier { self.lever_la_foule(&mut gens, s); }
        let tete = self.w.prix_de_sa_tete(self.moi);
        let somme = match v.affaire { Affaire::Justice => tete.max(20), Affaire::Prime => tete.max(5), Affaire::Venger => 25, Affaire::Besogne => 20, _ => 0 };
        self.ouvrir(Groupe { gens, affaire: v.affaire, cible: self.moi, evt: v.evt, somme, etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
    }

    /// Pour une grosse somme, on ne vient pas seul.
    fn recruter_des_chasseurs(&mut self, gens: &mut Vec<Pid>, l: Lid, s: usize) {
        let n = (self.w.prix_de_sa_tete(self.moi) / 30).min(2) as usize;
        self.recruter(gens, l, s, n);
    }
    pub(super) fn recruter(&mut self, gens: &mut Vec<Pid>, l: Lid, s: usize, n: usize) {
        let mut v: Vec<Pid> = self.w.par_lieu[l].iter().copied().filter(|&p| p != gens[0] && self.w.adulte(p) && self.w.age(p) < 50 && self.w.personnes[p].maison.is_none() && self.w.personnes[p].traits.courage > 50 && !self.guide(p) && self.libre(p)).collect();
        v.sort_by_key(|&p| (std::cmp::Reverse(self.w.personnes[p].traits.armes), p));
        for p in v.into_iter().take(n) { self.faire_venir(p, s); gens.push(p); }
        for &p in gens.iter() { let i = self.indice(p).unwrap(); if self.corps[i].arme.vaut() < Arme::Gourdin.vaut() { self.corps[i].arme = Arme::Gourdin; } self.corps[i].degaine = true; }
    }

    /// Une compagnie sans guerre vit sur le pays. Aujourd'hui, le pays, c'est ici.
    fn recevoir_des_ecorcheurs(&mut self, v: Visite) {
        let mut gens: Vec<Pid> = self.w.compagnie_de(v.qui).map_or(vec![], |c| c.gens.iter().map(|g| g.0).collect());
        gens.retain(|&p| self.w.vivant(p) && !self.guide(p) && self.libre(p));
        gens.truncate(4);
        let Some(cible) = (gens.len() >= 2).then(|| self.proie(&gens)).flatten() else { return };
        let s = self.sortie_vers(self.w.personnes[gens[0]].lieu);
        for &p in &gens {
            self.faire_venir(p, s);
            let i = self.indice(p).unwrap();
            if self.corps[i].arme.vaut() < Arme::Gourdin.vaut() { self.corps[i].arme = Arme::Gourdin; }
            (self.corps[i].dedans, self.corps[i].degaine) = (None, true);
        }
        let evt = self.w.se_presenter(&gens, cible, self.lieu, Affaire::Piller, Some(v.evt));
        self.noter(format!("{} et les siens n'ont plus de guerre. Ils prennent la place comme s'ils en avaient trouvé une.", self.w.nom(gens[0])));
        self.ouvrir(Groupe { gens, affaire: Affaire::Piller, cible, evt, somme: 0, etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
    }

    /// Ceux d'ici qui ont juré de brûler ce qu'on est.
    fn lever_la_foule(&mut self, gens: &mut Vec<Pid>, s: usize) {
        let chef = gens[0];
        let mut v: Vec<Pid> = self.w.heresie_de(chef).map_or(vec![], |h| h.gens.clone());
        v.retain(|&p| p != chef && self.w.vivant(p) && self.w.adulte(p) && self.w.personnes[p].lieu == self.lieu && !self.guide(p) && self.libre(p) && self.w.age(p) < 60);
        for p in v.into_iter().take(3) { self.faire_venir(p, s); gens.push(p); }
        for &p in gens.iter() { let i = self.indice(p).unwrap(); if self.corps[i].arme.vaut() < Arme::Gourdin.vaut() { self.corps[i].arme = Arme::Gourdin; } self.corps[i].dedans = None; self.corps[i].degaine = true; }
    }

    /// Sur une route ou au camp : un chasseur de primes nous a suivis jusque-là.
    pub(super) fn etre_traque(&mut self) -> bool {
        let Some(n) = self.w.visites.iter().position(|v| v.affaire == Affaire::Prime) else { return false };
        let v = self.w.visites.remove(n);
        if !self.w.vivant(v.qui) || self.guide(v.qui) || self.groupe.is_some() || !self.libre(v.qui) { return false; }
        let Some(i) = self.indice(self.moi) else { return false };
        let c = self.case(i);
        self.placer_sur(v.qui, (c.0 + if c.0 > CENTRE.0 { -14 } else { 14 }, c.1 + if c.1 > CENTRE.1 { -8 } else { 8 }));
        let mut gens = vec![v.qui];
        let l = self.w.personnes[v.qui].lieu;
        self.recruter_des_chasseurs(&mut gens, l, 0);
        for (k, &p) in gens.iter().enumerate().skip(1) { let ici = self.case(self.indice(gens[0]).unwrap()); let j = self.indice(p).unwrap(); let c = self.plan.praticable((ici.0 + 2 * k as i32, ici.1 + 1)).unwrap_or(ici); (self.corps[j].x, self.corps[j].y) = Self::repere(p, c); }
        self.noter("On a suivi tes traces.".into());
        self.ouvrir(Groupe { gens, affaire: Affaire::Prime, cible: self.moi, evt: v.evt, somme: self.w.prix_de_sa_tete(self.moi).max(5), etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
        true
    }

    /// Des gens de ce lieu, pauvres ou sans scrupules, prennent un gourdin et la route.
    /// Avec une case, ils y attendent le joueur en embuscade.
    pub(super) fn piller(&mut self, l: Lid, cache: Option<Case>) {
        let mut gens = self.brigands(l);
        gens.truncate(self.alea.entre(2, 4) as usize);
        let Some(cible) = (gens.len() >= 2).then(|| if cache.is_some() { Some(self.moi) } else { self.proie(&[]) }).flatten() else { return };
        let s = self.sortie_vers(l);
        for (k, &p) in gens.iter().enumerate() {
            match cache { Some(c) => self.placer_sur(p, (c.0 + k as i32 * 2, c.1)), None => self.faire_venir(p, s) }
            let i = self.indice(p).unwrap();
            (self.corps[i].arme, self.corps[i].degaine) = (Arme::Gourdin, true);
        }
        // Une disette récente chez eux explique bien des choses.
        let cause = self.w.lieux[l].malheur.filter(|&e| self.w.date - self.w.evts[e].date < 36);
        let evt = self.w.se_presenter(&gens, cible, self.lieu, Affaire::Piller, cause);
        let nombre = ["Deux", "Trois", "Quatre"][gens.len() - 2];
        let t = Plume::new(&self.w).texte(&if cache.is_some() { format!("{nombre} brigands sortent du couvert.") } else { format!("{nombre} brigands arrivent par la route {}.", crate::sim::dl(l)) }, false);
        self.noter(t);
        if let Some(q) = self.sentinelle().filter(|_| cache.is_none()) { let t = format!("{} siffle. Les tiens laissent tout et reviennent vers toi.", self.w.nom(q)); self.noter(t); }
        self.ouvrir(Groupe { gens, affaire: Affaire::Piller, cible, evt, somme: 0, etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
    }

    /// Ceux qui tiennent déjà les bois près d'ici, puis ceux de ce lieu qui se laisseraient tenter, les moins honnêtes d'abord.
    pub(super) fn brigands(&self, l: Lid) -> Vec<Pid> {
        let w = &self.w;
        // Dans un hameau, tout le monde connaît tout le monde.
        if w.lieux[l].hameau.is_some() { return vec![]; }
        let bois = w.bandes.iter().filter(|b| self.route.map_or(b.entre.0 == l || b.entre.1 == l, |(x, y)| b.entre == (x.min(y), x.max(y)))).flat_map(|b| b.gens.iter().copied()).filter(|&p| w.vivant(p) && !w.joue(p) && self.libre(p));
        let mut gens: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| {
            let q = &w.personnes[p];
            !w.a_l_ecart(p) && w.adulte(p) && w.age(p) < 50 && q.maison.is_none() && !matches!(q.metier, Metier::Pretre | Metier::Chevalier) && q.traits.honneur < 48 && q.traits.courage > 38 && !w.joue(p) && self.libre(p)
        }).collect();
        gens.sort_by_key(|&p| (w.personnes[p].traits.honneur, p));
        bois.chain(gens).collect()
    }

    fn ouvrir(&mut self, g: Groupe) {
        for &p in &g.gens { let i = self.indice(p).unwrap(); self.cesser(i); self.corps[i].fait = Fait::Vient; self.corps[i].pause = 0; }
        self.alerte = self.tic;
        if g.cible == self.moi { self.journee_remplie(); }
        self.groupe = Some(g);
    }

    /// Ni blessé, ni déjà pris dans autre chose ici.
    pub(super) fn libre(&self, p: Pid) -> bool { self.indice(p).is_none_or(|i| self.tranquille(i) && !self.corps[i].sante.mal_en_point() && self.corps[i].fait != Fait::Part) }

    /// La route par où l'on arrive de ce lieu.
    pub(super) fn sortie_vers(&self, l: Lid) -> usize {
        let vers = &self.w.lieux[l];
        (0..self.plan.sorties.len()).min_by_key(|&s| { let v = &self.w.lieux[self.plan.sorties[s].0]; ((v.x - vers.x).pow(2) + (v.y - vers.y).pow(2), s) }).unwrap()
    }

    pub(super) fn faire_venir(&mut self, p: Pid, s: usize) {
        if self.indice(p).is_some() { return; }
        self.entrer(p, true);
        let i = self.indice(p).unwrap();
        (self.corps[i].x, self.corps[i].y) = Self::repere(p, self.plan.sorties[s].1);
    }

    /// À qui prendre ? Au joueur une fois sur deux, sinon au plus riche de ceux qui sont dehors.
    fn proie(&mut self, deja: &[Pid]) -> Option<Pid> {
        // On n'est qu'un passant : il y a d'autres bourses dehors.
        if !deja.contains(&self.moi) && self.w.personnes[self.moi].or() > 0 && self.alea.pct(28) { return Some(self.moi); }
        let w = &self.w;
        self.corps.iter().filter(|c| c.dedans.is_none() && c.sante.sonne == 0 && w.adulte(c.qui) && self.habite_ici(c.qui) && !self.guide(c.qui) && !deja.contains(&c.qui) && w.personnes[c.qui].or() > 0)
            .map(|c| c.qui).max_by_key(|&p| (w.personnes[p].or(), p))
    }

    // ---------- La rencontre ----------

    fn mener_visite(&mut self, mut g: Groupe) -> Option<Groupe> {
        let valides: Vec<usize> = g.gens.iter().filter_map(|&p| self.indice(p)).filter(|&i| !self.sonne(i) && self.corps[i].fait != Fait::Fuit).collect();
        if valides.is_empty() || self.tic > g.fin && g.etat == Etat::Vient { if g.affaire == Affaire::Piller && valides.is_empty() { self.bande_defaite(g.evt); } return self.clore(g); }
        // Quand la moitié est tombée, les autres n'insistent pas.
        if g.affaire == Affaire::Piller && valides.len() * 2 <= g.gens.len() && g.etat == Etat::SeBat { for i in valides { self.fuir(i); } self.bande_defaite(g.evt); return self.clore(g); }
        let chef = valides[0];
        let but = self.indice(g.cible).filter(|&j| self.debout(j));
        let frappe = valides.iter().any(|&i| self.corps[i].en_combat());
        match g.etat {
            Etat::SeBat => {
                if self.corps.iter().any(|c| c.qui == self.moi && c.combat.contre.is_some_and(|q| g.gens.contains(&q))) { g.aide = true; }
                if !valides.iter().any(|&i| self.corps[i].en_combat() || self.corps[i].combat.tache.is_some()) { return self.clore(g); }
            }
            _ if frappe => { self.assaillir(&g, &valides); g.etat = Etat::SeBat; }
            Etat::Vient | Etat::Attend(_) if self.arreter_au_seuil(chef, g.affaire, &mut g.fin) => {
                if self.tic >= g.fin { return self.clore(g); }
                g.etat = Etat::Vient;
            }
            Etat::Vient => {
                let Some(j) = but else {
                    // Rentré chez lui, ou déjà à terre. Les brigands en trouvent un autre, les autres reviendront.
                    if g.affaire != Affaire::Piller { if self.w.vivant(g.cible) && self.tic + 20 < g.fin { return Some(g); } return self.clore(g); }
                    let Some(q) = self.proie(&[g.cible]) else { return self.clore(g) };
                    g.cible = q;
                    return Some(g);
                };
                let ici = self.ou(j);
                if self.ecart(chef, ici) > 3 * CASE {
                    let c = self.case(j);
                    for i in valides { if self.ecart(i, ici) > 3 * CASE { self.diriger(i, c); } }
                    return Some(g);
                }
                for &i in &valides { self.corps[i].chemin.clear(); self.tourner(i, ici); }
                return self.aborder_cible(g, chef, j, &valides);
            }
            Etat::Attend(t) => {
                let parti = but.is_none_or(|j| self.ecart(chef, self.ou(j)) > 9 * CASE);
                if self.tic >= t || parti { self.assaillir(&g, &valides); g.etat = Etat::SeBat; }
            }
        }
        Some(g)
    }

    fn aborder_cible(&mut self, mut g: Groupe, chef: usize, j: usize, valides: &[usize]) -> Option<Groupe> {
        let (a, moi) = (self.corps[chef].qui, self.moi);
        let nom = self.w.nom(a);
        if g.affaire != Affaire::Piller {
            let cause = Some(g.evt).filter(|&e| e > 0);
            // Un mois a pu passer en chemin, et l'un d'eux en mourir.
            g.gens.retain(|&p| self.w.vivant(p));
            g.evt = self.w.se_presenter(&g.gens, moi, self.lieu, g.affaire, cause);
        }
        if g.affaire == Affaire::Remercier {
            let n = (self.w.personnes[a].or() / 3).min(12);
            let n = self.w.payer(Bourse::Personne(a), Bourse::Personne(moi), n);
            let don = match n { 0 => "Je n'ai rien à donner, mais demande-moi ce que tu veux.".into(), 1 => "Prends cette pièce.".into(), n => format!("Prends ces {n} pièces.") };
            self.parole = Some((a, format!("« Je te dois la vie, ou presque. {don} »"), self.tic));
            self.noter(format!("{nom} est venu{} te remercier.", self.w.e(a)));
            self.corps[chef].pause = self.tic + 25 * TICS_PAR_SECONDE;
            return self.clore(g);
        }
        // Ceux qui viennent parler, et s'en vont ensuite.
        let pause = match g.affaire { Affaire::Citer => 12, Affaire::Questionner => 25, Affaire::Defi => 30, Affaire::Quemander | Affaire::Pacte | Affaire::Appel | Affaire::Debaucher | Affaire::Doleances => 20, _ => 0 };
        if pause > 0 {
            self.corps[chef].pause = self.tic + pause * TICS_PAR_SECONDE;
            match g.affaire {
                Affaire::Citer => self.recevoir_la_convocation(a),
                Affaire::Quemander => self.ecouter_une_demande(a),
                Affaire::Questionner => self.etre_interroge(a),
                Affaire::Debaucher => self.ecouter_une_offre(a),
                Affaire::Doleances => self.recevoir_les_doleances(a),
                Affaire::Defi => self.recevoir_le_gant(a, g.evt),
                _ => self.recevoir_un_pair(a, g.affaire),
            }
            return self.clore(g);
        }
        if g.affaire == Affaire::Recouvrer {
            let Some(d) = self.dette_reclamee(g.evt) else { return self.clore(g) };
            if self.perdre_sa_maison(&d, a) { return self.clore(g); }
            g.somme = self.w.personnes[moi].or().min(d.du);
        }
        // Venir menacer, c'est déjà commencer : se défendre ne sera pas un crime.
        self.querelles.push(Querelle::new(g.gens.clone(), self.camp(g.cible), g.evt));
        if g.cible == moi {
            if g.affaire == Affaire::Piller {
                // Entre gens du même métier, on se salue.
                if self.w.prix_de_sa_tete(moi) >= 30 && self.alea.pct(60) {
                    self.parole = Some((a, "« Toi, je te connais. Passe. On n'a rien vu. »".into(), self.tic));
                    self.querelles.pop();
                    return self.clore(g);
                }
                // Ils prennent ce qu'ils voient. Une pièce cousue dans l'ourlet ne se voit pas.
                g.somme = { let or = self.w.personnes[moi].or(); (or * 2 / 3).max(or.min(4)) };
                if g.somme == 0 && self.commerce.cargaison.is_empty() && self.sur_la_piste().is_none() {
                    self.parole = Some((a, "« Rien ? Garde ta misère, on trouvera mieux. »".into(), self.tic));
                    self.querelles.pop();
                    g.cible = match self.proie(&[moi]) { Some(q) => q, None => return self.clore(g) };
                    return Some(g);
                }
            }
            self.noter(match g.affaire {
                Affaire::Justice => format!("{nom} vient te demander des comptes."),
                Affaire::Venger => format!("{nom} t'a retrouvé{}.", self.w.e(moi)),
                Affaire::Prime => format!("{nom} vient pour ta tête."),
                Affaire::Besogne => format!("{nom} t'attend au coin d'un mur, les manches retroussées."),
                Affaire::Retour => format!("{nom} est revenu{}{}.", self.w.e(a), if g.gens.len() > 1 { ", et pas seul".to_string() + self.w.e(a) } else { String::new() }),
                Affaire::Purifier => format!("{nom} et les siens t'entourent, des torches à la main."),
                Affaire::Recouvrer => format!("{nom} vient pour l'or que tu dois."),
                Affaire::Reclamer => format!("{nom} regarde ta lame avant de te regarder{}.", if self.w.femme(moi) { ", toi" } else { "" }),
                _ => format!("{nom} et sa bande t'entourent."),
            });
            self.alerte = self.tic;
            g.etat = Etat::Attend(self.tic + REPONSE);
            return Some(g);
        }
        self.voler_un_habitant(g, chef, j, valides)
    }

    /// Les gens d'ici paient, ou se battent.
    fn voler_un_habitant(&mut self, mut g: Groupe, chef: usize, j: usize, valides: &[usize]) -> Option<Groupe> {
        let a = self.corps[chef].qui;
        let (q, t) = (g.cible, self.w.personnes[g.cible].traits);
        if t.courage < 55 {
            let or = self.w.personnes[q].or();
            let n = self.w.payer(Bourse::Personne(q), Bourse::Personne(a), or);
            let e = g.evt;
            self.w.retenir(q, a, -35, e, "une bourse volée".into());
            let t = format!("{} donne {} aux brigands.", self.w.nom(q), if n > 1 { format!("ses {n} pièces d'or") } else { "sa seule pièce d'or".into() });
            self.noter(t);
            return self.clore(g);
        }
        let t = format!("{} tient tête aux brigands.", self.w.nom(q));
        self.noter(t);
        self.assaillir(&g, valides);
        self.engager(j, a, false);
        g.etat = Etat::SeBat;
        Some(g)
    }

    fn assaillir(&mut self, g: &Groupe, valides: &[usize]) { for &i in valides { if !self.corps[i].en_combat() { self.engager(i, g.cible, false); } } }

    /// La visite est finie. Ceux d'ailleurs reprendront la route, ceux d'ici leur journée.
    pub(super) fn clore(&mut self, g: Groupe) -> Option<Groupe> {
        if g.aide && g.cible != self.moi && self.w.vivant(g.cible) && self.w.vivant(self.moi) {
            self.w.defendre(self.moi, g.cible, g.evt);
            let t = format!("{} n'oubliera pas ton aide.", self.w.nom(g.cible));
            self.noter(t);
        }
        for p in g.gens { if let Some(i) = self.indice(p) { if self.corps[i].fait == Fait::Vient { self.corps[i].fait = Fait::Attend; } } }
        None
    }

    pub(super) fn payer(&mut self) {
        let Some(g) = self.groupe.clone().filter(|g| g.cible == self.moi && matches!(g.etat, Etat::Attend(_))) else { return };
        let (a, moi) = (g.gens[0], self.moi);
        if self.w.personnes[moi].or() < g.somme {
            match g.affaire {
                Affaire::Justice | Affaire::Prime => return self.tendre_les_poignets(g),
                Affaire::Venger => {
                    let (n, motif) = (self.w.personnes[moi].or(), self.w.pire_contre(a, moi).map_or("une vieille affaire".into(), |s| s.motif));
                    self.querelles.retain(|q| q.evt != g.evt);
                    self.w.devoir_le_sang(a, moi, n, g.somme - n, motif, &[g.evt]);
                    self.noter(format!("Tu retournes tes poches. {} compte, et retient le reste : {}, dans l'année.", self.w.nom(a), pieces(g.somme - n)));
                    self.groupe = self.clore(g);
                    return;
                }
                _ => return self.noter(format!("Il te faudrait {} pièces d'or.", g.somme)),
            }
        }
        if g.affaire == Affaire::Reclamer {
            self.querelles.retain(|q| q.evt != g.evt);
            if let Some(r) = self.w.relique_de(moi, Chose::Lame) { self.rendre(a, r); }
            self.groupe = self.clore(g);
            return;
        }
        if g.affaire == Affaire::Retour {
            self.querelles.retain(|q| q.evt != g.evt);
            self.plier(a, g.evt);
            self.groupe = self.clore(g);
            return;
        }
        if g.affaire == Affaire::Purifier {
            self.querelles.retain(|q| q.evt != g.evt);
            self.w.jurer_a_genoux(moi, a, g.evt);
            self.noter("Tu dis les mots, à genoux dans la boue. Les torches baissent une à une.".into());
            self.groupe = self.clore(g);
            return;
        }
        if g.affaire == Affaire::Recouvrer {
            self.querelles.retain(|q| q.evt != g.evt);
            if let Some(d) = self.dette_reclamee(g.evt) { self.payer_le_recouvreur(&d, a, g.somme); }
            self.groupe = self.clore(g);
            return;
        }
        let vers = if g.affaire == Affaire::Justice { Bourse::Maison(self.w.lieux[self.lieu].proprietaire) } else { Bourse::Personne(a) };
        self.w.payer(Bourse::Personne(moi), vers, g.somme);
        if g.affaire == Affaire::Piller { self.se_faire_prendre_les_paquets(); }
        if g.affaire == Affaire::Besogne {
            let par = self.w.evts[g.evt].causes.first().and_then(|&c| self.w.evts[c].acteurs.first()).map(|a| a.1);
            if let Some(p) = par { self.noter(format!("« {}. » On remet ses manches. « Tu ne le tiens pas de moi. »", self.w.nom(p))); }
        }
        if g.affaire == Affaire::Venger { self.w.acheter_la_paix(a, moi, g.somme, g.evt); }
        self.querelles.retain(|q| q.evt != g.evt);
        if g.affaire == Affaire::Justice { self.w.solder_sa_tete(moi, self.lieu); }
        if g.somme == 0 { if let Some(t) = self.piller_la_cargaison() { self.noter(format!("Ils emportent {t}.")); } self.groupe = self.clore(g); return; }
        self.noter(format!("Tu paies {} pièce{} d'or.", g.somme, if g.somme > 1 { "s" } else { "" }));
        self.groupe = self.clore(g);
    }

    /// Pas de quoi payer, et pas envie de saigner : on suit. Le cachot est le même, avec ses deux bras.
    fn tendre_les_poignets(&mut self, g: Groupe) {
        let a = g.gens[0];
        self.querelles.retain(|q| q.evt != g.evt);
        self.noter("Tu poses ce que tu as dans les mains, et tu tends les poignets.".into());
        if g.affaire == Affaire::Prime { self.w.livrer(a, self.moi, self.lieu, Some(g.evt)); }
        self.groupe = None;
        self.se_rendre(a, g.gens, g.affaire, g.evt);
    }

    // ---------- Le temps ----------

    /// Une année de petits travaux. Elle s'arrête si quelqu'un vient nous trouver.
    pub(super) fn laisser_passer(&mut self) {
        let calme = self.groupe.is_none() && !self.bete_aux_trousses() && self.indice(self.moi).is_some_and(|i| self.tranquille(i)) && !self.corps.iter().any(|c| c.combat.contre.is_some_and(|q| self.guide(q)));
        if self.route.is_some() { return self.noter("Pas en pleine route.".into()); }
        if self.les_miens().iter().any(|&p| self.w.malade(p)) { return self.noter("Pas avec cette fièvre. Il faut d'abord en finir, dans un sens ou dans l'autre.".into()); }
        if !calme || self.captif.is_some() || !self.brasiers.is_empty() { return self.noter("Ce n'est pas le moment.".into()); }
        self.escorte = None;
        let (moi, mut mois, mut or) = (self.moi, 0, 0);
        while mois < 12 && self.w.vivant(moi) && (self.w.visites.is_empty() || mois == 0) && (self.menace_du_seigneur().is_none() || mois == 0) {
            self.tic += JOUR;
            self.mois();
            for f in std::mem::take(&mut self.w.etincelles) { self.w.feu_au_loin(f); }
            self.passer_un_mois_de_travail();
            if self.peste() && self.alea.pct(12) { self.attraper(moi, "Un matin, tu ne te lèves pas. C'est la peste."); if self.w.malade(moi) { mois += 1; break; } }
            mois += 1;
            if self.w.vivant(moi) && self.w.lieux[self.lieu].or() > 5 { or += self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(moi), 1); }
        }
        self.tic = (self.tic / JOUR + 1) * JOUR + 8 * HEURE;
        self.interlocuteur = None;
        self.querelles.clear();
        self.coups.clear();
        self.absents.retain(|_, a| a.1.marquee());
        self.rassasier();
        (self.seuil, self.comptoir, self.labeur) = (None, None, None);
        let w = &self.w;
        self.corps.retain(|c| w.personnes[c.qui].lieu == self.lieu);
        for i in 0..self.corps.len() {
            self.cesser(i);
            let c = &mut self.corps[i];
            (c.sante, c.combat, c.pause, c.degaine, c.touche) = (c.sante.refaite(), Combat::paix(), 0, false, 0);
            if !self.guide(self.corps[i].qui) { self.occuper(i); self.installer(i); }
        }
        for q in self.bande.clone() { if let (Some(j), Some(i)) = (self.indice(moi), self.indice(q)) { let c = self.case(j); (self.corps[i].x, self.corps[i].y) = Self::repere(q, c); self.corps[i].dedans = None; } }
        let duree = match mois { 12 => "Une année passe".into(), 1 => "Un mois passe".into(), n => format!("{n} mois passent") };
        self.noter(match or { 0 => format!("{duree}. Personne ici n'avait de quoi te payer."), n => format!("{duree}. Tu loues tes bras et mets {n} pièce{} de côté.", if n > 1 { "s" } else { "" }) });
        if !self.w.visites.is_empty() { self.noter("On raconte que quelqu'un te cherche.".into()); }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::modele::Moignon;

    /// Un village calme, trois pièces en poche, et quelqu'un devant nous qui en veut trente.
    fn face_a(affaire: Affaire) -> (Bulle, Pid) {
        let mut w = crate::sim::creer(Config { graine: 6, annees: 60, population: 500 });
        w.avancer(24);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        while b.heure().0 != 10 { b.tic(); }
        let moi = b.moi;
        let a = b.corps.iter().map(|c| c.qui).find(|&p| p != moi && b.w.adulte(p) && b.w.personnes[p].maison.is_none()).unwrap();
        let n = b.w.personnes[moi].or();
        b.w.payer(Bourse::Personne(moi), Bourse::Lieu(l), (n - 3).max(0));
        b.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), 3 - n);
        let evt = b.w.evts.len() - 1;
        b.w.retenir(a, moi, -70, evt, "un frère à terre".into());
        b.groupe = Some(Groupe { gens: vec![a], affaire, cible: moi, evt, somme: 30, etat: Etat::Attend(b.tic + REPONSE), fin: b.tic + REPONSE, aide: false });
        (b, a)
    }

    #[test]
    fn qui_n_a_rien_peut_se_rendre() {
        let (mut b, _) = face_a(Affaire::Justice);
        assert_eq!(b.exigence().unwrap().cede, "tendre les poignets");
        b.ordonner(Ordre::Payer);
        assert!(b.captif.is_some() && b.groupe.is_none() && b.w.vivant(b.moi));
        assert!(b.w.personnes[b.moi].membres.iter().all(|&m| m == Moignon::Entier));
        assert!(b.w.lois(0).is_empty(), "{:?}", b.w.lois(0));
    }

    #[test]
    fn qui_n_a_rien_peut_devoir() {
        let (mut b, a) = face_a(Affaire::Venger);
        let (moi, avant) = (b.moi, b.w.opinion(a, b.moi));
        let or = b.w.personnes[moi].or();
        b.ordonner(Ordre::Payer);
        let d = b.w.dettes_de(moi).first().map(|d| (d.a.qui, d.du));
        assert_eq!(d, Some((a, 30 - or)));
        assert!(b.w.personnes[moi].or() == 0 && b.w.opinion(a, moi) > avant && b.captif.is_none() && b.exigence().is_none());
        assert!(b.w.lois(0).is_empty(), "{:?}", b.w.lois(0));
    }

    /// Perdre un bras met à terre : on n'en perd pas deux dans la même bagarre.
    #[test]
    fn un_membre_perdu_arrete_le_combat() {
        let (mut b, a) = face_a(Affaire::Venger);
        let (i, j) = (b.indice(a).unwrap(), b.indice(b.moi).unwrap());
        b.blesser(i, j, combat::Membre::BrasG, 200, true, false);
        assert!(!b.a_terre(b.moi));
        b.blesser(i, j, combat::Membre::BrasG, 30, true, false);
        assert!(b.a_terre(b.moi) && b.corps[j].sante.perdu(combat::Membre::BrasG));
    }
}
