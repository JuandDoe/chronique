//! Ceux qui viennent trouver quelqu'un — brigands, vengeurs, justice, vieux débiteurs — et celui qui nous suit.

use super::*;

/// Le temps laissé pour répondre à une menace.
const REPONSE: u64 = 14 * TICS_PAR_SECONDE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Etat { Vient, Attend(u64), SeBat }

#[derive(Clone, Debug)]
pub(super) struct Groupe { gens: Vec<Pid>, affaire: Affaire, cible: Pid, evt: Eid, somme: i64, etat: Etat, fin: u64, aide: bool }

/// Ce qu'on exige du joueur, tant qu'il peut encore répondre.
pub struct Exigence { pub qui: Pid, pub mots: String, pub somme: i64, pub secondes: u64 }

impl Bulle {
    pub fn exigence(&self) -> Option<Exigence> {
        let g = self.groupe.as_ref().filter(|g| g.cible == self.moi)?;
        let Etat::Attend(t) = g.etat else { return None };
        let w = &self.w;
        let mots = match g.affaire {
            Affaire::Piller => "« La bourse, et on se quitte bons amis. »".into(),
            Affaire::Justice => "« Tu as du sang sur les mains. L'amende, ou les coups. »".into(),
            _ => match w.pire_contre(g.gens[0], self.moi) { Some(s) => format!("« Tu te souviens ? {}. Moi, je n'ai jamais oublié. »", majuscule(&Plume::new(w).texte(&s.motif, false))), None => "« Toi et moi, on a un compte à régler. »".into() },
        };
        Some(Exigence { qui: g.gens[0], mots, somme: g.somme, secondes: t.saturating_sub(self.tic) / TICS_PAR_SECONDE })
    }
    pub(super) fn en_visite(&self, p: Pid) -> bool { self.groupe.as_ref().is_some_and(|g| g.gens.contains(&p)) }
    /// Vient-il avec de mauvaises intentions ?
    pub fn hostile(&self, p: Pid) -> bool { self.groupe.as_ref().is_some_and(|g| g.affaire != Affaire::Remercier && g.gens.contains(&p)) }
    /// Celui qui exige quelque chose du joueur, ou qui le frappe.
    pub fn menace(&self) -> Option<Pid> { self.exigence().map(|x| x.qui).or_else(|| self.corps.iter().find(|c| c.combat.contre.is_some_and(|q| self.guide(q))).map(|c| c.qui)) }
    pub(super) fn affaire_de(&self, p: Pid) -> Option<Affaire> { self.groupe.as_ref().filter(|g| g.gens.contains(&p)).map(|g| g.affaire) }
    /// Les gardes de ce lieu courent après le joueur.
    pub(super) fn donner_l_alarme(&mut self, evt: Eid) {
        let gens: Vec<Pid> = self.w.par_lieu[self.lieu].iter().copied().filter(|&p| self.w.personnes[p].metier == Metier::Chevalier && self.w.adulte(p) && !self.guide(p) && self.libre(p)).take(3).collect();
        if gens.is_empty() { return; }
        let s = self.sortie_vers(self.lieu);
        for &p in &gens { self.faire_venir(p, s); let i = self.indice(p).unwrap(); self.corps[i].dedans = None; }
        self.noter("On crie derrière toi. Les gardes arrivent !".into());
        self.ouvrir(Groupe { gens, affaire: Affaire::Justice, cible: self.moi, evt, somme: 30, etat: Etat::Vient, fin: self.tic + 90 * TICS_PAR_SECONDE, aide: false });
    }
    pub(super) fn guide(&self, p: Pid) -> bool { p == self.moi || self.compagnon == Some(p) }
    /// p et ceux qui se battent à ses côtés.
    pub(super) fn camp(&self, p: Pid) -> Vec<Pid> {
        if self.guide(p) { return self.compagnon.into_iter().chain([self.moi]).collect(); }
        match &self.groupe { Some(g) if g.gens.contains(&p) => g.gens.clone(), _ => vec![p] }
    }
    pub(super) fn vient_se_servir(&self, a: Pid, b: Pid) -> bool { self.groupe.as_ref().is_some_and(|g| matches!(g.affaire, Affaire::Piller | Affaire::Justice) && g.cible == b && g.gens.contains(&a)) }

    // ---------- Arriver ----------

