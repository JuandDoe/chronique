//! Un toit qui brûle, vu de près : le chaume, le vent, les seaux qui passent de main en main, et ceux qui sont restés dedans.
//!
//! Repères : Les incendies (`Brasier`, `Brulis`, `Etincelle`) : torches, seaux, sauvetages, toits à relever. Si le joueur est là, la chronique n'allume qu'une étincelle, et la bulle joue le feu. Aussi : `src/sim/feu.rs`, `jeu/src/feu.rs`.

use super::*;

/// La force d'un feu qui prend, celle où il tue, et ce qu'il doit avoir mangé pour qu'il ne reste rien.
const ETINCELLE: i32 = 120;
const FOURNAISE: i32 = 450;
const CENDRES: i32 = 520;
/// Relever son toit : ce que coûte le bois, et les heures d'ouvrage.
const CHARPENTE: i64 = 12;
/// D'un toit à l'autre, en cases, d'un milieu à l'autre.
const SAUT: i32 = 17;

/// Un toit en flammes. `force` va de 0 à 1000, `mange` dit ce qui est déjà parti.
#[derive(Clone, Debug)]
pub struct Brasier { pub toit: usize, pub force: i32, mange: i32, evt: Eid, par: Option<(Pid, bool)>, chez: Pid,
    /// On a déjà sorti le coffre, ou on l'a pris.
    vide: bool,
    /// Quelqu'un qu'une poutre retient : il ne sortira pas seul.
    coince: Option<Pid> }

impl Bulle {
    pub(super) fn en_feu(&self, b: usize) -> bool { self.brasiers.iter().any(|x| x.toit == b) }
    /// Ne reste-t-il de ce toit que des murs noirs ?
    pub fn brule(&self, b: usize) -> bool {
        if self.route.is_some() || self.w.brulis.is_empty() || self.plan.batiments.get(b).is_none_or(|x| x.usage != Usage::Logis) { return false; }
        let n = self.toits();
        self.w.brulis.iter().any(|x| x.lieu == self.lieu && if x.gens.contains(&self.moi) && self.foyer.is_some() { self.chez_nous() == Some(b) } else { n.get(x.foyer % n.len().max(1)) == Some(&b) })
    }
    /// Les maisons du village, dans l'ordre du plan.
    pub(super) fn toits(&self) -> Vec<usize> { (0..self.plan.batiments.len()).filter(|&i| self.plan.batiments[i].usage == Usage::Logis).collect() }
    /// Un seau dans chaque main ?
    pub fn au_seau(&self, p: Pid) -> bool {
        if self.brasiers.is_empty() { return self.corps_de(p).is_some_and(|c| c.fait == Fait::Puise && c.dedans.is_none()); }
        if p == self.moi || self.bande.contains(&p) { self.seaux.is_some() && !self.a_terre(p) } else { self.corps_de(p).is_some_and(|c| matches!(c.fait, Fait::Seaux | Fait::Puise)) }
    }
    /// Assez près d'un toit en flammes pour ne plus sentir l'hiver.
    pub(super) fn pres_du_feu(&self, i: usize) -> bool { self.brasiers.iter().any(|f| f.force > ETINCELLE && carre(self.case(i), self.plan.batiments[f.toit].porte) <= 100) }
    fn habitants(&self, b: usize) -> Vec<Pid> { self.corps.iter().map(|c| c.qui).filter(|&q| self.habite_ici(q) && self.logis(q) == b && (!self.guide(q) || self.chez_nous() == Some(b))).collect() }
    /// Ceux qui sont encore à l'intérieur.
    fn pris_au_piege(&self, b: usize) -> Vec<Pid> { self.corps.iter().filter(|c| !self.guide(c.qui) && self.est_dans(c, b)).map(|c| c.qui).collect() }
    fn inflammable(&self, b: usize) -> bool {
        self.route.is_none() && self.plan.batiments.get(b).is_some_and(|x| x.usage == Usage::Logis) && !self.en_feu(b) && !self.brule(b) && (self.w.lieux[self.lieu].hameau.is_none() || b > 0) && self.habitants(b).iter().any(|&q| self.w.adulte(q))
    }

    // ---------- Mettre le feu ----------

