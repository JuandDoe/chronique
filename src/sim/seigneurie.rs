//! Tenir un village : le recevoir, l'acheter ou le prendre, y lever l'impôt, y juger, et le perdre. Les scènes du joueur sont dans `bulle/seigneurie.rs`.

use super::*;

/// Trois façons de lever l'impôt, sur cent. À la seconde, personne ne se plaint ; à la première, la colère retombe.
pub(crate) const LEGERE: i32 = 8;
pub(crate) const JUSTE: i32 = 17;
pub(crate) const LOURDE: i32 = 30;
/// Ce qu'un seigneur reverse à la maison : une pièce sur trois.
const PART: i64 = 3;
const QUERELLES: &[&str] = &["une borne déplacée", "une vache morte", "un puits à deux", "une dette de grain", "un mur mal placé", "un chemin fermé"];

/// Comment on a eu sa terre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Titre { Recu, Achete, Pris, Saisi }

impl Monde {
    pub fn fief_de(&self, p: Pid) -> Option<Lid> { self.lieux.iter().position(|l| l.fief().is_some_and(|t| t.maitre == p)) }

    /// La terre dont la maison m se passerait le mieux. Jamais son siège, ni la dernière.
    pub(crate) fn terre_a_ceder(&self, m: Mid) -> Option<Lid> {
        if !self.active(m) || self.decideur(m).is_none() { return None; }
        let villages: Vec<Lid> = self.terres(m).into_iter().filter(|&l| self.lieux[l].hameau.is_none()).collect();
        let tenus = villages.iter().filter(|&&l| self.lieux[l].tenure.is_some()).count();
        if villages.len() < 3 || tenus * 2 >= villages.len() { return None; }
        villages.into_iter().filter(|&l| self.lieux[l].tenure.is_none() && self.maisons[m].siege != l).min_by_key(|&l| (self.lieux[l].or(), l))
    }
    pub(crate) fn prix_d_une_terre(&self, l: Lid) -> i64 { (80 + self.lieux[l].or() * 50 / self.aisance().max(1)).min(250) }
    /// Une maison ne vend que si l'or manque.
    pub(crate) fn vendrait(&self, m: Mid) -> bool { self.maisons[m].or() < 2 * self.aisance() }

    // ---------- Gagner, perdre ----------

    pub(crate) fn infeoder(&mut self, p: Pid, l: Lid, titre: Titre, causes: Vec<Eid>) -> Eid {
        let m = self.lieux[l].proprietaire;
        let d = self.decideur(m);
        let (cle, verbe, genre) = match titre { Titre::Recu => ("fief_recu", "reçoit", Genre::Anoblissement), Titre::Achete => ("fief_achete", "achète", Genre::Anoblissement), Titre::Pris => ("fief_pris", "prend", Genre::Revolte), Titre::Saisi => ("fief_saisi", "se fait donner", Genre::Dette) };
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(d.filter(|&d| d != p).map(|d| (Role::Evoque, d)));
        let e = self.evt(genre, l, 46, format!("{} {verbe} {}", tp(p), tl(l)), t, &acteurs, &causes);
        self.lier_maison(e, m);
        let taille = if self.joue(p) { JUSTE } else { 10 + self.personnes[p].traits.avidite / 5 };
        let mut t = Tenure::new(p, e, taille);
        if titre == Titre::Pris { t.insoumis = Some((self.date, e)); }
        self.lieux[l].tenure = Some(t);
        if let Some(d) = d { match titre {
            Titre::Recu => self.retenir(p, d, 35, e, format!("la terre {}", dl(l))),
            Titre::Pris => self.retenir(d, p, -60, e, format!("la perte {}", dl(l))),
            Titre::Achete | Titre::Saisi => {}
        } }
        let de = self.personnes[p].lieu;
        if !self.joue(p) && de != l { for x in self.maisonnee(p) { if !self.joue(x) && !self.suite.contains(&x) { self.placer(x, l); self.personnes[x].venu = Some((de, e)); } } }
        e
    }

