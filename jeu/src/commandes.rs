//! La souris, le clavier et la vue : des gestes, traduits en ordres.

use super::{pixel::mesure::Crans, *};

/// Qui est sous le curseur.
#[derive(Resource, Default)]
pub struct Survol(pub Option<Pid>);

/// Ce que la vue donne de hauteur aux choses. Vu d'aplomb, rien ne dépasse ; de biais, viser une tête ou un toit doit marcher aussi.
/// `biais` : de combien un mètre de haut monte à l'écran, en mètres de sol. `toit` : le bâtiment sous le curseur, et un point de son sol. `ailleurs` : ce qu'on voit de pays au-delà du plan, en mètres.
/// `cale` : de combien regarder à côté de celui qu'on suit, quand un panneau cache le bas de la vue. `crans` : à quels grossissements on peut regarder, si l'image n'en supporte que certains.
#[derive(Resource)]
pub struct Relief { pub biais: f32, pub toit: fn(&Bulle, Vec2) -> Option<Vec2>, pub ailleurs: Vec2, pub cale: Vec2, pub crans: Option<Crans> }
impl Default for Relief { fn default() -> Self { Relief { biais: 0.0, toit: |_, _| None, ailleurs: Vec2::ZERO, cale: Vec2::ZERO, crans: None } } }
impl Relief {
    /// La distance du curseur à quelqu'un debout, des pieds à la tête.
    pub fn ecart(&self, pieds: Vec2, haut: f32, v: Vec2) -> f32 { let h = (v.y - pieds.y).clamp(0.0, haut * self.biais * METRE); v.distance(pieds + Vec2::Y * h) }
}

pub fn souris(ecran: Res<ecrans::Ecran>, relief: Res<Relief>, manette: Res<Manette>, mut p: ResMut<Partie>, coffre: Res<Coffre>, mut survol: ResMut<Survol>, boutons: Res<ButtonInput<MouseButton>>, fenetre: Single<&Window, With<PrimaryWindow>>,
    cam: Single<(&Camera, &GlobalTransform), With<Vue>>, gens: Query<&Silhouette>, fauves: Query<&betes::Fauve>) {
    // À la manette, sans rien montrer, c'est ce qu'on a devant soi.
    survol.0 = manette.devant;
    if coffre.menu.is_some() || p.page.is_some() || ecran.dessus { return; }
    let curseur = || fenetre.cursor_position().and_then(|c| cam.0.viewport_to_world_2d(cam.1, c).ok());
    let Some(v) = (if manette.active { manette.montre } else { curseur() }) else { return };
    // Un toit cache ce qui est derrière lui.
    let toit = (relief.toit)(&p.b, v);
    let vu = |ou: Vec2| toit.is_none_or(|t| ou.y < t.y);
    let taille = |q: Pid| if p.b.troupeau.iter().any(|b| b.monte && b.maitre == q) { 2.9 } else { 2.0 };
    survol.0 = gens.iter().filter(|s| p.b.corps_de(s.qui).is_none_or(|c| c.dedans.is_none() && !p.b.cache((c.x, c.y)))).filter(|s| vu(s.apres)).map(|s| (relief.ecart(s.apres, taille(s.qui), v), s.qui)).filter(|x| x.0 < 0.9 * METRE).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
    if boutons.just_pressed(MouseButton::Left) { p.choisi = survol.0; }
    if boutons.just_pressed(MouseButton::Right) || manette.agir {
        let fauve = fauves.iter().filter(|k| vu(k.apres)).map(|k| (relief.ecart(k.apres, 1.0, v), k.id)).filter(|x| x.0 < 1.1 * METRE).min_by(|a, b| a.0.total_cmp(&b.0));
        // Un témoin ne fait que suivre des yeux.
        if p.b.temoin { if let Some(q) = survol.0.filter(|&q| p.b.w.vivant(q)) { p.b.ordonner(Ordre::Suivre(q)); (p.choisi, p.suivre) = (Some(q), true); } return; }
        if let Some((_, id)) = fauve.filter(|_| survol.0.is_none()) { p.b.ordonner(Ordre::Traquer(id)); return; }
        match survol.0.filter(|&q| q != p.b.mene) {
            Some(q) if p.b.mene == p.b.moi || !p.b.w.vivant(q) => { p.choisi = Some(q); let mort = !p.b.w.vivant(q); p.b.ordonner(if mort { Ordre::Fouiller(q) } else { Ordre::Parler(q) }); }
            _ => {
                // Au-delà du bord, on marche jusqu'au bord.
                let (x, y) = terrain(toit.unwrap_or(v));
                let (x, y) = (x.clamp(0, COTE * CASE - 1), y.clamp(0, COTE * CASE - 1));
                let c = (x.div_euclid(CASE), y.div_euclid(CASE));
                // Dehors, on clique sur un toit ; dedans, sur le sol, le coffre ou le comptoir.
                let ordre = match p.b.plan.dans(c) {
                    Some(b) if !p.b.pieces.contains(&b) => Ordre::Entrer(b),
                    Some(b) if p.b.plan.batiments[b].piece.as_ref().is_some_and(|k| k.coffre == Some(c)) => Ordre::Ouvrir(b),
                    Some(b) if p.b.plan.sol(c) == chronique::bulle::plan::Sol::Meuble => Ordre::Entrer(b),
                    _ => match p.b.plan.batiments.iter().position(|b| b.piece.is_none() && b.zone.contient(c)) { Some(b) => Ordre::Entrer(b), None => Ordre::Aller(x, y) },
                };
                p.b.ordonner(ordre);
            }
        }
    }
}

