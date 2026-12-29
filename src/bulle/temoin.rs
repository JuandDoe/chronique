//! Regarder le monde sans y être : aller d'un village à l'autre, s'attacher à quelqu'un, l'entendre parler, le voir vieillir, et entrer dans sa vie si l'envie en vient.
//! Un témoin n'est personne. Il ne touche à rien, et rien ne le regarde : `moi` est un mort d'autrefois, que tout le monde a oublié.
//!
//! Repères : `regarder()` ouvre la fenêtre, `assister()` ne laisse passer que les ordres d'un témoin, `qui_regarder()` dit où il se passe quelque chose. L'image se centre sur `au_centre()`, jamais sur `mene`.

use super::*;

/// Ce qui mérite qu'on y aille : le poids d'un événement, et combien de mois il reste frais.
const GRAVE: i32 = 22;
const FRAIS: i32 = 8;

impl Bulle {
    /// Ouvre une fenêtre sur ce lieu. Rien si ce monde est si jeune que personne n'y est mort.
    pub fn regarder(w: Monde, lieu: Lid) -> Option<Bulle> {
        let ombre = w.personnes.iter().position(|p| p.mort.is_some() && p.maison.is_none())?;
        let mut b = Bulle::vide(w, lieu, ombre);
        b.devenir_temoin();
        b.s_installer(lieu);
        Some(b)
    }

    /// Au milieu de l'écran : celui qu'on dirige, ou celui qu'on suit.
    pub fn au_centre(&self) -> Pid { if self.temoin { self.suivi().unwrap_or(self.moi) } else { self.mene } }
    /// Celui qu'on suit des yeux.
    pub fn suivi(&self) -> Option<Pid> { self.suivi.filter(|&q| self.w.vivant(q)) }

    fn devenir_temoin(&mut self) {
        self.tout_laisser();
        (self.temoin, self.suivi, self.w.joueur, self.mene) = (true, None, None, self.moi);
        self.w.visites.clear();
        self.w.suite.clear();
    }

    /// Ce qu'un témoin peut demander. Le reste ne s'adresse à personne.
    pub(super) fn assister(&mut self, o: Ordre) {
        if !self.temoin { self.devenir_temoin(); }
        match o {
            Ordre::Voir(l) if l < self.w.lieux.len() => { self.suivi = None; self.s_installer(l); }
            Ordre::Suivre(q) if q < self.w.personnes.len() && self.w.vivant(q) => {
                let l = self.w.personnes[q].lieu;
                self.suivi = Some(q);
                if l != self.lieu || self.route.is_some() { self.s_installer(l); }
                self.causerie = None;
            }
            Ordre::Attendre => self.laisser_passer_un_an(),
            Ordre::Incarner(q) if self.w.vie_libre(q) => { self.temoin = false; self.suivi = None; self.reprendre(q); }
            Ordre::Renaitre => {
                (self.temoin, self.suivi) = (false, None);
                self.renaitre_ici();
            }
            _ => {}
        }
    }

    /// Il voit le pays de haut : tous les villages, à qui ils sont ce mois-ci, et les routes.
    fn tout_voir(&mut self) {
        let w = &self.w;
        for (l, x) in w.lieux.iter().enumerate() {
            self.carte.insert(l, Repere { x: x.x, y: x.y, maitre: x.proprietaire, date: w.date, vu: true });
            for &v in &x.voisins { let v = w.etape(l, v); self.chemins.insert((l.min(v), l.max(v))); }
        }
    }

    /// Le décor d'ici, avec les gens d'ici.
    fn s_installer(&mut self, l: Lid) {
        for c in std::mem::take(&mut self.corps) { self.se_souvenir(&c); }
        self.oublier_la_scene();
        (self.lieu, self.causerie, self.parole) = (l, None, None);
        self.peupler();
        self.tout_voir();
        self.relire_les_humeurs();
        self.convoquer(self.w.evts.partition_point(|e| e.date < self.w.date));
        let t = match self.suivi() {
            Some(q) => format!("Tu regardes {}, {}.", self.w.nom(q), crate::sim::al(l)),
            None => format!("Tu regardes vivre {}.", crate::sim::tl(l)),
        };
        self.noter(Plume::new(&self.w).texte(&t, false));
    }

