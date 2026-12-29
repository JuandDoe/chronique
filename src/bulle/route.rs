//! Changer d'endroit. Entre deux villages, la route est un vrai lieu qu'on traverse à pied, avec ce qu'on y trouve.

use super::*;
use std::mem::take;

impl Bulle {
    /// p vit-il à l'endroit où l'on est ? Sur la route, personne n'est chez soi.
    pub(super) fn habite_ici(&self, p: Pid) -> bool { self.route.is_none() && self.w.personnes[p].lieu == self.lieu && !self.w.dans_les_bois(p) }

    /// Le nom de l'endroit, pour l'afficher.
    pub fn endroit(&self) -> String {
        if let Some(b) = &self.bataille {
            use crate::sim::Motif;
            let l = b.champ.lieu;
            let t = match b.champ.motif {
                Motif::Convoi(_) => format!("L'arbre en travers, route {}", crate::sim::dl(l)),
                Motif::Siege(_) => format!("Les murs {}", crate::sim::dl(l)),
                Motif::Guerre(_) => format!("Bataille {}", crate::sim::dl(l)), Motif::Emeute(_) => format!("Émeute {}", crate::sim::al(l)), Motif::Voiles(_) => format!("Le quai {}", crate::sim::dl(l)), _ => format!("Assaut contre {}", crate::sim::tl(l)) };
            return Plume::new(&self.w).texte(&t, false);
        }
        if let Some(h) = self.hors { return self.nom_du_pays(h); }
        match self.route { None => self.w.lieux[self.lieu].nom.clone(), Some((_, vers)) => Plume::new(&self.w).texte(&format!("Route {}", crate::sim::dl(vers)), false) }
    }
    pub fn terrain(&self) -> Terrain {
        if let Some(n) = self.pays() { return match n { Nature::Bois => Terrain::Foret, Nature::Marais => Terrain::Vallee, Nature::Col => Terrain::Montagne, Nature::Lande => Terrain::Plaine }; }
        let t = |l: Lid| self.w.lieux[l].terrain;
        match self.route { None => t(self.lieu), Some((a, b)) => if matches!(t(a), Terrain::Foret | Terrain::Montagne) { t(a) } else { t(b) } }
    }

    /// Un passage large : personne ne vise la case du milieu.
    fn au_bord(bout: Case, c: Case) -> bool {
        let (dx, dy) = ((bout.0 - c.0).abs(), (bout.1 - c.1).abs());
        let (fond, large) = if bout.0 == 0 || bout.0 == COTE - 1 { (dx, dy) } else { (dy, dx) };
        fond <= 4 && large <= 12
    }

    /// Le joueur atteint-il le bord ? Alors il s'en va.
    pub(super) fn voyager(&mut self) {
        let Some(i) = self.indice(self.moi).filter(|&i| !self.sonne(i)) else { return };
        let ici = self.case(i);
        // Longer le bord n'est pas partir : il faut que ce soit là qu'on aille.
        let but = self.corps[i].chemin.first().copied().unwrap_or(ici);
        if self.hors.is_some() { return self.sortir_du_chemin(i, ici, but); }
        let Some(&(l, _)) = self.plan.sorties.iter().find(|s| Self::au_bord(s.1, ici) && Self::au_bord(s.1, but)) else { return self.sortir_du_chemin(i, ici, but) };
        if self.route.is_none() && self.retenu_a_la_barriere(i) { return; }
        match self.route { None => self.prendre_la_route(l), Some((de, _)) => self.atteindre(l, l == de) }
    }

