//! Ce qu'on se jure tout haut : un but qu'on se donne soi-même, qu'on tient, qu'on trahit, ou qu'on laisse à ses enfants.
//!
//! Les habitants jurent rarement, et cela pèse un peu sur ce qu'ils font. Le joueur jure quand il veut ; la chronique ne règle jamais son serment à sa place.

use super::*;
use super::reliques::MAITRE;

/// Au bout de quinze ans, un habitant cesse d'y croire.
const PATIENCE: i32 = 180;
/// On se souvient vingt ans de ce qu'un mort avait juré.
const MEMOIRE: i32 = 240;
/// Ce que vaut un nom : le total d'actes qui donne un surnom.
const NOM: i64 = 100;

/// Le but, à l'infinitif : « tenir un village ».
pub(crate) fn envie(quoi: Envie) -> String {
    match quoi {
        Envie::Or(n) => format!("mettre {n} pièces de côté"),
        Envie::Champs => "posséder quatre champs".into(),
        Envie::Hameau => "fonder un hameau".into(),
        Envie::Fief => "tenir un village".into(),
        Envie::Maison => "fonder une maison à son nom".into(),
        Envie::Nom => "se faire un nom de juste ou de brave".into(),
        Envie::Metier(s) => format!("passer maître en {}", s.nom()),
        Envie::Pays => "voir tous les villages du pays".into(),
        Envie::Venger(v, c) => format!("faire payer à {} la mort {}", tp(c), dp(v)),
    }
}

impl Monde {
    /// Ce que p a juré, s'il a juré quelque chose.
    pub fn jure_de(&self, p: Pid) -> Option<&Jure> { self.jures.iter().find(|j| j.qui == p) }
    pub(super) fn a_jure(&self, p: Pid, quoi: Envie) -> bool { self.jure_de(p).is_some_and(|j| j.quoi == quoi) }
    pub(crate) fn villages(&self) -> usize { self.lieux.iter().filter(|l| l.hameau.is_none()).count() }

    /// Où p en est : ce qui est fait, ce qu'il faut. Les champs et la carte du joueur sont dans la bulle, qui compte à sa façon.
    pub(crate) fn avancee(&self, p: Pid, quoi: Envie) -> (i64, i64) {
        let q = &self.personnes[p];
        let oui = |b: bool| (b as i64, 1);
        match quoi {
            Envie::Or(n) => ((q.or() + q.cache()).min(n), n),
            Envie::Champs => (q.terres.min(4), 4),
            Envie::Hameau => oui(self.hameau_de(p).is_some()),
            Envie::Fief => oui(self.fief_de(p).is_some()),
            Envie::Maison => oui(q.maison.is_some()),
            Envie::Nom => if matches!(q.renom, Some(Renom::Juste | Renom::Brave)) { (NOM, NOM) } else { ((self.total(p, Renom::Juste).max(self.total(p, Renom::Brave)) as i64).clamp(0, NOM - 1), NOM) },
            Envie::Metier(s) => ((self.su(p, s) as i64).min(MAITRE as i64), MAITRE as i64),
            Envie::Pays => (self.jure_de(p).map_or(0, |j| j.vus.len()) as i64, self.villages() as i64),
            Envie::Venger(_, c) => oui(!self.vivant(c)),
        }
    }

    /// Le dire tout haut : c'est ce qui fait qu'on y tient.
    pub(crate) fn faire_serment(&mut self, p: Pid, quoi: Envie, causes: &[Eid]) {
        if self.jure_de(p).is_some() { return; }
        let l = self.personnes[p].lieu;
        let evt = self.dire_son_serment(p, quoi, "jure", format!("{} jure de {}", tp(p), envie(quoi)), 24, causes);
        self.jures.push(Jure { qui: p, quoi, evt, debut: self.date, vus: vec![l] });
    }