    /// La nuit, devant une porte close.
    pub(super) fn torche(&self, b: usize) -> Option<(String, i64, Offre)> { self.inflammable(b).then(|| ("glisser une torche sous le chaume".into(), 0, Offre::Torche(b))) }

    fn bouter_le_feu(&mut self, b: usize) {
        if !self.inflammable(b) { return; }
        let moi = self.moi;
        let Some(i) = self.indice(moi) else { return };
        let ici = self.ou(i);
        let vus = self.corps.iter().enumerate().any(|(k, c)| c.dedans.is_none() && !self.guide(c.qui) && self.w.adulte(c.qui) && !self.sonne(k) && c.fait != Fait::Dort && self.ecart(k, ici) < 14 * CASE);
        let chien = self.habitants(b).iter().map(|&q| self.w.chien_de_garde(q)).max().unwrap_or(0);
        let vu = vus || !self.alea.pct((70 + self.w.savoir(moi, Savoir::Discretion) / 3 - chien).clamp(10, 95));
        self.pratiquer(moi, Savoir::Discretion, 160);
        self.noter("Le chaume fume, hésite, puis prend d'un coup. Tu recules : ça chauffe déjà.".into());
        self.embraser(b, Some((moi, vu)), &[]);
        if vu { let e = self.brasiers.last().unwrap().evt; self.noter("« Là ! Je l'ai vu ! »".replace("vu", if self.w.femme(moi) { "vue" } else { "vu" })); self.commettre(e, 0); self.donner_l_alarme(e); }
    }

    /// Le feu prend sous ce toit.
    pub(super) fn embraser(&mut self, b: usize, par: Option<(Pid, bool)>, causes: &[Eid]) {
        let v = self.habitants(b);
        let Some(chez) = v.iter().copied().filter(|&q| self.w.adulte(q)).max_by_key(|&q| (self.w.age(q), q)) else { return };
        let dedans: Vec<Pid> = self.pris_au_piege(b).into_iter().filter(|&q| self.w.adulte(q)).collect();
        let coince = if !dedans.is_empty() && self.alea.pct(40) { Some(*self.alea.choix(&dedans)) } else { None };
        let evt = self.w.partir_en_feu(chez, self.lieu, par, causes);
        self.brasiers.push(Brasier { toit: b, force: ETINCELLE, mange: 0, evt, par, chez, vide: false, coince });
        self.alerte = self.tic;
        if par.is_none_or(|x| x.0 != self.moi) { let t = format!("« Au feu ! » C'est chez {}.", self.w.nom(chez)); self.noter(t); }
    }

    /// Ce que la chronique a décidé pour cette nuit, et que nous allons voir.
    pub(super) fn feux_de_la_nuit(&mut self) {
        for f in std::mem::take(&mut self.w.etincelles) {
            // Celui qui devait venir avec une torche est mort dans la journée.
            if f.par.is_some_and(|x| !self.w.vivant(x.0)) { continue; }
            if self.route.is_some() { self.w.feu_au_loin(f); continue; }
            let b = self.logis(f.chez);
            if self.captif.is_some() || self.bataille.is_some() || !self.inflammable(b) || !self.w.vivant(f.chez) { self.w.feu_au_loin(f); continue; }
            self.embraser(b, f.par, &f.causes);
        }
        // Un feu qu'on n'a pas vu a pu prendre quelqu'un d'ici.
        let w = &self.w;
        self.corps.retain(|c| w.vivant(c.qui));
    }

    // ---------- Les flammes ----------

