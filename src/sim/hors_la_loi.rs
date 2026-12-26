//! Ce que la chronique retient des crimes du joueur : une tête mise à prix, et ceux que la somme fait lever de table.

use super::*;

/// En dessous, on en parle au marché ; au-dessus, on l'affiche.
pub(crate) const AFFICHE: i64 = 15;
/// À partir de là, quelqu'un se dit que cela vaut le voyage.
const TENTANT: i64 = 20;

impl Monde {
    /// Ce que vaut la tête de p, mort ou vif. Vif, surtout.
    pub fn prix_de_sa_tete(&self, p: Pid) -> i64 { self.tete.filter(|t| t.qui == p).map_or(0, |t| t.somme) }

    /// Un crime de plus. Passé un certain prix, on le crie sur les places.
    pub(crate) fn mettre_a_prix(&mut self, p: Pid, crime: Eid, n: i64) {
        let l = self.evts[crime].lieu;
        let avant = self.prix_de_sa_tete(p);
        let somme = (avant + n).min(150);
        self.tete = Some(Tete { qui: p, somme, evt: crime, par: self.lieux[l].proprietaire, depuis: self.date });
        if avant >= AFFICHE || somme < AFFICHE { return; }
        let t = self.dire("tete_a_prix", Scene { a: Some(p), l: Some(l), mots: &[("n", somme.to_string())], ..Default::default() });
        let e = self.evt(Genre::Proces, l, 24, format!("La tête {} mise à prix", dp(p)), t, &[(Role::Evoque, p)], &[crime]);
        self.lier_maison(e, self.lieux[l].proprietaire);
        if let Some(t) = &mut self.tete { t.evt = e; }
    }
    /// La somme est payée, ou la peine purgée.
    pub(crate) fn solder_sa_tete(&mut self, p: Pid, l: Lid) {
        let Some(k) = self.tete.filter(|t| t.qui == p) else { return };
        self.tete = None;
        self.visites.retain(|v| !matches!(v.affaire, Affaire::Prime | Affaire::Justice));
        let t = self.dire("tete_soldee", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Proces, l, 14, format!("{} a payé sa dette", tp(p)), t, &[(Role::Evoque, p)], &[k.evt]);
    }

    /// p vide les poches de b, sous la menace.
    pub(crate) fn detrousser(&mut self, p: Pid, b: Pid, l: Lid, resiste: bool) -> Eid {
        let t = self.dire(if resiste { "detrousser_rate" } else { "detrousser" }, Scene { a: Some(p), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 16 + self.rang(b) * 6, format!("{} détrousse {}", tp(p), tp(b)), t, &[(Role::Acteur, p), (Role::Victime, b)], &[]);
        self.retenir(b, p, -35, e, "une bourse volée".into());
        e
    }
    /// Un vol de nuit. Sans témoin, personne ne saura jamais que c'était p.
    pub(crate) fn voler(&mut self, p: Pid, l: Lid, chez: &str, victimes: &[Pid], vu: bool) -> Eid {
        let t = self.dire(if vu { "vol_vu" } else { "vol" }, Scene { a: Some(p), l: Some(l), mots: &[("chez", chez.into())], ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(victimes.iter().map(|&v| (Role::Victime, v)));
        let e = self.evt(Genre::Affront, l, 14, format!("Un vol {}", al(l)), t, &acteurs, &[]);
        if vu { for &v in victimes { self.retenir(v, p, -40, e, "une porte forcée en pleine nuit".into()); } }
        e
    }

    /// Chaque mois : le prix d'une tête s'oublie lentement, ou fait lever quelqu'un.
    pub(crate) fn traquer(&mut self) {
        let Some(t) = self.tete else { return };
        if !self.joue(t.qui) || !self.vivant(t.qui) { self.tete = None; return; }
        if self.date - t.depuis >= 12 {
            if t.somme <= 1 { self.tete = None; return; }
            self.tete = Some(Tete { somme: t.somme - 1, ..t });
        }
        if t.somme < TENTANT || self.visites.iter().any(|v| v.affaire == Affaire::Prime) || !self.alea.pct((4 + t.somme as i32 / 6).min(20)) { return; }
        let mut v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| {
            let q = &self.personnes[p];
            p != t.qui && self.adulte(p) && self.age(p) < 50 && q.maison.is_none() && q.metier != Metier::Pretre && q.traits.courage > 55 && q.traits.armes >= 25 && self.proche(p, t.qui) < 2 && self.opinion(p, t.qui) < 25 && self.date - q.derniere_action > 6
        }).collect();
        v.sort_by_key(|&p| (std::cmp::Reverse(self.personnes[p].traits.armes), p));
        v.truncate(6);
        if v.is_empty() { return; }
        let q = *self.alea.choix(&v);
        self.personnes[q].derniere_action = self.date;
        self.aller_trouver(q, Affaire::Prime, t.evt);
    }

    /// x livre p au maître des lieux, qui paie ce qu'il peut.
    pub(crate) fn livrer(&mut self, x: Pid, p: Pid, l: Lid, cause: Option<Eid>) {
        let Some(k) = self.tete.filter(|t| t.qui == p) else { return };
        let n = self.payer(Bourse::Maison(k.par), Bourse::Personne(x), k.somme);
        let t = self.dire("livrer", Scene { a: Some(x), b: Some(p), l: Some(l), mots: &[("n", n.to_string())] });
        let causes: Vec<Eid> = cause.into_iter().chain([k.evt]).collect();
        let e = self.evt(Genre::Proces, l, 24, format!("{} livre {}", tp(x), tp(p)), t, &[(Role::Acteur, x), (Role::Evoque, p)], &causes);
        self.reputer(x, Renom::Brave, 20, e);
    }

    /// p plante sa tente là où personne ne passe.
    pub(crate) fn prendre_le_maquis(&mut self, p: Pid, l: Lid, vers: Lid) {
        let t = self.dire("maquis", Scene { a: Some(p), l: Some(l), mots: &[("vers", dl(vers))], ..Default::default() });
        let causes: Vec<Eid> = self.tete.filter(|t| t.qui == p).map(|t| t.evt).into_iter().collect();
        self.evt(Genre::Fondation, l, 14, format!("{} prend le maquis", tp(p)), t, &[(Role::Acteur, p)], &causes);
    }
}
