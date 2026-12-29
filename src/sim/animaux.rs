//! Les chevaux et les chiens : chacun a un nom, un maître, un âge et une fin. Ce sont les mêmes que la bulle montre.

use super::*;

/// Ce que demande un maquignon, et ce que vaut un chien dressé.
pub(crate) const CHEVAL: i64 = 45;
pub(crate) const CHIEN: i64 = 6;
/// L'âge où une bête peut mourir de vieillesse, en mois.
const VIEUX: [Date; 2] = [18 * 12, 10 * 12];
const CHEVAUX: &[&str] = &["Bayard", "Grisart", "Morel", "Vaillant", "Tempête", "Passavant", "Ferrant", "Blanchart", "Broiefort", "Gringalet", "Liart", "Tencendur", "Carbon", "Fauvel", "Brumaire", "Rouan", "Marchegai", "Sorel"];
const CHIENS: &[&str] = &["Miraut", "Brifaut", "Clabaud", "Rustaud", "Tayaut", "Finaud", "Mordant", "Ronflot", "Grognard", "Loup", "Cendre", "Husdent", "Ravageur", "Tison", "Galopin", "Pataud", "Rase-Motte", "Tranche-Os"];

impl Betail {
    pub fn nom(self) -> &'static str { match self { Betail::Cheval => "cheval", Betail::Chien => "chien" } }
    pub(crate) fn prix(self) -> i64 { match self { Betail::Cheval => CHEVAL, Betail::Chien => CHIEN } }
}

impl Monde {
    /// Les bêtes meurent, changent de maître, et l'on en prend d'autres.
    pub(super) fn vie_des_animaux(&mut self) {
        for a in 0..self.animaux.len() {
            let Animal { espece, maitre, ne, mort, .. } = self.animaux[a];
            let (None, Some(p)) = (mort, maitre) else { continue };
            if !self.vivant(p) { self.laisser_au_suivant(a, p); continue; }
            let trop = self.date - ne - VIEUX[espece as usize];
            if trop > 0 && self.alea.sur10k(150 + trop * 12) {
                let l = self.personnes[p].lieu;
                self.perdre_la_bete(a, None, l, "bete_vieille", &[]);
            }
        }
        for p in self.vivants.clone() {
            self.des_de("vie_des_animaux", p);
            let chevalier = self.personnes[p].maison.is_some() || self.personnes[p].metier == Metier::Chevalier || self.personnes[p].or() >= 50;
            let espece = if chevalier && self.alea.pct(65) { Betail::Cheval } else { Betail::Chien };
            let chance = if espece == Betail::Cheval { 110 } else if chevalier || self.personnes[p].jet != Jet::Rien { 50 } else { 16 };
            if !self.alea.sur10k(chance) || !self.disponible(p) || self.age(p) > 65 || self.bete_de(p, espece).is_some() { continue; }
            let bourse = match self.personnes[p].maison { Some(m) if self.personnes[p].or() < espece.prix() + 5 && self.maisons[m].or() > 4 * CHEVAL => Bourse::Maison(m), _ => Bourse::Personne(p) };
            if self.solde(bourse) < espece.prix() + 2 { continue; }
            self.payer(bourse, Bourse::Lieu(self.personnes[p].lieu), espece.prix());
            self.adopter(p, espece);
        }
        self.voler_un_cheval();
    }

    /// p a déjà payé. La bête est jeune, et reçoit son nom.
    pub(crate) fn adopter(&mut self, p: Pid, espece: Betail) -> usize {
        let l = self.personnes[p].lieu;
        let noms = match espece { Betail::Cheval => CHEVAUX, Betail::Chien => CHIENS };
        let nom = (*self.alea.choix(noms)).to_string();
        let (age, robe) = match espece { Betail::Cheval => (self.alea.i32(36, 84), self.alea.i32(0, 4)), Betail::Chien => (self.alea.i32(8, 30), self.alea.i32(0, 4)) };
        let t = self.dire(if espece == Betail::Cheval { "cheval_achete" } else { "chien_adopte" }, Scene { a: Some(p), l: Some(l), mots: &[("x", nom.clone())], ..Default::default() });
        let e = self.evt(Genre::Animal, l, 5, format!("{} a un {}, {nom}", tp(p), espece.nom()), t, &[(Role::Acteur, p)], &[]);
        self.animaux.push(Animal { espece, nom, robe: robe as u8, ne: self.date - age, maitre: Some(p), acquis: e, mort: None });
        self.animaux.len() - 1
    }

