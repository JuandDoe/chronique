//! Tenir tête au seigneur : les gardes, le refus, l'assaut. Les coups eux-mêmes sont ceux d'une bataille.
//!
//! Repères : Refuser l'impôt, les gardes, l'assaut : une bataille sans guerre (`Champ.guerre` vide). Aussi : `src/sim/siege.rs`.

use super::*;
use crate::sim::{Champ, Motif};

type Choix2 = Choses;

impl Bulle {
    fn chez_moi(&self) -> Option<&Tenure> { self.w.lieux[self.lieu].tenure.as_ref().filter(|t| t.maitre == self.moi && self.route.is_none()) }
    /// Se bat-on en ce moment pour le hameau ?
    pub fn assiege(&self) -> bool { self.bataille.as_ref().is_some_and(|b| b.fini.is_none() && !matches!(b.champ.motif, Motif::Guerre(_))) }
    /// Le premier mois où l'on viendra en armes chez nous, ici ou ailleurs.
    pub(super) fn menace_du_seigneur(&self) -> Option<Date> { self.w.lieux.iter().filter_map(|l| l.tenure.as_ref().filter(|t| t.maitre == self.moi)?.menace.map(|m| m.0)).min() }

    // ---------- Avant ----------

    pub(super) fn etat_de_siege(&self) -> String {
        let Some(h) = self.chez_moi() else { return "La première cabane. Le reste est venu après.".into() };
        let m = self.w.nom_maison(self.w.lieux[self.lieu].proprietaire);
        let gardes = match h.gardes.len() { 0 => "Personne ne garde la route.".into(), 1 => "Un garde veille.".into(), n => format!("{n} gardes veillent.") };
        if h.repousses >= 2 { return format!("Ici, on ne paie plus personne. {gardes}"); }
        if h.menace.is_some() { return format!("Les {m} arrivent. {gardes}"); }
        if h.insoumis.is_some() { return format!("Les {m} attendent leur impôt. Ils n'attendront pas toujours. {gardes}"); }
        format!("Chaque automne, les {m} prennent leur part. {gardes}")
    }
    pub(super) fn choix_du_maitre(&self) -> Choix2 {
        let Some(h) = self.chez_moi() else { return vec![] };
        let m = self.w.nom_maison(self.w.lieux[self.lieu].proprietaire);
        if h.repousses >= 2 { return vec![]; }
        if h.insoumis.is_some() { vec![(format!("céder : payer aux {m} ce que tu leur dois"), 25, Offre::Soumettre)] } else { vec![(format!("ne plus payer l'impôt aux {m}"), 0, Offre::Refuser)] }
    }

    /// Confier la route à l'un des siens, ou le rendre aux champs.
    pub(super) fn poster(&self, q: Pid) -> Option<Choix2> {
        let (h, w) = (self.chez_moi()?, &self.w);
        let x = &w.personnes[q];
        if x.lieu != self.lieu || self.guide(q) || x.maison.is_some() || !(18..60).contains(&w.age(q)) || w.opinion(q, self.moi) <= -10 { return None; }
        let garde = h.gardes.contains(&q);
        Some(vec![(if garde { format!("rendre {} aux champs", x.prenom) } else { format!("confier la garde de la route à {} (trois pièces par an, sur la caisse)", x.prenom) }, 0, Offre::Poster(q, !garde))])
    }

    pub(super) fn commander(&mut self, o: Offre, prix: i64) {
        let l = self.lieu;
        match o {
            Offre::Poster(q, garde) => {
                let Some(h) = self.w.lieux[l].tenure.as_mut() else { return };
                h.gardes.retain(|&p| p != q);
                if garde { h.gardes.push(q); }
                if let (Some(i), Some((a, b))) = (self.indice(q), self.armer_un_garde(q)) { self.corps[i].arme = a; self.corps[i].harnois.au_moins(b); }
                self.parole = Some((q, if garde { "« Personne ne passera sans que je le voie. »" } else { "« Bon. Mes mains préfèrent la terre. »" }.into(), self.tic));
            }
            Offre::Refuser => { self.w.refuser_l_impot(l); self.noter("Le collecteur te regarde longtemps. « Vous êtes sûr ? » Puis il s'en va.".replace("sûr", if self.w.femme(self.moi) { "sûre" } else { "sûr" })); }
            Offre::Soumettre => {
                self.w.payer(Bourse::Lieu(l), Bourse::Maison(self.w.lieux[l].proprietaire), prix);
                self.w.se_soumettre(l);
                self.noter("L'or change de main. Personne ne sourit.".into());
            }
            _ => {}
        }
    }

    /// Ce que le hameau donne à ses gardes : une lame s'il a une forge, du cuir s'il a un atelier.
    pub(super) fn armer_un_garde(&self, p: Pid) -> Option<(Arme, Armure)> {
        if !self.w.est_garde(p) { return None; }
        let Some(h) = self.w.lieux[self.w.personnes[p].lieu].hameau.as_ref() else { return Some((Arme::Epee, Armure::Cuir)) };
        Some((if h.compte(Edifice::Forge) > 0 { Arme::Epee } else { Arme::Fourche }, if h.compte(Edifice::Atelier) > 0 { Armure::Cuir } else { Armure::Rien }))
    }

    // ---------- L'assaut ----------