    /// Vide l'endroit qu'on quitte. Rend le corps de ceux qui voyagent, et ceux qui nous poursuivent.
    pub(super) fn quitter(&mut self) -> (Vec<Corps>, Vec<Pid>) {
        self.laisser_le_lieu();
        let ici = self.ou(self.indice(self.moi).unwrap());
        // À cheval, seul un autre cavalier nous rattrape.
        let sellé = self.a_cheval(self.moi);
        let suiveurs: Vec<Pid> = (0..self.corps.len()).filter(|&k| {
            let c = &self.corps[k];
            if sellé && !self.a_cheval(c.qui) { return false; }
            !self.guide(c.qui) && !self.sonne(k) && c.sante.jambes_perdues() == 0 && self.ecart(k, ici) < 15 * CASE && (c.combat.contre.is_some_and(|q| self.guide(q)) || self.hostile(c.qui))
        }).map(|k| self.corps[k].qui).collect();
        for q in self.bande.clone().into_iter().chain(self.escorte.map(|x| x.qui)) {
            if self.indice(q).is_some_and(|k| !self.sonne(k)) { continue; }
            self.w.abandonner(self.moi, q, self.lieu);
            let t = format!("Tu laisses {} derrière toi.", self.w.nom(q));
            self.noter(t);
            if self.bande.contains(&q) { self.quitter_la_bande(q); } else { self.escorte = None; }
        }
        // Ceux qu'on laisse se vider de leur sang ne nous attendront pas.
        let perdus: Vec<Pid> = self.corps.iter().filter(|c| !self.guide(c.qui) && c.sante.sonne != 0 && c.sante.mourra()).map(|c| c.qui).collect();
        for v in perdus { self.trepasser(v); }
        let mut avec = vec![];
        for mut c in take(&mut self.corps) {
            if self.guide(c.qui) { (c.combat, c.cible, c.fait, c.dedans) = (c.combat.apaise(), None, Fait::Attend, None); c.chemin.clear(); avec.push(c); }
            else { self.se_souvenir(&c); }
        }
        self.querelles.retain(|q| suiveurs.iter().any(|p| q.a.contains(p) || q.b.contains(p)));
        let poursuite = take(&mut self.querelles);
        self.oublier_la_scene();
        self.querelles = poursuite;
        (avec, suiveurs)
    }

    /// Ses blessures et son arme l'attendent, pour quand on le reverra.
    pub(super) fn se_souvenir(&mut self, c: &Corps) {
        if !c.sante.intacte() || c.sante.marquee() || c.arme != Arme::de(self.w.personnes[c.qui].metier) || c.harnois != self.harnois_de(c.qui) { self.absents.insert(c.qui, (self.tic, c.sante.clone(), c.arme, c.harnois)); }
    }

    /// Ce qui n'avait de sens qu'à l'endroit qu'on quitte.
    pub(super) fn oublier_la_scene(&mut self) {
        (self.hors, self.egare) = (None, None);
        self.curiosites.clear();
        self.abandonner_le_feu();
        self.quitter_le_cercle(true);
        self.gant = None;
        self.quitter_la_bataille();
        self.querelles.clear();
        self.depouilles.clear();
        self.betes.clear();
        self.fleches.clear();
        self.coups.clear();
        (self.groupe, self.interlocuteur) = (None, None);
        self.tiennent.clear();
        self.consignes.clear();
        self.pieces.clear();
        self.coffre = None;
        (self.seuil, self.comptoir, self.labeur) = (None, None, None);
    }

    /// Les heures de marche qu'on ne montre pas. La nuit de la chronique peut tomber en chemin.
    fn marche(&mut self, a: Lid, b: Lid, avec: &mut [Corps]) {
        let (x, y) = (&self.w.lieux[a], &self.w.lieux[b]);
        let heures = ((((x.x - y.x).pow(2) + (x.y - y.y).pow(2)) as u32).isqrt() as u64 / 80).clamp(1, 4);
        let heures = if avec.iter().all(|c| self.a_cheval(c.qui)) { heures.div_ceil(2) } else { heures };
        self.passer_des_heures(heures, avec);
    }
    pub(super) fn passer_des_heures(&mut self, heures: u64, avec: &mut [Corps]) {
        for _ in 0..heures {
            self.tic += HEURE - self.tic % HEURE;
            if self.tic % JOUR == 3 * HEURE { self.mois(); }
            self.grelotter();
            for c in avec.iter() { if self.w.malade(c.qui) { if let Some(m) = self.w.malades.iter_mut().find(|m| m.qui == c.qui) { m.forces = (m.forces - 2).max(1); } } }
            for c in avec.iter_mut() { c.sante.guerir(2); }
        }
    }

