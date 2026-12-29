//! Les choix qu'on prend à la souris ou à la manette : le sac, la bande, l'étal, et toutes les listes d'un comptoir.
//! L'écran se décrit en lignes de cases ; une case qui fait quelque chose se tient et se clique, les autres se lisent.

use super::*;

/// Ce que fait une case.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Geste { Faire(Ordre), Voir(Page),
    /// Appuyer sur cette touche.
    Touche(KeyCode),
    /// Ce qui ne se rattrape pas demande deux fois.
    Certain(Ordre) }

#[derive(Clone, PartialEq, Debug)]
struct Case { mots: String, geste: Option<Geste>, large: f32, vif: bool }
#[derive(Clone, PartialEq, Debug, Default)]
struct Vue { titre: String, mots: String, lignes: Vec<Vec<Case>>, pied: String,
    /// Au milieu, le monde arrêté ; sinon en bas, là où l'on se parle.
    milieu: bool }

#[derive(Resource, Default)]
pub struct Ecran { vue: Option<Vue>, ici: (usize, usize), sur: Option<Ordre>, souris: Vec2,
    /// Le curseur est sur l'écran : le monde derrière ne prend pas le clic.
    pub dessus: bool }

impl Ecran {
    /// On nous demande de choisir, en bas de l'écran.
    pub fn demande(&self) -> bool { self.vue.as_ref().is_some_and(|v| !v.milieu) }
}

/// Ce qui tient tout l'écran, invisible.
#[derive(Component)]
pub struct Voile;
#[derive(Component)]
pub struct Cadre;
/// Une case, par sa ligne et son rang parmi celles qui se tiennent.
#[derive(Component)]
pub struct Place(usize, usize);

/// Un écran où l'on se déplace dans les deux sens : la croix et les flèches sont à lui.
pub fn tient(p: &Partie) -> bool { matches!(p.page, Some(Page::Sac(_) | Page::Bande | Page::Gestes | Page::Monde | Page::Villages)) || p.page.is_none() && p.b.exigence().is_none() && p.b.comptoir.as_ref().is_some_and(|c| c.marche) }

fn dit(mots: impl Into<String>, large: f32) -> Case { Case { mots: mots.into(), geste: None, large, vif: false } }
fn fait(mots: impl Into<String>, large: f32, geste: Geste) -> Case { Case { mots: mots.into(), geste: Some(geste), large, vif: false } }
fn or(n: i64) -> String { format!("{n} pièce{}", if n > 1 { "s" } else { "" }) }

/// Comment va l'un des nôtres, en un mot ou deux.
pub fn etat(b: &Bulle, q: Pid) -> String {
    let Some(c) = b.corps_de(q) else { return "loin d'ici".into() };
    if b.a_terre(q) { "à terre" } else if c.sante.saigne > 0 { "saigne" } else if c.sante.mal_en_point() { "mal en point" } else if c.en_combat() { "se bat" } else if let Some(t) = b.consigne(q) { t } else if b.faim(q) > 0 { "a faim" }
    else if b.tiennent.contains(&q) { "attend" } else { b.occupation(q).unwrap_or("Te suit") }.to_lowercase()
}

fn le_sac(b: &Bulle, q: Pid) -> Vue {
    let nom = |q: Pid| if q == b.moi { "Toi".to_string() } else { b.w.personnes[q].prenom.clone() };
    let chose = |a: &chronique::bulle::ecrans::Article| vec![dit(a.nom.clone(), 190.0), dit(a.vertu.clone(), 420.0), dit(if a.etat < 100 { format!("état {}", a.etat) } else { String::new() }, 80.0)];
    let mut lignes = vec![b.a_equiper().into_iter().map(|x| Case { vif: x == q, ..fait(nom(x), 0.0, Geste::Voir(Page::Sac(x))) }).collect::<Vec<_>>()];
    lignes.push(vec![dit(if q == b.moi { "SUR TOI".into() } else { format!("SUR {}", nom(q).to_uppercase()) }, 400.0)]);
    lignes.extend(b.porte(q).iter().map(chose));
    let sac = b.dans_le_sac();
    lignes.push(vec![dit(if sac.is_empty() { "TON SAC EST VIDE" } else { "DANS TON SAC" }, 400.0)]);
    lignes.extend(sac.iter().enumerate().map(|(n, a)| { let mut v = chose(a); v.push(fait(if q == b.moi { "mettre" } else { "donner" }, 92.0, Geste::Faire(Ordre::Mettre(n, q)))); v.push(fait("jeter", 92.0, Geste::Certain(Ordre::Jeter(n)))); v }));
    let ballots: Vec<String> = b.commerce.cargaison.iter().map(|(d, n)| format!("{n} de {}", d.nom())).collect();
    let mots = format!("{}{}", or(b.w.personnes[b.moi].or()), if ballots.is_empty() { String::new() } else { format!(". Ballots : {}", ballots.join(", ")) });
    Vue { titre: "Le sac".into(), mots, lignes, pied: "F3 : ta bande.   F2 : fermer".into(), milieu: true }
}

