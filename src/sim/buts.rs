//! Ce qu'on veut fait bouger : une fois l'an, chacun tente quelque chose pour son but, chez ses voisins plutôt que dans l'histoire. Les serments (`serments.rs`) et les projets (`projets.rs`) sont pour ceux qui voient plus loin.
//!
//! Repères : Ce que le but de chacun (`But`) lui fait faire dans l'année : racheter un champ, relever un voisin, prendre un orphelin, plaider au manoir ; la date du dernier est dans `Personne.geste`, et seul ce qui sort de l'ordinaire s'écrit.

use super::*;

/// Sur cent personnes qui ont un but, combien tentent quelque chose dans l'année.
const ELAN: i32 = 34;
/// Le prix d'un champ qu'on arrache à plus pauvre que soi.
const CHAMP_BRADE: i64 = 18;
/// Ce qu'on fait pour un but : les verbes des titres.
#[cfg(test)]
const GESTES: [&str; 11] = [" part chercher fortune ", " rachète un champ à ", " se loue pour deux ", " relève ", " prend chez ", " plaide pour ", " se fait bien voir ", " joue un tour à ", " tourne autour ", " apprend à se taire", " change de village pour "];

impl Monde {
    pub(super) fn vie_des_buts(&mut self) {
        for p in self.vivants.clone() {
            if (p as i32 + self.date) % 12 != 9 || !self.disponible(p) || !self.adulte(p) || self.joue(p) || self.age(p) > 68 || !self.a_le_temps(p) || !self.alea.pct(ELAN) { continue; }
            let roture = self.personnes[p].maison.is_none();
            let fait = match self.personnes[p].but {
                But::Richesse if roture => self.racheter_un_champ(p) || self.chercher_fortune(p) || self.se_louer(p),
                But::Devoir => self.prendre_un_orphelin(p) || self.relever_un_voisin(p),
                But::Pouvoir if roture => self.plaider_pour_les_siens(p) || self.se_faire_bien_voir(p),
                But::Vengeance(c) if roture => self.jouer_un_tour(p, c),
                But::Amour(a) => self.tourner_autour(p, a),
                But::Survie => self.cacher_son_don(p),
                _ => false,
            };
            if fait { self.personnes[p].geste = Some(self.date); }
        }
    }

    fn faire(&mut self, genre: Genre, cle: &'static str, p: Pid, q: Option<Pid>, l: Lid, poids: i32, titre: String, causes: &[Eid]) -> Eid {
        let t = self.dire(cle, Scene { a: Some(p), b: q, l: Some(l), ..Default::default() });
        let mut ac = vec![(Role::Acteur, p)];
        ac.extend(q.map(|q| (Role::Evoque, q)));
        self.evt(genre, l, poids + 3 * self.rang(p), titre, t, &ac, causes)
    }

    /// Ce qui a pu donner envie de changer de vie : le dernier malheur qu'on a vécu, ou celui du village.
    pub(super) fn ce_qui_pousse(&self, p: Pid) -> Option<Eid> {
        let q = &self.personnes[p];
        let sien = q.evts.iter().rev().copied().take_while(|&e| self.date - self.evts[e].date < 72)
            .find(|&e| matches!(self.evts[e].genre, Genre::Dette | Genre::Affront | Genre::Feu | Genre::Duel | Genre::Mort | Genre::Proces | Genre::Mariage | Genre::Naissance | Genre::Age | Genre::Fleuve | Genre::Hiver));
        sien.or(self.lieux[q.lieu].malheur.filter(|&e| self.date - self.evts[e].date < 48))
    }

    // ---------- S'enrichir ----------

