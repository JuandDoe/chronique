//! Tuer sans se battre, et mentir pour perdre quelqu'un. Ce que la chronique en retient est dans `sim/coups_bas.rs`.
//!
//! Repères : Poison, corps maquillés, innocents accusés, mensonges (`Mystere`, `Rumeur.eventee`) ; la vérité qui ressort. Aussi : `src/sim/coups_bas.rs`.

use super::*;

const FIOLE: i64 = 14;
/// Ce que montre une liste : au-delà, on ne lit plus.
const NOMS: usize = 5;

/// Un verre qu'on a versé, et l'heure où il fera son effet.
#[derive(Clone, Copy, Debug)]
pub(super) struct Verre { par: Pid, pour: Pid, heure: u64 }

impl Bulle {
    pub(super) fn nuit(&self) -> bool { !(5..22).contains(&self.heure().0) }
    fn ruse(&self) -> i32 { self.w.personnes[self.moi].traits.ruse }

    // ---------- La fiole ----------

    /// Certains vendent de tout, le soir, à qui ne pose pas de questions.
    pub(super) fn vendre_une_fiole(&self, q: Pid) -> Option<Choses> {
        let t = self.w.personnes[q].traits;
        let louche = self.w.adulte(q) && !self.guide(q) && t.ruse >= 58 && t.honneur < 45 && self.w.opinion(q, self.moi) >= -5;
        (louche && self.route.is_none() && !(5..19).contains(&self.heure().0)).then(|| vec![("acheter une petite fiole, sans étiquette".into(), FIOLE, Offre::Fiole(Some(q)))])
    }
    /// La belladone pousse au bord des bois, pour qui sait la reconnaître.
    pub(super) fn cueillir(&self) -> Option<(String, i64, Offre)> {
        (self.w.savoir(self.moi, Savoir::Soins) >= 15 && (3..11).contains(&self.w.date.rem_euclid(12))).then(|| ("cueillir de la belladone sous les arbres, et la presser".into(), 0, Offre::Fiole(None)))
    }

    /// Ceux du même toit, à qui l'on pourrait servir à boire.
    pub(super) fn verser(&self, q: Pid) -> Option<Choses> {
        let b = self.plan.batiments.iter().position(|b| b.usage == Usage::Taverne)?;
        let dedans = |p: Pid| self.corps_de(p).is_some_and(|c| self.est_dans(c, b));
        (self.fioles > 0 && self.w.adulte(q) && !self.guide(q) && self.route.is_none() && dedans(self.moi) && dedans(q) && !self.verres.iter().any(|v| v.pour == q)).then(|| vec![("lui payer un verre, et y vider ta fiole".into(), 1, Offre::Verser(q))])
    }

    /// Chez les autres, la nuit : la cruche, et la paillasse.
    pub(super) fn chez_quelqu_un(&self, b: usize) -> Choses {
        let moi = self.moi;
        let gens: Vec<Pid> = self.corps.iter().map(|c| c.qui).filter(|&q| self.logis(q) == b && self.habite_ici(q) && !self.guide(q) && self.w.adulte(q) && q != moi).collect();
        let mut v: Choses = vec![];
        if self.fioles > 0 { for &q in gens.iter().filter(|&&q| !self.verres.iter().any(|v| v.pour == q)).take(3) { v.push((format!("vider ta fiole dans la cruche {}", de(&self.w.nom(q))), 0, Offre::Verser(q))); } }
        for m in self.w.morts_cachees(moi) { for &q in gens.iter().filter(|&&q| q != m).take(2) { if v.len() < 7 { v.push((format!("cacher ici de quoi accuser {} de la mort {}", self.w.nom(q), de(&self.w.nom(m))), 0, Offre::Accuser(m, q, 30))); } } }
        v
    }

    fn servir_a_boire(&mut self, q: Pid) {
        let moi = self.moi;
        let Some(j) = self.indice(q) else { return self.noter("Il n'y a plus personne pour boire.".into()) };
        self.fioles -= 1;
        // Ceux qui ont les yeux ouverts, sous ce toit.
        let toit = (0..self.plan.batiments.len()).find(|&b| self.corps_de(moi).is_some_and(|c| self.est_dans(c, b)));
        let voient: Vec<Pid> = self.corps.iter().filter(|c| c.qui != moi && !self.guide(c.qui) && self.w.adulte(c.qui) && c.fait != Fait::Dort && c.sante.sonne == 0 && toit.is_some_and(|b| self.est_dans(c, b))).map(|c| c.qui).collect();
        let eveille = self.corps[j].fait != Fait::Dort;
        let chance = 62 + self.ruse() / 4 + self.w.savoir(moi, Savoir::Discretion) / 2 - 4 * voient.len().min(8) as i32 - if eveille { self.w.personnes[q].traits.ruse / 4 } else { 0 };
        self.pratiquer(moi, Savoir::Discretion, 160);
        if !voient.is_empty() && !self.alea.pct(chance.clamp(8, 96)) {
            let e = self.w.rater_le_poison(moi, q, true);
            self.noter(format!("Une main attrape ton poignet. La fiole roule sous la table, et {} la regarde rouler.", self.w.nom(q)));
            self.commettre(e, 25);
            return self.donner_l_alarme(e);
        }
        let heure = self.tic + (3 + self.alea.i32(0, 6) as u64) * HEURE;
        self.verres.push(Verre { par: moi, pour: q, heure });
        self.noter(if eveille { format!("{} boit, et s'essuie la bouche. Il faudra quelques heures.", self.w.nom(q)) } else { "Trois gouttes, puis tout le reste. L'eau ne change pas de couleur.".into() });
    }