    /// Pose ceux qui voyagent à quelques pas du bord, du côté de ce lieu.
    pub(super) fn poser(&mut self, avec: Vec<Corps>, cote: Lid) {
        let s = self.plan.sorties.iter().position(|s| s.0 == cote).or_else(|| { let l = self.w.au_dela(self.lieu, cote); self.plan.sorties.iter().position(|s| s.0 == l) }).unwrap_or(0);
        let c = self.pas_du_bord(s);
        for mut k in avec {
            if !self.w.vivant(k.qui) { continue; }
            (k.x, k.y) = Self::repere(k.qui, c);
            k.pause = 0;
            let i = self.corps.partition_point(|x| x.qui < k.qui);
            self.corps.insert(i, k);
        }
    }
    /// Assez loin du bord pour ne pas repartir aussitôt, et sur le chemin de la suite.
    fn pas_du_bord(&self, s: usize) -> Case {
        let b = self.plan.sorties[s].1;
        let c = self.plan.praticable((b.0 + (CENTRE.0 - b.0).signum() * 5 * (b.0 != CENTRE.0) as i32, b.1 + (CENTRE.1 - b.1).signum() * 5 * (b.1 != CENTRE.1) as i32)).unwrap_or(CENTRE);
        if !Self::au_bord(b, c) { return c; }
        let but = if self.route.is_some() { self.plan.sorties[1 - s].1 } else { CENTRE };
        let trajet = self.plan.chemin(b, but).unwrap_or_default();
        trajet.into_iter().filter(|&k| !Self::au_bord(b, k)).min_by_key(|k| (k.0 - b.0).abs() + (k.1 - b.1).abs()).unwrap_or(c)
    }

    /// On nous porte dans un autre village.
    pub(super) fn etre_emmene(&mut self, l: Lid) {
        let (avec, _) = self.quitter();
        for c in &avec { self.w.placer(c.qui, l); }
        self.lieu = l;
        self.peupler();
        self.poser(avec, self.plan.sorties[0].0);
    }
    /// On nous traîne hors du village, au milieu de la route.
    pub(super) fn etre_emmene_sur_la_route(&mut self, vers: Lid) {
        let vers = self.w.etape(self.lieu, vers);
        let (avec, _) = self.quitter();
        self.route = Some((self.lieu, vers));
        self.plan = Plan::route(&self.w, self.lieu, vers);
        self.dresser_le_camp();
        self.scene += 1;
        self.poser(avec, vers);
        let c = self.plan.chemin(self.plan.sorties[0].1, self.plan.sorties[1].1).and_then(|t| t.get(t.len() / 2).copied()).unwrap_or(CENTRE);
        for p in self.les_miens() { if let Some(i) = self.indice(p) { (self.corps[i].x, self.corps[i].y) = Self::repere(p, c); } }
    }

    fn prendre_la_route(&mut self, vers: Lid) {
        let de = self.lieu;
        let vers = self.w.etape(de, vers);
        let (mut avec, suiveurs) = self.quitter();
        self.route = Some((de, vers));
        self.plan = Plan::route(&self.w, de, vers);
        self.dresser_le_camp();
        self.scene += 1;
        if suiveurs.is_empty() { self.marche(de, vers, &mut avec); }
        self.poser(avec, de);
        let t = Plume::new(&self.w).texte(&format!("Tu prends la route {}.", crate::sim::dl(vers)), false);
        self.noter(t);
        self.deviner_la_ruine();
        self.deviner_la_friche();
        if suiveurs.is_empty() { return self.rencontrer(de, vers); }
        let s = self.plan.sorties.iter().position(|s| s.0 == de).unwrap();
        for p in suiveurs {
            if !self.w.vivant(p) { continue; }
            self.faire_venir(p, s);
            let i = self.indice(p).unwrap();
            self.engager(i, self.moi, false);
        }
        self.alerte = self.tic;
        self.noter("On te poursuit.".into());
    }

