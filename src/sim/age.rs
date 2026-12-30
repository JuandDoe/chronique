//! Vieillir : le corps qui cède, les cicatrices qui restent, et ceux à qui l'on passe la main avant qu'elle ne tremble. Le joueur en parle dans `bulle/age.rs`.

use super::*;

/// L'âge où un habitant commence à penser à la suite.
const MUR: i32 = 45;
/// Ce qu'il faut savoir pour avoir quelque chose à transmettre.
pub(crate) const ACQUIS: i32 = 52;
/// En dessous de cet écart, l'élève n'a plus rien à apprendre.
const EGAL: i32 = 5;

impl Monde {
    // ---------- Le corps ----------

    /// Les années que porte ce corps : les siennes, celles que la magie a prises, et deux par cicatrice.
    pub fn poids_des_ans(&self, p: Pid) -> i32 {
        let q = &self.personnes[p];
        self.age(p) + q.usure + 2 * q.balafres.iter().filter(|&&b| b).count() as i32
    }
    /// Ce que l'âge retire aux bras et aux jambes, sur cent : rien avant trente ans, un peu ensuite, beaucoup après cinquante-cinq.
    pub fn declin(&self, p: Pid) -> i32 { let a = self.poids_des_ans(p); ((a - 30).max(0) / 3 + (a - 55).max(0)).min(45) }
    /// Ce que la main qui tremble retire à un ouvrage fin. Chacun a son heure.
    pub fn tremblement(&self, p: Pid) -> i32 { ((self.poids_des_ans(p) - 56 - (p % 9) as i32) * 2).clamp(0, 40) }

