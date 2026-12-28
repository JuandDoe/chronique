//! La manette. Le stick gauche marche, le droit montre ; le reste appuie sur les touches du clavier à la place des doigts : aucune règle n'est écrite deux fois.

use super::*;
use bevy::input::mouse::AccumulatedMouseMotion;

pub const TOUCHES: &str = "LA MANETTE

Stick gauche : marcher. Le bord du plan mène ailleurs.
Stick droit : montrer quelque chose de loin ; au bord de l'écran, la vue suit. Sans lui, l'anneau se pose sur ce que tu as devant toi.
A : parler, entrer, ouvrir, choisir.   B : s'arrêter, fermer.
X : attaquer, achever, dépecer ; d'abord celui qui te menace.   Y : tous les autres gestes.
LT, tenu : la garde.   RT : bousculer.   LB : un pas en arrière.   RB : appuyer le prochain coup.
Croix : en haut, crier un ordre ; en bas, panser ; à gauche, choisir où frapper ; à droite, toi puis chacun des tiens.
Dans une liste, un étal ou le sac, la croix choisit et A valide.
Start : pause.   Select : la carte.   Stick gauche enfoncé : vitesse.   Stick droit enfoncé : zoom.

Une maison vide s'achète : va frapper à sa porte.";

/// Ce qui n'a pas de bouton à soi : la touche, son nom, ce qu'elle fait.
const GESTES: [(KeyCode, &str, &str); 20] = [
    (KeyCode::F2, "F2", "ton sac, et ce que chacun porte"),
    (KeyCode::F3, "F3", "les tiens, et ce qu'ils font"),
    (KeyCode::F4, "F4", "ce que tu veux, et le jurer"),
    (KeyCode::KeyE, "E", "fouiller, ou équiper un des tiens"),
    (KeyCode::KeyR, "R", "recruter, ou laisser partir"),
    (KeyCode::KeyK, "K", "détrousser"),
    (KeyCode::KeyI, "I", "porter un blessé, ou ton carnet"),
    (KeyCode::KeyV, "V", "travailler"),
    (KeyCode::KeyN, "N", "la terre : bâtir, camper, gouverner, prendre"),
    (KeyCode::KeyU, "U", "monter à cheval, ou en descendre"),
    (KeyCode::KeyJ, "J", "le don"),
    (KeyCode::KeyO, "O", "changer d'habit"),
    (KeyCode::KeyY, "Y", "l'arc au dos, ou en main"),
    (KeyCode::KeyP, "P", "payer"),
    (KeyCode::KeyT, "T", "laisser passer une année"),
    (KeyCode::KeyC, "C", "revenir sur toi"),
    (KeyCode::KeyL, "L", "le récit de ta vie"),
    (KeyCode::F9, "F9", "les parties"),
    (KeyCode::F12, "F12", "une photo"),
    (KeyCode::F1, "F1", "toutes les touches"),
];
const CHIFFRES: [(KeyCode, &str); 9] = [(KeyCode::Digit1, "1"), (KeyCode::Digit2, "2"), (KeyCode::Digit3, "3"), (KeyCode::Digit4, "4"), (KeyCode::Digit5, "5"), (KeyCode::Digit6, "6"), (KeyCode::Digit7, "7"), (KeyCode::Digit8, "8"), (KeyCode::Digit9, "9")];
/// En deçà, un stick est au repos.
const REPOS: f32 = 0.3;
/// Une liste qui s'ouvre n'écoute pas tout de suite : on ne paie pas un brigand d'un A de trop.
const SURPRISE: f32 = 0.4;

