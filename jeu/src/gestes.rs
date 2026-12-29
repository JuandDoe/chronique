//! Tout ce qu'on peut faire, là, maintenant : une seule liste pour le clavier, la souris et la manette.
//! Choisir une ligne appuie sur sa touche : ce qu'elle fait est dans `commandes.rs`, et nulle part ailleurs.

use super::*;
use bevy::input::keyboard::{Key, KeyboardInput};

pub type Ligne = (KeyCode, &'static str, String);

/// Les gestes du moment, par paquets : celui qu'on regarde, soi, puis le jeu lui-même. Ce qui n'aurait aucun effet ne se montre pas.
pub fn possibles(b: &Bulle, choisi: Option<Pid>) -> Vec<(String, Vec<Ligne>)> {
    let l = |k, nom, mots: &str| (k, nom, mots.to_string());
    let mut v = vec![];
    if b.temoin {
        if let Some(q) = choisi.or(b.suivi()).filter(|&q| b.w.vivant(q)) {
            let mut g = vec![];
            if b.suivi() != Some(q) { g.push(l(KeyCode::KeyF, "F", "suivre des yeux")); }
            if b.w.vie_libre(q) { g.push(l(KeyCode::KeyR, "R", "entrer dans sa vie")); }
            if !g.is_empty() { v.push((b.nom_vu(q), g)); }
        }
        v.push(("Le monde".into(), vec![l(KeyCode::KeyN, "N", "ce qui se passe ailleurs, et y aller"), l(KeyCode::KeyM, "M", "la carte"), l(KeyCode::KeyT, "T", "laisser passer une année"), l(KeyCode::F9, "F9", "les parties")]));
        return v;
    }
    if !b.w.vivant(b.moi) { return v; }
    let (moi, corps) = (b.mene, b.corps_de(b.mene));
    let bat = corps.is_some_and(|c| c.en_combat());
    if let Some(q) = choisi.filter(|&q| q != moi) {
        let (couche, sien, grand) = (b.a_terre(q), b.bande.contains(&q), b.w.adulte(q));
        let mut g = vec![];
        if !b.w.vivant(q) || couche { g.push(l(KeyCode::KeyE, "E", "fouiller")); } else if sien { g.push(l(KeyCode::KeyE, "E", "équiper avec ton butin")); }
        if b.w.vivant(q) {
            g.push(l(KeyCode::KeyB, "B", "panser"));
            if couche { g.push(l(KeyCode::KeyI, "I", "charger sur ton dos")); }
            if grand && !couche { g.push(l(KeyCode::KeyR, "R", if sien { "laisser partir" } else { "proposer de te suivre" })); }
            if grand && !couche && !sien { g.push(l(KeyCode::KeyK, "K", "détrousser")); }
            if grand { g.push(l(KeyCode::KeyF, "F", if couche { "achever" } else { "attaquer" })); }
        }
        v.push((b.nom_vu(q), g));
    }
    let mut g = vec![];
    if bat || b.menace().is_some() {
        g.extend([l(KeyCode::KeyG, "G", if corps.is_some_and(|c| c.garde) { "baisser ta garde" } else { "te mettre en garde" }), l(KeyCode::KeyQ, "Q", "choisir où frapper"), l(KeyCode::KeyZ, "Z", "appuyer le prochain coup"), l(KeyCode::ShiftLeft, "Maj", "un pas en arrière"), l(KeyCode::ControlLeft, "Ctrl", "bousculer")]);
    }
    // Quand on regarde quelqu'un, B est pour lui.
    if choisi.is_none_or(|q| q == moi) && corps.is_some_and(|c| c.sante.saigne > 0) { g.push(l(KeyCode::KeyB, "B", "panser tes plaies")); }
    if corps.is_some_and(|c| c.porte().is_some()) { g.push(l(KeyCode::KeyI, "I", "poser celui que tu portes")); }
    if !b.bande.is_empty() { g.extend([l(KeyCode::KeyH, "H", "crier un ordre"), l(KeyCode::Tab, "Tab", "en diriger un autre")]); }
    if !bat {
        g.extend([l(KeyCode::KeyV, "V", "travailler"), l(KeyCode::KeyN, "N", "la terre : bâtir, camper, gouverner, prendre")]);
        let ici = corps.map_or((0, 0), |c| (c.x, c.y));
        let cheval = b.troupeau.iter().filter(|x| x.espece == Betail::Cheval && (x.maitre == moi || (x.x - ici.0).pow(2) + (x.y - ici.1).pow(2) < (4 * CASE).pow(2)));
        if let Some(x) = cheval.max_by_key(|x| x.maitre == moi) { g.push(l(KeyCode::KeyU, "U", if x.maitre != moi { "prendre ce cheval, qui n'est pas à toi" } else if x.monte { "descendre de cheval" } else { "monter à cheval, ou le siffler" })); }
        if !b.malle.is_empty() || b.tenue_de(moi).is_some() { g.push(l(KeyCode::KeyO, "O", if b.tenue_de(moi).is_some() { "reprendre ton habit et ton nom" } else { "changer d'habit et de nom" })); }
    }
    if b.w.personnes[moi].jet != Jet::Rien { g.push(l(KeyCode::KeyY, "Y", if b.au_dos.contains(&moi) { "reprendre l'arc en main" } else { "mettre l'arc au dos" })); }
    if b.w.personnes[b.moi].don != Don::Aucun { g.push(l(KeyCode::KeyJ, "J", "appeler le don")); }
    g.push(l(KeyCode::F2, "F2", "ton sac"));
    if !b.bande.is_empty() || !b.maisonnee.restes.is_empty() { g.push(l(KeyCode::F3, "F3", "les tiens, et ce qu'ils font")); }
    if !bat { g.extend([l(KeyCode::F4, "F4", "ce que tu veux, et le jurer"), l(KeyCode::KeyT, "T", "laisser passer une année")]); }
    v.push(("Toi".into(), g));
    v.push(("Le reste".into(), vec![l(KeyCode::KeyM, "M", "ta carte"), l(KeyCode::KeyI, "I", "ce que tu as entendu sur les morts"), l(KeyCode::KeyL, "L", "le récit de ta vie"), l(KeyCode::F9, "F9", "les parties")]));
    // Avec un blessé en vue, ou sur le dos, I ne parle plus des morts.
    let pris = v.iter().rev().skip(1).any(|p| p.1.iter().any(|x| x.0 == KeyCode::KeyI));
    if pris && let Some(p) = v.last_mut() { p.1.retain(|x| x.0 != KeyCode::KeyI); }
    v
}

/// Ce qui est écrit sur les touches. Elles se lisent par leur place : là où un clavier américain a Q et Z, un clavier français a A et W.
#[derive(Resource)]
pub struct Lettres { pub francais: bool }
/// Le jeu parle français : on le suppose, jusqu'à ce qu'une touche dise le contraire.
impl Default for Lettres { fn default() -> Self { Lettres { francais: true } } }
impl Lettres {
    pub fn nom(&self, n: &'static str) -> &'static str { match n { "Q" if self.francais => "A", "Z" if self.francais => "W", n => n } }
}

pub fn apprendre(mut lettres: ResMut<Lettres>, mut frappes: MessageReader<KeyboardInput>) {
    for f in frappes.read() {
        let Key::Character(c) = &f.logical_key else { continue };
        let vu = match (f.key_code, c.to_lowercase().as_str()) { (KeyCode::KeyA, "q") | (KeyCode::KeyQ, "a") | (KeyCode::KeyW, "z") | (KeyCode::KeyZ, "w") => true, (KeyCode::KeyA, "a") | (KeyCode::KeyQ, "q") | (KeyCode::KeyW, "w") | (KeyCode::KeyZ, "z") => false, _ => continue };
        if lettres.francais != vu { lettres.francais = vu; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Qui regarde n'a que des gestes de témoin.
    #[test]
    fn un_temoin_ne_touche_a_rien() {
        let mut b = Bulle::regarder(partie::Depart::monde(1, 50), 0).unwrap();
        let q = b.corps.iter().map(|c| c.qui).find(|&q| b.w.vie_libre(q)).unwrap();
        let touches = |b: &Bulle, c| possibles(b, c).iter().flat_map(|p| p.1.iter().map(|x| x.0)).collect::<Vec<_>>();
        assert!(!touches(&b, None).contains(&KeyCode::KeyR));
        assert!(touches(&b, Some(q)).contains(&KeyCode::KeyF) && touches(&b, Some(q)).contains(&KeyCode::KeyR));
        b.ordonner(Ordre::Suivre(q));
        assert!(!touches(&b, None).contains(&KeyCode::KeyF) && touches(&b, None).contains(&KeyCode::KeyR));
    }

    /// Une ligne appuie sur une touche : deux lignes ne peuvent pas avoir la même.
    #[test]
    fn chaque_geste_a_sa_touche() {
        let mut b = Bulle::new(partie::Depart::monde(1, 5), 0);
        let autre = b.corps.iter().map(|c| c.qui).find(|&q| q != b.moi && b.w.adulte(q)).unwrap();
        for tour in 0..2 {
            if tour == 1 { b.bande.push(autre); }
            for choisi in [None, Some(autre)] {
                let v = possibles(&b, choisi);
                let touches: Vec<KeyCode> = v.iter().flat_map(|p| p.1.iter().map(|x| x.0)).collect();
                for (i, k) in touches.iter().enumerate() { assert!(!touches[..i].contains(k), "{k:?} deux fois"); }
                assert!(touches.len() < 24, "{} lignes", touches.len());
                assert_eq!(touches.contains(&KeyCode::KeyR), choisi.is_some());
                assert_eq!(touches.contains(&KeyCode::KeyH), tour > 0);
            }
        }
    }
}