    /// C'est fait. Les gens aiment ceux qui font ce qu'ils disent.
    pub(crate) fn tenir_son_serment(&mut self, p: Pid) {
        let Some(k) = self.jures.iter().position(|j| j.qui == p) else { return };
        let j = self.jures.remove(k);
        let mut causes = vec![j.evt];
        causes.extend(match j.quoi {
            Envie::Hameau | Envie::Champs => self.dernier_evt(p, Genre::Fondation),
            Envie::Nom => self.dernier_evt(p, Genre::Renom),
            Envie::Fief => self.fief_de(p).and_then(|l| self.lieux[l].tenure.as_ref()).map(|t| t.origine),
            Envie::Venger(_, c) => self.personnes[c].evt_mort,
            _ => None,
        });
        let ans = (self.date - j.debut) / 12;
        let e = self.dire_son_serment(p, j.quoi, "jure_tenu", format!("{} a tenu parole : {}", tp(p), envie(j.quoi)), 38, &causes);
        if ans > 1 { self.evts[e].texte.push_str(&format!(" Il aura fallu {ans} ans.")); }
        self.reputer(p, Renom::Juste, 25, e);
        if let Some(c) = self.personnes[p].conjoint { self.retenir(c, p, 15, e, "une parole tenue".into()); }
    }

    /// Le dire tout haut aussi : on a cessé d'y croire.
    pub(crate) fn abandonner_son_serment(&mut self, p: Pid) {
        let Some(k) = self.jures.iter().position(|j| j.qui == p) else { return };
        let j = self.jures.remove(k);
        let e = self.dire_son_serment(p, j.quoi, "jure_rompu", format!("{} ne parle plus de {}", tp(p), envie(j.quoi)), 20, &[j.evt]);
        self.reputer(p, Renom::Parjure, 15, e);
    }

    /// h reprend ce que le mort a avait juré. Il repart de là où il en est, lui.
    pub(crate) fn reprendre_le_serment(&mut self, h: Pid, a: Pid) {
        if self.jure_de(h).is_some() { return; }
        let Some(k) = self.jures.iter().position(|j| j.qui == a) else { return };
        let j = self.jures.remove(k);
        let causes: Vec<Eid> = [Some(j.evt), self.personnes[a].evt_mort].into_iter().flatten().collect();
        let evt = self.dire_son_serment(h, j.quoi, "jure_repris", format!("{} reprend le serment {}", tp(h), dp(a)), 28, &causes);
        self.evts[evt].acteurs.push((Role::Evoque, a));
        self.personnes[a].evts.push(evt);
        let vus = vec![self.personnes[h].lieu];
        self.jures.push(Jure { qui: h, quoi: j.quoi, evt, debut: self.date, vus });
    }

    /// Les serments des morts que p peut faire siens : ceux de ses proches, et des vies d'avant.
    pub(crate) fn serments_a_reprendre(&self, p: Pid, avant: &[Pid]) -> Vec<Pid> {
        self.jures.iter().filter(|j| !self.vivant(j.qui) && (self.proche(p, j.qui) >= 2 || avant.contains(&j.qui)) && self.a_sa_portee(p, j.quoi)).map(|j| j.qui).collect()
    }

    /// Ni déjà fait, ni devenu impossible.
    pub(crate) fn a_sa_portee(&self, p: Pid, quoi: Envie) -> bool {
        let (n, voulu) = self.avancee(p, quoi);
        n < voulu && match quoi { Envie::Venger(_, c) => c != p && self.proche(p, c) < 3, Envie::Hameau => self.personnes[p].maison.is_none(), _ => true }
    }