    /// Une fois par seconde : quelqu'un vient-il, et où en est-il ?
    pub(super) fn recevoir(&mut self) {
        if let Some(g) = self.groupe.take() { self.groupe = self.mener_visite(g); return; }
        if self.route.is_some() || self.captif.is_some() { return; }
        let h = self.heure().0;
        let pret = self.w.vivant(self.moi) && self.indice(self.moi).is_some_and(|i| self.debout(i) && self.tranquille(i));
        if !(9..18).contains(&h) || !pret { return; }
        if !self.w.visites.is_empty() {
            // On ne sait jamais à quelle heure.
            if !self.alea.sur10k(120) { return; }
            let v = self.w.visites.remove(0);
            if self.w.vivant(v.qui) && !self.guide(v.qui) { self.annoncer(v); }
        } else if self.tic.is_multiple_of(HEURE) && self.alea.pct(6) {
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
        if !self.libre(gens[0]) { return self.w.visites.push(v); }
        let l = self.w.personnes[gens[0]].lieu;
        let s = self.sortie_vers(l);
        for &p in &gens { self.faire_venir(p, s); }
        let somme = match v.affaire { Affaire::Justice => 20, Affaire::Venger => 25, _ => 0 };
        self.ouvrir(Groupe { gens, affaire: v.affaire, cible: self.moi, evt: v.evt, somme, etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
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
        self.ouvrir(Groupe { gens, affaire: Affaire::Piller, cible, evt, somme: 0, etat: Etat::Vient, fin: self.tic + 150 * TICS_PAR_SECONDE, aide: false });
    }

    /// Ceux de ce lieu qui se laisseraient tenter, les moins honnêtes d'abord.
    pub(super) fn brigands(&self, l: Lid) -> Vec<Pid> {
        let w = &self.w;
        let mut gens: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| {
            let q = &w.personnes[p];
            w.adulte(p) && w.age(p) < 50 && q.maison.is_none() && !matches!(q.metier, Metier::Pretre | Metier::Chevalier) && q.traits.honneur < 48 && q.traits.courage > 38 && !w.joue(p) && self.libre(p)
        }).collect();
        gens.sort_by_key(|&p| (w.personnes[p].traits.honneur, p));
        gens
    }

    fn ouvrir(&mut self, g: Groupe) {
        for &p in &g.gens { let i = self.indice(p).unwrap(); self.cesser(i); self.corps[i].fait = Fait::Vient; self.corps[i].pause = 0; }
        self.alerte = self.tic;
        self.groupe = Some(g);
    }

    /// Ni blessé, ni déjà pris dans autre chose ici.
    fn libre(&self, p: Pid) -> bool { self.indice(p).is_none_or(|i| self.tranquille(i) && !self.corps[i].sante.mal_en_point() && self.corps[i].fait != Fait::Part) }

    /// La route par où l'on arrive de ce lieu.
    fn sortie_vers(&self, l: Lid) -> usize {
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
        if !deja.contains(&self.moi) && self.w.personnes[self.moi].or > 0 && self.alea.pct(50) { return Some(self.moi); }
        let w = &self.w;
        self.corps.iter().filter(|c| c.dedans.is_none() && c.sante.sonne == 0 && w.adulte(c.qui) && self.habite_ici(c.qui) && !self.guide(c.qui) && !deja.contains(&c.qui) && w.personnes[c.qui].or > 0)
            .map(|c| c.qui).max_by_key(|&p| (w.personnes[p].or, p))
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
            g.evt = self.w.se_presenter(&g.gens, moi, self.lieu, g.affaire, cause);
        }
        if g.affaire == Affaire::Remercier {
            let n = (self.w.personnes[a].or / 3).min(12);
            let n = self.w.payer(Bourse::Personne(a), Bourse::Personne(moi), n);
            let don = match n { 0 => "Je n'ai rien à donner, mais demande-moi ce que tu veux.".into(), 1 => "Prends cette pièce.".into(), n => format!("Prends ces {n} pièces.") };
            self.parole = Some((a, format!("« Je te dois la vie, ou presque. {don} »"), self.tic));
            self.noter(format!("{nom} est venu{} te remercier.", self.w.e(a)));
            self.corps[chef].pause = self.tic + 25 * TICS_PAR_SECONDE;
            return self.clore(g);
        }
        // Venir menacer, c'est déjà commencer : se défendre ne sera pas un crime.
        self.querelles.push(Querelle::new(g.gens.clone(), self.camp(g.cible), g.evt));
        if g.cible == moi {
            if g.affaire == Affaire::Piller {
                g.somme = self.w.personnes[moi].or;
                if g.somme == 0 {
                    self.parole = Some((a, "« Rien ? Garde ta misère, on trouvera mieux. »".into(), self.tic));
                    self.querelles.pop();
                    g.cible = match self.proie(&[moi]) { Some(q) => q, None => return self.clore(g) };
                    return Some(g);
                }
            }
            self.noter(match g.affaire { Affaire::Justice => format!("{nom} vient te demander des comptes."), Affaire::Venger => format!("{nom} t'a retrouvé{}.", self.w.e(moi)), _ => format!("{nom} et sa bande t'entourent.") });
            self.alerte = self.tic;
            g.etat = Etat::Attend(self.tic + REPONSE);
            return Some(g);
        }
        // Les gens d'ici paient, ou se battent.
        let (q, t) = (g.cible, self.w.personnes[g.cible].traits);
        if t.courage < 55 {
            let or = self.w.personnes[q].or;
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
    fn clore(&mut self, g: Groupe) -> Option<Groupe> {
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
        if self.w.personnes[moi].or < g.somme { return self.noter(format!("Il te faudrait {} pièces d'or.", g.somme)); }
        let vers = if g.affaire == Affaire::Justice { Bourse::Maison(self.w.lieux[self.lieu].proprietaire) } else { Bourse::Personne(a) };
        self.w.payer(Bourse::Personne(moi), vers, g.somme);
        if g.affaire == Affaire::Venger { self.w.acheter_la_paix(a, moi, g.somme, g.evt); }
        self.querelles.retain(|q| q.evt != g.evt);
        self.noter(format!("Tu paies {} pièce{} d'or.", g.somme, if g.somme > 1 { "s" } else { "" }));
        self.groupe = self.clore(g);
    }

    // ---------- Le compagnon ----------

    /// Ce que q répond quand on lui propose de nous suivre.
    pub(super) fn negocier(&mut self, q: Pid) -> String {
        let (w, moi) = (&self.w, self.moi);
        let (x, op) = (&w.personnes[q], w.opinion(q, moi));
        if self.compagnon.is_some() { return "« Tu as déjà quelqu'un avec toi. »".into(); }
        if !w.adulte(q) { return "« Ma mère ne voudrait pas. »".into(); }
        if x.maison.is_some() { return "« Me mettre à ton service ? Tu as de l'esprit. »".into(); }
        if w.age(q) > 60 { return "« À mon âge ? Mes jambes ne suivraient pas. »".into(); }
        let prix = if w.dette(q, moi).is_some() && op > 0 { 0 } else {
            if op < -10 { return "« Avec toi ? Plutôt crever. »".into(); }
            if x.enfants.iter().any(|&e| w.vivant(e) && w.age(e) < 14) { return "« J'ai des petits à nourrir. Trouve quelqu'un d'autre. »".into(); }
            if x.traits.courage < 35 { return "« Moi ? Non. Je tiens à ma peau. »".into(); }
            // Quitter un foyer se paie plus cher.
            (6 + x.traits.armes as i64 / 6) * if x.conjoint.is_some() { 2 } else { 1 }
        };
        if w.personnes[moi].or < prix { return format!("« Pour {prix} pièces d'or, je te suis. Reviens quand tu les auras. »"); }
        self.w.payer(Bourse::Personne(moi), Bourse::Personne(q), prix);
        self.w.accompagner(q, moi, self.lieu);
        self.compagnon = Some(q);
        self.repas.insert(q, self.tic);
        self.tient = false;
        let t = format!("{} te suit désormais.", self.w.nom(q));
        self.noter(t);
        let i = self.indice(q).unwrap();
        self.cesser(i);
        self.corps[i].pause = 0;
        if prix == 0 { "« Après ce que tu as fait pour moi ? Je te suis. »".into() } else { "« Marché conclu. On va où ? »".into() }
    }

    pub(super) fn congedier(&mut self) {
        let Some(q) = self.compagnon.take() else { return };
        self.repas.remove(&q);
        self.mene = self.moi;
        let t = format!("{} reprend sa vie.", self.w.nom(q));
        self.noter(t);
    }

    /// Chaque mois : le compagnon a sa propre vie, et ses propres limites.
    pub(super) fn compter_les_siens(&mut self) {
        let Some(q) = self.compagnon else { return };
        let nom = self.w.nom(q);
        if !self.w.vivant(q) { self.noter(format!("{nom} est mort{}.", self.w.e(q))); }
        else if self.w.personnes[q].lieu != self.lieu { self.noter(format!("{nom} part vivre ailleurs.")); }
        else if self.w.opinion(q, self.moi) < -25 { self.noter(format!("{nom} ne veut plus te suivre.")); }
        else { return; }
        self.compagnon = None;
        self.mene = self.moi;
    }

    /// Il se bat à nos côtés, nous panse, et nous suit de près.
    pub(super) fn accompagner(&mut self) {
        let Some(q) = self.compagnon else { return };
        if !self.w.vivant(q) { return self.compter_les_siens(); }
        let (Some(i), Some(j)) = (self.indice(q), self.indice(self.moi)) else { return };
        if !self.tic.is_multiple_of(5) || !self.tranquille(i) { return; }
        let moi = self.moi;
        // Il attend le premier coup : on ne commence pas une guerre sur un malentendu.
        let ennemi = self.corps[j].combat.contre.or_else(|| self.corps.iter().find(|c| c.combat.contre == Some(moi)).map(|c| c.qui))
            .filter(|&e| self.querelle(moi, e).is_some_and(|n| self.querelles[n].vue) && self.indice(e).is_some_and(|k| self.debout(k)));
        if let Some(e) = ennemi { if !self.corps[i].sante.mal_en_point() { return self.engager(i, e, false); } }
        if self.corps[j].sante.saigne > 0 && !self.corps[j].en_combat() && self.corps[j].dedans.is_none() && !self.corps[j].occupe() { return self.entreprendre(i, Tache::Panser(moi)); }
        self.corps[i].fait = Fait::Suit;
        self.corps[i].cible = None;
        if self.tient { return; }
        if self.ecart(i, self.ou(j)) > 3 * CASE {
            if self.tic.is_multiple_of(10) || self.corps[i].chemin.is_empty() { let c = self.case(j); self.diriger(i, c); }
        } else { self.corps[i].chemin.clear(); }
    }

    /// Le compagnon nous survit : on continue avec lui, ses parents, ses rancunes, son nom.
    pub(super) fn succeder(&mut self) -> bool {
        let Some(q) = self.compagnon.take().filter(|&q| self.w.vivant(q) && self.indice(q).is_some()) else { return false };
        let ancien = format!("{} est mort{}", self.w.nom(self.moi), self.w.e(self.moi));
        self.w.devenir(q);
        (self.moi, self.mene, self.tient) = (q, q, false);
        let t = format!("Tu es {}, maintenant. {ancien}, et tu étais là.", self.w.nom(q));
        self.noter(t);
        true
    }

    // ---------- Le temps ----------

    /// Une année de petits travaux. Elle s'arrête si quelqu'un vient nous trouver.
    pub(super) fn laisser_passer(&mut self) {
        let calme = self.groupe.is_none() && self.indice(self.moi).is_some_and(|i| self.tranquille(i)) && !self.corps.iter().any(|c| c.combat.contre.is_some_and(|q| self.guide(q)));
        if self.route.is_some() { return self.noter("Pas en pleine route.".into()); }
        if !calme { return self.noter("Ce n'est pas le moment.".into()); }
        let (moi, mut mois, mut or) = (self.moi, 0, 0);
        while mois < 12 && self.w.vivant(moi) && (self.w.visites.is_empty() || mois == 0) {
            self.tic += JOUR;
            self.mois();
            mois += 1;
            if self.w.vivant(moi) && self.w.lieux[self.lieu].or > 5 { or += self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(moi), 1); }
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
        if let (Some(j), Some(i)) = (self.indice(moi), self.compagnon.and_then(|q| self.indice(q))) { let c = self.case(j); (self.corps[i].x, self.corps[i].y) = Self::repere(self.corps[i].qui, c); self.corps[i].dedans = None; }
        let duree = match mois { 12 => "Une année passe".into(), 1 => "Un mois passe".into(), n => format!("{n} mois passent") };
        self.noter(match or { 0 => format!("{duree}. Personne ici n'avait de quoi te payer."), n => format!("{duree}. Tu loues tes bras et mets {n} pièce{} de côté.", if n > 1 { "s" } else { "" }) });
        if !self.w.visites.is_empty() { self.noter("On raconte que quelqu'un te cherche.".into()); }
    }
}