fn la_bande(b: &Bulle) -> Vue {
    let mut lignes = vec![];
    for &q in b.bande.iter().chain(&b.maisonnee.restes) {
        let suit = b.bande.contains(&q);
        let mut v = vec![dit(b.w.nom(q), 210.0), dit(if suit { etat(b, q) } else { "garde la maison".into() }, 170.0)];
        if suit && b.corps_de(q).is_some() {
            v.push(fait("équiper", 90.0, Geste::Voir(Page::Sac(q))));
            v.push(Case { vif: b.mene == q, ..fait(if b.mene == q { "te rendre la main" } else { "diriger" }, 150.0, Geste::Faire(Ordre::Mener(if b.mene == q { b.moi } else { q }))) });
            v.push(fait("laisser partir", 130.0, Geste::Certain(Ordre::Engager(q))));
        }
        lignes.push(v);
        let tache = b.tache_de(q);
        let sorte = |e: Option<Emploi>| match e { None => "rien de plus", Some(Emploi::Garder) => "veiller", Some(Emploi::Chasser) => "chasser", Some(Emploi::Forger) => "forger", Some(Emploi::Soigner) => "soigner", Some(Emploi::Peiner) => "louer ses bras" };
        lignes.push([None].into_iter().chain(Emploi::TOUS.map(Some)).map(|e| Case { vif: e == tache, ..fait(sorte(e), if e == Some(Emploi::Peiner) { 134.0 } else { 112.0 }, Geste::Faire(Ordre::Confier(q, e))) }).collect());
    }
    let mots = if lignes.is_empty() { "Personne ne te suit.".into() } else { match b.maisonnee.vivres { 0 => "Aucun repas d'avance.".into(), 1 => "Un repas d'avance.".into(), n => format!("{n} repas d'avance.") } };
    Vue { titre: "Les tiens".into(), mots, lignes, pied: "F2 : le sac.   F3 : fermer".into(), milieu: true }
}

/// Ce qui vient d'arriver ailleurs, et chez qui : une ligne y mène.
fn le_monde(b: &Bulle) -> Vue {
    let pl = chronique::export::Plume::new(&b.w);
    let mut lignes: Vec<Vec<Case>> = b.qui_regarder().into_iter().map(|(q, e)| vec![dit(format!("{} ({})", pl.titre(e), b.w.lieux[b.w.evts[e].lieu].nom), 560.0), fait(format!("suivre {}", b.w.personnes[q].prenom), 220.0, Geste::Faire(Ordre::Suivre(q)))]).collect();
    let mots = if lignes.is_empty() { "Rien de grave ces derniers mois." } else { "" }.into();
    lignes.push(vec![fait("choisir un village", 270.0, Geste::Voir(Page::Villages)), fait("arriver ici, en inconnu", 270.0, Geste::Certain(Ordre::Renaitre))]);
    Vue { titre: "Ailleurs, ces derniers mois".into(), mots, lignes, pied: "Échap : fermer".into(), milieu: true }
}
fn les_villages(b: &Bulle) -> Vue {
    let mut v: Vec<usize> = (0..b.w.lieux.len()).filter(|&l| !b.w.par_lieu[l].is_empty()).collect();
    v.sort_by_key(|&l| &b.w.lieux[l].nom);
    let lignes = v.chunks(4).map(|x| x.iter().map(|&l| Case { vif: l == b.lieu, ..fait(format!("{}, {}", b.w.lieux[l].nom, b.w.par_lieu[l].len()), 220.0, Geste::Faire(Ordre::Voir(l))) }).collect()).collect();
    Vue { titre: "Les villages, et combien y vivent".into(), mots: String::new(), lignes, pied: "Échap : fermer".into(), milieu: true }
}