    /// Le village n'a plus de seigneur, et la maison le reprend.
    pub(super) fn perdre_la_terre(&mut self, l: Lid, cle: &'static str, cause: Eid) {
        let Some(t) = self.lieux[l].tenure.take() else { return };
        self.litiges.retain(|x| x.lieu != l);
        let (p, m) = (t.maitre, self.lieux[l].proprietaire);
        let texte = self.dire(cle, Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Succession, l, 32, format!("{} perd {}", tp(p), tl(l)), texte, &[(Role::Evoque, p)], &[t.origine, cause]);
        self.lier_maison(e, m);
        if !self.vivant(p) { return; }
        if let Some(d) = self.decideur(m) { self.retenir(p, d, -45, e, format!("la perte {}", dl(l))); }
        // Un vaincu ne s'attarde pas, ou on l'enferme.
        if cle == "fief_repris" && !self.joue(p) && !self.suite.contains(&p) && self.alea.pct(50) { self.arreter(p, m, Some(e)); }
    }

    /// Le seigneur est mort : un enfant, un conjoint, ou personne.
    fn heriter_du_fief(&mut self, l: Lid) {
        let (avant, origine) = (self.ten(l).maitre, self.ten(l).origine);
        let q = &self.personnes[avant];
        let digne = |&x: &Pid| self.vivant(x) && self.adulte(x) && !self.joue(x) && self.personnes[x].maison.is_none() && self.captif(x).is_none() && self.fief_de(x).is_none();
        let suivant = q.enfants.iter().copied().filter(digne).min_by_key(|&e| (self.personnes[e].naissance, e)).or(q.conjoint.filter(digne));
        let mort = q.evt_mort;
        let causes: Vec<Eid> = mort.into_iter().chain([origine]).collect();
        let Some(h) = suivant else { return self.perdre_la_terre(l, "fief_vacant", mort.unwrap_or(origine)) };
        let t = self.dire("fief_herite", Scene { a: Some(h), b: Some(avant), l: Some(l), ..Default::default() });
        self.evt(Genre::Succession, l, 26, format!("{} hérite {}", tp(h), dl(l)), t, &[(Role::Acteur, h), (Role::Evoque, avant)], &causes);
        let taille = 10 + self.personnes[h].traits.avidite / 5;
        let t = self.ten_mut(l);
        (t.maitre, t.taille) = (h, taille);
    }

    // ---------- L'impôt ----------

    /// L'automne d'un village qui a son seigneur : il prend, il reverse, il paie ses gardes.
    pub(super) fn lever_la_taille(&mut self, l: Lid) {
        let (m, t) = (self.lieux[l].proprietaire, self.ten(l).clone());
        // Mort ce mois-ci : son héritier commencera l'an prochain.
        if !self.vivant(t.maitre) { return; }
        let mut n = self.payer(Bourse::Lieu(l), Bourse::Personne(t.maitre), self.lieux[l].or() * t.taille as i64 / 100);
        if t.insoumis.is_none() { n -= self.payer(Bourse::Personne(t.maitre), Bourse::Maison(m), n / PART); }
        for g in t.gardes { if self.vivant(g) { n -= self.payer(Bourse::Personne(t.maitre), Bourse::Personne(g), 3); } }
        self.ten_mut(l).rente = n;
        let x = &mut self.lieux[l];
        x.colere = (x.colere + (t.taille - JUSTE) * 3 - 6).clamp(0, 150);
        if x.colere > 85 && self.alea.pct(45) { self.gronder(l); }
    }

    pub(crate) fn fixer_la_taille(&mut self, l: Lid, taille: i32) {
        let t = self.ten(l).clone();
        if t.taille == taille { return; }
        let baisse = taille < t.taille;
        let texte = self.dire(if baisse { "taille_basse" } else { "taille_haute" }, Scene { a: Some(t.maitre), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = [t.origine].into_iter().chain(t.menace.filter(|_| t.emeute && baisse).map(|x| x.1)).collect();
        self.evt(Genre::Cour, l, 16, format!("{} {} l'impôt {}", tp(t.maitre), if baisse { "allège" } else { "alourdit" }, al(l)), texte, &[(Role::Acteur, t.maitre)], &causes);
        let x = self.ten_mut(l);
        x.taille = taille;
        if baisse && x.emeute { (x.menace, x.emeute) = (None, false); }
        let c = &mut self.lieux[l].colere;
        *c = (*c + if baisse { -30 } else { 12 }).max(0);
    }

    // ---------- La colère ----------

    fn meneur(&self, l: Lid, p: Pid) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&q| q != p && self.personnes[q].maison.is_none() && self.disponible(q) && !self.ten(l).gardes.contains(&q))
            .max_by_key(|&q| (self.personnes[q].traits.courage - self.opinion(q, p) / 2, q))
    }