type Rang = (KeyCode, &'static str);

#[derive(Resource, Default)]
pub struct Manette {
    /// On joue à la manette, tant que ni le clavier ni la souris ne bougent.
    pub active: bool,
    /// La liste des gestes est ouverte : le monde attend.
    pub gestes: bool,
    /// Ce que montre le stick droit, depuis le milieu de l'écran, et depuis combien de temps il ne bouge plus.
    viseur: Option<(Vec2, f32)>,
    /// Le même endroit, dans le monde : la souris s'y pose.
    pub montre: Option<Vec2>,
    /// Sans le stick, ce qu'on a devant soi.
    pub devant: Option<Pid>,
    /// A, là où montre le stick.
    pub agir: bool,
    /// La vue que pousse le stick droit au bord de l'écran, et le zoom demandé.
    pub pousse: Vec2,
    pub zoom: Option<f32>,
    /// Où se pose l'anneau.
    anneau: Option<Vec2>,
    /// Les choix ouverts, et celui qu'on tient.
    rangs: Vec<Rang>,
    rang: usize,
    depuis: f32,
    /// Les touches enfoncées à la place des doigts, à relâcher à l'image suivante.
    enfoncees: Vec<KeyCode>,
    cap: Vec2,
    marche: bool,
    /// Un geste vient d'être demandé : le stick ne le défait pas avant d'être revenu au repos.
    lache: bool,
    attente: f32,
    repete: f32,
    garde: bool,
}

impl Manette {
    fn touche(&mut self, t: &mut ButtonInput<KeyCode>, k: KeyCode) { t.press(k); self.enfoncees.push(k); }

    /// Le choix qu'on tient.
    pub fn rang(&self) -> usize { self.rang }

    /// La liste des gestes, telle qu'on la lit.
    pub fn liste(&self, qui: Option<String>) -> String {
        format!("{}\n\n{}\n\nA : faire.   B : fermer", qui.unwrap_or("GESTES".into()), GESTES.map(|g| format!("{} : {}", g.1, g.2)).join("\n"))
    }

    /// Le texte d'une liste, avec une marque devant le choix qu'on tient.
    pub fn marquer(&self, texte: String) -> String {
        let Some(&(_, nom)) = self.rangs.get(self.rang).filter(|_| self.active) else { return texte };
        let clef = format!("{nom} : ");
        let ici = texte.match_indices(&clef).map(|x| x.0).find(|&i| i == 0 || texte[..i].ends_with('\n') || texte[..i].ends_with("   "));
        match ici { Some(i) => format!("{}> {}", &texte[..i], &texte[i..]), None => texte }
    }

    /// Les touches que nomme une page, dites en boutons.
    pub fn traduire(&self, texte: String) -> String {
        if !self.active { return texte; }
        [("F9 ou Échap : ", "B : "), ("Échap : ", "B : "), ("L : fermer", "B : fermer"), ("I : fermer", "B : fermer"), ("L : revenir", "B : revenir"), ("Tab : ", "Y : "), ("flèches gauche et droite", "croix gauche et droite")]
            .into_iter().fold(texte, |t, (a, b)| t.replace(a, b))
    }
}

/// Ce qu'on peut choisir en ce moment : les mêmes touches qu'au clavier, dans l'ordre où elles s'écrivent.
fn rangs(p: &Partie, coffre: &Coffre, gestes: bool) -> Vec<Rang> {
    let b = &p.b;
    let chiffres = |n: usize| CHIFFRES.into_iter().take(n);
    if coffre.menu.is_some() {
        let (n, vies) = coffre.nombre();
        return if vies { chiffres(n).collect() } else { chiffres(n).chain([(KeyCode::KeyN, "N"), (KeyCode::KeyV, "V"), (KeyCode::F5, "F5"), (KeyCode::F6, "F6"), (KeyCode::F8, "F8"), (KeyCode::F10, "F10"), (KeyCode::KeyQ, "Q")]).collect() };
    }
    if p.page.is_some() || !gestes && ecrans::tient(p) { return vec![]; }
    if gestes { return GESTES.iter().map(|g| (g.0, g.1)).collect(); }
    if !b.w.vivant(b.moi) { return [(KeyCode::KeyL, "L"), (KeyCode::KeyR, "R")].into_iter().chain(chiffres(b.autres_vies().len())).collect(); }
    if b.exigence().is_some() { return vec![(KeyCode::KeyP, "P"), (KeyCode::KeyF, "F")]; }
    b.comptoir.as_ref().map_or(vec![], |c| chiffres(c.choix.len()).collect())
}

/// Où poser le pied dans cette direction : tout droit, sinon le long du mur. On ne sort d'une pièce que par sa porte.
fn pas(b: &Bulle, (x, y): (i32, i32), cap: Vec2, loin: i32) -> Option<(i32, i32)> {
    let case = |x: i32, y: i32| (x.div_euclid(CASE).clamp(0, COTE - 1), y.div_euclid(CASE).clamp(0, COTE - 1));
    let ici = b.plan.dans(case(x, y));
    for angle in [0.0, 0.5, -0.5, 1.0, -1.0] {
        let v = Vec2::from_angle(angle).rotate(cap);
        for n in (1..=loin).rev() {
            // L'écran monte, le plan descend.
            let c = case(x + (v.x * (n * CASE) as f32) as i32, y - (v.y * (n * CASE) as f32) as i32);
            if c != case(x, y) && b.plan.dans(c) == ici && b.plan.sol(c).passe() { return Some((c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2)); }
        }
    }
    None
}

/// Ce qu'on a sous la main, sans rien montrer : le plus près, et plutôt devant soi. Sans ordre, on ne peut que regarder.
fn sous_la_main(p: &Partie, gens: &Query<&Silhouette>, fauves: &Query<&betes::Fauve>, moi: Vec2, cap: Vec2) -> Option<(Vec2, Option<Pid>, Option<Ordre>)> {
    let b = &p.b;
    let note = |v: Vec2, portee: f32| { let d = v - moi; (d.length() < portee * METRE).then(|| d.length() * (1.6 - 0.6 * d.normalize_or_zero().dot(cap))) };
    let milieu = |c: (i32, i32)| ecran(c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2);
    let mut v: Vec<(f32, Vec2, Option<Pid>, Option<Ordre>)> = vec![];
    for s in gens.iter().filter(|s| s.qui != b.mene && b.corps_de(s.qui).is_none_or(|c| c.dedans.is_none() && !b.cache((c.x, c.y)))) {
        let mort = !b.w.vivant(s.qui);
        let ordre = if mort { Some(Ordre::Fouiller(s.qui)) } else if b.mene == b.moi { Some(Ordre::Parler(s.qui)) } else { None };
        if let Some(n) = note(s.apres, 3.5) { v.push((n, s.apres, Some(s.qui), ordre)); }
    }
    for k in fauves { if let Some(n) = note(k.apres, 4.0) { v.push((n, k.apres, None, Some(Ordre::Traquer(k.id)))); } }
    // Entre quatre murs, la porte du voisin ne compte pas.
    let murs = b.corps_de(b.mene).and_then(|c| b.plan.dans((c.x.div_euclid(CASE), c.y.div_euclid(CASE))));
    for (i, t) in b.plan.batiments.iter().enumerate().filter(|x| murs.is_none_or(|m| m == x.0)) {
        let dedans = b.pieces.contains(&i);
        let piece = t.piece.as_ref().filter(|_| dedans);
        for (c, o) in [(if dedans { piece.map(|k| k.service) } else { Some(t.porte) }, Ordre::Entrer(i)), (piece.and_then(|k| k.coffre), Ordre::Ouvrir(i))] {
            if let Some((c, n)) = c.and_then(|c| Some((c, note(milieu(c), 3.0)?))) { v.push((n, milieu(c), None, Some(o))); }
        }
    }
    v.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, v, q, o)| (v, q, o))
}