/// Tout ce qu'on peut faire en ce moment. À la manette, les touches ne disent rien à personne.
fn les_gestes(p: &Partie, manette: &Manette, lettres: &gestes::Lettres) -> Vue {
    let mut lignes = vec![];
    for (titre, v) in gestes::possibles(&p.b, p.choisi) {
        lignes.push(vec![dit(titre.to_uppercase(), 400.0)]);
        // Deux par ligne : la liste reste courte.
        for deux in v.chunks(2) { lignes.push(deux.iter().map(|(k, nom, mots)| fait(if manette.active { mots.clone() } else { format!("{} : {mots}", lettres.nom(nom)) }, 400.0, Geste::Touche(*k))).collect()); }
    }
    lignes.push(vec![fait("comment on marche, on regarde, on s'arrête", 400.0, Geste::Voir(Page::Aide))]);
    Vue { titre: "Ce que tu peux faire".into(), mots: String::new(), lignes, pied: "Échap : fermer".into(), milieu: true }
}

/// Ce qui se choisit au comptoir : l'étal a ses colonnes, le reste est une liste.
fn le_comptoir(b: &Bulle) -> Option<Vue> {
    let c = b.comptoir.as_ref()?;
    let bourse = b.w.personnes[b.moi].or();
    let mut lignes = vec![];
    for r in b.etal().unwrap_or_default() {
        let achat = if !r.place { dit("il n'y en a plus", 170.0) } else if r.achat > bourse { dit(format!("{}, trop cher", or(r.achat)), 170.0) } else { fait(format!("acheter, {}", or(r.achat)), 170.0, Geste::Faire(Ordre::Troquer(r.quoi, true))) };
        let vente = if r.mien > 0 { fait(format!("vendre, {}", or(r.vente)), 160.0, Geste::Faire(Ordre::Troquer(r.quoi, false))) } else { dit(format!("se vend {}", or(r.vente)), 160.0) };
        lignes.push(vec![dit(r.quoi.nom(), 110.0), achat, vente, dit(if r.mien > 0 { format!("tu en portes {}", r.mien) } else { String::new() }, 130.0)]);
    }
    for (i, k) in c.choix.iter().enumerate().filter(|(_, k)| !c.marche || !matches!(k.genre().as_str(), "Charger" | "Ceder" | "Marche")) {
        let prix = match k.prix { 0 => String::new(), n => format!("   ({}{})", or(n), if n > bourse { ", trop cher" } else { "" }) };
        lignes.push(vec![fait(format!("{} : {}{prix}", i + 1, k.mots), 0.0, Geste::Faire(Ordre::Choisir(i)))]);
    }
    let mots = if lignes.is_empty() { format!("{}\nRien pour toi ici.", c.mots).trim().into() } else { c.mots.clone() };
    Some(Vue { titre: c.titre.clone(), mots, lignes, pied: if c.marche { format!("Tu as {} d'or.", or(bourse)) } else { String::new() }, milieu: false })
}

fn composer(p: &Partie, coffre: &Coffre, manette: &Manette, lettres: &gestes::Lettres) -> Option<Vue> {
    let b = &p.b;
    if coffre.menu.is_some() { return None; }
    match p.page {
        Some(Page::Sac(q)) => return Some(le_sac(b, q)),
        Some(Page::Bande) => return Some(la_bande(b)),
        Some(Page::Monde) => return Some(le_monde(b)),
        Some(Page::Villages) => return Some(les_villages(b)),
        Some(Page::Gestes) => return Some(les_gestes(p, manette, lettres)),
        Some(_) => return None,
        None => {}
    }
    if !b.w.vivant(b.moi) { return None; }
    if let Some(x) = b.exigence() {
        return Some(Vue { titre: b.w.nom(x.qui), mots: x.mots.clone(), lignes: vec![vec![fait(format!("P : {}", x.cede), 0.0, Geste::Faire(Ordre::Payer)), fait("F : te battre", 0.0, Geste::Faire(Ordre::Attaquer(x.qui))), dit(format!("{} s", x.secondes), 50.0)]], ..default() });
    }
    if b.a_terre(b.moi) { return None; }
    le_comptoir(b)
}

/// Les cases qu'on peut tenir, ligne par ligne.
fn prises(v: &Vue) -> Vec<Vec<Geste>> { v.lignes.iter().map(|l| l.iter().filter_map(|c| c.geste).collect()).collect() }

