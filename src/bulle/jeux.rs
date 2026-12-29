//! La table de la taverne : des dés, un bras à coucher, et l'envie de se refaire. Ce que les autres y perdent est dans `sim/jeux.rs`.
//!
//! Repères : Les dés et les bras de fer : tricheurs, mordus (`Mordu`), ce qu'on mise quand on n'a plus d'or. Aussi : `src/sim/jeux.rs`.

use super::*;

const PLOMB: i64 = 6;
const CHEVAL: i64 = 25;

/// La partie en cours, tant qu'on ne se lève pas.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tapis { contre: Pid, triche: bool, pris: i64, coups: i32 }

/// Un bras de fer. `penche` : positif quand son bras cède. `air` : ce qu'on lit sur son visage.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bras { lui: Pid, mise: i64, penche: i32, reprises: i32, air: i32 }

impl Bulle {
    /// Ceux qui sont attablés, et qui joueraient bien.
    fn attables(&self, b: usize) -> Vec<Pid> {
        let w = &self.w;
        let mut v: Vec<Pid> = self.corps.iter().enumerate().filter(|(i, c)| {
            c.qui != self.moi && !self.guide(c.qui) && self.est_dans(c, b) && w.vivant(c.qui) && w.adulte(c.qui) && w.personnes[c.qui].metier != Metier::Pretre && w.captif(c.qui).is_none() && self.tranquille(*i) && !self.sonne(*i) && w.opinion(c.qui, self.moi) > -40
        }).map(|(_, c)| c.qui).collect();
        v.sort_by_key(|&q| (std::cmp::Reverse((w.mordu(q).is_some(), w.personnes[q].or())), q));
        v
    }
    pub(super) fn choix_de_la_table(&self, b: usize) -> Choses {
        if self.route.is_some() || self.interdit_de_table == Some((self.lieu, self.w.date)) { return vec![]; }
        let v = self.attables(b);
        let mut o: Choses = v.iter().copied().filter(|&q| self.w.personnes[q].or() >= 2).take(2).map(|q| (format!("jouer aux dés contre {}", self.w.nom(q)), 0, Offre::Table(q))).collect();
        if let Some(&q) = v.iter().filter(|&&q| self.w.personnes[q].or() >= 3 && self.w.age(q) < 60).max_by_key(|&&q| (self.w.vigueur(q), q)) { o.push((format!("poser le coude en face {}", de(&self.w.nom(q))), 0, Offre::Coude(q))); }
        o
    }
    pub(super) fn des_a_vendre(&self) -> Choses { if self.des_plombes { vec![] } else { vec![("des dés qui tombent toujours bien".into(), PLOMB, Offre::Plomb)] } }

    fn encore_la(&self, q: Pid) -> bool { self.w.vivant(q) && self.indice(q).is_some_and(|i| self.tranquille(i) && !self.sonne(i)) }

    /// Ce qu'on peut poser sur la table, et ce qu'il a devant lui.
    fn s_attabler(&mut self, q: Pid, mots: String) {
        let (w, moi) = (&self.w, self.moi);
        let (or, sien) = (w.personnes[moi].or(), w.personnes[q].or());
        let coup = self.tapis.filter(|t| t.contre == q);
        let mut v: Choses = vec![];
        for n in [2, 8] { if or >= n && sien >= n { v.push((format!("miser {}", pieces(n)), 0, Offre::Jeter(q, n, false))); if self.des_plombes { v.push((format!("miser {}, avec tes dés à toi", pieces(n)), 0, Offre::Jeter(q, n, true))); } } }
        let tout = or.min(sien);
        if tout > 8 { v.push((format!("tout pousser au milieu : {}", pieces(tout)), 0, Offre::Jeter(q, tout, false))); }
        if or < 8 && sien >= 8 {
            if let Some(a) = w.bete_de(moi, Betail::Cheval) { v.push((format!("miser {}, ton cheval, contre {}", w.animaux[a].nom, pieces(sien.min(CHEVAL))), 0, Offre::Bride(q, false))); }
            if self.foyer.is_some_and(|f| w.lieux[f.lieu].hameau.is_none()) && sien >= 15 { v.push((format!("miser ta maison, contre tout ce qu'il y a dans sa bourse : {}", pieces(sien)), 0, Offre::Toit(q))); }
        }
        if sien < 8 && or >= CHEVAL { if let Some(a) = w.bete_de(q, Betail::Cheval) { v.push((format!("mettre {} contre {}, son cheval", pieces(CHEVAL), w.animaux[a].nom), 0, Offre::Bride(q, true))); } }
        if coup.is_some_and(|t| t.pris > 0) { v.push(("attraper ses dés, et les ouvrir au couteau".into(), 0, Offre::Dessous(q))); }
        v.push(("te lever".into(), 0, Offre::Debout));
        let bourse = match sien { 0..=3 => "Il ne lui reste presque rien.", 4..=15 => "Une petite pile, bien droite.", 16..=50 => "Une bourse qui tient debout toute seule.", _ => "Tellement d'or que les autres tables se taisent." };
        let mots = if mots.is_empty() { format!("{bourse}{}", if w.mordu(q).is_some() { " Ses doigts bougent tout seuls." } else { "" }) } else { mots };
        self.proposer(format!("Des dés, contre {}", self.w.nom(q)), mots, v);
    }