    /// Le poison prend son temps, et n'a pas besoin qu'on le regarde.
    pub(super) fn attendre_l_effet(&mut self) {
        let Some(k) = self.verres.iter().position(|v| v.heure <= self.tic) else { return };
        let Verre { par, pour: q, .. } = self.verres.remove(k);
        if !self.w.vivant(q) || self.bataille.is_some() { return; }
        let ici = self.indice(q);
        let (nom, e) = (self.w.nom(q), self.w.e(q));
        let force = 78 + self.w.savoir(par, Savoir::Soins) / 5 - self.w.personnes[q].traits.armes / 5;
        if !self.alea.pct(force.clamp(40, 96)) {
            self.w.rater_le_poison(par, q, false);
            if let Some(j) = ici { self.corps[j].sante.meurtrir(25); self.noter(format!("{nom} vomit contre un mur, longtemps. Puis se redresse.")); }
            return;
        }
        if let Some(j) = ici {
            let c = self.corps.remove(j);
            self.depouilles.push(Depouille { qui: q, x: c.x, y: c.y, cap: c.cap, arme: c.arme });
        }
        self.w.empoisonner(par, q, &[]);
        if ici.is_some() { self.noter(format!("{nom} cherche l'air, renverse un banc, et ne se relève pas. Mort{e}, sans un coup.")); }
        self.compter_les_siens();
    }

    /// Ceux qui nous haïssent mangent parfois à la même table.
    pub(super) fn gouter(&mut self) {
        let (w, moi) = (&self.w, self.moi);
        let main = self.corps.iter().map(|c| c.qui).find(|&q| { let t = w.personnes[q].traits; w.adulte(q) && !self.guide(q) && t.ruse > 58 && t.honneur < 45 && w.opinion(q, moi) <= -55 && w.date - w.personnes[q].derniere_action >= 18 });
        let Some(q) = main.filter(|_| self.alea.pct(35)) else { return };
        self.w.personnes[q].derniere_action = self.w.date;
        let e = self.w.rater_le_poison(q, moi, false);
        if let Some(i) = self.indice(moi) { let s = &mut self.corps[i].sante; s.sang = s.sang.min(SANG * 2 / 5); s.meurtrir(30); self.s_evanouir(i, "La soupe avait un arrière-goût de mûres. Tes doigts ne sentent plus la cuillère."); }
        // On a vu passer quelqu'un en cuisine, ou rien du tout.
        if self.alea.pct(20 + self.ruse() / 2) { self.w.retenir(moi, q, -85, e, "du poison dans une soupe".into()); let t = format!("En tombant, tu vois {} qui ne mange pas.", self.w.nom(q)); self.noter(t); }
    }

    // ---------- Le corps ----------

    /// On a fouillé quelqu'un qu'on a tué sans témoin. Que faire de lui ?
    pub(super) fn devant_le_corps(&mut self, v: Pid) {
        let moi = self.moi;
        if self.w.vivant(v) || !self.w.morts_cachees(moi).contains(&v) || self.route.is_some() { return; }
        let mut c: Choses = vec![];
        if self.w.personnes[v].mort == Some(self.w.date) { c.push(("arranger le corps : une mauvaise chute".into(), 0, Offre::Maquiller(v))); }
        for x in self.w.faux_coupables(moi, v).into_iter().filter(|&x| !self.guide(x)).take(NOMS) { c.push((format!("laisser près du corps quelque chose qui accuse {}", self.w.nom(x)), 0, Offre::Accuser(v, x, 5))); }
        if c.is_empty() { return; }
        c.push(("le laisser là".replace("le", if self.w.femme(v) { "la" } else { "le" }), 0, Offre::Taire));
        self.proposer(self.w.nom(v), "Personne n'a rien vu. Pas encore.".into(), c);
    }