/// D'une case à l'autre : on saute les lignes où il n'y a rien à prendre, et l'on garde sa colonne si l'on peut.
fn glisser(v: &Vue, (l, c): (usize, usize), (dx, dy): (i32, i32)) -> (usize, usize) {
    let t = prises(v);
    let pleines: Vec<usize> = (0..t.len()).filter(|&i| !t[i].is_empty()).collect();
    if pleines.is_empty() { return (0, 0); }
    // La ligne a pu disparaître sous nos doigts : la plus proche.
    let k = (0..pleines.len()).min_by_key(|&k| pleines[k].abs_diff(l)).unwrap_or(0);
    let k = (k as i32 + dy).rem_euclid(pleines.len() as i32) as usize;
    let l = pleines[k];
    (l, (c.min(t[l].len() - 1) as i32 + dx).clamp(0, t[l].len() as i32 - 1) as usize)
}

pub fn tenir(mut c: Commands, mut e: ResMut<Ecran>, mut p: ResMut<Partie>, coffre: Res<Coffre>, (manette, lettres): (Res<Manette>, Res<gestes::Lettres>), f: Res<Formes>, t: Res<ButtonInput<KeyCode>>, clics: Res<ButtonInput<MouseButton>>, fenetre: Single<&Window, With<PrimaryWindow>>,
    voiles: Query<Entity, With<Voile>>, cadre: Query<(&ComputedNode, &UiGlobalTransform), With<Cadre>>, mut places: Query<(&Place, &ComputedNode, &UiGlobalTransform, &mut BackgroundColor)>) {
    let e = &mut *e;
    // Ce qu'on tient : sous le curseur s'il a bougé, sinon là où mènent les flèches.
    let curseur = fenetre.physical_cursor_position().filter(|_| !manette.active);
    e.dessus = curseur.is_some_and(|v| cadre.iter().any(|(n, g)| n.contains_point(*g, v)));
    let sous = curseur.and_then(|v| places.iter().find(|x| x.1.contains_point(*x.2, v)).map(|x| (x.0.0, x.0.1)));
    let avant = e.ici;
    let libre = tient(&p);
    if let Some(v) = &e.vue {
        if let (Some(s), Some(ou)) = (sous, curseur) && (ou != e.souris || clics.just_pressed(MouseButton::Left)) { e.ici = s; e.souris = ou; }
        if libre {
            let sens = |a, b| t.just_pressed(a) as i32 - t.just_pressed(b) as i32;
            let d = (sens(KeyCode::ArrowRight, KeyCode::ArrowLeft), sens(KeyCode::ArrowDown, KeyCode::ArrowUp));
            e.ici = glisser(v, e.ici, d);
        } else if manette.active { e.ici = if v.lignes.len() == 1 { (0, manette.rang()) } else { (manette.rang(), 0) }; }
        if e.ici != avant { e.sur = None; }
        let voulu = clics.just_pressed(MouseButton::Left) && sous.is_some() || libre && t.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
        let geste = prises(v).get(e.ici.0).and_then(|l| l.get(e.ici.1)).copied().filter(|_| voulu);
        match geste {
            Some(Geste::Certain(o)) if e.sur != Some(o) => e.sur = Some(o),
            Some(Geste::Faire(o) | Geste::Certain(o)) => {
                e.sur = None;
                p.b.ordonner(o);
                // Le voyage est fait : on regarde.
                if matches!(p.page, Some(Page::Monde | Page::Villages)) { (p.page, p.choisi, p.suivre) = (None, None, true); }
            }
            Some(Geste::Voir(page)) => p.page = Some(page),
            Some(Geste::Touche(k)) => (p.page, p.geste) = (None, Some(k)),
            None => {}
        }
    }
    // Celui qu'on habillait n'est plus là : on revient à soi.
    if let Some(Page::Sac(q)) = p.page && !p.b.a_equiper().contains(&q) { p.page = if p.b.a_equiper().is_empty() { None } else { Some(Page::Sac(p.b.a_equiper()[0])) }; }

    let mut neuve = composer(&p, &coffre, &manette, &lettres);
    if let Some(v) = &mut neuve { for k in v.lignes.iter_mut().flatten() { if matches!(k.geste, Some(Geste::Certain(o)) if e.sur == Some(o)) { k.mots = "vraiment ?".into(); } } if manette.active { v.pied = if v.milieu { "A : faire.   B : fermer".into() } else { v.pied.clone() }; } }
    if neuve != e.vue {
        // Un autre écran : on repart du début.
        if neuve.as_ref().map(|v| &v.titre) != e.vue.as_ref().map(|v| &v.titre) { (e.ici, e.sur) = ((0, 0), None); }
        for x in &voiles { c.entity(x).despawn(); }
        if let Some(v) = &neuve { if libre || tient(&p) { e.ici = glisser(v, e.ici, (0, 0)); } dresser(&mut c, v, &f, e.ici); }
        e.vue = neuve;
        return;
    }
    let montre = libre || manette.active || sous.is_some();
    for (n, _, _, mut fond) in &mut places {
        let k = teinte(montre && (n.0, n.1) == e.ici, e.vue.as_ref().and_then(|v| v.lignes.get(n.0)?.iter().filter(|c| c.geste.is_some()).nth(n.1)).is_some_and(|c| c.vif));
        if fond.0 != k { fond.0 = k; }
    }
}