    /// Quelqu'un de gêné, un voisin qui a compté : la moitié du prix, et on ne se salue plus pareil.
    fn racheter_un_champ(&mut self, p: Pid) -> bool {
        let (l, or, terres) = (self.personnes[p].lieu, self.personnes[p].or(), self.personnes[p].terres);
        if or < CHAMP_BRADE + 8 || terres >= 6 { return false; }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && !self.joue(q) && self.personnes[q].maison.is_none() && self.personnes[q].terres > 0 && self.personnes[q].or() < 5 && self.proche(p, q) < 2).collect();
        let Some(q) = self.tirer(&v) else { return false };
        self.payer(Bourse::Personne(p), Bourse::Personne(q), CHAMP_BRADE);
        self.personnes[q].terres -= 1;
        self.personnes[p].terres += 1;
        let causes: Vec<Eid> = self.ce_qui_pousse(q).into_iter().collect();
        let e = self.faire(Genre::Affront, "but_champ", p, Some(q), l, 9, format!("{} rachète un champ à {}", tp(p), tp(q)), &causes);
        self.attester(l, Disputable::Champ, p, Some(q), e);
        self.retenir(q, p, -24, e, "un champ vendu trop bas".into());
        true
    }

    /// Jeune, sans terre ni attaches : ailleurs, on paie peut-être mieux.
    fn chercher_fortune(&mut self, p: Pid) -> bool {
        let (q, l) = (&self.personnes[p], self.personnes[p].lieu);
        if q.terres > 0 || q.conjoint.is_some() || self.age(p) > 38 || q.or() >= 25 || !self.peut_partir(p) || self.promis(p).is_some() || !self.alea.pct(45) { return false; }
        let vers = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.famine_ici(v).is_none() && self.peste_ici(v).is_none() && self.lieux[v].or() > self.lieux[l].or() * 5 / 4).max_by_key(|&v| (self.lieux[v].or(), v));
        let Some(v) = vers else { return false };
        let causes: Vec<Eid> = self.ce_qui_pousse(p).into_iter().collect();
        let e = self.faire(Genre::Fondation, "but_fortune", p, None, v, 9, format!("{} part chercher fortune {}", tp(p), al(v)), &causes);
        self.arriver(p, v, e);
        let n = self.alea.entre(3, 9);
        self.payer(Bourse::Lieu(v), Bourse::Personne(p), n);
        true
    }

    /// Deux journées dans une. L'or vient, le corps le paie, et la famille aussi.
    fn se_louer(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        // Le manoir a toujours un fossé à curer, et l'or qui dort y dort pour quelque chose.
        let m = self.lieux[l].proprietaire;
        if self.maisons[m].or() < 60 || self.age(p) > 55 { return false; }
        let n = self.alea.entre(4, 9);
        self.payer(Bourse::Maison(m), Bourse::Personne(p), n);
        // Le plus souvent, cela ne se raconte pas.
        if !self.alea.pct(30) { return true; }
        let conjoint = self.personnes[p].conjoint;
        let causes: Vec<Eid> = self.ce_qui_pousse(p).into_iter().collect();
        let e = self.faire(Genre::Projet, "but_labeur", p, conjoint, l, 7, format!("{} se loue pour deux {}", tp(p), al(l)), &causes);
        if let Some(c) = conjoint { self.retenir(c, p, if self.personnes[c].traits.avidite > 50 { 14 } else { -14 }, e, "une année où l'on ne se voyait qu'endormis".into()); }
        true
    }

    // ---------- Faire son devoir ----------

    /// Un enfant que plus personne n'attend le soir.
    fn prendre_un_orphelin(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        if self.personnes[p].traits.compassion < 50 || self.par_lieu[l].len() < 2 { return false; }
        let seul = |q: Pid| self.age(q) < 13 && self.personnes[q].maison.is_none() && !self.joue(q) && self.parents(q).iter().all(|&x| !self.vivant(x)) && self.captif(q).is_none() && self.personnes[q].souvenirs.iter().all(|s| s.motif != TOIT);
        let Some(q) = self.par_lieu[l].iter().copied().find(|&q| q != p && seul(q)) else { return false };
        let causes: Vec<Eid> = self.parents(q).into_iter().filter_map(|x| self.personnes[x].evt_mort).max().into_iter().collect();
        let e = self.faire(Genre::Reconciliation, "but_orphelin", p, Some(q), l, 14, format!("{} prend chez {} {}", tp(p), if self.femme(p) { "elle" } else { "lui" }, tp(q)), &causes);
        self.retenir(q, p, 75, e, TOIT.into());
        self.retenir(p, q, 45, e, "un enfant qu'on a vu grandir".into());
        if let Some(c) = self.personnes[p].conjoint { let n = if self.personnes[c].traits.compassion > 45 { 16 } else { -16 }; self.retenir(c, p, n, e, "une bouche de plus à table".into()); }
        self.reputer(p, Renom::Juste, 12, e);
        true
    }

    /// Quelqu'un est tombé : le feu, la fièvre, un deuil, une dette. On y va sans qu'il demande.
    fn relever_un_voisin(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        let mut choix: Vec<(Pid, Eid)> = vec![];
        for &q in &self.par_lieu[l] {
            if q == p || !self.disponible(q) || self.personnes[q].maison.is_some() || self.opinion(p, q) < -15 { continue; }
            let malheur = self.sans_toit(q).map(|b| b.evt).or_else(|| self.peine_de(q).map(|x| x.1)).or_else(|| self.dettes.iter().find(|d| d.de.qui == q && d.de.maison.is_none()).map(|d| d.evt));
            if let Some(e) = malheur { if !self.personnes[q].souvenirs.iter().any(|s| s.cible == p && self.date - s.date < 60 && s.poids > 0) { choix.push((q, e)); } }
        }
        // Les siens d'abord, puis celui qu'on aime le mieux.
        let Some(&(q, cause)) = choix.iter().max_by_key(|x| (self.proche(p, x.0), self.opinion(p, x.0), x.0)) else { return false };
        let n = (self.personnes[p].or() / 5).min(8);
        self.payer(Bourse::Personne(p), Bourse::Personne(q), n);
        // Aider les siens va de soi, et un voisin souvent aussi : on s'en souvient, on ne l'écrit pas.
        let e = if self.proche(p, q) < 2 && self.alea.pct(12) { self.faire(Genre::Reconciliation, "but_relever", p, Some(q), l, 9, format!("{} relève {}", tp(p), tp(q)), &[cause]) } else { cause };
        self.retenir(q, p, 34, e, "quelqu'un qui est venu sans qu'on l'appelle".into());
        self.retenir(p, q, 8, e, "une main tendue, et prise".into());
        true
    }

    // ---------- Compter pour quelque chose ----------

    /// Le village gronde : quelqu'un monte au manoir parler pour tous.
    fn plaider_pour_les_siens(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        if self.lieux[l].colere < 30 || self.lieux[l].hameau.is_some() || self.personnes[p].traits.courage < 42 { return false; }
        let Some(d) = self.decideur(self.lieux[l].proprietaire).filter(|&d| d != p && !self.joue(d)) else { return false };
        let causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 60).into_iter().collect();
        let t = self.personnes[d].traits;
        let ecoute = t.compassion / 2 + t.honneur / 3 + self.opinion(d, p) / 2 + self.alea.i32(-20, 20) > 40;
        let e = self.faire(Genre::Projet, if ecoute { "but_plaide" } else { "but_econduit" }, p, Some(d), l, 13, format!("{} plaide pour {}", tp(p), tl(l)), &causes);
        if ecoute {
            let m = self.lieux[l].proprietaire;
            self.payer(Bourse::Maison(m), Bourse::Lieu(l), 8);
            self.lieux[l].colere = (self.lieux[l].colere - 14).max(0);
            for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(20) { self.retenir(q, p, 20, e, "quelqu'un qui a parlé pour tous".into()); } }
            self.reputer(p, Renom::Juste, 18, e);
        } else {
            self.lieux[l].colere = (self.lieux[l].colere + 4).min(150);
            self.retenir(p, d, -30, e, "une porte fermée au nez de tout un village".into());
        }
        true
    }

    /// Un cadeau, un mot, un service : le chemin le plus court passe par le manoir. Les voisins voient passer le panier.
    fn se_faire_bien_voir(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        let Some(d) = self.decideur(self.lieux[l].proprietaire).filter(|&d| d != p && !self.joue(d) && self.opinion(d, p) < 45) else { return false };
        if self.personnes[p].or() < 8 || self.opinion(p, d) < -20 { return false; }
        self.payer(Bourse::Personne(p), Bourse::Personne(d), 4);
        let cause = self.ce_qui_pousse(p);
        let e = match cause { Some(e) if !self.alea.pct(35) => e, _ => { let causes: Vec<Eid> = cause.into_iter().collect(); self.faire(Genre::Projet, "but_courbette", p, Some(d), l, 7, format!("{} se fait bien voir {}", tp(p), dp(d)), &causes) } };
        self.retenir(d, p, 18, e, "quelqu'un d'utile".into());
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.adulte(q) && self.personnes[q].maison.is_none() && self.personnes[q].traits.honneur > 58).collect();
        if let Some(q) = self.tirer(&v) { self.retenir(q, p, -12, e, "un panier porté au manoir".into()); }
        true
    }

    // ---------- Haïr, aimer, se cacher ----------

    /// Une borne qui bouge, un chien qui disparaît. Rien qu'on puisse prouver, et l'autre sait très bien.
    fn jouer_un_tour(&mut self, p: Pid, c: Pid) -> bool {
        let l = self.personnes[p].lieu;
        if !self.vivant(c) || self.joue(c) || !self.adulte(c) || self.personnes[c].lieu != l || self.a_l_ecart(c) || self.poursuit(p, c) || self.personnes[p].traits.honneur > 66 { return false; }
        let causes: Vec<Eid> = self.pire_contre(p, c).map(|s| s.evt).into_iter().collect();
        let n = self.personnes[c].or().min(3);
        self.payer(Bourse::Personne(c), Bourse::Lieu(l), n);
        let e = self.faire(Genre::Affront, "but_tour", p, Some(c), l, 8, format!("{} joue un tour à {}", tp(p), tp(c)), &causes);
        self.retenir(c, p, -20, e, "un sale tour".into());
        // Cela soulage, un peu.
        if let Some(s) = causes.first() { if let Some(x) = self.personnes[p].souvenirs.iter_mut().find(|x| x.evt == *s && x.cible == c && x.poids < 0) { x.poids = x.poids * 9 / 10; } }
        true
    }

    fn tourner_autour(&mut self, p: Pid, a: Pid) -> bool {
        let l = self.personnes[p].lieu;
        if !self.vivant(a) || self.joue(a) || self.personnes[a].lieu != l || self.a_l_ecart(a) { return false; }
        let cause = self.dernier_evt(p, Genre::Amour);
        let e = match cause { Some(e) if !self.alea.pct(30) => e, _ => { let causes: Vec<Eid> = cause.into_iter().collect(); self.faire(Genre::Amour, "but_amour", p, Some(a), l, 7, format!("{} tourne autour {}", tp(p), dp(a)), &causes) } };
        self.retenir(a, p, if self.personnes[a].amour == Some(p) { 16 } else { 7 }, e, "des attentions".into());
        self.retenir(p, a, 6, e, "un sourire, au bon moment".into());
        // À force, il arrive qu'on regarde aussi.
        if self.personnes[a].amour.is_none() && self.personnes[a].conjoint.is_none_or(|c| c == p) && self.opinion(a, p) > 25 && self.alea.pct(35) { self.personnes[a].amour = Some(p); }
        if let Some(c) = self.personnes[p].conjoint.filter(|&c| c != a && self.personnes[c].lieu == l) { self.retenir(c, p, -15, e, "un regard qui s'attarde ailleurs".into()); }
        true
    }

    /// Celui qui porte le don apprend à ne rien montrer. Si l'on parle déjà, il s'en va.
    fn cacher_son_don(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        let bruit = self.rumeurs.iter().enumerate().rev().find(|(_, r)| matches!(r.sujet, Sujet::Mage { qui } if qui == p)).map(|(c, r)| (c, r.evt));
        let su = bruit.filter(|&(c, _)| self.par_lieu[l].iter().any(|&q| q != p && self.proche(p, q) < 2 && self.personnes[q].croyances.contains_key(&c)));
        let ailleurs: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() && self.peste_ici(v).is_none()).collect();
        if let (Some((_, cause)), Some(v), true) = (su, self.elire(&ailleurs), self.peut_partir(p) && self.personnes[p].conjoint.is_none()) {
            let e = self.faire(Genre::Fondation, "but_fuir_les_mots", p, None, v, 12, format!("{} change de village pour qu'on l'oublie", tp(p)), &[cause]);
            self.arriver(p, v, e);
            return true;
        }
        // Le reste de l'année, on n'en voit rien : c'est réussi.
        if !self.alea.pct(20) { return true; }
        let causes: Vec<Eid> = self.dernier_evt(p, Genre::Eveil).or(self.dernier_evt(p, Genre::Magie)).into_iter().collect();
        self.faire(Genre::Projet, "but_se_taire", p, None, l, 8, format!("{} apprend à se taire", tp(p)), &causes);
        true
    }
}

