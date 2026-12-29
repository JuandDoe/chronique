//! Chercher qui a tué quelqu'un : l'herbe où il était, ce que disent les voisins, ce qu'ils ne disent pas. Rien ne nous dira si nous avons raison.
//! Ce que savent les témoins, et les enquêtes des habitants, sont dans `sim/enquetes.rs`.
//!
//! Repères : Qui a tué (`Enquete`, `Indice`, `Dit`) : témoins qui voient, confondent, couvrent ou mentent ; la trace sur place, le carnet (`I`). Le jeu ne dit jamais si le nom était le bon. Aussi : `src/sim/enquetes.rs`, `jeu/src/enquete.rs`.

use super::*;

/// Là où l'on a trouvé quelqu'un.
#[derive(Clone, Copy, Debug)]
pub struct Trace { pub victime: Pid, pub x: i32, pub y: i32, vue: bool }

/// Ce que nous avons entendu, mot pour mot.
#[derive(Clone, Debug)]
pub(super) struct Deposition { victime: Pid, de: Option<Pid>, mots: String, presse: bool }

impl Bulle {
    /// Les endroits où l'on a trouvé des morts, tant qu'il en reste quelque chose.
    pub(super) fn poser_les_traces(&mut self) {
        let morts: Vec<Pid> = if self.route.is_some() { vec![] } else { self.w.morts_sans_nom(self.lieu).iter().filter(|m| m.tueur != self.moi).map(|m| m.victime).collect() };
        self.traces.retain(|t| morts.contains(&t.victime));
        for v in morts {
            if self.traces.iter().any(|t| t.victime == v) { continue; }
            if let Some((x, y)) = self.ou_l_on_a_trouve(v) { self.traces.push(Trace { victime: v, x, y, vue: false }); }
        }
    }
    /// Dehors, près d'une porte, toujours au même endroit, et jamais derrière une maison.
    fn ou_l_on_a_trouve(&self, v: Pid) -> Option<(i32, i32)> {
        if let Some(d) = self.depouilles.iter().find(|d| d.qui == v) { return Some((d.x, d.y)); }
        let portes: Vec<(i32, i32)> = self.plan.batiments.iter().map(|b| b.porte).collect();
        if portes.is_empty() { return None; }
        (0..portes.len()).find_map(|k| self.pres_de(v, portes[(v * 7 + k) % portes.len()], &portes))
    }
    fn pres_de(&self, v: Pid, (px, py): Case, portes: &[Case]) -> Option<(i32, i32)> {
        (3..9).flat_map(|r| (0..8).map(move |k| (r, (k + v) % 8))).map(|(r, k)| { let d = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][k]; (px + d.0 * r, py + d.1 * r) })
            .find(|&c| self.plan.sol(c).passe() && !portes.contains(&c) && (0..8).all(|k| self.plan.dans((c.0, c.1 + k)).is_none())).map(|c| (c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2))
    }

    /// On s'est arrêté devant : l'herbe est brune, et personne ne marche dessus.
    pub(super) fn devant_une_trace(&mut self) {
        if self.traces.is_empty() || self.comptoir.is_some() || self.mene != self.moi { return; }
        let Some(i) = self.indice(self.moi).filter(|&i| self.corps[i].chemin.is_empty() && self.tranquille(i)) else { return };
        let ici = self.ou(i);
        let Some(k) = self.traces.iter().position(|t| (t.x - ici.0).abs().max((t.y - ici.1).abs()) < CASE * 3 / 2) else {
            // On s'éloigne : au retour, on regardera de nouveau.
            for t in &mut self.traces { t.vue = false; }
            return;
        };
        if std::mem::replace(&mut self.traces[k].vue, true) { return; }
        let v = self.traces[k].victime;
        if self.w.enquete_de(self.moi, v).is_some_and(|i| self.w.enquetes[i].nomme.is_some() || self.w.enquetes[i].indices.iter().any(|d| d.de.is_none())) { return; }
        self.proposer(self.w.nom(v), format!("C'est ici qu'on a trouvé {}. L'herbe est brune. Quelqu'un a laissé une chandelle.", self.w.nom(v)), vec![("chercher dans l'herbe, une heure".into(), 0, Offre::Fureter(v))]);
    }

    /// Le mort dont q peut nous parler, quand nous cherchons, ou quand on pourrait chercher.
    pub(super) fn parler_des_morts(&self, q: Pid) -> Option<Choses> {
        let (w, moi) = (&self.w, self.moi);
        if self.route.is_some() || self.guide(q) || w.age(q) < 12 { return None; }
        let mut c: Choses = vec![];
        for m in w.morts_sans_nom(self.lieu) {
            if m.tueur != moi && w.proche(q, m.victime) >= 2 && w.enquete_de(moi, m.victime).is_none() { c.push((format!("demander comment {} est mort{}", w.nom(m.victime), w.e(m.victime)), 0, Offre::Chercher(m.victime))); }
        }
        for (i, x) in w.enquetes.iter().enumerate().filter(|(_, x)| x.qui == moi && x.nomme.is_none() && w.personnes[x.victime].lieu == self.lieu) {
            let (v, mort) = (x.victime, de(&w.nom(x.victime)));
            match x.indices.iter().find(|d| d.de == Some(q)) {
                None => c.push((format!("demander ce qu'on sait de la mort {mort}"), 0, Offre::Interroger(q, v))),
                Some(_) if !self.depositions.iter().any(|d| d.victime == v && d.de == Some(q) && d.presse) => c.push((format!("insister, pour la mort {mort}"), 0, Offre::Insister(q, v))),
                _ => {}
            }
            let noms = w.soupcons(i);
            if noms.iter().any(|s| s.1 == q && s.0 >= 3) && w.adulte(q) && !x.indices.iter().any(|d| d.de == Some(q) && d.contre == Some(q)) { c.push((format!("lui dire en face ce qu'on raconte sur la mort {mort}"), 0, Offre::Confronter(q, v))); }
            if w.proche(q, v) >= 2 && w.adulte(q) { for (_, y) in noms.into_iter().filter(|s| s.1 != q).take(3) { c.push((format!("lui donner un nom : {}", w.nom(y)), 0, Offre::Designer(q, y, v))); } }
        }
        (!c.is_empty()).then_some(c)
    }

    fn retenir_les_mots(&mut self, victime: Pid, de: Option<Pid>, mots: &str, presse: bool) {
        match self.depositions.iter_mut().find(|d| d.victime == victime && d.de == de) {
            Some(d) => { d.presse = presse; if d.mots != mots { d.mots = format!("{} Puis : {mots}", d.mots); } }
            None => self.depositions.push(Deposition { victime, de, mots: mots.into(), presse }),
        }
    }
    fn en_clair(&self, t: &str) -> String { Plume::new(&self.w).texte(t, false) }

    pub(super) fn enqueter(&mut self, o: Offre) {
        let moi = self.moi;
        let mort = match o { Offre::Fureter(v) | Offre::Chercher(v) | Offre::Interroger(_, v) | Offre::Insister(_, v) | Offre::Confronter(_, v) | Offre::Designer(_, _, v) => v, Offre::Deposer(k, y) => return self.repondre_a(k, y), Offre::Avouer(k) => return self.tout_avouer(k), _ => return };
        let i = match self.w.enquete_de(moi, mort) {
            Some(i) => i,
            None => {
                let Some(m) = self.w.morts_sans_nom(self.lieu).into_iter().find(|m| m.victime == mort) else { return };
                let i = self.w.enqueter(moi, &m, m.evt);
                self.noter(format!("Tu veux savoir comment {} est mort{}. I : ce que tu as entendu.", self.w.nom(mort), self.w.e(mort)));
                i
            }
        };
        let nom = self.w.nom(mort);
        match o {
            Offre::Fureter(_) => {
                if !self.s_appliquer(1) { return self.noter("On t'a dérangé. L'herbe attendra.".into()); }
                // Une heure a passé : le monde a pu bouger.
                let Some(i) = self.w.enquete_de(moi, mort) else { return };
                let d = self.w.relever(i);
                self.pratiquer(moi, Savoir::Discretion, 40);
                let t = if d.contre.is_some() { let t = self.w.paroles(i, d); self.en_clair(&t) } else { "De l'herbe, de la cire, les pas de tout le village. Rien qui parle.".into() };
                self.retenir_les_mots(mort, None, &t, false);
                self.noter(t);
            }
            Offre::Chercher(_) => {
                let accident = self.w.morts_sans_nom(self.lieu).iter().any(|m| m.victime == mort && m.accident);
                let t = if accident { format!("« Un accident, on m'a dit. {nom} connaissait ce chemin par cœur, pourtant. »") } else { format!("« On a trouvé {nom} au matin. Personne n'a rien vu. Personne ne me regarde, non plus. »") };
                self.noter(t);
            }
            Offre::Interroger(q, _) => {
                let d = self.w.repondre(i, q);
                let t = self.w.paroles(i, d);
                let t = self.en_clair(&t);
                self.retenir_les_mots(mort, Some(q), &t, false);
                self.parole = Some((q, t, self.tic));
            }
            Offre::Insister(q, _) => {
                let cede = self.w.insister(i, q);
                let d = *self.w.enquetes[i].indices.iter().find(|d| d.de == Some(q)).unwrap();
                let t = if cede && d.contre.is_none() { "« D'accord. Je n'ai rien vu. J'ai dit ça comme ça. »".into() }
                    else if cede { let t = self.w.paroles(i, d); self.en_clair(&t) }
                    else if let Some(y) = d.contre { format!("« Je te l'ai dit. {}. Et maintenant, laisse-moi. »", self.w.nom(y)) }
                    else { ["« J'ai répondu. »", "« Demande encore, et tu auras la même chose. »", "« Tu n'es pas le bailli. »"][q % 3].into() };
                self.retenir_les_mots(mort, Some(q), &t, true);
                self.parole = Some((q, t, self.tic));
            }
            Offre::Confronter(y, _) => {
                let avoue = self.w.confronter(i, y);
                let t = if avoue { let t = self.w.mots_de_l_aveu(y, mort); self.en_clair(&t) } else { ["« Qui a dit ça ? Donne-moi un nom. »", "« Fais attention à toi. Ce n'est pas une menace, c'est la saison. »", "« Moi ? » Un temps. « Moi ? »"][y % 3].into() };
                self.retenir_les_mots(mort, Some(y), &t, true);
                if avoue {
                    let pl = Plume::new(&self.w);
                    let avant: Vec<String> = self.w.remonter(self.w.enquetes[i].mort, 3).into_iter().map(|e| format!("{} ({})", pl.titre(e), an(self.w.evts[e].date))).collect();
                    if !avant.is_empty() { self.noter(format!("Et il parle longtemps. Avant cela, il y avait eu : {}.", avant.join(" ; avant encore, ")).replace("Et il parle", if self.w.femme(y) { "Et elle parle" } else { "Et il parle" })); }
                }
                self.parole = Some((y, t, self.tic));
            }
            Offre::Designer(k, y, _) => {
                if self.w.proche(k, y) == 3 { self.parole = Some((k, "« Sors de chez moi. »".into(), self.tic)); return; }
                let (_, n) = self.w.livrer_un_nom(i, k, y);
                let t = format!("« {}. » {} le répète, comme on goûte quelque chose.{}", self.w.nom(y), self.w.personnes[k].prenom, if n > 0 { format!(" Tu repars avec {}.", pieces(n)) } else { String::new() });
                self.parole = Some((k, t, self.tic));
                self.noter(format!("Tu as donné un nom pour la mort {}. Il ne t'appartient plus.", de(&nom)));
            }
            _ => {}
        }
    }

    // ---------- Quand c'est nous qu'on interroge ----------

    pub(super) fn etre_interroge(&mut self, k: Pid) {
        let moi = self.moi;
        let Some(x) = self.w.enquetes.iter().find(|x| x.qui == k && x.nomme.is_none() && x.indices.iter().all(|d| d.de != Some(moi))).cloned() else { return };
        let v = x.victime;
        let mut c: Choses = vec![("dire que tu n'as rien vu".into(), 0, Offre::Deposer(k, None))];
        let sus: Vec<Pid> = self.w.personnes[moi].croyances.keys().filter_map(|&r| match self.w.rumeurs[r].sujet { Sujet::Meurtre { tueur, victime } if victime == v && tueur != moi && self.w.vivant(tueur) => Some(tueur), _ => None }).collect();
        for &y in sus.iter().take(2) { c.push((format!("dire ce que tu sais : {}", self.w.nom(y)), 0, Offre::Deposer(k, Some(y)))); }
        for y in self.w.faux_coupables(moi, v).into_iter().filter(|&y| y != k && !sus.contains(&y) && !self.guide(y)).take(3) { c.push((format!("donner un nom au hasard des rancunes : {}", self.w.nom(y)), 0, Offre::Deposer(k, Some(y)))); }
        // Faute de rancune, il reste celui qu'on aime le moins.
        if c.len() < 2 && x.tueur != moi {
            let autre = self.w.par_lieu[self.lieu].iter().copied().filter(|&y| y != k && y != moi && self.w.adulte(y) && self.w.proche(k, y) < 3 && !self.guide(y)).min_by_key(|&y| (self.w.opinion(moi, y), y));
            if let Some(y) = autre { c.push((format!("donner un nom, n'importe lequel : {}", self.w.nom(y)), 0, Offre::Deposer(k, Some(y)))); }
        }
        if x.tueur == moi { c.push(("dire que c'est toi".into(), 0, Offre::Avouer(k))); }
        self.noter(format!("{} fait le tour des portes, et te demande où tu étais la nuit où {} est mort{}.", self.w.nom(k), self.w.nom(v), self.w.e(v)));
        self.proposer(self.w.nom(k), "« Je n'accuse personne. Je demande. »".into(), c);
    }
    fn repondre_a(&mut self, k: Pid, y: Option<Pid>) {
        let Some(i) = self.w.enquetes.iter().position(|x| x.qui == k && x.nomme.is_none() && x.indices.iter().all(|d| d.de != Some(self.moi))) else { return };
        let croit = self.w.repondre_au_voisin(i, y);
        self.parole = Some((k, if croit { "« Merci. » Un signe de tête, et la porte d'à côté." } else { "« Bien sûr. » On te regarde une seconde de trop." }.into(), self.tic));
    }
    fn tout_avouer(&mut self, k: Pid) {
        let Some(i) = self.w.enquetes.iter().position(|x| x.qui == k && x.nomme.is_none()) else { return };
        self.w.avouer(i);
        self.parole = Some((k, "Rien. Pas un mot. Puis des pas, qui s'éloignent vite.".into(), self.tic));
    }

    /// Ce que nous avons entendu, mort par mort. À nous de voir qui ment.
    pub fn carnet(&self) -> String {
        let w = &self.w;
        let mut o = String::from("CE QUE TU AS ENTENDU\n");
        for x in w.enquetes.iter().rev().filter(|x| x.qui == self.moi) {
            let v = x.victime;
            let mois = w.date - w.evts[x.mort].date;
            o += &format!("\n{}, à {}, il y a {}\n", w.nom(v), w.lieux[w.personnes[v].lieu].nom, match mois { 0 | 1 => "un mois".into(), n if n < 24 => format!("{n} mois"), n => format!("{} ans", n / 12) });
            for d in self.depositions.iter().filter(|d| d.victime == v) { o += &format!("    {} : {}\n", d.de.map_or("Là-bas".into(), |q| format!("{}{}", w.nom(q), if w.vivant(q) { "" } else { " †" })), d.mots); }
            if let Some(y) = x.nomme { o += &format!("    Tu as donné un nom : {}{}\n", w.nom(y), if w.vivant(y) { "" } else { " †" }); }
        }
        if !w.enquetes.iter().any(|x| x.qui == self.moi) { o += "\nRien encore. Il faut un mort, et quelqu'un qui le pleure.\n"; }
        o
    }
}