pub fn teinte(tenue: bool, vif: bool) -> Color { if tenue { Color::srgba(0.95, 0.80, 0.42, 0.38) } else if vif { Color::srgba(1.0, 1.0, 1.0, 0.22) } else { Color::srgba(1.0, 1.0, 1.0, 0.07) } }

fn dresser(c: &mut Commands, v: &Vue, f: &Formes, ici: (usize, usize)) {
    let lettre = |t: f32| TextFont { font: f.police.clone().into(), font_size: FontSize::Px(t), ..default() };
    let encre = |k: f32| TextColor(Color::srgba(0.93, 0.90, 0.83, k));
    let place = if v.milieu { Node { align_items: AlignItems::Center, ..default() } } else { Node { align_items: AlignItems::End, padding: UiRect::bottom(px(90)), ..default() } };
    c.spawn((GlobalZIndex(5), Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, ..place }, Voile)).with_children(|c| {
        c.spawn((Cadre, Node { flex_direction: FlexDirection::Column, row_gap: px(4), max_width: px(f.ampleur * if v.milieu || v.lignes.iter().any(|l| l.len() > 3) { 960.0 } else { 640.0 }), padding: UiRect::axes(px(20), px(14)),
            border_radius: BorderRadius::all(px(6)), ..default() }, BackgroundColor(Color::srgba(0.07, 0.08, 0.10, if v.milieu { 0.96 } else { 0.86 })))).with_children(|c| {
            c.spawn((Text::new(v.titre.clone()), lettre(21.0), encre(1.0)));
            if !v.mots.is_empty() { c.spawn((Text::new(v.mots.clone()), lettre(16.0), encre(0.80), Node { margin: UiRect::bottom(px(4)), ..default() })); }
            for (l, ligne) in v.lignes.iter().enumerate() {
                c.spawn(Node { column_gap: px(6), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                    let mut n = 0;
                    for k in ligne {
                        let taille = Node { padding: UiRect::axes(px(if k.geste.is_some() { 9 } else { 2 }), px(3)), border_radius: BorderRadius::all(px(4)), width: if k.large > 0.0 { px(k.large * f.ampleur) } else { auto() }, ..default() };
                        let texte = (Text::new(k.mots.clone()), lettre(16.0), encre(if k.geste.is_some() { 1.0 } else { 0.78 }));
                        if k.geste.is_some() { c.spawn((Place(l, n), taille, BackgroundColor(teinte((l, n) == ici && v.milieu, k.vif)), children![texte])); n += 1; } else { c.spawn((taille, children![texte])); }
                    }
                });
            }
            if !v.pied.is_empty() { c.spawn((Text::new(v.pied.clone()), lettre(14.0), encre(0.60), Node { margin: UiRect::top(px(6)), ..default() })); }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_saute_ce_qui_ne_se_prend_pas() {
        let x = || fait("x", 0.0, Geste::Faire(Ordre::Payer));
        let v = Vue { lignes: vec![vec![x(), x()], vec![dit("rien", 0.0)], vec![x(), x(), x()], vec![x()]], ..default() };
        assert_eq!(glisser(&v, (0, 1), (0, 1)), (2, 1));
        assert_eq!(glisser(&v, (2, 2), (0, 1)), (3, 0));
        assert_eq!(glisser(&v, (3, 0), (0, 1)), (0, 0));
        assert_eq!(glisser(&v, (2, 2), (1, 0)), (2, 2));
        // La ligne qu'on tenait n'existe plus.
        assert_eq!(glisser(&v, (9, 0), (0, 0)), (3, 0));
        assert_eq!(glisser(&Vue::default(), (4, 4), (0, 1)), (0, 0));
    }
}