/// Ce dont se souvient l'orphelin qu'on a pris chez soi.
const TOIT: &str = "un toit, quand il n'y avait plus personne";

#[cfg(test)]
mod essais {
    use super::*;

    /// Deux adultes du commun, libres et sans lien entre eux, dans le même village.
    fn deux_voisins() -> (Monde, Pid, Pid, Lid) {
        let mut w = creer(Config { graine: 6, annees: 60, population: 500 });
        w.avancer(24);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let v: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&p| w.disponible(p) && w.personnes[p].maison.is_none() && w.age(p) < 50).collect();
        let p = v[0];
        let q = v.iter().copied().find(|&q| q != p && w.proche(p, q) == 0 && w.personnes[p].conjoint != Some(q)).unwrap();
        for x in w.par_lieu[l].clone() { w.personnes[x].terres = 0; }
        (w, p, q, l)
    }
    fn regler_sa_bourse(w: &mut Monde, p: Pid, n: i64) {
        let or = w.personnes[p].or();
        let riche = (0..w.maisons.len()).max_by_key(|&m| w.maisons[m].or()).unwrap();
        w.payer(Bourse::Personne(p), Bourse::Maison(riche), or);
        assert_eq!(w.payer(Bourse::Maison(riche), Bourse::Personne(p), n), n);
    }

    #[test]
    fn un_champ_change_de_mains_et_cela_se_retient() {
        let (mut w, p, q, _) = deux_voisins();
        regler_sa_bourse(&mut w, p, 40);
        regler_sa_bourse(&mut w, q, 1);
        w.personnes[q].terres = 1;
        assert!(w.racheter_un_champ(p));
        assert_eq!((w.personnes[p].terres, w.personnes[q].terres, w.personnes[q].or()), (1, 0, 1 + CHAMP_BRADE));
        assert!(w.pire_contre(q, p).is_some() && w.or_total() == w.or_initial + w.or_frappe);
    }

    #[test]
    fn un_orphelin_ne_se_prend_qu_une_fois() {
        let (mut w, p, _, l) = deux_voisins();
        w.personnes[p].traits.compassion = 80;
        while w.prendre_un_orphelin(p) {}
        let q = w.vivants.iter().copied().find(|&q| w.age(q) < 10 && w.personnes[q].maison.is_none() && w.parents(q).len() == 2 && !w.parents(q).contains(&p)).unwrap();
        w.placer(q, l);
        for x in w.parents(q) { let e = w.evt(Genre::Mort, l, 5, "Mort".into(), String::new(), &[(Role::Victime, x)], &[]); w.mourir(x, "essai".into(), e); }
        assert!(w.prendre_un_orphelin(p), "personne n'a pris l'enfant");
        let e = w.evts.last().unwrap();
        assert!(e.acteurs.contains(&(Role::Evoque, q)) && e.causes.iter().all(|&c| w.evts[c].genre == Genre::Mort) && !e.causes.is_empty());
        assert!(!w.prendre_un_orphelin(p), "il a déjà un toit");
    }

    #[test]
    fn chaque_geste_a_son_titre() {
        let mut w = creer(Config { graine: 6, annees: 200, population: 1000 });
        w.avancer(200 * 12);
        for g in GESTES { assert!(w.evts.iter().any(|e| e.titre.contains(g)), "personne ne{g}: le titre a-t-il changé ?"); }
    }
}