    fn dire_son_serment(&mut self, p: Pid, quoi: Envie, cle: &'static str, titre: String, poids: i32, causes: &[Eid]) -> Eid {
        let l = self.personnes[p].lieu;
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &[("but", envie(quoi))], ..Default::default() });
        let mut ac = vec![(Role::Acteur, p)];
        if let Envie::Venger(v, c) = quoi { ac.extend([(Role::Evoque, v), (Role::Evoque, c)]); }
        self.evt(Genre::Projet, l, poids, titre, t, &ac, causes)
    }

    // ---------- Les habitants ----------

    pub(super) fn vie_des_serments(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("vie_des_serments", p);
            if (p as i32 + self.date) % 12 != 3 || !self.disponible(p) || self.age(p) >= 55 || self.jure_de(p).is_some() || self.projet_de(p).is_some() { continue; }
            let t = self.personnes[p].traits;
            if t.ambition + t.courage < 105 || !self.alea.pct(7) { continue; }
            if let Some(quoi) = self.de_quoi_rever(p) { let causes: Vec<Eid> = self.ce_qui_pousse(p).into_iter().collect(); self.faire_serment(p, quoi, &causes); }
        }
        let mut oublies = std::mem::take(&mut self.jures);
        oublies.retain(|j| self.personnes[j.qui].mort.is_none_or(|m| self.date - m < MEMOIRE));
        self.jures = oublies;
        for j in self.jures.clone() {
            let p = j.qui;
            if self.joue(p) { continue; }
            if !self.vivant(p) { self.leguer_son_serment(p); continue; }
            if self.age(p) > 70 || self.date - j.debut > PATIENCE { self.abandonner_son_serment(p); continue; }
            if self.disponible(p) { self.s_y_tenir(&j); }
            let (n, voulu) = self.avancee(p, j.quoi);
            if n >= voulu { self.tenir_son_serment(p); }
        }
    }

    /// Dans les semaines qui suivent, un enfant ou un parent se lève et dit : moi.
    fn leguer_son_serment(&mut self, a: Pid) {
        if self.personnes[a].mort.is_none_or(|m| self.date - m > 1) { return; }
        let v: Vec<Pid> = self.personnes[a].enfants.iter().copied().filter(|&x| self.disponible(x) && self.jure_de(x).is_none()).collect();
        let j = self.jure_de(a).unwrap().quoi;
        if let Some(h) = v.into_iter().find(|&x| self.a_sa_portee(x, j)) { if self.alea.pct(25) { self.reprendre_le_serment(h, a); } }
    }

    /// Ce que p peut vouloir, là où il en est de sa vie.
    pub(super) fn de_quoi_rever(&mut self, p: Pid) -> Option<Envie> {
        let q = &self.personnes[p];
        let (t, roture) = (q.traits, q.maison.is_none());
        let mut v = vec![];
        if roture && matches!(q.metier, Metier::Paysan | Metier::Artisan | Metier::Marchand) {
            v.push(Envie::Or(if q.metier == Metier::Marchand { 120 } else { 60 }));
            if q.metier != Metier::Marchand { v.push(Envie::Champs); }
            if t.ambition > 48 && t.courage > 45 && self.age(p) < 45 { v.push(Envie::Hameau); }
        }
        if let Some(s) = match q.metier { Metier::Artisan => Some(Savoir::Forge), Metier::Pretre => Some(Savoir::Soins), Metier::Paysan => Some(Savoir::Champs), _ => None } { v.push(Envie::Metier(s)); }
        if self.age(p) < 35 && t.courage > 60 && roture { v.push(Envie::Pays); }
        if q.metier == Metier::Chevalier { v.push(Envie::Nom); if roture { v.push(Envie::Fief); } }
        if roture && self.fief_de(p).is_some() { v.push(Envie::Maison); }
        v.retain(|&x| self.a_sa_portee(p, x));
        if v.is_empty() { None } else { Some(*self.alea.choix(&v)) }
    }

    /// Un mois de plus à y penser : on travaille un peu plus, on part un peu plus loin. Le reste se joue là où ces choses arrivent d'ordinaire.
    fn s_y_tenir(&mut self, j: &Jure) {
        let (p, l) = (j.qui, self.personnes[j.qui].lieu);
        match j.quoi {
            Envie::Or(_) | Envie::Champs => if self.lieux[l].or() > 80 && self.alea.pct(40) { self.payer(Bourse::Lieu(l), Bourse::Personne(p), 1); },
            Envie::Metier(s) => self.pratiquer(p, s, 12),
            // À la belle saison, un village de plus, de proche en proche, et l'on rentre pour les foins.
            Envie::Pays if (3..10).contains(&self.date.rem_euclid(12)) && self.alea.pct(30) => {
                let vus = &j.vus;
                let v: Vec<Lid> = vus.iter().flat_map(|&x| self.lieux[x].voisins.iter().copied()).filter(|&x| self.lieux[x].hameau.is_none() && !vus.contains(&x)).collect();
                let suivant = v.into_iter().min_by_key(|&x| ((self.lieux[x].x - self.lieux[l].x).pow(2) + (self.lieux[x].y - self.lieux[l].y).pow(2), x));
                if let (Some(x), Some(m)) = (suivant, self.jures.iter_mut().find(|m| m.qui == p)) { m.vus.push(x); }
            }
            _ => {}
        }
    }
}