    /// Ils arrivent en fin de matinée. Si l'on est ailleurs, la chronique dira comment cela s'est passé.
    pub(super) fn subir_l_assaut(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) || self.route.is_some() || self.captif.is_some() || self.bataille.is_some() || !(10..18).contains(&self.heure().0) { return; }
        if !self.chez_moi().and_then(|t| t.menace).is_some_and(|d| self.w.date >= d.0) || self.a_terre(self.moi) { return; }
        let (l, siens) = (self.lieu, self.les_miens());
        let emeute = self.w.ten(l).emeute;
        let Some(champ) = self.w.lancer_l_assaut(l, &siens) else { return self.noter(if emeute { "Le jour dit, personne ne se lève. On te regarde passer, c'est tout." } else { "Personne ne vient. Le seigneur n'a pas trouvé trois hommes pour marcher." }.into()) };
        let (n, avec) = (champ.camps[0].len(), champ.camps[1].len());
        self.deployer(champ, siens);
        self.noter(format!("Ils sont {n} {}. {} se tiennent à tes côtés.", if emeute { "devant toi, et tu connais tous leurs noms" } else { "sur la route, avec des torches" }, match avec { 0 => "Aucun des tiens ne".into(), n => format!("{n} des tiens") }).replace("ne se tiennent", "ne se tient"));
    }

    /// Les assaillants sur la route, la défense au milieu. Nous sommes du côté que dit le champ.
    pub(super) fn deployer(&mut self, champ: Champ, siens: Vec<Pid>) {
        self.groupe = None;
        (self.comptoir, self.seuil, self.labeur) = (None, None, None);
        let mut camps = champ.camps.clone();
        camps[champ.mien].splice(0..0, siens.iter().copied());
        let s = self.sortie_vers(self.w.maisons[champ.maisons[0]].siege);
        let b = match (champ.motif, self.plan.quai) { (Motif::Voiles(_), Some((c, _))) => c, (Motif::Convoi(_), _) => (CENTRE.0 - 7, CENTRE.1 - 7), _ => self.plan.sorties[s].1 };
        let axe = ((CENTRE.0 - b.0).signum(), (CENTRE.1 - b.1).signum());
        for (k, &p) in camps[0].iter().enumerate() {
            let (fond, file) = (if matches!(champ.motif, Motif::Voiles(_) | Motif::Convoi(_)) { 1 } else { 6 } + 2 * (k as i32 / 4), (k as i32 % 4) * 2 - 3);
            self.placer_sur(p, (b.0 + axe.0 * fond + axe.1 * file, b.1 + axe.1 * fond + axe.0 * file));
            let i = self.indice(p).unwrap();
            self.cesser(i);
            let c = &mut self.corps[i];
            (c.fait, c.cap, c.dedans, c.pause) = (Fait::Attend, axe, None, 0);
            if !siens.contains(&p) && c.arme == Arme::Poings { c.arme = Arme::Gourdin; }
            c.degaine = true;
        }
        for (k, &p) in champ.camps[1].iter().enumerate() {
            if self.indice(p).is_none() && matches!(champ.motif, Motif::Prise(_) | Motif::Convoi(_) | Motif::Siege(_)) { self.placer_sur(p, (CENTRE.0 + k as i32 % 4 * 2 - 3, CENTRE.1 + 3 + k as i32 / 4 * 2)); }
            let Some(i) = self.indice(p) else { continue };
            self.cesser(i);
            let c = &mut self.corps[i];
            (c.fait, c.dedans, c.pause) = (Fait::Attend, None, 0);
            if c.arme == Arme::Poings { c.arme = Arme::Gourdin; }
            c.degaine = true;
        }
        for &p in &siens { if let Some(i) = self.indice(p) { self.corps[i].dedans = None; } }
        let mut q = Querelle::new(camps[0].clone(), camps[1].clone(), champ.evt);
        q.vue = true;
        self.querelles.push(q);
        self.alerte = self.tic;
        self.ranger_les_lignes(Champ { camps, ..champ });
    }

    /// Les champs et la palissade ne comptent pas parmi les toits.
    pub(super) fn bati_du_toit(&self, b: usize) -> Option<usize> { self.w.lieux[self.lieu].hameau.as_ref()?.batis.iter().enumerate().filter(|(_, x)| !matches!(x.quoi, Edifice::Champ | Edifice::Palissade)).nth(b).map(|x| x.0) }

    /// Un assaillant près d'un mur, une torche, et le toit part.
    pub(super) fn mettre_le_feu(&mut self, assaillants: &[usize]) -> bool {
        if self.w.lieux[self.lieu].hameau.is_none() { return false; }
        let Some((_, b)) = assaillants.iter().flat_map(|&i| { let c = self.case(i); self.plan.batiments.iter().enumerate().skip(1).map(move |(k, b)| (carre(c, b.porte), k)) }).filter(|x| x.0 < 64).min() else { return false };
        if !self.alea.pct(30) { return false; }
        let (l, z, evt) = (self.lieu, self.plan.batiments[b].zone, self.bataille.as_ref().unwrap().champ.evt);
        let Some(k) = self.bati_du_toit(b) else { return false };
        self.w.bruler(l, k, evt);
        self.remodeler();
        let (x, y) = ((z.x + z.l / 2) * CASE, (z.y + z.h / 2) * CASE);
        for (dx, dy) in [(0, 0), (-2, -1), (2, 1)] { self.feux.push((self.tic, (x + dx * CASE, y + dy * CASE))); }
        self.noter("Un toit s'embrase. On entend craquer les poutres.".into());
        true
    }

    /// Quand le dernier assaillant est parti, la vie reprend.
    pub(super) fn lever_le_siege(&mut self) {
        let Some(b) = self.bataille.as_ref().filter(|b| b.fini.is_some() && !matches!(b.champ.motif, Motif::Guerre(_))) else { return };
        if self.a_terre(self.moi) || b.champ.motif == Motif::Punir && b.champ.camps[0].iter().any(|&p| self.indice(p).is_some_and(|i| !self.sonne(i))) { return; }
        self.bataille = None;
    }
}