    /// La bête a meurt. `par` : qui l'a tuée, et le maître ne l'oubliera pas.
    pub(crate) fn perdre_la_bete(&mut self, a: usize, par: Option<Pid>, l: Lid, cle: &'static str, causes: &[Eid]) -> Eid {
        let Animal { espece, nom, maitre, acquis, .. } = self.animaux[a].clone();
        let p = maitre.unwrap();
        let t = self.dire(cle, Scene { a: Some(p), b: par, l: Some(l), mots: &[("x", nom.clone())] });
        let mut c = vec![acquis];
        c.extend(causes.iter().copied().filter(|&e| e != acquis));
        let titre = match par { Some(k) => format!("{} tue {nom}, le {} {}", tp(k), espece.nom(), dp(p)), None => format!("Mort de {nom}, le {} {}", espece.nom(), dp(p)) };
        let acteurs: Vec<(Role, Pid)> = std::iter::once((Role::Evoque, p)).chain(par.map(|k| (if self.vivant(k) { Role::Acteur } else { Role::Evoque }, k))).collect();
        let e = self.evt(Genre::Animal, l, if par.is_some() { 12 } else { 6 }, titre, t, &acteurs, &c);
        self.animaux[a].mort = Some((self.date, e));
        if let Some(k) = par { self.retenir(p, k, -26 - self.personnes[p].traits.compassion / 5, e, format!("{nom}, un {} qu'on aimait", espece.nom())); }
        e
    }