pub fn ouvrir_les_gestes(p: &mut Partie, survol: &Survol) {
    if !p.b.temoin && !p.b.w.vivant(p.b.moi) { p.page = Some(Page::Aide); return; }
    p.choisi = survol.0.or(p.choisi);
    p.page = Some(Page::Gestes);
}

pub fn clavier(mut p: ResMut<Partie>, manette: Res<Manette>, coffre: Res<Coffre>, survol: Res<Survol>, t: Res<ButtonInput<KeyCode>>) {
    if coffre.menu.is_some() || coffre.vient_de_fermer { return; }
    // Une page ouverte arrête le monde, et ne laisse passer que ses propres touches.
    if let Some(page) = p.page {
        // Le monde sans nous ne se calcule que si on le demande : quelques secondes.
        if t.just_pressed(KeyCode::Tab) && matches!(page, Page::Vie(_) | Page::Ailleurs) {
            if page == Page::Ailleurs { p.page = Some(Page::Vie(p.b.vies.len() - 1)); return; }
            let mois = p.b.w.date;
            if p.ailleurs.as_ref().is_none_or(|a| a.0 != mois) { let a = p.b.sans_moi(); p.ailleurs = Some((mois, a)); }
            p.page = Some(Page::Ailleurs);
            return;
        }
        if let Page::Vie(n) = page {
            if t.just_pressed(KeyCode::ArrowLeft) { p.page = Some(Page::Vie(n.saturating_sub(1))); }
            if t.just_pressed(KeyCode::ArrowRight) { p.page = Some(Page::Vie((n + 1).min(p.b.vies.len() - 1))); }
        }
        // D'un écran à l'autre, ou dehors.
        if matches!(page, Page::Sac(_) | Page::Bande) {
            let sac = matches!(page, Page::Sac(_));
            if t.just_pressed(KeyCode::F2) { p.page = if sac { None } else { Some(Page::Sac(p.b.moi)) }; return; }
            if t.just_pressed(KeyCode::F3) { p.page = sac.then_some(Page::Bande); return; }
        }
        if [KeyCode::Escape, KeyCode::Space, KeyCode::KeyL, KeyCode::KeyI, KeyCode::KeyN, KeyCode::F1].into_iter().any(|k| t.just_pressed(k)) { p.page = None; }
        return;
    }
    if t.just_pressed(KeyCode::F1) { ouvrir_les_gestes(&mut p, &survol); return; }
    if p.b.w.vivant(p.b.moi) && t.just_pressed(KeyCode::F2) { p.page = Some(Page::Sac(p.b.mene)); return; }
    if p.b.w.vivant(p.b.moi) && t.just_pressed(KeyCode::F3) { p.page = Some(Page::Bande); return; }
    if t.just_pressed(KeyCode::KeyL) && !p.b.vies.is_empty() { p.page = Some(Page::Vie(p.b.vies.len() - 1)); return; }
    if t.just_pressed(KeyCode::Space) { p.pause = !p.pause; }
    // Devant un comptoir, les chiffres choisissent ; sinon, ils règlent la vitesse.
    const CHIFFRES: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    // Mort, ils choisissent la vie qu'on reprend.
    if !p.b.temoin && !p.b.w.vivant(p.b.moi) && let Some(i) = CHIFFRES.into_iter().position(|k| t.just_pressed(k)) {
        if let Some(q) = p.b.autres_vies().get(i).map(|s| s.qui) { p.b.ordonner(Ordre::Incarner(q)); (p.choisi, p.suivre, p.vitesse, p.ailleurs) = (None, true, 0, None); }
        return;
    }
    if let Some(n) = p.b.comptoir.as_ref().map(|c| c.choix.len()) {
        if let Some(i) = CHIFFRES.into_iter().take(n).position(|k| t.just_pressed(k)) { p.b.ordonner(Ordre::Choisir(i)); return; }
    } else { for (i, k) in CHIFFRES.into_iter().take(3).enumerate() { if t.just_pressed(k) { p.vitesse = i; p.pause = false; } } }
    if t.just_pressed(KeyCode::KeyC) { p.suivre = true; }
    if t.just_pressed(KeyCode::Escape) { p.choisi = None; }
    if p.b.temoin { temoigner(&mut p, &survol, &t); return; }
    if t.just_pressed(KeyCode::KeyX) { p.b.ordonner(Ordre::Arreter); }
    if !p.b.w.vivant(p.b.moi) { if t.just_pressed(KeyCode::KeyI) { p.page = Some(Page::Carnet); } else if t.just_pressed(KeyCode::KeyN) { let l = p.b.lieu; p.b.ordonner(Ordre::Voir(l)); (p.choisi, p.vitesse) = (None, 0); } else if t.just_pressed(KeyCode::KeyR) { p.b.ordonner(Ordre::Renaitre); (p.choisi, p.suivre, p.vitesse, p.ailleurs) = (None, true, 0, None); } return; }
    // Sur la personne sous le curseur, sinon sur celle qu'on regarde. Panser sans personne, c'est se panser.
    let moi = p.b.mene;
    // Un geste choisi dans la liste vaut pour celui dont elle portait le nom, où que soit le curseur.
    let de_la_liste = manette.choisie.is_some();
    let vise = survol.0.filter(|_| !de_la_liste).or(p.choisi).filter(|&q| q != moi);
    if t.just_pressed(KeyCode::Tab) && !p.b.bande.is_empty() {
        // Toi, puis chacun des tiens, puis toi.
        let autre = match p.b.bande.iter().position(|&q| q == moi) { Some(i) => p.b.bande.get(i + 1).copied().unwrap_or(p.b.moi), None => p.b.bande[0] };
        p.b.ordonner(Ordre::Mener(autre)); (p.choisi, p.suivre) = (None, true); }
    if t.just_pressed(KeyCode::KeyH) { p.b.ordonner(Ordre::Crier(vise)); }
    if t.just_pressed(KeyCode::KeyJ) { let q = vise.or(p.b.menace()); p.b.ordonner(Ordre::Invoquer(q)); }
    if t.just_pressed(KeyCode::KeyV) { p.b.ordonner(Ordre::Travailler); }
    if t.just_pressed(KeyCode::KeyO) { p.b.ordonner(Ordre::SeVetir); }
    if t.just_pressed(KeyCode::KeyU) { p.b.ordonner(Ordre::Monter); }
    if t.just_pressed(KeyCode::KeyN) { p.b.ordonner(Ordre::Batir); }
    if t.just_pressed(KeyCode::F4) { p.b.ordonner(Ordre::Jurer); }
    if t.just_pressed(KeyCode::KeyP) { p.b.ordonner(Ordre::Payer); }
    if t.just_pressed(KeyCode::KeyT) { p.b.ordonner(Ordre::Attendre); p.choisi = None; }
    if t.just_pressed(KeyCode::KeyY) { let d = p.b.au_dos.contains(&moi); p.b.ordonner(Ordre::AuDos(!d)); }
    if t.just_pressed(KeyCode::KeyG) { let g = p.b.corps_de(moi).is_some_and(|c| c.garde); p.b.ordonner(Ordre::Garde(!g)); }
    if t.just_pressed(KeyCode::KeyQ) {
        // La tête, le torse, le bras qui tient l'arme, les jambes, puis de nouveau au hasard.
        let suite = [None, Some(Membre::Tete), Some(Membre::Torse), Some(Membre::BrasD), Some(Membre::JambeG)];
        let ici = p.b.corps_de(moi).and_then(|c| c.mire());
        let n = suite.iter().position(|&m| m == ici).unwrap_or(0);
        p.b.ordonner(Ordre::Viser(suite[(n + 1) % suite.len()]));
    }
    if t.just_pressed(KeyCode::KeyZ) { p.b.ordonner(Ordre::Appuyer); }
    if t.just_pressed(KeyCode::ShiftLeft) { p.b.ordonner(Ordre::Esquiver); }
    if t.just_pressed(KeyCode::KeyI) { if let Some(q) = p.b.corps_de(moi).and_then(|c| c.porte()).or(vise.filter(|&q| p.b.a_terre(q))) { p.b.ordonner(Ordre::Porter(q)); } else { p.page = Some(Page::Carnet); } }
    if t.just_pressed(KeyCode::ControlLeft) { let contre = p.b.corps_de(moi).and_then(|c| c.adversaire()); if let Some(q) = vise.or(contre) { p.b.ordonner(Ordre::Bousculer(q)); } }
    if t.just_pressed(KeyCode::KeyB) { p.b.ordonner(Ordre::Panser(vise.unwrap_or(moi))); }
    // Sans viser personne, on frappe celui qui nous menace ou nous attaque.
    if vise.is_none() && t.just_pressed(KeyCode::KeyF) { if let Some(q) = p.b.menace() { p.b.ordonner(Ordre::Attaquer(q)); } else if let Some(id) = p.b.bete_proche() { p.b.ordonner(Ordre::Traquer(id)); } }
    if let Some(q) = vise {
        for (k, o) in [
            (KeyCode::KeyF, Ordre::Attaquer(q)),
            (KeyCode::KeyE, if p.b.bande.contains(&q) && !p.b.a_terre(q) { Ordre::Equiper(q) } else { Ordre::Fouiller(q) }),
            (KeyCode::KeyR, Ordre::Engager(q)),
            (KeyCode::KeyK, Ordre::Detrousser(q)),
        ] {
            if t.just_pressed(k) {
                p.choisi = Some(q);
                p.b.ordonner(o);
            }
        }
    }
}