    /// p portera la marque de l'événement e : au visage, ou en travers du torse.
    pub(crate) fn marquer(&mut self, p: Pid, k: usize, e: Eid) {
        if std::mem::replace(&mut self.personnes[p].balafres[k], true) { return; }
        let t = self.dire(["balafre", "cicatrice"][k], Scene { a: Some(p), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
    }

    // ---------- Les élèves ----------

    pub fn niveau(&self, p: Pid, m: Matiere) -> i32 { match m { Matiere::Armes => self.personnes[p].traits.armes, Matiere::Main(s) => self.su(p, s) } }
    /// Ce que p sait de mieux, si cela vaut d'être appris.
    pub fn a_transmettre(&self, p: Pid) -> Option<Matiere> {
        let armes = !matches!(self.personnes[p].metier, Metier::Pretre);
        [Matiere::Armes, Matiere::Main(Savoir::Forge), Matiere::Main(Savoir::Soins), Matiere::Main(Savoir::Tir)].into_iter()
            .filter(|&m| (m != Matiere::Armes || armes) && self.niveau(p, m) >= ACQUIS).max_by_key(|&m| self.niveau(p, m))
    }
    /// L'enseignement en cours où p tient l'un des deux rôles.
    pub fn ecole_de(&self, p: Pid) -> Option<usize> { self.ecoles.iter().position(|k| k.fin.is_none() && (k.maitre == p || k.eleve == p)) }
    /// Celui à qui p a le plus récemment appris quelque chose, s'ils ne se sont pas fâchés.
    pub fn eleve_de(&self, p: Pid) -> Option<Pid> { self.ecoles.iter().rev().find(|k| k.maitre == p && !k.fache && self.vivant(k.eleve)).map(|k| k.eleve) }
    pub fn maitre_de(&self, p: Pid) -> Option<Pid> { self.ecoles.iter().rev().find(|k| k.eleve == p && !k.fache).map(|k| k.maitre) }

    /// a prend b pour élève.
    pub(crate) fn prendre_un_eleve(&mut self, a: Pid, b: Pid, quoi: Matiere) -> Eid {
        let l = self.personnes[a].lieu;
        let mots = [("quoi", quoi.nom().to_string())];
        let t = self.dire(if quoi == Matiere::Armes { "eleve_armes" } else { "eleve_main" }, Scene { a: Some(a), b: Some(b), l: Some(l), mots: &mots });
        let e = self.evt(Genre::Age, l, 9 + self.rang(a) * 3, format!("{} prend {} pour élève", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[]);
        self.ecoles.push(Ecole { maitre: a, eleve: b, quoi, depuis: self.date, evt: e, fin: None, fache: false });
        if let Matiere::Main(s) = quoi {
            let metier = match s { Savoir::Forge => Metier::Artisan, Savoir::Soins => Metier::Pretre, _ => self.personnes[b].metier };
            if s == Savoir::Tir && self.personnes[b].jet == Jet::Rien { self.personnes[b].jet = Jet::Arc; }
            // Le métier vient avec les années, pas avec le tablier.
            if !self.joue(b) && metier != self.personnes[b].metier { self.personnes[b].metier = metier; self.personnes[b].savoirs[s as usize] -= 3500; }
        }
        self.retenir(b, a, 25, e, "ce qu'il faut savoir".into());
        self.retenir(a, b, 15, e, "quelqu'un à qui parler du métier".into());
        e
    }

    /// Un mois, ou une journée entière, auprès du maître de l'école k. `effort` : dix pour un mois ordinaire.
    pub(crate) fn enseigner_a(&mut self, k: usize, effort: i32) {
        let (a, b, quoi) = (self.ecoles[k].maitre, self.ecoles[k].eleve, self.ecoles[k].quoi);
        let ecart = self.niveau(a, quoi) - self.niveau(b, quoi);
        if ecart > 0 {
            match quoi {
                Matiere::Armes => if self.alea.pct((ecart * effort / 12).clamp(8, 90)) { self.personnes[b].traits.armes += 1 + ecart / 25; },
                Matiere::Main(s) => self.personnes[b].savoirs[s as usize] += (30 + ecart * 3) * effort / 10,
            }
        }
        if self.niveau(a, quoi) - self.niveau(b, quoi) <= EGAL { self.finir_d_apprendre(k); }
    }

    /// Le maître n'a plus rien à montrer. S'il a une lame et que la main lui tremble, il sait à qui la donner.
    fn finir_d_apprendre(&mut self, k: usize) {
        let (a, b, quoi, evt) = (self.ecoles[k].maitre, self.ecoles[k].eleve, self.ecoles[k].quoi, self.ecoles[k].evt);
        self.ecoles[k].fin = Some(self.date);
        let l = self.personnes[b].lieu;
        let t = self.dire("eleve_egal", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("quoi", quoi.nom().to_string())] });
        let e = self.evt(Genre::Age, l, 13 + self.rang(a) * 3, format!("{} n'a plus rien à apprendre {}", tp(b), dp(a)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[evt]);
        self.retenir(b, a, 25, e, "tout ce qu'il y avait à savoir".into());
        if quoi == Matiere::Armes && !self.joue(a) && self.declin(a) >= 12 { self.donner_sa_lame(a, b, e); }
    }

    /// Une lame passe de la main de a à celle de b, de leur vivant.
    pub(crate) fn donner_sa_lame(&mut self, a: Pid, b: Pid, cause: Eid) -> Option<Eid> {
        let r = self.relique_de(a, Chose::Lame).filter(|_| self.relique_de(b, Chose::Lame).is_none())?;
        let (l, nom) = (self.personnes[a].lieu, self.nom_de_relique(r));
        let t = self.dire("lame_transmise", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 24, format!("{} donne {nom} à {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &[cause]);
        self.reliques[r].main = Some(b);
        self.reliques[r].passe.push((b, e));
        self.retenir(b, a, 40, e, format!("{nom}, reçue de sa main"));
        Some(e)
    }

    pub(super) fn vie_des_vieux(&mut self) {
        for k in 0..self.ecoles.len() {
            let (a, b, evt) = (self.ecoles[k].maitre, self.ecoles[k].eleve, self.ecoles[k].evt);
            if self.ecoles[k].fin.is_some() { continue; }
            if !self.vivant(b) { self.ecoles[k].fin = Some(self.date); continue; }
            if self.opinion(b, a) < -8 && !self.joue(b) { self.claquer_la_porte(k, a, b, evt); continue; }
            if self.personnes[a].lieu == self.personnes[b].lieu && !self.a_l_ecart(a) && !self.a_l_ecart(b) { self.enseigner_a(k, 10); }
        }
        for a in self.vivants.clone() {
            self.des_de("vie_des_vieux", a);
            if self.age(a) < MUR || !self.disponible(a) { continue; }
            if self.date.rem_euclid(12) == 7 && (1..=2).contains(&self.tremblement(a)) { self.sentir_sa_main(a); }
            if self.ecole_de(a).is_none() && self.alea.sur10k(60) { self.chercher_un_eleve(a); }
        }
    }

    fn chercher_un_eleve(&mut self, a: Pid) {
        let Some(quoi) = self.a_transmettre(a) else { return };
        let v: Vec<Pid> = self.par_lieu[self.personnes[a].lieu].iter().copied().filter(|&b| b != a && self.peut_apprendre(a, b, quoi) && self.disponible(b)).collect();
        // Son enfant d'abord, puis celui qui le regarde déjà avec respect.
        let Some(b) = v.into_iter().max_by_key(|&b| (self.proche(a, b) == 3, self.opinion(a, b) + self.opinion(b, a), std::cmp::Reverse(b))) else { return };
        self.prendre_un_eleve(a, b, quoi);
    }
    /// b est en âge d'apprendre, il en a besoin, et personne ne lui apprend rien.
    pub(crate) fn peut_apprendre(&self, a: Pid, b: Pid, quoi: Matiere) -> bool {
        let x = &self.personnes[b];
        let libre = x.maison.is_none() && matches!(x.metier, Metier::Paysan) || quoi == Matiere::Armes && (x.maison.is_none() || x.maison == self.personnes[a].maison);
        (18..30).contains(&self.age(b)) && self.age(a) >= self.age(b) + 5 && libre && self.ecole_de(b).is_none() && self.niveau(b, quoi) + 12 <= self.niveau(a, quoi) && self.opinion(b, a) >= 0 && (self.joue(a) || self.opinion(a, b) >= 0)
    }

    fn claquer_la_porte(&mut self, k: usize, a: Pid, b: Pid, evt: Eid) {
        (self.ecoles[k].fin, self.ecoles[k].fache) = (Some(self.date), true);
        let l = self.personnes[b].lieu;
        let mut causes = vec![evt];
        if let Some(s) = self.pire_contre(b, a) { if s.evt != evt { causes.push(s.evt); } }
        let t = self.dire("eleve_parti", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Age, l, 12, format!("{} quitte son maître, {}", tp(b), tp(a)), t, &[(Role::Acteur, b), (Role::Acteur, a)], &causes);
        if !self.joue(a) { self.retenir(a, b, -20, e, "des années perdues à enseigner".into()); }
    }

    /// L'année où la main se met à trembler. On n'en parle que pour ceux qui vivaient d'elle.
    fn sentir_sa_main(&mut self, a: Pid) {
        let forge = self.su(a, Savoir::Forge) >= 85;
        if self.alea.pct(50) || !forge && self.su(a, Savoir::Soins) < 85 && self.su(a, Savoir::Tir) < 60 && self.personnes[a].traits.armes < 82 { return; }
        let l = self.personnes[a].lieu;
        let t = self.dire(if forge { "tremble_forge" } else { "tremble" }, Scene { a: Some(a), l: Some(l), ..Default::default() });
        self.evt(Genre::Age, l, 8 + self.rang(a) * 4, format!("La main {} se met à trembler", dp(a)), t, &[(Role::Acteur, a)], &[]);
    }

    /// Le maître p est mort de l'événement e : l'élève continue, et n'oublie pas qui l'a tué.
    pub(super) fn reprendre_le_flambeau(&mut self, p: Pid, e: Eid) {
        let Some(k) = self.ecole_de(p).filter(|&k| self.ecoles[k].maitre == p) else { return };
        let (b, evt) = (self.ecoles[k].eleve, self.ecoles[k].evt);
        self.ecoles[k].fin = Some(self.date);
        if !self.vivant(b) { return; }
        let l = self.personnes[b].lieu;
        let public = matches!(self.evts[e].genre, Genre::Duel) || self.evts[e].genre == Genre::Meurtre && self.evts[e].acteurs.iter().any(|x| x.0 == Role::Temoin);
        let tueur = self.evts[e].acteurs.iter().find(|x| x.0 == Role::Acteur && x.1 != p && x.1 != b).map(|x| x.1).filter(|&x| public && self.vivant(x));
        let t = self.dire(if tueur.is_some() { "maitre_tue" } else { "maitre_mort" }, Scene { a: Some(p), b: Some(b), l: Some(l), mots: &[("x", tueur.map_or(String::new(), tp))] });
        let e = self.evt(Genre::Age, l, 11 + self.rang(p) * 3, format!("{} perd son maître", tp(b)), t, &[(Role::Acteur, b), (Role::Evoque, p)], &[evt, e]);
        if let Some(x) = tueur { self.retenir(b, x, -58, e, format!("la mort {}, son maître", dp(p))); }
    }
}