    /// Une année d'un coup, et ce qui en reste.
    fn laisser_passer_un_an(&mut self) {
        let avant = self.w.evts.len();
        for c in std::mem::take(&mut self.corps) { self.se_souvenir(&c); }
        self.oublier_la_scene();
        self.w.avancer(12);
        self.tic += 12 * JOUR;
        self.raconter_au_temoin(avant, 5);
        self.lever_les_yeux();
        let l = self.suivi().map_or(self.lieu, |q| self.w.personnes[q].lieu);
        self.s_installer(l);
    }

    /// Après chaque mois : ce que le pays a vécu de grave, et où est passé celui qu'on suit.
    pub(super) fn tourner_la_tete(&mut self, avant: Eid) {
        if !self.temoin { return; }
        self.tout_voir();
        self.raconter_au_temoin(avant, 2);
        self.lever_les_yeux();
        if let Some(l) = self.suivi().map(|q| self.w.personnes[q].lieu).filter(|&l| l != self.lieu) { self.s_installer(l); }
    }
    /// Celui qu'on suivait est mort : on le dit, et l'on reste là.
    fn lever_les_yeux(&mut self) {
        let Some(q) = self.suivi.filter(|&q| !self.w.vivant(q)) else { return };
        self.suivi = None;
        let x = &self.w.personnes[q];
        let t = Plume::new(&self.w).texte(&format!("{} est mort{}, à {} ans : {}.", self.w.nom(q), self.w.e(q), self.w.age(q), x.cause_mort), false);
        self.noter(t);
    }
    fn raconter_au_temoin(&mut self, avant: Eid, n: usize) {
        let w = &self.w;
        let mut v: Vec<(i32, Eid)> = (avant..w.evts.len()).filter(|e| !self.sues.contains(e)).map(|e| (w.evts[e].poids + if w.evts[e].acteurs.iter().any(|a| Some(a.1) == self.suivi) { 100 } else { 0 }, e)).filter(|x| x.0 >= GRAVE).collect();
        v.sort_unstable_by_key(|&(p, e)| (std::cmp::Reverse(p), e));
        v.truncate(n);
        v.sort_unstable_by_key(|x| x.1);
        let pl = Plume::new(w);
        let lignes: Vec<String> = v.iter().map(|&(_, e)| format!("{} ({})", pl.titre(e), w.lieux[w.evts[e].lieu].nom)).collect();
        for t in lignes { self.noter(t); }
        self.sues.extend(v.into_iter().map(|x| x.1));
    }

    /// Quelqu'un d'ailleurs à qui il vient d'arriver quelque chose, du plus grave au moins grave. Ceux qu'on suit déjà, ou qu'on a sous les yeux, n'y sont pas.
    pub fn qui_regarder(&self) -> Vec<(Pid, Eid)> {
        let w = &self.w;
        let mut v: Vec<(i32, Eid, Pid)> = w.evts.iter().enumerate().rev().take_while(|(_, e)| w.date - e.date <= FRAIS).filter(|(_, e)| e.poids >= GRAVE)
            .filter_map(|(i, e)| e.acteurs.iter().map(|a| a.1).find(|&q| w.vivant(q) && w.adulte(q) && w.personnes[q].lieu != self.lieu && Some(q) != self.suivi).map(|q| (e.poids, i, q))).collect();
        v.sort_unstable_by_key(|&(p, e, q)| (std::cmp::Reverse(p), std::cmp::Reverse(e), q));
        let mut vus = std::collections::BTreeSet::new();
        v.into_iter().filter(|x| vus.insert(x.2)).map(|(_, e, q)| (q, e)).take(9).collect()
    }

    /// D'où l'on tend l'oreille : près de nous, ou de celui qu'on suit, ou du milieu de la place.
    pub(super) fn oreille(&self) -> Option<usize> {
        if !self.temoin { return self.indice(self.moi); }
        self.suivi().and_then(|q| self.indice(q)).or_else(|| (0..self.corps.len()).filter(|&i| self.corps[i].dedans.is_none()).min_by_key(|&i| (self.ecart(i, Self::repere(0, CENTRE)), i)))
    }
}
