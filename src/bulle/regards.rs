//! Ce que les gens pensent de nous, et pourquoi. Rien ne change ici : on montre ce que la chronique sait déjà.
//!
//! On ne lit pas dans les cœurs. L'air qu'on nous fait se voit ; la raison, on ne la connaît que si l'on y était tous les deux, ou si l'on s'est parlé.
//!
//! Repères : Ce que les gens pensent de nous et pourquoi (`regard()`, `raison()`), ce qu'on retrouve en revenant (`retrouver_le_lieu()`). On ne montre une raison que si le personnage peut la savoir.

use super::*;

impl Bulle {
    /// L'air que q nous fait, et sa raison si nous pouvons la savoir.
    pub fn regard(&self, q: Pid) -> Option<String> {
        let (w, moi) = (&self.w, self.moi);
        if q == moi || !w.vivant(q) || !w.vivant(moi) || w.age(q) < 5 || self.a_terre(q) { return None; }
        if self.trompe(q) { return Some(format!("Te prend pour {}", w.nom_pour(q, moi))); }
        let n = w.opinion(q, moi);
        let air = match n { ..=-60 => "Te hait", -59..=-25 => "T'en veut", -24..=-9 => "Se méfie de toi", 12..=34 => "T'aime bien", 35.. => "Tient à toi", _ => return None };
        Some(match self.raison(q, n > 0) { Some(r) => format!("{air} : {r}"), None => air.into() })
    }

    /// Ce qui pèse le plus dans ce que q pense de nous, du bon ou du mauvais côté.
    fn raison(&self, q: Pid, bonne: bool) -> Option<String> {
        let (w, moi) = (&self.w, self.moi);
        let su = |s: &Souvenir| self.entendus.contains(&q) || { let a = &w.evts[s.evt].acteurs; [q, moi].iter().all(|&p| a.iter().any(|x| x.1 == p)) };
        if let Some(s) = self.souvenir(q, bonne).filter(|s| su(s)) { return Some(Plume::new(w).texte(&s.motif, false)); }
        if bonne && w.proche(q, moi) >= 2 { return Some("vous êtes du même sang".into()); }
        let r = w.personnes[moi].renom.filter(|r| r.regard(&w.personnes[q].traits).signum() == if bonne { 1 } else { -1 });
        if let Some(r) = r { return Some(format!("on t'appelle {}", r.surnom(w.femme(moi)))); }
        if !bonne && w.personnes[moi].don == Don::Connu { return Some("tu portes le don".into()); }
        (!bonne && w.etranger(moi) && w.coutume(w.personnes[q].lieu, Usance::Etranger) < 0).then(|| "tu n'es pas d'ici".into())
    }
    fn souvenir(&self, q: Pid, bon: bool) -> Option<&Souvenir> {
        let w = &self.w;
        w.personnes[q].souvenirs.iter().filter(|s| s.cible == self.moi && if bon { w.poids_actuel(s) >= 8 } else { w.poids_actuel(s) <= -8 }).max_by_key(|s| (w.poids_actuel(s).abs(), s.evt))
    }

    /// Ce que q nous dit de ce que nous avons fait, s'il y a de quoi en parler.
    pub(super) fn se_souvenir_de_nous(&self, q: Pid) -> Option<String> {
        let w = &self.w;
        let n = w.opinion(q, self.moi);
        let s = self.souvenir(q, n > 0).filter(|_| !(-8..12).contains(&n))?;
        let quoi = majuscule(&Plume::new(w).texte(&s.motif, false));
        let k = (q + s.evt) % 3;
        Some(match n {
            ..=-40 => [format!("« {quoi}. Tu croyais que j'aurais oublié ? »"), format!("« {quoi}. Voilà ce que tu es. »"), format!("« Tu oses me parler ? {quoi}. »")][k].clone(),
            ..0 => [format!("« {quoi}. Alors parle, mais de loin. »"), format!("« J'ai de la mémoire. {quoi}. »"), format!("« {quoi}. On n'est pas quittes. »")][k].clone(),
            _ => [format!("« {quoi}. Ça ne s'oublie pas. »"), format!("« Toi, entre. {quoi}, ce n'est pas rien. »"), format!("« {quoi}. Je le raconte encore. »")][k].clone(),
        })
    }