fn vif(g: &Gamepad) -> bool { g.get_pressed().next().is_some() || g.get_just_released().next().is_some() || g.left_stick().length() > REPOS || g.right_stick().length() > REPOS }

pub fn lire(mut m: ResMut<Manette>, mut p: ResMut<Partie>, mut t: ResMut<ButtonInput<KeyCode>>, coffre: Res<Coffre>, survol: Res<Survol>, pads: Query<&Gamepad>, clics: Res<ButtonInput<MouseButton>>, bouge: Res<AccumulatedMouseMotion>, temps: Res<Time<Real>>,
    cartes: Query<(), With<carte::Carte>>, gens: Query<&Silhouette>, fauves: Query<&betes::Fauve>, cam: Single<(&Transform, &Projection), With<Camera2d>>, fenetre: Single<&Window, With<PrimaryWindow>>) {
    let m = &mut *m;
    for k in m.enfoncees.drain(..) { t.release(k); }
    (m.agir, m.pousse, m.devant, m.montre, m.anneau) = (false, Vec2::ZERO, None, None, None);
    if clics.get_just_pressed().next().is_some() || t.get_just_pressed().next().is_some() || bouge.delta.length() > 2.0 { m.active = false; }
    let g = pads.iter().find(|g| vif(g)).or(pads.iter().next()).filter(|_| fenetre.focused);
    if g.is_some_and(vif) { m.active = true; }
    // La main passe au clavier, ou la manette se débranche : la garde ne reste pas levée toute seule.
    let Some(g) = g.filter(|_| m.active) else {
        if std::mem::take(&mut m.garde) { p.b.ordonner(Ordre::Garde(false)); }
        (m.active, m.gestes, m.viseur, m.marche) = (false, false, None, false);
        m.rangs.clear();
        return;
    };
    let dt = temps.delta_secs();
    let vient = |b: GamepadButton| g.just_pressed(b);
    use GamepadButton as B;

    // Les listes : la croix, et le stick quand le monde attend.
    let neufs = rangs(&p, &coffre, m.gestes);
    if neufs != m.rangs { (m.rangs, m.rang, m.depuis) = (neufs, 0, 0.0); }
    m.depuis += dt;
    let arrete = m.gestes || coffre.menu.is_some() || p.page.is_some() || !cartes.is_empty();
    let (gauche, droit) = (g.left_stick(), g.right_stick());
    let sens = if g.pressed(B::DPadDown) || arrete && gauche.y < -0.6 { 1 } else if g.pressed(B::DPadUp) || arrete && gauche.y > 0.6 { -1 } else { 0 };
    let grille = !m.gestes && coffre.menu.is_none() && ecrans::tient(&p);
    if sens == 0 { m.repete = 0.0; } else if grille || !m.rangs.is_empty() {
        // Le premier cran tout de suite, puis un temps, puis vite.
        let cran = |t: f32| if t <= 0.0 { -1 } else { ((t - 0.35) / 0.11).max(-0.5).ceil() as i32 };
        let avant = cran(m.repete);
        m.repete += dt;
        if cran(m.repete) != avant && grille { m.touche(&mut t, if sens > 0 { KeyCode::ArrowDown } else { KeyCode::ArrowUp }); }
        else if cran(m.repete) != avant { m.rang = (m.rang as i32 + sens).rem_euclid(m.rangs.len() as i32) as usize; }
    }
    let choix = vient(B::South) && (grille || !m.rangs.is_empty());
    if grille {
        if choix { m.lache = true; m.touche(&mut t, KeyCode::Enter); }
        if vient(B::DPadLeft) { m.touche(&mut t, KeyCode::ArrowLeft); }
        if vient(B::DPadRight) { m.touche(&mut t, KeyCode::ArrowRight); }
    } else if choix && m.depuis > SURPRISE { let k = m.rangs[m.rang].0; m.gestes = false; m.lache = true; m.touche(&mut t, k); }

    if arrete {
        (m.viseur, m.marche, m.lache) = (None, false, true);
        if (vient(B::East) || m.gestes && vient(B::North)) && !std::mem::take(&mut m.gestes) { m.touche(&mut t, KeyCode::Escape); }
        if vient(B::North) && matches!(p.page, Some(Page::Vie(_) | Page::Ailleurs)) { m.touche(&mut t, KeyCode::Tab); }
        if !grille && vient(B::DPadLeft) { m.touche(&mut t, KeyCode::ArrowLeft); }
        if !grille && vient(B::DPadRight) { m.touche(&mut t, KeyCode::ArrowRight); }
        if vient(B::Select) && !cartes.is_empty() { m.touche(&mut t, KeyCode::KeyM); }
        return;
    }
    if vient(B::Start) { m.touche(&mut t, KeyCode::Space); }
    if vient(B::Select) { m.touche(&mut t, KeyCode::KeyM); }
    if vient(B::LeftThumb) { p.vitesse = (p.vitesse + 1) % VITESSES.len(); p.pause = false; }
    let Projection::Orthographic(o) = cam.1 else { return };
    if vient(B::RightThumb) { m.zoom = Some(if o.scale > 0.8 { 0.28 } else if o.scale > 0.4 { 1.0 } else { 0.55 }); }

    // Le stick droit : un viseur, qui s'efface quand on l'oublie.
    let centre = cam.0.translation.truncate();
    let corps = p.b.corps_de(p.b.mene).map(|c| (c.x, c.y));
    let moi = gens.iter().find(|s| s.qui == p.b.mene).map(|s| s.apres).or(corps.map(|c| ecran(c.0, c.1)));
    if droit.length() > REPOS {
        let demi = Vec2::new(fenetre.width(), fenetre.height()) * o.scale * 0.46;
        let v = m.viseur.map_or(moi.unwrap_or(centre) - centre, |v| v.0) + droit * droit.length() * 620.0 * o.scale * dt;
        let borne = v.clamp(-demi, demi);
        if borne != v { m.pousse = (v - borne).normalize_or_zero(); }
        m.viseur = Some((borne, 0.0));
    } else if let Some(v) = &mut m.viseur { v.1 += dt; if v.1 > 5.0 { m.viseur = None; } }
    if vient(B::East) { if m.viseur.take().is_none() { m.touche(&mut t, KeyCode::KeyX); } m.touche(&mut t, KeyCode::Escape); m.lache = true; }
    m.montre = m.viseur.map(|v| centre + v.0);
    if !p.b.w.vivant(p.b.moi) { m.anneau = m.montre; return; }

    // Sans lui, ce qu'on a devant soi.
    if gauche.length() > REPOS { m.cap = gauche.normalize(); }
    let main = if m.montre.is_none() { moi.and_then(|v| sous_la_main(&p, &gens, &fauves, v, m.cap)) } else { None };
    m.anneau = m.montre.or(main.map(|x| x.0));
    m.devant = main.and_then(|x| x.1);
    if vient(B::South) && !choix {
        m.lache = true;
        if m.montre.is_some() { m.agir = true; } else if let Some((_, q, Some(ordre))) = main { p.choisi = q.or(p.choisi); p.b.ordonner(ordre); }
    }
    if vient(B::North) { m.gestes = true; p.choisi = survol.0.or(p.choisi); }
    // On rend d'abord les coups : un passant plus proche ne les prend pas à sa place.
    if vient(B::West) { m.lache = true; if m.montre.is_none() { m.devant = p.b.menace().or(m.devant); } m.touche(&mut t, KeyCode::KeyF); }
    if vient(B::LeftTrigger) { m.touche(&mut t, KeyCode::ShiftLeft); }
    if vient(B::RightTrigger) { m.touche(&mut t, KeyCode::KeyZ); }
    if vient(B::RightTrigger2) { m.lache = true; if m.montre.is_none() { m.devant = p.b.menace().or(m.devant); } m.touche(&mut t, KeyCode::ControlLeft); }
    let garde = g.pressed(B::LeftTrigger2);
    if garde != m.garde { m.garde = garde; p.b.ordonner(Ordre::Garde(garde)); }
    if m.rangs.is_empty() && !grille {
        for (b, k) in [(B::DPadUp, KeyCode::KeyH), (B::DPadDown, KeyCode::KeyB), (B::DPadLeft, KeyCode::KeyQ), (B::DPadRight, KeyCode::Tab)] { if vient(b) { m.touche(&mut t, k); } }
    }

    // Le stick gauche : quelques pas devant soi, redits tant qu'il est poussé.
    m.attente -= dt;
    if gauche.length() <= REPOS {
        if std::mem::take(&mut m.marche) && !m.lache && let Some((x, y)) = corps { p.b.ordonner(Ordre::Aller(x, y)); }
        (m.lache, m.attente) = (false, 0.0);
    } else if !m.lache && !p.pause && m.attente <= 0.0 && let Some(ici) = corps && !p.b.a_terre(p.b.mene) {
        p.suivre = true;
        let bat = p.b.corps_de(p.b.mene).is_some_and(|c| c.en_combat());
        if let Some((x, y)) = pas(&p.b, ici, m.cap, if bat { 2 } else { [3, 6, 12][p.vitesse] }) { p.b.ordonner(Ordre::Aller(x, y)); (m.marche, m.attente) = (true, 0.2); }
    }
}