    /// Une fois par seconde.
    pub(super) fn bruler_ici(&mut self) {
        if self.brasiers.is_empty() { self.seaux = None; return; }
        let ciel = self.ciel();
        let sec = matches!(self.w.date.rem_euclid(12), 5..=7) && self.w.meteo < 90;
        let souffle = match ciel { Ciel::Pluie | Ciel::Neige => 3, Ciel::Tempete => 13, _ => 9 } + if sec { 3 } else { 0 };
        for k in (0..self.brasiers.len()).rev() {
            // La fin d'un feu peut nous emmener ailleurs, et il n'y a plus rien à brûler ici.
            if k >= self.brasiers.len() { break; }
            let (b, avant) = (self.brasiers[k].toit, self.brasiers[k].force);
            let bras = self.a_la_chaine(b);
            let f = &mut self.brasiers[k];
            f.force = (f.force + souffle + f.force / 60 - bras).min(1000);
            // Ce qui couve sous les seaux finit par s'éteindre : sinon, dix voisins et un feu qui n'avance plus se tiendraient tête pour toujours.
            if bras > 0 && (f.force < 100 || f.force <= avant) { f.force -= 2; }
            f.mange += f.force.max(0) / 100;
            let (force, mange) = (f.force, f.mange);
            if avant < FOURNAISE && force >= FOURNAISE { self.noter("Le toit entier est pris. On sent la chaleur de l'autre bout de la place.".into()); }
            self.sortir_des_flammes(k);
            if k >= self.brasiers.len() { break; }
            if force <= 0 { self.finir_le_feu(k, false); continue; }
            if mange >= CENDRES { self.finir_le_feu(k, true); continue; }
            let saute = match ciel { Ciel::Pluie | Ciel::Neige => 8, Ciel::Tempete => 280, _ => 210 };
            if force > FOURNAISE && self.alea.sur10k(saute) { self.sauter_de_toit_en_toit(k); }
        }
    }

    /// Ce que valent ceux qui passent des seaux. Il en faut une dizaine pour que le feu recule.
    fn a_la_chaine(&self, b: usize) -> i32 {
        let porte = self.plan.batiments[b].porte;
        let pres = |i: usize| carre(self.case(i), porte) <= 49 && !self.sonne(i) && self.corps[i].dedans.is_none();
        (0..self.corps.len()).filter(|&i| pres(i)).map(|i| {
            let q = self.corps[i].qui;
            if q == self.moi { if self.seaux == Some(b) { 3 } else { 0 } } else if self.bande.contains(&q) { if self.seaux == Some(b) { 2 } else { 0 } } else { (self.corps[i].fait == Fait::Seaux) as i32 }
        }).sum()
    }

    /// Qui court vers le feu, et où il se met. Les autres regardent, ou se bouchent les oreilles.
    pub(super) fn appele_par_le_feu(&self, p: Pid) -> Option<(Cible, Fait)> {
        let f = self.brasiers.first()?;
        let t = self.w.personnes[p].traits;
        // Tant qu'on est sous le toit, c'est `sortir_des_flammes` qui décide.
        if let Some(f) = self.corps_de(p).and_then(|c| self.brasiers.iter().find(|f| self.est_dans(c, f.toit) && (c.x.div_euclid(CASE), c.y.div_euclid(CASE)) != self.plan.batiments[f.toit].porte)) { return Some((Cible::Batiment(f.toit), Fait::Dort)); }
        if self.brasiers.iter().any(|f| self.logis(p) == f.toit) { return Some(if self.w.adulte(p) && self.w.age(p) < 65 { (Cible::Feu(f.toit), Fait::Seaux) } else { (Cible::Place, Fait::Fuit) }); }
        // Il faut le temps qu'on entende.
        if f.force < ETINCELLE + 60 && f.mange < 60 { return None; }
        (self.w.adulte(p) && self.w.age(p) < 65 && !self.w.malade(p) && Some(p) != f.par.map(|x| x.0) && self.w.opinion(p, f.chez) > -20 && t.courage + t.compassion > 88).then_some((Cible::Feu(f.toit), Fait::Seaux))
    }

    /// Une place autour de la porte, pas trop près.
    pub(super) fn autour_du_feu(&mut self, b: usize) -> Case {
        let p = self.plan.batiments[b].porte;
        self.plan.praticable((p.0 + self.alea.i32(-4, 4), p.1 + self.alea.i32(-4, 4))).filter(|&c| self.plan.dans(c).is_none()).unwrap_or(p)
    }