/// Les touches de celui qui regarde sans être là.
fn temoigner(p: &mut Partie, survol: &Survol, t: &ButtonInput<KeyCode>) {
    if t.just_pressed(KeyCode::KeyN) { p.page = Some(Page::Monde); }
    if t.just_pressed(KeyCode::KeyT) { p.b.ordonner(Ordre::Attendre); }
    let vise = p.choisi.or(survol.0).or(p.b.suivi());
    if t.just_pressed(KeyCode::KeyF) && let Some(q) = vise.filter(|&q| p.b.w.vivant(q)) { p.b.ordonner(Ordre::Suivre(q)); p.suivre = true; }
    if t.just_pressed(KeyCode::KeyR) && let Some(q) = vise.filter(|&q| p.b.w.vie_libre(q)) { p.b.ordonner(Ordre::Incarner(q)); (p.choisi, p.suivre, p.vitesse, p.ailleurs) = (None, true, 0, None); }
}

pub fn camera(mut p: ResMut<Partie>, relief: Res<Relief>, mut manette: ResMut<Manette>, t: Res<ButtonInput<KeyCode>>, molette: Res<AccumulatedMouseScroll>, temps: Res<Time>, cam: Single<(&mut Transform, &mut Projection), With<Vue>>,
    gens: Query<&Silhouette>, fenetre: Single<&Window, With<PrimaryWindow>>, mut zoom: Local<(f32, Option<f32>)>) {
    let (mut c, mut vue) = cam.into_inner();
    let Projection::Orthographic(o) = &mut *vue else { return };
    // Une molette donne des crans, un pavé tactile des dizaines de pixels.
    if let Some(k) = relief.crans {
        // On ne s'arrête que sur un compte rond, mais on y glisse.
        let (reste, but) = &mut *zoom;
        *reste += if molette.unit == MouseScrollUnit::Pixel { molette.delta.y / 40.0 } else { molette.delta.y };
        let n = reste.trunc();
        *reste -= n;
        if let Some(z) = manette.zoom.take() { *but = Some(k.caler(z, 0.0)); } else if n != 0.0 || but.is_none() { *but = Some(k.caler(but.unwrap_or(o.scale), n)); }
        if let Some(z) = *but { if (o.scale / z - 1.0).abs() < 0.01 { (o.scale, *but) = (z, None); } else { o.scale *= (z / o.scale).powf(1.0 - (-14.0 * temps.delta_secs()).exp()); } }
    } else {
        if molette.delta.y != 0.0 { o.scale = (o.scale * 0.88f32.powf(molette.delta.y.clamp(-2.0, 2.0))).clamp(0.12, 1.3); }
        if let Some(z) = manette.zoom.take() { o.scale = z; }
    }
    // Les touches se lisent par leur place : ZQSD sur un clavier français, WASD ailleurs.
    // Devant un étal, les flèches vont d'une case à l'autre.
    let fleches = !ecrans::tient(&p);
    let axe = |a, b, c, d| (t.pressed(a) || fleches && t.pressed(b)) as i32 as f32 - (t.pressed(c) || fleches && t.pressed(d)) as i32 as f32;
    let v = if p.page.is_some() { Vec2::ZERO } else { Vec2::new(axe(KeyCode::KeyD, KeyCode::ArrowRight, KeyCode::KeyA, KeyCode::ArrowLeft), axe(KeyCode::KeyW, KeyCode::ArrowUp, KeyCode::KeyS, KeyCode::ArrowDown)) + manette.pousse };
    if v != Vec2::ZERO { p.suivre = false; c.translation += (v.normalize() * 900.0 * o.scale * temps.delta_secs()).extend(0.0); }
    // Celui qui est à l'intérieur est caché : on regarde la porte.
    let porte = p.b.corps_de(p.b.au_centre()).and_then(|k| p.b.plan.batiments.get(k.dedans?)).map(|d| ecran(d.porte.0 * CASE, d.porte.1 * CASE));
    let ou = porte.or(gens.iter().find(|s| s.qui == p.b.au_centre()).map(|s| s.apres));
    if p.suivre && let Some(v) = ou { let z = c.translation.z; c.translation.smooth_nudge(&(v + relief.cale).extend(z), 4.0, temps.delta_secs()); }
    // On ne regarde pas au-delà du plan, tant qu'il est plus grand que la fenêtre. Vue de biais, elle embrasse plus de sol en hauteur.
    let marge = ((COTE as f32 + 2.0 * relief.ailleurs) * METRE - Vec2::new(fenetre.width(), fenetre.height()) * o.scale * c.scale.truncate()).max(Vec2::ZERO) / 2.0;
    let v = c.translation.truncate().clamp(-marge, marge);
    (c.translation.x, c.translation.y) = (v.x, v.y);
}