    fn atteindre(&mut self, l: Lid, demi_tour: bool) {
        let (a, b) = self.route.unwrap();
        let (mut avec, _) = self.quitter();
        self.marche(a, b, &mut avec);
        for c in &avec { if self.w.vivant(c.qui) { self.w.placer(c.qui, l); } }
        self.lieu = l;
        self.peupler();
        self.poser(avec, if demi_tour { b } else { a });
        let t = Plume::new(&self.w).texte(&if demi_tour { format!("Tu rebrousses chemin. Te revoilà {}.", crate::sim::al(l)) } else { format!("Tu arrives {}.", crate::sim::al(l)) }, false);
        self.noter(t);
        self.debarquer();
    }
    /// Ce qui nous attend quand on arrive quelque part, à pied ou par l'eau.
    pub(super) fn debarquer(&mut self) {
        self.cohue = None;
        self.entrer_dans_la_peste();
        if self.route.is_none() && self.w.siege_devant(self.lieu).is_some() { self.noter("Des tentes autour du manoir, et des pieux autour des fenêtres. Le village fait semblant de travailler.".into()); }
        self.conclure_l_escorte();
        self.reconnaitre();
        self.etre_reconnu();
        self.retrouver_le_lieu();
        self.apprendre_les_nouvelles();
    }

    /// Dresse le village où l'on est, avec tous ses habitants à leur affaire. Ceux qu'on dirige sont posés à part.
    pub(super) fn peupler(&mut self) {
        self.route = None;
        self.plan = Plan::new(&self.w, self.lieu);
        // On ne cherche pas ici la taverne du village d'avant.
        self.assemblees.clear();
        self.scene += 1;
        self.corps.clear();
        for p in self.w.par_lieu[self.lieu].clone() { if !self.guide(p) && !self.w.dans_les_bois(p) { self.entrer(p, false); } }
        for i in 0..self.corps.len() { self.corps[i].dedans = None; self.occuper(i); self.installer(i); }
        self.poser_les_traces();
        self.relever_le_lieu();
    }

    // ---------- Ce qu'on trouve en chemin ----------

    fn rencontrer(&mut self, de: Lid, vers: Lid) {
        let trajet = self.plan.chemin(self.plan.sorties[0].1, self.plan.sorties[1].1).unwrap_or_default();
        if trajet.is_empty() { return; }
        // Des gens rentrent chez eux.
        for _ in 0..self.alea.entre(0, 2) {
            let l = if self.alea.pct(50) { de } else { vers };
            let Some(p) = self.passant(l) else { continue };
            let c = trajet[self.alea.entre(trajet.len() as i64 / 4, trajet.len() as i64 * 3 / 4) as usize];
            self.placer_sur(p, c);
            let i = self.indice(p).unwrap();
            self.partir(i);
        }
        self.croiser_un_depart(de, vers, trajet[trajet.len() / 3]);
        let milieu = trajet[trajet.len() / 2];
        if self.alea.pct(50) && self.etre_traque() { return; }
        // D'un bout ou de l'autre, pourvu qu'il en reste. Sinon la prime tombe : attendre ne ferait venir personne.
        let promise = self.sur_la_piste();
        let piste = promise.and_then(|v| [v, de, vers].into_iter().find(|&l| self.brigands(l).len() >= 2));
        if promise.is_some() && piste.is_none() { self.route_deserte(); }
        if piste.is_none() && self.croiser_des_betes(de, vers, milieu) { return; }
        // Une mule chargée se voit de loin.
        let tentant = if self.commerce.charge() >= 6 { 62 } else { 99 };
        match if piste.is_some() { 0 } else { self.alea.entre(0, if self.escorte.is_some() { 60 } else { tentant }) } {
            0..35 => {
                let l = piste.unwrap_or(if self.alea.pct(50) { de } else { vers });
                // À couvert, à quelques pas de la route.
                let garde = self.veilleur();
                let loin = if self.visibilite() < 60 { 4 } else { 6 } + if garde.is_some() { 5 } else { 0 };
                let (dx, dy) = (self.alea.i32(loin, loin + 4), self.alea.i32(loin, loin + 4));
                self.piller(l, Some((milieu.0 + dx, milieu.1 + dy)));
                if let Some(q) = garde.filter(|_| self.groupe.is_some()) { let t = format!("{q} les avait vus bouger, et tu as quelques pas d'avance."); self.noter(t); }
            }
            35..60 => self.trouver_un_blesse(de, vers, milieu),
            _ => { let l = if self.alea.pct(50) { de } else { vers }; self.croiser_des_cerfs(l, milieu) }
        }
    }