    /// On se réveille, on tousse, on cherche la porte. Certains ne la trouvent pas.
    fn sortir_des_flammes(&mut self, k: usize) {
        let Brasier { toit, force, evt, par, coince, .. } = self.brasiers[k].clone();
        let porte = self.plan.batiments[toit].porte;
        for q in self.pris_au_piege(toit) {
            let Some(i) = self.indice(q) else { continue };
            if coince == Some(q) {
                if force > FOURNAISE && self.alea.pct(3) { self.mourir_brule(i, evt, par); }
                // Quelqu'un de la chaîne lâche son seau, et entre.
                else if force > 250 && self.alea.pct(3) { self.quelqu_un_y_va(k, q); }
                continue;
            }
            // Les petits, on les sort d'abord.
            let dort = self.corps[i].fait == Fait::Dort || self.sonne(i);
            if !self.w.adulte(q) && !self.alea.pct(35) || self.w.adulte(q) && !self.alea.pct(if dort { 5 } else { 22 }) {
                if self.w.adulte(q) && force > FOURNAISE && self.alea.pct(3) { self.mourir_brule(i, evt, par); }
                continue;
            }
            self.corps[i].sante.sonne = 0;
            self.cesser(i);
            (self.corps[i].x, self.corps[i].y) = Self::repere(q, porte);
            (self.corps[i].dedans, self.corps[i].pause, self.corps[i].fait) = (None, 0, Fait::Attend);
        }
        for q in self.les_miens() {
            let Some(i) = self.indice(q).filter(|&i| self.plan.dans(self.case(i)) == Some(toit) || self.corps[i].dedans == Some(toit)) else { continue };
            if self.corps[i].dedans.is_some() || self.corps[i].fait == Fait::Dort { self.corps[i].dedans = None; if q == self.moi && self.tranquille(i) { self.noter("La fumée te réveille. Dehors, vite.".into()); } }
            if self.sonne(i) { if force > FOURNAISE && self.alea.pct(4) { self.mourir_brule(i, evt, par); } continue; }
            if force < FOURNAISE / 2 { continue; }
            self.corps[i].sante.meurtrir(1 + force / 300);
            if force > FOURNAISE && self.alea.pct(6) { let t = if q == self.moi { "La fumée te prend à la gorge. Tu cherches le mur, puis le sol.".into() } else { format!("{} s'effondre dans la fumée.", self.w.nom(q)) }; self.s_evanouir(i, &t); }
        }
    }

    fn quelqu_un_y_va(&mut self, k: usize, q: Pid) {
        let (b, evt) = (self.brasiers[k].toit, self.brasiers[k].evt);
        let porte = self.plan.batiments[b].porte;
        let chaine = (0..self.corps.len()).filter(|&i| self.corps[i].fait == Fait::Seaux && !self.sonne(i) && carre(self.case(i), porte) <= 49).map(|i| self.corps[i].qui);
        let Some(x) = chaine.filter(|&x| self.w.personnes[x].traits.courage + 15 * self.w.proche(x, q) > 66).max_by_key(|&x| (self.w.personnes[x].traits.courage, x)) else { return };
        self.brasiers[k].coince = None;
        self.dehors(q, porte);
        self.w.sauver_du_feu(x, q, self.lieu, evt);
        self.noter(format!("{} entre dans la fumée, et ressort avec {}.", self.w.nom(x), self.w.nom(q)));
    }
    fn dehors(&mut self, q: Pid, porte: Case) {
        let Some(j) = self.indice(q) else { return };
        self.cesser(j);
        (self.corps[j].x, self.corps[j].y) = Self::repere(q, porte);
        (self.corps[j].dedans, self.corps[j].fait, self.corps[j].pause) = (None, Fait::Attend, 0);
    }

    fn mourir_brule(&mut self, i: usize, evt: Eid, par: Option<(Pid, bool)>) {
        let c = self.corps.remove(i);
        self.depouilles.push(Depouille { qui: c.qui, x: c.x, y: c.y, cap: c.cap, arme: c.arme });
        self.w.perir_par_le_feu(c.qui, self.lieu, &[evt], par);
        let t = if c.qui == self.moi { "Une poutre, puis plus rien.".into() } else { format!("Un cri, sous le toit. {} n'est pas ressorti{}.", self.w.nom(c.qui), self.w.e(c.qui)) };
        self.noter(t);
    }