    /// Deux dés chacun. Les siens peuvent être plombés aussi : cela s'entend, quand on écoute.
    fn lancer(&mut self, q: Pid, miens: bool) -> (bool, bool, String) {
        let mut de = |plomb: bool| { let mut v = [self.alea.i32(1, 6), self.alea.i32(1, 6), if plomb { self.alea.i32(3, 6) } else { 0 }]; v.sort_unstable(); (v[2], v[1]) };
        let louche = self.w.tricheur(q);
        let triche = louche && de(false).0 > 3;
        loop {
            let (a, b) = (de(miens), de(triche));
            if a.0 + a.1 == b.0 + b.1 { continue; }
            let bruit = if triche && de(false).0 > 2 { " Ses dés ne rebondissent pas." } else if !triche && de(false) == (6, 6) { " Un dé tourne longtemps sur lui-même." } else { "" };
            return (a.0 + a.1 > b.0 + b.1, triche, format!("Tu fais {} et {}. {} fait {} et {}.{bruit}", a.0, a.1, self.w.nom(q), b.0, b.1));
        }
    }

    pub(super) fn jouer_son_or(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Plomb => { self.des_plombes = true; self.noter("Un peu de plomb sous le six. « Je ne t'ai rien vendu », dit-on dans ton dos.".into()); }
            Offre::Table(q) => { self.tapis = None; if self.encore_la(q) { self.s_attabler(q, String::new()); } }
            Offre::Debout => { self.tapis = None; self.noter("Tu te lèves. Quelqu'un prend ta place avant qu'elle refroidisse.".into()); }
            Offre::Jeter(q, n, plomb) => {
                if !self.encore_la(q) { return; }
                let n = n.min(self.w.personnes[moi].or()).min(self.w.personnes[q].or());
                let coups = self.tapis.filter(|t| t.contre == q).map_or(0, |t| t.coups);
                if plomb && self.alea.pct((4 + self.w.personnes[q].traits.ruse / 6 + 7 * coups - self.w.savoir(moi, Savoir::Discretion) / 5).clamp(3, 80)) { return self.etre_pris_a_tricher(q); }
                if plomb { self.pratiquer(moi, Savoir::Discretion, 30); }
                let (gagne, triche, t) = self.lancer(q, plomb);
                let (de, a) = if gagne { (q, moi) } else { (moi, q) };
                self.w.payer(Bourse::Personne(de), Bourse::Personne(a), n);
                if gagne { self.w.perdre_aux_des(q, moi, n, l); }
                self.tapis = Some(Tapis { contre: q, triche, pris: if gagne { 0 } else { n }, coups: coups + 1 });
                self.s_attabler(q, format!("{t} {}", if gagne { format!("Tu ramasses {}.", pieces(n)) } else { format!("Tu perds {}.", pieces(n)) }));
            }
            Offre::Bride(q, sien) => {
                let Some(a) = self.w.bete_de(if sien { q } else { moi }, Betail::Cheval).filter(|_| self.encore_la(q)) else { return };
                let nom = self.w.animaux[a].nom.clone();
                let (gagne, triche, t) = self.lancer(q, false);
                let cause = self.w.animaux[a].acquis;
                let or = CHEVAL.min(self.w.personnes[q].or());
                let mots = match (sien, gagne) {
                    (true, true) => { self.w.gagner_un_cheval(moi, q, a, l, cause); format!("{nom} est à toi. {} sort lui parler à l'oreille.", self.w.nom(q)) }
                    (true, false) => { self.w.payer(Bourse::Personne(moi), Bourse::Personne(q), CHEVAL); format!("{nom} reste à l'écurie, et tes pièces aussi.") }
                    (false, true) => { self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), or); format!("{nom} ne saura jamais. Tu ramasses {}.", pieces(or)) }
                    (false, false) => { self.w.gagner_un_cheval(q, moi, a, l, cause); format!("Dehors, {nom} s'en va au pas, sans comprendre.") }
                };
                self.rassembler();
                self.tapis = Some(Tapis { contre: q, triche, pris: if gagne { 0 } else { CHEVAL }, coups: 1 });
                self.s_attabler(q, format!("{t} {mots}"));
            }
            Offre::Toit(q) => {
                if !self.encore_la(q) || self.foyer.is_none() { return; }
                let or = self.w.personnes[q].or();
                let (gagne, _, t) = self.lancer(q, false);
                if gagne {
                    self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), or);
                    self.w.perdre_aux_des(q, moi, or, l);
                    self.tapis = None;
                    return self.noter(format!("{t} La salle entière souffle. {}, et ton toit. Lève-toi, maintenant.", majuscule(&pieces(or))));
                }
                self.w.jouer_sa_maison(q, moi, l, None);
                self.foyer = None;
                self.noter(format!("{t} Personne ne rit. Tu poses la clé sur la table. {} ne la prend pas tout de suite.", self.w.nom(q)));
            }
            Offre::Dessous(q) => {
                let Some(t) = self.tapis.take().filter(|t| t.contre == q) else { return };
                let Some(j) = self.indice(q) else { return };
                if t.triche {
                    let e = self.w.prendre_a_tricher(q, moi, l, &[]);
                    let n = (t.pris * 2).min(self.w.personnes[q].or());
                    self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), n);
                    self.w.reputer(moi, Renom::Juste, 8, e);
                    self.noter(format!("Du plomb. Le silence, puis les bancs qu'on repousse. {} te rend {} avant qu'on lui demande.", self.w.nom(q), pieces(n)));
                    if self.w.personnes[q].traits.courage > 60 { self.engager(j, moi, false); }
                    return;
                }
                let e = self.w.agresser(moi, q);
                self.noter(format!("De l'os. Rien que de l'os. {} regarde ses dés, coupés en deux.", self.w.nom(q)));
                if self.w.personnes[q].traits.courage > 40 { self.ouvrir_une_rixe(moi, q, e); }
            }
            Offre::Coude(q) => {
                if !self.encore_la(q) { return; }
                let v = [3, 10].into_iter().filter(|&n| self.w.personnes[moi].or() >= n && self.w.personnes[q].or() >= n).map(|n| (pieces(n), 0, Offre::Serrer(q, n))).collect::<Vec<_>>();
                if v.is_empty() { return self.noter("Il faut trois pièces chacun sur la table, au moins.".into()); }
                let mots = match self.w.vigueur(q) - self.w.vigueur(moi) { ..-15 => "Tu en as vu de plus gros.", -15..15 => "Vos mains font la même taille.", _ => "Sa main avale la tienne." };
                self.proposer(format!("Le coude sur la table, face à {}", self.w.nom(q)), mots.into(), v);
            }
            Offre::Serrer(q, n) => { let air = self.alea.i32(0, 2); self.bras = Some(Bras { lui: q, mise: n, penche: 0, reprises: 0, air }); self.tenir_le_bras(String::new()); }
            Offre::Pousser(k) => self.pousser(k),
            _ => {}
        }
    }

    fn etre_pris_a_tricher(&mut self, q: Pid) {
        let (moi, l) = (self.moi, self.lieu);
        let e = self.w.prendre_a_tricher(moi, q, l, &[]);
        let n = self.w.personnes[moi].or().min(12);
        self.w.payer(Bourse::Personne(moi), Bourse::Personne(q), n);
        (self.tapis, self.des_plombes, self.interdit_de_table) = (None, false, Some((l, self.w.date)));
        self.noter(format!("Une main se pose sur la tienne. {} a compté les six. On te prend tes dés, {}, et ta place.", self.w.nom(q), pieces(n)));
        if self.w.personnes[q].traits.courage > 40 { self.ouvrir_une_rixe(q, moi, e); }
    }
    /// Les bancs s'écartent.
    fn ouvrir_une_rixe(&mut self, a: Pid, b: Pid, e: Eid) {
        let (Some(i), Some(j)) = (self.indice(a), self.indice(b)) else { return };
        for k in [i, j] { self.corps[k].dedans = None; }
        let mut q = Querelle::new(vec![a], vec![b], e);
        q.vue = true;
        self.querelles.push(q);
        self.engager(if a == self.moi { j } else { i }, self.moi, false);
    }

    /// Lire son visage, et choisir. Forcer quand il souffle, attendre quand il force, parler quand il se concentre.
    fn tenir_le_bras(&mut self, avant: String) {
        let Some(b) = self.bras else { return };
        let air = match b.air { 0 => "Les veines de son cou gonflent.", 1 => "Son souffle passe par la bouche.", _ => "Ses yeux ne quittent pas les tiens." };
        let ou = match b.penche { 2.. => "Sa main est à un doigt du bois.", 1 => "Son poignet plie.", 0 => "Rien ne bouge.", -1 => "Ton poignet plie.", _ => "Ta main est à un doigt du bois." };
        self.proposer(format!("Bras de fer, {}", self.w.nom(b.lui)), format!("{avant} {ou} {air}").trim().into(), vec![("tout donner".into(), 0, Offre::Pousser(0)), ("tenir, et attendre".into(), 0, Offre::Pousser(1)), ("lui parler de sa mère".into(), 0, Offre::Pousser(2))]);
    }
    fn pousser(&mut self, k: u8) {
        let Some(mut b) = self.bras.take().filter(|b| self.encore_la(b.lui)) else { return };
        let (moi, l) = (self.moi, self.lieu);
        let force = self.w.vigueur(moi) - self.w.vigueur(b.lui) + self.alea.i32(-40, 40);
        let force = if force > 25 { 1 } else if force < -25 { -1 } else { 0 };
        let (n, mots) = match (k, b.air) {
            (0, 1) => (2, "Tu mets tout, et ça vient."), (0, 0) => (force, "Vous poussez tous les deux. La table craque."), (0, _) => (-1, "Tu pousses dans un mur, et le mur attendait ça."),
            (1, 0) => (1, "Tu laisses passer. Sa force s'use sur toi."), (1, 1) => (0, "Vous soufflez."), (1, _) => (force.min(0), "Vous vous regardez."),
            (_, 2) => (1, "Un sourcil se lève. C'est assez."), (_, 0) => (-1, "Trop de sang aux oreilles pour t'entendre."), _ => (0, "« Garde ton souffle. »"),
        };
        b.penche += n;
        b.reprises += 1;
        b.air = self.alea.i32(0, 2);
        if b.penche.abs() < 3 && b.reprises < 7 { self.bras = Some(b); return self.tenir_le_bras(mots.into()); }
        let gagne = if b.penche == 0 { self.w.vigueur(moi) >= self.w.vigueur(b.lui) } else { b.penche > 0 };
        let (g, d) = if gagne { (moi, b.lui) } else { (b.lui, moi) };
        let n = self.w.payer(Bourse::Personne(d), Bourse::Personne(g), b.mise);
        let e = self.w.gagner_au_bras(g, d, l);
        let fair = self.w.personnes[b.lui].traits.honneur > 40;
        self.w.retenir(b.lui, moi, if fair { 14 } else if gagne { -12 } else { 5 }, e, "un bras de fer".into());
        self.noter(if gagne { format!("{mots} Le bois sonne. {} secoue sa main, et compte {}.", self.w.nom(b.lui), pieces(n)) } else { format!("{mots} Le bois sonne, sous tes doigts à toi. {} de moins, et des rires.", majuscule(&pieces(n))) });
    }
}