    /// Le village n'en peut plus de son seigneur.
    fn gronder(&mut self, l: Lid) {
        let t = self.ten(l).clone();
        let (p, traits) = (t.maitre, self.personnes[t.maitre].traits);
        let Some(q) = self.meneur(l, p) else { return };
        let mut causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 60).into_iter().chain([t.origine]).chain(self.exemple(l)).collect();
        if self.joue(p) {
            if t.menace.is_some() { return; }
            self.lieux[l].colere = 60;
            let texte = self.dire("doleances", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Revolte, l, 30, format!("On gronde {}", al(l)), texte, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
            let quand = self.date + 3;
            let x = self.ten_mut(l);
            (x.menace, x.emeute) = (Some((quand, e)), true);
            return self.aller_trouver(q, Affaire::Doleances, e);
        }
        if (traits.avidite < 45 || traits.courage < 40) && self.alea.pct(60) { return self.fixer_la_taille(l, LEGERE); }
        self.lieux[l].colere = 20;
        if self.alea.i32(0, 100) + self.personnes[q].traits.armes / 3 <= 40 + traits.courage / 3 + 8 * t.gardes.len() as i32 { return self.ecraser(l, q, p, causes); }
        let texte = self.dire("fief_souleve", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Revolte, l, 44, format!("{} chasse son seigneur", tl(l)), texte, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
        self.retenir(p, q, -58, e, format!("le soulèvement {}", dl(l)));
        self.perdre_la_terre(l, "fief_chasse", e);
        causes.push(e);
        let tq = self.personnes[q].traits;
        if tq.ambition > 58 && self.fief_de(q).is_none() && self.alea.pct(50) { self.infeoder(q, l, Titre::Pris, causes); }
    }

    /// Le jour venu, ceux qui en veulent à leur seigneur se lèvent. Rien, s'ils ne sont pas trois.
    pub(super) fn lancer_l_emeute(&mut self, l: Lid, siens: &[Pid]) -> Option<Champ> {
        let (_, menace) = self.ten_mut(l).menace.take()?;
        self.ten_mut(l).emeute = false;
        let (p, m, gardes) = (self.ten(l).maitre, self.lieux[l].proprietaire, self.ten(l).gardes.clone());
        let valide = |q: Pid| (18..60).contains(&self.age(q)) && self.disponible(q) && !siens.contains(&q) && self.personnes[q].maison.is_none() && q != p;
        let d_ici: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| valide(q)).collect();
        let defense: Vec<Pid> = d_ici.iter().copied().filter(|&q| gardes.contains(&q) || self.personnes[q].traits.courage > 45 && self.opinion(q, p) > 25).take(10).collect();
        let mut attaque: Vec<Pid> = d_ici.into_iter().filter(|&q| !defense.contains(&q) && self.personnes[q].traits.courage > 35 && self.opinion(q, p) < 15).collect();
        attaque.sort_by_key(|&q| (self.opinion(q, p) - self.personnes[q].traits.courage, q));
        attaque.truncate(5 + self.lieux[l].colere as usize / 20);
        if attaque.len() < 3 { self.lieux[l].colere /= 2; return None; }
        let q = attaque[0];
        let t = self.dire("emeute", Scene { a: Some(q), b: Some(p), l: Some(l), mots: &[("n", attaque.len().to_string())] });
        let mut acteurs = vec![(Role::Acteur, q)];
        acteurs.extend(siens.iter().chain(&defense).map(|&x| (Role::Acteur, x)));
        let e = self.evt(Genre::Revolte, l, 44, format!("Émeute {}", al(l)), t, &acteurs, &[menace]);
        self.lier_maison(e, m);
        Some(Champ { motif: Motif::Emeute(q), evt: e, lieu: l, maisons: [m, m], camps: [attaque, defense], mien: 1 })
    }