    /// Ceux qui ont quitté leur village ce mois-ci font la route avec leurs enfants, et on les y croise.
    fn croiser_un_depart(&mut self, de: Lid, vers: Lid, c: Case) {
        let v: Vec<Pid> = [de, vers].iter().flat_map(|&l| &self.w.par_lieu[l]).copied().filter(|&p| self.w.arrive_depuis(p, 1).is_some_and(|o| o == de || o == vers) && !self.guide(p) && !self.w.a_l_ecart(p) && !self.absents.contains_key(&p)).collect();
        for p in v {
            let (l, enfants) = (self.w.personnes[p].lieu, self.w.personnes[p].enfants.clone());
            for x in std::iter::once(p).chain(enfants) {
                if !self.w.vivant(x) || self.w.personnes[x].lieu != l || x != p && self.w.age(x) >= 16 || self.indice(x).is_some() { continue; }
                self.placer_sur(x, (c.0 + x as i32 % 3 - 1, c.1 + x as i32 / 3 % 3 - 1));
                let i = self.indice(x).unwrap();
                self.partir(i);
            }
            if self.w.adulte(p) { let t = Plume::new(&self.w).texte(&format!("{} s'en va vivre {}.", crate::sim::tp(p), crate::sim::al(l)), false); self.noter(t); }
        }
    }

    fn passant(&mut self, l: Lid) -> Option<Pid> {
        let v: Vec<Pid> = self.w.par_lieu[l].iter().copied().filter(|&p| self.w.adulte(p) && self.w.age(p) < 65 && self.w.personnes[p].maison.is_none() && !self.w.a_l_ecart(p) && !self.guide(p) && self.indice(p).is_none() && !self.absents.contains_key(&p)).collect();
        (!v.is_empty()).then(|| *self.alea.choix(&v))
    }

    pub(super) fn placer_sur(&mut self, p: Pid, c: Case) {
        self.faire_venir(p, 0);
        let (i, c) = (self.indice(p).unwrap(), self.plan.praticable(c).unwrap_or(CENTRE));
        (self.corps[i].x, self.corps[i].y) = Self::repere(p, c);
    }

    /// Quelqu'un est tombé avant nous sur les brigands. Sans secours, il ne verra pas le soir.
    fn trouver_un_blesse(&mut self, de: Lid, vers: Lid, c: Case) {
        let Some(v) = self.passant(vers) else { return };
        let Some(x) = self.brigands(de).into_iter().find(|&x| x != v && self.indice(x).is_none() && self.w.proche(x, v) < 2) else { return };
        let e = self.w.agresser(x, v);
        self.w.completer_rixe(e, "rixe_chute", x, v);
        let or = self.w.personnes[v].or();
        self.w.payer(Bourse::Personne(v), Bourse::Personne(x), or);
        self.placer_sur(v, c);
        let i = self.indice(v).unwrap();
        self.coucher(i, x);
        let mut q = Querelle::new(vec![x], vec![v], e);
        q.vue = true;
        self.querelles.push(q);
        self.noter("Quelqu'un gît en travers de la route.".into());
    }
}