    /// Le maître est mort. Un proche garde la bête ; un chien, parfois, garde la tombe.
    fn laisser_au_suivant(&mut self, a: usize, p: Pid) {
        let Animal { espece, nom, acquis, .. } = self.animaux[a].clone();
        let (l, fin) = (self.personnes[p].lieu, self.personnes[p].evt_mort.unwrap_or(acquis));
        let causes = if fin == acquis { vec![acquis] } else { vec![acquis, fin] };
        if espece == Betail::Chien && self.alea.pct(22) { self.perdre_la_bete(a, None, l, "chien_tombe", &causes); return; }
        let q = self.parente(p).into_iter().filter(|&q| self.adulte(q) && self.vivant(q) && !self.a_l_ecart(q) && self.proche(q, p) >= 2 && self.bete_de(q, espece).is_none())
            .max_by_key(|&q| (self.proche(q, p), self.opinion(q, p), std::cmp::Reverse(q)));
        let Some(q) = q else { self.animaux[a].maitre = None; return };
        let t = self.dire("bete_heritee", Scene { a: Some(q), b: Some(p), l: Some(self.personnes[q].lieu), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Animal, self.personnes[q].lieu, 5, format!("{} garde {nom}, le {} {}", tp(q), espece.nom(), dp(p)), t, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
        (self.animaux[a].maitre, self.animaux[a].acquis) = (Some(q), e);
    }

    /// Un cheval vaut plus qu'une bourse, et il court.
    fn voler_un_cheval(&mut self) {
        for a in 0..self.animaux.len() {
            let Animal { espece: Betail::Cheval, maitre: Some(q), mort: None, .. } = self.animaux[a] else { continue };
            if !self.alea.sur10k(16) || !self.disponible(q) { continue; }
            let l = self.personnes[q].lieu;
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != q && self.disponible(p) && self.personnes[p].maison.is_none() && self.personnes[p].traits.honneur < 45 && self.personnes[p].traits.ruse > 45
                && self.proche(p, q) < 2 && self.bete_de(p, Betail::Cheval).is_none()).collect();
            let Some(p) = self.tirer(&v) else { continue };
            // Un chien dans la cour, et l'on repart à pied.
            if let Some(c) = self.bete_de(q, Betail::Chien).filter(|_| self.alea.pct(50)) { self.donner_l_alarme(c, p, q, l); continue; }
            self.prendre_le_cheval(p, a, l, &[]);
        }
    }

    /// p emmène le cheval a, qui était à quelqu'un.
    pub(crate) fn prendre_le_cheval(&mut self, p: Pid, a: usize, l: Lid, causes: &[Eid]) -> Eid {
        let Animal { nom, maitre, acquis, .. } = self.animaux[a].clone();
        let q = maitre.unwrap();
        let mut c = vec![acquis];
        c.extend(causes.iter().copied().filter(|&e| e != acquis));
        let t = self.dire("cheval_vole", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Animal, l, 12, format!("{} vole {nom}, le cheval {}", tp(p), dp(q)), t, &[(Role::Acteur, p), (if self.vivant(q) { Role::Victime } else { Role::Evoque }, q)], &c);
        self.retenir(q, p, -42, e, format!("{nom}, un cheval volé"));
        if self.vivant(q) && self.bande_de(q).is_none() && self.prix_de_sa_tete(q) == 0 { self.mettre_a_prix(p, e, 8); }
        // Il en a déjà un : celui-ci se vendra au loin.
        self.animaux[a].maitre = if self.bete_de(p, Betail::Cheval).is_some() { None } else { Some(p) };
        self.animaux[a].acquis = e;
        e
    }

    /// Le chien c de q a senti p dans le noir.
    fn donner_l_alarme(&mut self, c: usize, p: Pid, q: Pid, l: Lid) {
        let (nom, acquis) = (self.animaux[c].nom.clone(), self.animaux[c].acquis);
        let t = self.dire("chien_alarme", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Animal, l, 8, format!("{nom} fait fuir {}", tp(p)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[acquis]);
        self.retenir(q, p, -25, e, "une ombre près de l'écurie".into());
    }

    /// Le chien de c a-t-il de quoi gêner celui qui vient la nuit ? Ce qu'il retire à ses chances.
    pub(crate) fn chien_de_garde(&self, c: Pid) -> i32 { if self.bete_de(c, Betail::Chien).is_some() { 14 } else { 0 } }

    /// v allait tomber sous les coups de k : le cheval prend le fer à sa place.
    pub(super) fn sauver_par_son_cheval(&mut self, v: Pid, l: Lid, e: Eid) -> bool {
        let Some(a) = self.bete_de(v, Betail::Cheval) else { return false };
        if !self.alea.pct(28) { return false; }
        self.perdre_la_bete(a, None, l, "cheval_bataille", &[e]);
        true
    }

    /// Des brigands barrent la route, et v pique des deux.
    pub(super) fn semer_au_galop(&mut self, v: Pid, e: Eid) -> bool {
        let Some(a) = self.bete_de(v, Betail::Cheval) else { return false };
        if !self.alea.pct(70) { return false; }
        let (nom, acquis) = (self.animaux[a].nom.clone(), self.animaux[a].acquis);
        let t = self.dire("cheval_fuite", Scene { a: Some(v), mots: &[("x", nom)], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        if acquis < e && !self.evts[e].causes.contains(&acquis) { self.evts[e].causes.push(acquis); }
        true
    }

    /// Le chien qui peut mener k, ou les siens, à celui qui a tué v : le sien, ou celui du mort.
    pub(crate) fn chien_sur_la_piste(&self, k: Pid, m: &Mystere) -> Option<usize> {
        if m.accident || m.brouille || !self.vivant(m.tueur) || self.personnes[m.tueur].lieu != self.personnes[k].lieu { return None; }
        self.bete_de(k, Betail::Chien).or_else(|| self.animaux.iter().position(|a| a.espece == Betail::Chien && a.maitre == Some(m.victime) && a.mort.is_none()))
    }

    /// Le chien c mène k droit au tueur. k sait, désormais.
    pub(crate) fn remonter_la_piste(&mut self, k: Pid, c: usize, m: &Mystere) -> Eid {
        let (l, nom, acquis) = (self.personnes[k].lieu, self.animaux[c].nom.clone(), self.animaux[c].acquis);
        let t = self.dire("chien_piste", Scene { a: Some(k), b: Some(m.tueur), l: Some(l), mots: &[("x", nom.clone()), ("v", tp(m.victime)), ("dv", dp(m.victime))] });
        let causes = if acquis == m.evt { vec![m.evt] } else { vec![m.evt, acquis] };
        let e = self.evt(Genre::Revelation, l, 26 + self.rang(m.victime) * 5, format!("{nom} mène {} au meurtrier {}", tp(k), dp(m.victime)), t, &[(Role::Acteur, k), (Role::Evoque, m.tueur), (Role::Evoque, m.victime)], &causes);
        self.apprendre_la_verite(k, m.tueur, m.victime, e);
        e
    }

    /// Tout ce qu'on en sait, en une phrase.
    pub fn histoire_d_animal(&self, a: usize) -> String {
        let q = &self.animaux[a];
        let ans = (q.mort.map_or(self.date, |m| m.0) - q.ne) / 12;
        format!("{}, un {} {}, {}", q.nom, q.espece.nom(), q.robe(), if ans < 2 { "tout jeune".into() } else { format!("{ans} ans") })
    }
}

impl Animal {
    pub fn robe(&self) -> &'static str {
        match self.espece { Betail::Cheval => ["bai", "noir", "gris", "alezan", "blanc"][self.robe as usize], Betail::Chien => ["brun", "noir", "gris", "roux", "blanc"][self.robe as usize] }
    }
}