#[derive(Component)]
pub struct Viseur;

pub fn preparer(mut c: Commands) {
    c.spawn((Viseur, Visibility::Hidden, Node { position_type: PositionType::Absolute, width: px(26), height: px(26), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::all(Color::srgba(0.95, 0.80, 0.42, 0.9))));
}

/// L'anneau se dessine par-dessus l'image : il est le même dans les deux rendus.
pub fn montrer(m: Res<Manette>, coffre: Res<Coffre>, p: Res<Partie>, cam: Single<(&Camera, &GlobalTransform), With<Camera2d>>, viseur: Single<(&mut Node, &mut Visibility), With<Viseur>>) {
    let (mut n, mut v) = viseur.into_inner();
    let ou = m.anneau.filter(|_| m.active && !m.gestes && coffre.menu.is_none() && p.page.is_none()).and_then(|a| cam.0.world_to_viewport(cam.1, a.extend(0.0)).ok());
    v.set_if_neq(if ou.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some(a) = ou { (n.left, n.top) = (px(a.x - 13.0), px(a.y - 13.0)); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_marque_suit_le_choix() {
        let mut m = Manette { active: true, rangs: vec![(KeyCode::KeyP, "P"), (KeyCode::KeyF, "F")], ..default() };
        assert_eq!(m.marquer("Un brigand\nP : céder.   F : te battre.".into()), "Un brigand\n> P : céder.   F : te battre.");
        m.rang = 1;
        assert_eq!(m.marquer("Un brigand\nP : céder.   F : te battre.".into()), "Un brigand\nP : céder.   > F : te battre.");
        // Au clavier, rien ne change.
        m.active = false;
        assert_eq!(m.marquer("P : céder".into()), "P : céder");
    }

    #[test]
    fn chaque_geste_a_sa_ligne() {
        let mut m = Manette { active: true, rangs: GESTES.iter().map(|g| (g.0, g.1)).collect(), ..default() };
        for (n, g) in GESTES.iter().enumerate() {
            m.rang = n;
            assert!(m.marquer(m.liste(None)).contains(&format!("\n> {} : {}", g.1, g.2)), "{}", g.1);
        }
    }

    /// Le stick ne fait traverser aucun mur, et trouve presque toujours où poser le pied.
    #[test]
    fn on_ne_marche_pas_dans_les_murs() {
        let b = Bulle::new(partie::Depart::monde(1, 5), 0);
        let (mut libres, mut bloques) = (0, 0);
        for x in 0..COTE { for y in 0..COTE {
            if !b.plan.sol((x, y)).passe() { continue; }
            for k in 0..8 {
                let cap = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
                let Some((u, v)) = pas(&b, (x * CASE + 50, y * CASE + 50), cap, 3) else { bloques += 1; continue };
                libres += 1;
                let c = (u.div_euclid(CASE), v.div_euclid(CASE));
                assert!(b.plan.sol(c).passe() && b.plan.dans(c) == b.plan.dans((x, y)), "de {x} {y} vers {c:?}");
            }
        } }
        assert!(libres > 20 * bloques, "{libres} pas, {bloques} arrêts");
    }
}