    fn sauter_de_toit_en_toit(&mut self, k: usize) {
        let (f, z) = (self.brasiers[k].clone(), self.plan.batiments[self.brasiers[k].toit].zone);
        let milieu = |z: Zone| (z.x + z.l / 2, z.y + z.h / 2);
        let Some((_, b)) = (0..self.plan.batiments.len()).filter(|&b| self.inflammable(b)).map(|b| (carre(milieu(self.plan.batiments[b].zone), milieu(z)), b)).filter(|x| x.0 <= SAUT * SAUT).min() else { return };
        let Some(chez) = self.habitants(b).into_iter().find(|&q| self.w.adulte(q)) else { return };
        self.brasiers.push(Brasier { toit: b, force: ETINCELLE, mange: 0, evt: f.evt, par: f.par, chez, vide: false, coince: None });
        self.noter(format!("Des brandons volent. Le toit {} prend à son tour.", de(&self.w.nom(chez))));
    }

    /// Éteint à temps, ou consumé.
    fn finir_le_feu(&mut self, k: usize, perdu: bool) {
        let f = self.brasiers.remove(k);
        let (b, l, moi) = (f.toit, self.lieu, self.moi);
        let gens = self.habitants(b);
        // Ceux qui sont encore dedans sortent, ou y restent.
        for q in self.pris_au_piege(b) { if let Some(i) = self.indice(q) { (self.corps[i].x, self.corps[i].y) = Self::repere(q, self.plan.batiments[b].porte); self.corps[i].dedans = None; self.cesser(i); } }
        let aide = self.seaux == Some(b) && self.indice(moi).is_some_and(|i| carre(self.case(i), self.plan.batiments[b].porte) <= 49);
        if aide && f.par.is_none_or(|x| x.0 != moi) { for &q in &gens { if q != moi && self.w.adulte(q) { self.w.retenir(q, moi, if perdu { 12 } else { 28 }, f.evt, "un seau, la nuit du feu".into()); } } }
        if aide { self.seaux = None; }
        if !perdu {
            let t = self.w.dire("feu_eteint", crate::sim::Scene { a: Some(f.chez), l: Some(l), ..Default::default() });
            self.w.evts[f.evt].texte.push_str(&format!(" {t}"));
            return self.noter("Une dernière gerbe de vapeur. Le toit fume, mais il tient.".into());
        }
        self.noter(format!("Le toit {} s'effondre dans une pluie d'étincelles.", de(&self.w.nom(f.chez))));
        if self.w.lieux[l].hameau.is_some() {
            if let Some(n) = self.bati_du_toit(b) { self.w.bruler(l, n, f.evt); self.brasiers.clear(); self.remodeler(); }
        } else {
            for &q in &gens { if self.w.adulte(q) && self.w.foyer_de(q) == q || q == moi { self.w.perdre_son_toit(q, l, f.evt); } }
            if gens.iter().all(|&q| self.w.sans_toit(q).is_none()) { self.w.perdre_son_toit(f.chez, l, f.evt); }
        }
        if !self.brasiers.iter().any(|x| x.evt == f.evt) {
            self.w.compter_les_toits(l, f.evt);
            if let Some((p, false)) = f.par { if self.w.vivant(f.chez) { self.w.chercher_l_incendiaire(f.chez, p, f.evt); } }
        }
    }

    /// On s'en va, et le feu finit sans nous.
    pub(super) fn abandonner_le_feu(&mut self) {
        while let Some(f) = self.brasiers.last() { let perdu = f.force > FOURNAISE / 2; self.finir_le_feu(self.brasiers.len() - 1, perdu); }
        self.seaux = None;
    }

    // ---------- Ce qu'on y fait ----------

    pub(super) fn devant_le_feu(&mut self, b: usize) {
        let Some(f) = self.brasiers.iter().find(|x| x.toit == b).cloned() else { return };
        let dedans = self.pris_au_piege(b);
        let mots = match dedans.len() { 0 => "Ça ronfle là-dedans. Il ne reste personne à l'intérieur, dit-on.".into(), 1 => format!("On compte les têtes. Il manque {}.", self.w.nom(dedans[0])), n => format!("On compte les têtes. Il en manque {n}.") };
        let mut v: Choses = vec![("passer des seaux".into(), 0, Offre::Seaux(b))];
        for &q in dedans.iter().take(4) { v.push((format!("entrer chercher {}", self.w.nom(q)), 0, Offre::Flammes(q))); }
        if !f.vide && self.chez_nous() != Some(b) {
            v.push(("sortir le coffre, et le rendre".into(), 0, Offre::Sauver(b, true)));
            v.push(("sortir le coffre, et le garder".into(), 0, Offre::Sauver(b, false)));
        }
        self.proposer(format!("Au feu, chez {}", self.w.nom(f.chez)), mots, v);
    }