    pub(super) fn finir_l_emeute(&mut self, c: &Champ, q: Pid, vainqueur: usize) {
        let (l, p) = (c.lieu, self.lieux[c.lieu].maitre());
        self.lieux[l].colere = if vainqueur == 0 { 5 } else { 30 };
        if vainqueur == 0 { return self.perdre_la_terre(l, "fief_chasse", c.evt); }
        let t = self.dire("emeute_matee", Scene { a: Some(q), l: Some(l), ..Default::default() });
        self.evts[c.evt].texte.push_str(&format!(" {t}"));
        let Some(p) = p.filter(|&p| self.vivant(p)) else { return };
        self.reputer(p, Renom::Cruel, 30, c.evt);
        for x in c.camps[0].clone() { self.retenir(x, p, -40, c.evt, format!("la répression {}", dl(l))); }
    }

    // ---------- Prendre ----------

    /// p marche sur le village où il se trouve. Les mécontents le suivent ; la maison défend son bien.
    pub(crate) fn marcher_sur(&mut self, p: Pid, l: Lid, siens: &[Pid]) -> Option<Champ> {
        let (m, colere) = (self.lieux[l].proprietaire, self.lieux[l].colere);
        let d = self.decideur(m)?;
        let seigneur = self.lieux[l].maitre();
        let gardes = self.lieux[l].tenure.as_ref().map_or(vec![], |t| t.gardes.clone());
        let valide = |q: Pid| (18..60).contains(&self.age(q)) && self.disponible(q) && !siens.contains(&q);
        let d_ici: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| valide(q)).collect();
        let x = |q: Pid| &self.personnes[q];
        let mut defense: Vec<Pid> = d_ici.iter().copied().filter(|&q| gardes.contains(&q) || seigneur == Some(q) || x(q).maison == Some(m) || x(q).metier == Metier::Chevalier || x(q).serment.is_some_and(|s| s.0 == m)).take(10).collect();
        let suivent: Vec<Pid> = d_ici.into_iter().filter(|&q| !defense.contains(&q) && x(q).maison.is_none() && x(q).traits.courage > 45 && self.opinion(q, p) + colere / 2 > 28).take(8).collect();
        let sauf: Vec<Pid> = siens.iter().chain(&suivent).chain(&defense).copied().collect();
        let manque = (5 + siens.len() / 2).saturating_sub(defense.len());
        defense.extend(self.lever(&[m], manque, &sauf));
        if defense.len() < 3 { return None; }
        let causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 60).into_iter().chain(self.pire_contre(p, d).map(|s| s.evt)).collect();
        let t = self.dire("marche_sur", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m)), ("n", (siens.len() + suivent.len()).to_string())], ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p), (Role::Evoque, d)];
        acteurs.extend(siens.iter().filter(|&&q| q != p).chain(&suivent).map(|&q| (Role::Acteur, q)));
        let e = self.evt(Genre::Bataille, l, 46, format!("{} marche sur {}", tp(p), tl(l)), t, &acteurs, &causes);
        self.lier_maison(e, m);
        if self.personnes[p].serment.is_some_and(|s| s.0 == m) { self.personnes[p].serment = None; self.reputer(p, Renom::Parjure, 45, e); }
        self.retenir(d, p, -50, e, format!("une attaque {}", al(l)));
        Some(Champ { motif: Motif::Prise(p), evt: e, lieu: l, maisons: [m, m], camps: [suivent, defense], mien: 0 })
    }

    pub(super) fn finir_la_prise(&mut self, c: &Champ, p: Pid, vainqueur: usize) {
        let l = c.lieu;
        if vainqueur == 0 && self.vivant(p) {
            if self.lieux[l].tenure.is_some() { self.perdre_la_terre(l, "fief_chasse", c.evt); }
            self.lieux[l].colere /= 2;
            self.infeoder(p, l, Titre::Pris, vec![c.evt]);
            return self.reputer(p, Renom::Brave, 30, c.evt);
        }
        let t = self.dire("prise_ratee", Scene { l: Some(l), mots: &[("m", tm(c.maisons[1]))], ..Default::default() });
        self.evts[c.evt].texte.push_str(&format!(" {t}"));
        if self.vivant(p) { self.mettre_a_prix(p, c.evt, 40); }
    }

    // ---------- La justice d'un village ----------

    fn se_quereller(&mut self, l: Lid) {
        let p = self.ten(l).maitre;
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].maison.is_none()).collect();
        let Some(a) = self.tirer(&v) else { return };
        let Some(b) = v.into_iter().filter(|&q| q != a && self.proche(q, a) < 2).min_by_key(|&q| (self.opinion(q, a) + self.opinion(a, q), q)) else { return };
        let quoi = *self.alea.choix(QUERELLES);
        let droit = self.personnes[a].traits.honneur + self.alea.i32(-25, 25) >= self.personnes[b].traits.honneur;
        let t = self.dire("litige", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("quoi", quoi.into())] });
        let evt = self.evt(Genre::Proces, l, 14, format!("{} et {} devant leur seigneur", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b), (Role::Evoque, p)], &[self.ten(l).origine]);
        self.litiges.push(Litige { lieu: l, entre: (a, b), quoi, droit, evt, depuis: self.date });
    }

    /// Le seigneur tranche : `pour` le premier, le second, ou coupe en deux. `epices` : ce que le gagnant lui glisse.
    pub(crate) fn trancher_le_litige(&mut self, l: Lid, pour: Option<bool>, epices: i64) {
        let Some(k) = self.litiges.iter().position(|x| x.lieu == l) else { return };
        let x = self.litiges.remove(k);
        let ((a, b), p) = (x.entre, self.ten(l).maitre);
        let (g, d) = if pour == Some(false) { (b, a) } else { (a, b) };
        let juste = pour == Some(x.droit);
        let cle = match pour { None => "litige_coupe", Some(_) if juste => "litige_juste", _ => "litige_inique" };
        let t = self.dire(cle, Scene { a: Some(g), b: Some(d), l: Some(l), mots: &[("quoi", x.quoi.into()), ("s", tp(p))] });
        let titre = if pour.is_none() { format!("{} coupe la poire en deux", tp(p)) } else { format!("{} donne raison à {}", tp(p), tp(g)) };
        let e = self.evt(Genre::Proces, l, 14, titre, t, &[(Role::Acteur, p), (Role::Evoque, g), (Role::Evoque, d)], &[x.evt]);
        self.payer(Bourse::Personne(g), Bourse::Personne(p), epices);
        let motif = || format!("un jugement {}", al(l));
        if pour.is_none() { for q in [a, b] { self.retenir(q, p, -8, e, motif()); } } else {
            self.retenir(g, p, 26, e, motif());
            self.retenir(d, p, if juste { -14 } else { -36 }, e, motif());
            self.retenir(d, g, -22, e, x.quoi.into());
        }
        let c = &mut self.lieux[l].colere;
        *c = (*c + if juste { -10 } else if pour.is_none() { -3 } else { 8 }).max(0);
        if juste { self.reputer(p, Renom::Juste, 14, e); }
    }

    /// Le joueur n'a jamais répondu : ils ont réglé cela à leur façon.
    fn oublier_le_litige(&mut self, l: Lid) {
        let Some(k) = self.litiges.iter().position(|x| x.lieu == l) else { return };
        let x = self.litiges.remove(k);
        let ((a, b), p) = (x.entre, self.ten(l).maitre);
        if !self.vivant(a) || !self.vivant(b) { return; }
        let t = self.dire("litige_oublie", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("quoi", x.quoi.into())] });
        let e = self.evt(Genre::Rivalite, l, 14, format!("{} et {} se passent de juge", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b), (Role::Evoque, p)], &[x.evt]);
        self.retenir(a, b, -30, e, x.quoi.into());
        self.retenir(b, a, -30, e, x.quoi.into());
        for q in [a, b] { self.retenir(q, p, -14, e, "une porte restée fermée".into()); }
        self.lieux[l].colere += 10;
    }

    /// Le seigneur d'ici, s'il a le droit de juger l'accusé.
    pub(super) fn juge_du_village(&self, l: Lid, accuse: Pid, plaignant: Pid) -> Option<Pid> {
        self.lieux[l].fief().map(|t| t.maitre).filter(|&j| self.vivant(j) && self.adulte(j) && self.captif(j).is_none() && j != accuse && j != plaignant)
    }

    /// Le joueur rend sa sentence, chez lui.
    pub(crate) fn juger_chez_soi(&mut self, accuse: Pid, v: Verdict) {
        let Some(k) = self.audiences.iter().position(|a| a.accuse == accuse) else { return };
        let a = self.audiences.remove(k);
        let Some(j) = self.juge_de(&a) else { return };
        let causes = [a.evt].into_iter().chain(a.appuis.iter().map(|x| x.1)).collect();
        self.rendre_la_sentence(&a, j, v, causes);
        self.regler_successions();
    }

    /// Le joueur devait juger, et n'est pas venu.
    pub(super) fn siege_vide(&mut self, a: &Audience, j: Pid) {
        let t = self.dire("siege_vide", Scene { a: Some(a.accuse), b: Some(j), l: Some(a.lieu), ..Default::default() });
        let e = self.evt(Genre::Proces, a.lieu, 20, format!("Personne ne juge {}", tp(a.accuse)), t, &[(Role::Evoque, a.accuse), (Role::Evoque, a.plaignant), (Role::Evoque, j)], &[a.evt]);
        self.retenir(a.plaignant, j, -30, e, "un procès qui n'a pas eu lieu".into());
        self.lieux[a.lieu].colere += 10;
    }

    // ---------- Quand personne ne joue ----------

    /// Chaque année, une maison récompense, ou vend ce qu'elle ne peut plus payer.
    pub(super) fn donner_des_terres(&mut self) {
        // Deux fois plus de monde, et toujours autant de villages : on attend son tour plus longtemps.
        let aisance = self.aisance().max(1) as i32;
        let envie = |n: i32| (n * 100 / aisance).max(1);
        for m in 0..self.maisons.len() {
            self.des("donner_des_terres", m as u64);
            let Some(l) = self.terre_a_ceder(m) else { continue };
            let d = self.decideur(m).unwrap();
            if self.joue(d) { continue; }
            let libres: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none() && self.suzerain(p) == m && self.age(p) < 60 && self.lieux.iter().all(|x| x.maitre() != Some(p))
                && self.maisonnee(p).iter().all(|&x| self.disponible(x) || !self.adulte(x) && !self.joue(x))).collect();
            let fidele = libres.iter().copied().filter(|&p| (self.personnes[p].metier == Metier::Chevalier || self.personnes[p].serment.is_some_and(|s| s.0 == m)) && self.opinion(d, p) >= 15).max_by_key(|&p| (self.opinion(d, p), p));
            if let Some(p) = fidele {
                if self.alea.pct(envie(12)) { let causes = self.pire_ou_meilleur(d, p); self.infeoder(p, l, Titre::Recu, causes); continue; }
            }
            let prix = self.prix_d_une_terre(l);
            if !self.vendrait(m) { continue; }
            let riche = libres.into_iter().filter(|&p| self.personnes[p].or() >= prix && self.personnes[p].traits.ambition > 40).max_by_key(|&p| (self.personnes[p].or(), p));
            if let Some(p) = riche { if self.alea.pct(envie(35)) { self.payer(Bourse::Personne(p), Bourse::Maison(m), prix); self.infeoder(p, l, Titre::Achete, vec![]); } }
        }
    }
    /// Ce qui fait que d estime p.
    fn pire_ou_meilleur(&self, d: Pid, p: Pid) -> Vec<Eid> {
        self.personnes[d].souvenirs.iter().filter(|s| s.cible == p && s.poids > 0).max_by_key(|s| (self.poids_actuel(s), s.evt)).map(|s| s.evt).into_iter().collect()
    }

    pub(super) fn vie_des_fiefs(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("vie_des_fiefs", l as u64);
            if self.lieux[l].fief().is_none() { continue; }
            if !self.vivant(self.ten(l).maitre) { self.heriter_du_fief(l); if self.lieux[l].tenure.is_none() { continue; } }
            self.tenir_tete(l);
            if self.lieux[l].tenure.is_none() { continue; }
            let p = self.ten(l).maitre;
            // Il vient de tomber sur ses murs : l'héritier jugera le mois prochain.
            if !self.vivant(p) { continue; }
            if let Some(x) = self.litiges.iter().find(|x| x.lieu == l).copied() {
                let (a, b) = x.entre;
                if !self.vivant(a) || !self.vivant(b) { self.litiges.retain(|x| x.lieu != l); }
                else if self.joue(p) { if self.date - x.depuis >= 3 { self.oublier_le_litige(l); } }
                else if self.date > x.depuis {
                    let t = self.personnes[p].traits;
                    let or = |q: Pid| self.personnes[q].or();
                    // L'or parle à ceux qui l'écoutent.
                    if t.avidite > t.honneur && or(a).max(or(b)) >= 6 && self.alea.pct(70) { self.trancher_le_litige(l, Some(self.personnes[a].or() >= self.personnes[b].or()), 4); }
                    else { let vu = self.alea.pct(50 + t.honneur / 3 + t.ruse / 6); let moitie = self.alea.pct(15); self.trancher_le_litige(l, if moitie { None } else { Some(x.droit == vu) }, 0); }
                }
            } else if self.alea.pct(if self.joue(p) { 14 } else { 3 }) { self.se_quereller(l); }
            if !self.joue(p) && self.captif(p).is_none() { self.gouverner(l); }
        }
    }

    /// Un seigneur qui n'est pas le joueur : ses gardes, son impôt, et l'envie de ne plus rien devoir.
    fn gouverner(&mut self, l: Lid) {
        let x = self.ten(l).clone();
        let (p, t, colere) = (x.maitre, self.personnes[x.maitre].traits, self.lieux[l].colere);
        if x.gardes.len() < 1 + self.par_lieu[l].len() / 10 && self.personnes[p].or() > 10 && self.alea.pct(if x.insoumis.is_some() { 35 } else { 8 }) { self.poster_un_garde(l, p); }
        if colere > 60 && x.taille > LEGERE && (t.avidite < 55 || t.courage < 45) && self.alea.pct(20) { self.fixer_la_taille(l, LEGERE); }
        else if colere < 5 && x.taille < JUSTE && t.avidite > 40 && self.alea.pct(2) { self.fixer_la_taille(l, 10 + t.avidite / 5); }
        if x.repousses >= 2 || x.emeute { return; }
        let m = self.lieux[l].proprietaire;
        if x.insoumis.is_none() {
            let humeur = t.courage / 4 + t.ambition / 5 - self.decideur(m).map_or(0, |d| self.opinion(p, d)) / 2;
            if !x.gardes.is_empty() && t.courage > 52 && humeur > 28 && self.alea.sur10k(12 * (humeur - 28).min(25)) { self.refuser_l_impot(l); }
        } else if x.menace.is_some() && t.courage < 68 && self.personnes[p].or() >= 25 && self.alea.pct(30) {
            self.payer(Bourse::Personne(p), Bourse::Maison(m), 25);
            self.se_soumettre(l);
        }
    }

    /// Le plus vigoureux de ceux qui veulent bien.
    pub(super) fn poster_un_garde(&mut self, l: Lid, p: Pid) {
        let v = self.par_lieu[l].iter().copied()
            .filter(|&q| q != p && self.disponible(q) && self.age(q) < 55 && !self.est_garde(q) && self.personnes[q].maison.is_none() && self.personnes[q].traits.courage > 48 && self.opinion(q, p) > -10)
            .max_by_key(|&q| (self.vigueur(q), q));
        self.ten_mut(l).gardes.extend(v);
    }
}