    /// Vrai si quelqu'un passe pendant qu'on a les mains prises.
    fn surpris(&mut self, v: Pid) -> bool {
        let Some(i) = self.indice(self.moi) else { return true };
        let temoin = self.proches(i, 8 * self.visibilite()).into_iter().find(|&k| self.debout(k) && !self.guide(self.corps[k].qui) && self.w.age(self.corps[k].qui) >= 12);
        let Some(q) = temoin.map(|k| self.corps[k].qui) else { return false };
        if self.alea.pct(30 + self.w.savoir(self.moi, Savoir::Discretion) / 2) { return false; }
        self.w.etre_vu_avec_le_corps(self.moi, v, q);
        self.noter(format!("{} est là, au coin, et te regarde faire.", self.w.nom(q)));
        true
    }

    // ---------- Mentir ----------

    /// q pleure quelqu'un. Il suffirait d'un nom.
    pub(super) fn souffler(&self, q: Pid) -> Option<Choses> {
        let w = &self.w;
        if !w.adulte(q) || self.guide(q) || w.opinion(q, self.moi) < -20 { return None; }
        let v = *w.deuils(q).first()?;
        Some(vec![(format!("mentir : tu sais qui a tué {}", w.nom(v)), 0, Offre::Souffler(q, v))])
    }
    /// Un nom à donner : ceux d'ici qu'on n'aime pas, ceux que q n'aime déjà pas.
    fn choisir_un_nom(&mut self, q: Pid, v: Pid) {
        let w = &self.w;
        let mut gens: Vec<(i32, Pid)> = self.corps.iter().map(|c| c.qui).chain(w.personnes[self.moi].souvenirs.iter().map(|s| s.cible)).chain(w.personnes[q].souvenirs.iter().map(|s| s.cible))
            .filter(|&x| x != q && x != v && w.vivant(x) && w.adulte(x) && !self.guide(x) && w.proche(q, x) < 3).map(|x| (w.opinion(q, x).min(w.opinion(self.moi, x)), x)).collect();
        gens.sort_unstable();
        gens.dedup();
        let v: Choses = gens.into_iter().take(NOMS + 2).map(|(_, x)| (w.nom(x), 0, Offre::Nommer(q, x, v))).collect();
        self.proposer(self.w.nom(q), "« Qui ? » Ses mains ne bougent plus.".into(), v);
    }

    pub(super) fn faire_un_coup_bas(&mut self, o: Offre, prix: i64) {
        let moi = self.moi;
        match o {
            Offre::Fiole(Some(q)) => { self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), prix); self.fioles += 1; self.parole = Some((q, "« C'est pour les rats, bien sûr. »".into(), self.tic)); }
            Offre::Fiole(None) => { if !self.s_appliquer(3) { return; } self.pratiquer(moi, Savoir::Soins, 60); self.fioles += 1; self.noter("Une poignée de baies noires, un linge, une fiole. Tu te laves les mains deux fois.".into()); }
            Offre::Verser(q) => self.servir_a_boire(q),
            Offre::Maquiller(v) => {
                if self.surpris(v) { return; }
                self.pratiquer(moi, Savoir::Discretion, 120);
                self.w.maquiller(moi, v);
                self.noter("Tu fais ce qu'il faut, vite, sans regarder son visage. On verra ce qu'ils en diront.".into());
            }
            Offre::Accuser(v, x, preuve) => {
                if preuve < 10 && self.surpris(v) { return; }
                self.pratiquer(moi, Savoir::Discretion, 90);
                self.w.faire_accuser(moi, v, x, preuve);
                self.noter(format!("Tu laisses là de quoi perdre {}. Reste à savoir qui le trouvera.", self.w.nom(x)));
            }
            Offre::Souffler(q, v) => self.choisir_un_nom(q, v),
            Offre::Nommer(q, x, v) => {
                let cru = self.w.mentir(moi, q, x, v);
                self.parole = Some((q, if cru { format!("« {}… » Tu vois le nom faire son chemin.", self.w.nom(x)) } else { "« Tu mens. Et mal. »".into() }, self.tic));
            }
            _ => {}
        }
    }

    // ---------- Au coin d'une rue ----------

    /// Le premier coup, sur quelqu'un qui ne s'y attend pas.
    pub(super) fn par_surprise(&mut self, i: usize, j: usize) -> bool {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        if !self.guide(a) || self.sonne(j) || self.corps[j].en_combat() || self.bataille.is_some() || self.querelle(a, b).is_some() || self.menace().is_some() || self.w.savoir(a, Savoir::Discretion) + self.w.personnes[a].traits.ruse / 2 < 25 { return false; }
        let ((x, y), (u, v), cap) = (self.ou(i), self.ou(j), self.corps[j].cap);
        let dos = (x - u) * cap.0 + (y - v) * cap.1 < 0;
        let chance = self.w.savoir(a, Savoir::Discretion) / 2 + if dos { 35 } else { 0 } + if self.nuit() { 30 } else { 0 } - self.w.personnes[b].traits.ruse / 4;
        self.pratiquer(a, Savoir::Discretion, 60);
        self.alea.pct(chance.clamp(0, 90))
    }
}