    pub(super) fn devant_les_cendres(&mut self, b: usize) {
        if self.chez_nous() != Some(b) { return self.noter("Quatre murs noirs, et le ciel au-dessus. Ça sent encore la suie quand il pleut.".into()); }
        self.proposer("Ta maison".into(), "Les murs tiennent. Le reste est à refaire.".into(), vec![("acheter des poutres, et relever le toit".into(), CHARPENTE, Offre::Charpente)]);
    }

    pub(super) fn jouer_avec_le_feu(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        let Some(i) = self.indice(moi) else { return };
        match o {
            Offre::Torche(b) => self.bouter_le_feu(b),
            Offre::Seaux(b) => if self.en_feu(b) { self.seaux = Some(b); self.noter("Un seau dans chaque main, le puits, la porte, le puits.".into()); },
            Offre::Charpente => {
                if !self.s_appliquer(10) { return self.noter("Tu laisses les poutres au milieu de la cour. L'or est dépensé, le travail reste.".into()); }
                self.w.brulis.retain(|x| !(x.lieu == l && x.gens.contains(&moi)));
                self.noter("Du chaume neuf, qui sent l'été. Tu es de nouveau chez toi.".into());
            }
            Offre::Flammes(q) => {
                let Some(k) = self.brasiers.iter().position(|f| self.pris_au_piege(f.toit).contains(&q)) else { return self.noter("Il n'y a plus personne là-dedans.".into()) };
                let (force, evt, b) = (self.brasiers[k].force, self.brasiers[k].evt, self.brasiers[k].toit);
                self.corps[i].sante.meurtrir(4 + force / 60);
                if !self.alea.pct((104 - force / 14 + self.w.personnes[moi].traits.courage / 8).clamp(25, 97)) {
                    let c = self.plan.batiments[b].piece.as_ref().map_or(self.plan.batiments[b].porte, |p| p.service);
                    (self.corps[i].x, self.corps[i].y) = Self::repere(moi, c);
                    return self.s_evanouir(i, "Tu entres, et il n'y a plus de porte. Seulement du blanc, puis du noir.");
                }
                self.dehors(q, self.plan.batiments[b].porte);
                if self.brasiers[k].coince == Some(q) { self.brasiers[k].coince = None; }
                self.w.sauver_du_feu(moi, q, l, evt);
                self.noter(format!("Tu ressors avec {} sur l'épaule. Tes manches fument.", self.w.nom(q)));
            }
            Offre::Sauver(b, rendre) => {
                let Some(k) = self.brasiers.iter().position(|f| f.toit == b && !f.vide) else { return };
                let (force, evt) = (self.brasiers[k].force, self.brasiers[k].evt);
                self.brasiers[k].vide = true;
                self.corps[i].sante.meurtrir(3 + force / 80);
                let gens: Vec<Pid> = self.habitants(b).into_iter().filter(|&q| self.w.adulte(q) && !self.guide(q)).collect();
                if rendre {
                    for &q in &gens { self.w.retenir(q, moi, 32, evt, "un coffre sorti des flammes".into()); }
                    return self.noter("Tu le traînes jusqu'au puits. On te regarde comme si tu l'avais inventé.".into());
                }
                let n: i64 = gens.iter().map(|&q| { let or = self.w.personnes[q].or(); self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), or) }).sum();
                let vu = !self.alea.pct(55 + self.w.savoir(moi, Savoir::Discretion) / 3);
                let e = self.w.voler(moi, l, "dans une maison en flammes", &gens, vu);
                self.noter(format!("Tu ressors par-derrière : {}. Tout le monde regardait le toit.", pieces(n)));
                if vu { self.noter("Presque tout le monde.".into()); self.commettre(e, 12); }
            }
            _ => {}
        }
    }
}