    // ---------- Partir, revenir ----------

    pub(super) fn laisser_le_lieu(&mut self) { if self.route.is_none() { self.laisses.insert(self.lieu, (self.w.date, self.w.evts.len())); } }

    /// De retour : ce qui est arrivé ici sans nous, et d'abord ce qui vient de nous.
    pub(super) fn retrouver_le_lieu(&mut self) {
        if self.route.is_some() { return; }
        let l = self.lieu;
        let Some((date, avant)) = self.laisses.remove(&l) else {
            // La première fois, on regarde comment c'est bâti.
            if self.w.lieux[l].hameau.is_none() { let t = Plume::new(&self.w).texte(&Allure::de(&self.w, l).mots(l), false); self.noter(t); }
            return;
        };
        let (w, moi) = (&self.w, self.moi);
        let nous: Vec<Pid> = self.vies.iter().map(|v| v.qui).collect();
        let suites = w.suites_de(&nous, self.vies.first().map_or(date, |v| v.debut));
        let acte = |e: Eid| w.evts[e].acteurs.iter().any(|a| a.0 == Role::Acteur && nous.contains(&a.1));
        // D'une cause à l'autre, jusqu'à ce que nous avons fait.
        let origine = |mut e: Eid| loop { if acte(e) { return Some(e); } e = w.evts[e].causes.iter().copied().filter(|&c| c < e && suites[c]).max()?; };
        let mut v: Vec<Eid> = (avant..w.evts.len()).filter(|&e| w.evts[e].lieu == l && !acte(e) && w.evts[e].poids >= 8).collect();
        v.sort_by_key(|&e| (!suites[e], std::cmp::Reverse(w.evts[e].poids), e));
        let pl = Plume::new(w);
        let mut lignes: Vec<String> = v.iter().filter(|&&e| suites[e]).take(2).filter_map(|&e| Some(format!("En ton absence : {}. C'est la suite de ceci : {}.", pl.titre(e), pl.titre(origine(e)?)))).collect();
        // Ce qui a fait du bruit jusqu'ici, on l'a déjà su en route.
        if lignes.len() < 2 { lignes.extend(v.iter().find(|&&e| !suites[e] && (14..38).contains(&w.evts[e].poids)).map(|&e| format!("En ton absence : {}.", pl.titre(e)))); }
        let neuf = |bon: bool| -> Vec<Pid> {
            let mut v: Vec<Pid> = w.par_lieu[l].iter().copied().filter(|&q| q != moi && !self.guide(q) && w.adulte(q) && !self.trompe(q) && self.souvenir(q, bon).is_some_and(|s| w.date - s.date <= 24) && if bon { w.opinion(q, moi) >= 25 } else { w.opinion(q, moi) <= -25 }).collect();
            v.sort_by_key(|&q| (-w.opinion(q, moi).abs(), q));
            v
        };
        let noms = |v: &[Pid]| match v { [a] => w.nom(*a), [a, b] => format!("{} et {}", w.nom(*a), w.nom(*b)), [a, r @ ..] => format!("{} et {} autres", w.nom(*a), r.len()), [] => String::new() };
        // On ne remarque un visage changé que si l'on a vraiment été absent.
        let (mal, bien) = if w.date - date < 2 { (vec![], vec![]) } else { (neuf(false), neuf(true)) };
        if !mal.is_empty() { lignes.push(format!("On se tait quand tu passes. {} {} rien oublié.", noms(&mal), if mal.len() > 1 { "n'ont" } else { "n'a" })); }
        if !bien.is_empty() { lignes.push(format!("{} {} de loin.", noms(&bien), if bien.len() > 1 { "te saluent" } else { "te salue" })); }
        for t in lignes { self.noter(t); }
    }
}
