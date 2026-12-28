// Le petit tableau, repris pixel par pixel : reflets, contours, brume, pluie, puis la palette. Rien ici n'est à la taille de la fenêtre.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Reglages {
    // Largeur et hauteur du petit tableau, mètres par pixel, temps.
    taille: vec4<f32>,
    // Le milieu de la vue dans le plan de l'écran, puis ce qu'y fait un mètre de haut, et un mètre de sol.
    vue: vec4<f32>,
    // Nuit, brouillard, pluie, neige qui tombe.
    ciel: vec4<f32>,
    // La couleur de la brume, et la brume basse.
    brume: vec4<f32>,
    // Le malaise, combien l'on est dedans, l'exposition, rien ; puis celui qu'on suit, au milieu du brouillard.
    etat: vec4<f32>,
    heros: vec4<f32>,
    // La pièce où l'on se tient : son coin du fond à gauche, puis l'autre.
    piece: vec4<f32>,
    // Vers où est le soleil, et la force de ses rais ; leur couleur.
    soleil: vec4<f32>,
    rais: vec4<f32>,
    // Ce que l'heure ajoute aux ombres, et ce qu'elle fait des clartés.
    ombres: vec4<f32>,
    clartes: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> r: Reglages;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tableau: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var table: texture_3d<f32>;
// Les lampes cuites d'avance, les mêmes que dans `matiere.wesl`.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var lueurs: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var doux: sampler;

fn hachage(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn bruit(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hachage(i), hachage(i + vec2(1.0, 0.0)), u.x), mix(hachage(i + vec2(0.0, 1.0)), hachage(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn lire(p: vec2<i32>) -> vec4<f32> { return textureLoad(tableau, clamp(p, vec2(0), vec2<i32>(r.taille.xy) - 1), 0); }
const EAU: f32 = -0.35;
// Ce que la brume renvoie des lampes.
const HALO: f32 = 0.10;
// Les gens portent leur hauteur vingt mètres plus haut.
fn est_quelquun(a: f32) -> bool { return a > 19.0; }
// Sous zéro, de l'eau : celle du fleuve, ou une flaque au ras du sol.
fn haut(a: f32) -> f32 { return select(select(a - 1.0, a - 21.0, a > 19.0), select(EAU, 0.0, a < -1.5), a < 0.0); }
// La hauteur du pixel dans le plan de l'écran, en mètres, vers le haut.
fn montee(y: i32) -> f32 { return r.vue.y + (r.taille.y * 0.5 - f32(y) - 0.5) * r.taille.z; }
fn travers(x: i32) -> f32 { return r.vue.x + (f32(x) + 0.5 - r.taille.x * 0.5) * r.taille.z; }
// Combien ce pixel est proche de nous.
fn proche(y: i32, a: f32) -> f32 { return (haut(a) - montee(y) * r.vue.z) / r.vue.w; }

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(floor(in.uv * r.taille.xy));
    let t = r.taille.w;
    let ici = lire(p);
    var c = ici.rgb;
    let h = haut(ici.a);

    if ici.a < 0.0 {
        // Ce qui dépasse de l'eau plus haut dans l'image s'y mire, la tête en bas.
        let niveau = haut(ici.a);
        let ride = i32(round(1.4 * sin(f32(p.y) * 0.9 + t * 3.0) * bruit(vec2(f32(p.y) * 0.3, t * 0.8))));
        for (var i = 1; i < 110; i++) {
            let q = p + vec2(ride, -i);
            if q.y < 0 { break; }
            let a = lire(q);
            if a.a < 0.0 { continue; }
            let monte = f32(i) * r.taille.z / (2.0 * r.vue.z);
            if abs((haut(a.a) - niveau) - monte) < r.taille.z * 0.9 { c = mix(c, a.rgb * vec3(0.60, 0.74, 0.80), 0.62); break; }
        }
    } else {
        let g = lire(p + vec2(-1, 0)); let dr = lire(p + vec2(1, 0)); let ha = lire(p + vec2(0, -1)); let ba = lire(p + vec2(0, 1));
        let d = proche(p.y, ici.a);
        let v = vec4(proche(p.y, g.a), proche(p.y, dr.a), proche(p.y - 1, ha.a), proche(p.y + 1, ba.a));
        let pente = r.taille.z * r.vue.z / r.vue.w;
        if est_quelquun(ici.a) {
            // Un bras devant le corps, un menton devant le col : ce qui est derrière prend un trait d'ombre.
            let devant = max(select(-9.0, v.x, est_quelquun(g.a)), max(select(-9.0, v.y, est_quelquun(dr.a)), select(-9.0, v.z, est_quelquun(ha.a)))) - d;
            if devant > 0.11 { c *= vec3(0.60, 0.50, 0.62); }
        } else {
            // On cerne les gens par dehors, d'une ombre de leur propre couleur : ils gardent tous leurs pixels.
            var cerne = vec4(0.0);
            if est_quelquun(g.a) && v.x > d + 0.10 { cerne = vec4(g.rgb, 1.0); }
            else if est_quelquun(dr.a) && v.y > d + 0.10 { cerne = vec4(dr.rgb, 1.0); }
            else if est_quelquun(ba.a) && v.w > d + 0.10 { cerne = vec4(ba.rgb, 1.0); }
            else if est_quelquun(ha.a) && v.z > d + 0.25 { cerne = vec4(ha.rgb, 1.0); }
            // Les choses : plus sombres là où elles passent devant le lointain, plus claires sur leurs arêtes, plus creuses dans leurs plis.
            let saut = max(max(d - v.x, d - v.y), max(d - v.z, d - v.w - pente));
            let arete = max(2.0 * d - v.x - v.y, 2.0 * d - v.z - v.w);
            let pli = max(v.x + v.y - 2.0 * d, v.z + v.w - 2.0 * d);
            if cerne.a > 0.0 { c = min(c, cerne.rgb) * vec3(0.30, 0.24, 0.34); }
            else if h > 0.12 && saut > 0.55 { c *= vec3(0.50, 0.44, 0.54); }
            else if h > 0.30 && saut < 0.4 && arete > r.taille.z * 0.85 && arete < 0.5 { c *= vec3(1.32, 1.28, 1.18); }
            else if h > 0.10 && pli > r.taille.z * 1.2 && pli < 0.8 { c *= vec3(0.80, 0.76, 0.84); }
        }
    }
    // Où l'on est dans le monde.
    let sud = (h * r.vue.z - montee(p.y)) / r.vue.w;
    let monde = vec2(travers(p.x), sud);
    // Au-delà du plan, on n'ira pas : le pays s'y enfonce dans l'ombre, puis dans la nuit.
    let hors = max(abs(monde.x), abs(monde.y)) - 60.0;
    if hors > -4.0 {
        let bord = hors + 5.0 * (bruit(monde * vec2(0.22, 0.40)) - 0.5) + 2.0 * (bruit(monde * vec2(0.9, 1.7)) - 0.5);
        c = mix(c * mix(vec3(1.0), vec3(0.26, 0.32, 0.46), smoothstep(-3.0, 7.0, bord)), vec3(0.0018, 0.0015, 0.0080), smoothstep(6.0, 10.5, bord));
    }
    // La brume du matin traîne au ras du sol, en écharpes.
    let echarpe = bruit(monde * vec2(0.07, 0.16) + vec2(t * 0.05, 0.0)) * 0.65 + bruit(monde * vec2(0.22, 0.5) + vec2(t * 0.09, 3.0)) * 0.35;
    let basse = r.brume.w * smoothstep(0.42, 0.80, echarpe) * clamp(1.0 - h / 2.4, 0.0, 1.0);
    c = mix(c, r.brume.rgb, basse * select(1.0, 0.35, ici.a < 0.0));
    // Le brouillard est une mer : les toits et les cimes en sortent, des bancs y dérivent, et l'on voit clair autour de soi. Dans la tempête, c'est la neige qui file au ras du sol.
    // Sur l'eau, un voile léger ne ferait que des taches.
    let epais = r.ciel.y * select(1.0, r.ciel.y, ici.a < 0.0);
    if r.ciel.y > 0.0 {
        let file = smoothstep(0.7, 1.0, r.ciel.w);
        let allure = t * mix(vec3(0.10, 0.19, 0.30), vec3(0.75, 1.50, 2.60), file);
        let large = mix(vec2(1.0), vec2(0.45, 1.25), file);
        let vagues = bruit(monde * vec2(0.055, 0.12) * large - vec2(allure.x, 0.0)) * 0.36 + bruit(monde * vec2(0.17, 0.40) * large - vec2(allure.y, 9.0)) * 0.30
            + bruit(monde * vec2(0.42, 1.3) * large - vec2(allure.z, 23.0)) * 0.21 + bruit(monde * vec2(1.0, 3.6) * large - vec2(allure.z * 1.6, 41.0)) * 0.13;
        // Un voile léger est partout le même : une éclaircie autour de soi y ferait une tache. La nuit, elle découvrirait un trou noir : il y reste un peu de brume, mais pas sur les gens.
        let clairiere = smoothstep(2.0, 20.0, length(monde - r.heros.xz) + 9.0 * (vagues - 0.5));
        let loin = mix(1.0, max(clairiere, select(0.42, 0.0, est_quelquun(ici.a)) * r.ciel.x), smoothstep(0.15, 0.5, r.ciel.y));
        let sort = 1.0 - 0.80 * smoothstep(1.4, 6.0, h + 2.0 * (vagues - 0.5));
        let avant = c;
        // L'air boit la couleur avant la lumière : ce qui s'éloigne prend la teinte de la brume, et reste dans sa rampe. Un vert passe d'abord par le vert-de-gris. Les lampes percent.
        let clarte = dot(c, vec3(0.3, 0.6, 0.1));
        // On les reconnaît à ce qu'elles sont chaudes, et plus claires que la brume : de nuit, il en faut bien moins qu'à midi.
        let perce = clarte / max(dot(r.brume.rgb, vec3(0.3, 0.6, 0.1)), 0.001);
        let feu = smoothstep(0.35, 0.65, smoothstep(0.7, 2.5, perce) * smoothstep(0.25, 0.65, (c.r - c.b) / max(c.r, 0.001)));
        let air = epais * loin * (1.0 - max(smoothstep(1.6, 5.0, perce), 0.85 * feu));
        let vert = clamp((c.g - max(c.r, c.b)) / max(c.g, 0.001) * 3.0, 0.0, 1.0);
        let ton = mix(r.brume.rgb / max(dot(r.brume.rgb, vec3(0.3, 0.6, 0.1)), 0.001), vec3(0.58, 1.22, 0.92), vert * (1.0 - smoothstep(0.30, 0.75, air)));
        c = mix(c, clarte * ton, min(air * 1.6, 1.0) * 0.95);
        c = mix(c, r.brume.rgb * 0.60, air * (0.10 + 0.18 * sort));
        // Ce qui était chaud passe par le gris avant de bleuir, pas par le mauve.
        if avant.r > avant.b && avant.g >= avant.b * 0.9 { c.g += 0.85 * max(min(c.r, c.b) - c.g, 0.0); }
        // Puis les bancs, qui s'effilochent : c'est la palette qui leur donne leurs tons.
        let banc = smoothstep(0.38, 0.72, vagues);
        c = mix(c, r.brume.rgb * (0.58 + 0.70 * banc), epais * loin * sort * (0.06 + 0.72 * banc) * (1.0 - 0.7 * feu));
        // Devant une lampe, l'air s'éclaire : on remonte du sol vers l'œil, et l'on ramasse ce qu'il renvoie.
        var halo = 0.0;
        for (var i = 0; i < 7; i++) {
            let s = (f32(i) + 0.4 + 0.5 * vagues) * 0.75;
            let la = textureSampleLevel(lueurs, doux, (monde + vec2(0.0, s * r.vue.z)) / 120.0 + 0.5, 0.0);
            halo += step(0.3, la.b) * (la.r + 0.8 * la.g) * exp(-0.62 * (max(h, 0.0) + s * r.vue.w));
        }
        // Faible, elle éclaircit la brume sans la dorer : un peu d'or dans du bleu ferait du kaki.
        let rend = HALO * halo * r.ciel.x * epais * (0.45 + 0.55 * loin) * (0.6 + 0.8 * vagues);
        let reste = max(dot(c, vec3(0.3, 0.6, 0.1)), 0.0001);
        c = mix(c / reste, vec3(1.58, 0.82, 0.32), smoothstep(0.22, 0.78, rend / (rend + reste))) * (reste + rend);
    }
    // Le matin et le soir, le soleil passe par rais entre les nuages.
    if r.rais.w > 0.0 {
        // Ils tombent toujours un peu de haut : couchés, ils feraient des rayures.
        let vers = normalize(vec2(r.soleil.x, max(r.soleil.y * r.vue.z - r.soleil.z * r.vue.w, 0.62)));
        let la = vec2(travers(p.x), montee(p.y));
        let bande = dot(la, vec2(-vers.y, vers.x));
        let rai = smoothstep(0.52, 0.74, bruit(vec2(bande * 0.34 + t * 0.03, 2.0)) * 0.7 + bruit(vec2(bande * 1.1 - t * 0.05, 5.0)) * 0.3) * (0.55 + 0.45 * bruit(vec2(dot(la, vers) * 0.12, bande * 0.2 + t * 0.06)));
        // La lumière réveille ce qu'elle touche, plus qu'elle ne le couvre : le vert reste vert.
        let force = floor(rai * 3.0 + 0.5) / 3.0;
        // Sur l'eau, l'orange ferait du gris : il n'y reste que de la clarté.
        let sec = select(0.0, 1.0, ici.a >= 0.0);
        c = c * (1.0 + 11.0 * r.rais.w * force * mix(vec3(0.70, 0.80, 0.80), vec3(1.10, 1.0, 0.72), sec)) + r.rais.rgb * r.rais.w * 0.22 * force * sec;
    }

    // Quand on est quelque part, le reste du monde s'éteint : il n'en reste que des formes bleues, et les lampes.
    if r.etat.y > 0.0 && !(monde.x > r.piece.x && monde.x < r.piece.z && monde.y > r.piece.y && monde.y < r.piece.w) {
        let chaleur = clamp((c.r - c.b) / max(c.r, 0.0001) * 1.3 - 0.2, 0.0, 1.0);
        // Si sombre, il faut un bleu franc : à moitié gris, la palette le prendrait pour du vert.
        c = mix(c, mix(c, vec3(dot(c, vec3(0.3, 0.6, 0.1))) * vec3(0.56, 0.64, 2.10), 0.88 * (1.0 - chaleur)) * mix(0.24, 0.30, chaleur), r.etat.y);
    }

    // Ce qui tombe du ciel.
    if r.ciel.z > 0.0 {
        // Deux rideaux de pluie : le proche, long et clair ; le lointain, court et sombre.
        for (var n = 0; n < 2; n++) {
            let f = f32(n);
            let x = floor(f32(p.x) + f32(p.y) * (0.24 - 0.05 * f)) + f * 501.0;
            let pas = 96.0 - 30.0 * f;
            let chute = f32(p.y) - floor(t * 30.0) / 30.0 * (460.0 - 150.0 * f + 120.0 * hachage(vec2(x, 1.0))) + hachage(vec2(x, 7.0)) * 400.0;
            let ici = fract(chute / pas) * pas;
            if hachage(vec2(x, floor(chute / pas))) < (0.13 + 0.07 * f) * r.ciel.z && ici < 9.0 - 4.0 * f { c = c * 0.66 + (vec3(0.18, 0.22, 0.28) + r.brume.rgb * 0.6) * (0.44 - 0.18 * f) * select(0.7, 1.0, ici > 4.0 - 2.0 * f); }
        }
    }
    if r.ciel.w > 0.0 {
        // Trois rideaux de flocons. Il neige doucement ; dans la tempête, chacun laisse un trait en travers.
        let file = smoothstep(0.7, 1.0, r.ciel.w);
        for (var n = 0; n < 3; n++) {
            let f = f32(n);
            let s = 1.0 + f * 0.5;
            let maille = vec2(13.0 + 6.0 * f) * vec2(1.0 + 1.4 * file, 1.0);
            let q = vec2(f32(p.x) + 14.0 * sin(t * 0.7 + f) * (1.0 - file) + (f32(p.y) * 0.35 - t * 210.0 * s) * file + 14.0 * t * s * (1.0 - file), f32(p.y) - t * (26.0 + 52.0 * file) * s) / maille;
            let o = vec2(hachage(floor(q) + f * 17.0), hachage(floor(q) + 91.0 + f));
            let e = abs(fract(q) - o) * maille / vec2(1.0 + (2.0 + 2.0 * f) * file, 1.0);
            if max(e.x, e.y) < 0.55 + 0.25 * f * (1.0 - file) && o.x + o.y < 0.55 + 0.6 * r.ciel.w { c = mix(c, vec3(0.80, 0.88, 1.0) * (0.35 + 0.65 * (1.0 - r.ciel.x)) * (0.66 + 0.22 * f), 0.85); }
        }
    }

    // La pellicule : exposition, épaule douce, puis l'heure, qui teint les ombres d'un côté et les clartés de l'autre.
    c *= r.etat.z;
    c = c * (1.0 + c * 0.12) / (1.0 + c * 0.85);
    let l0 = clamp(dot(c, vec3(0.3, 0.6, 0.1)), 0.0, 1.0);
    c = mix(c + r.ombres.rgb * (1.0 - l0) * (1.0 - l0), c * r.clartes.rgb, smoothstep(0.0, 0.7, l0));
    c = max(mix(vec3(l0), c, r.clartes.w), vec3(0.0));
    let coin = length((vec2<f32>(p) / r.taille.xy - 0.5) * vec2(1.0, 0.85));
    // Les coins s'éteignent en bleuissant, comme toute ombre ici ; le brouillard, lui, n'a qu'une couleur.
    c *= 1.0 - smoothstep(0.42, 0.78, coin) * mix(vec3(0.52, 0.45, 0.30), vec3(0.40), r.ciel.y);
    // Sans connaissance : il ne reste que des formes d'un rouge sombre, et la nuit qui se referme sur le corps.
    if r.etat.x > 0.0 {
        let la = vec2(travers(p.x), montee(p.y)) - vec2(r.heros.x, 0.4 - r.heros.z * r.vue.w);
        let ferme = smoothstep(2.5, 12.0, length(la) + 2.4 * (bruit(la * vec2(0.5, 0.9) + t * 0.15) - 0.5) + 0.5 * sin(t * 2.2));
        let clair = dot(c, vec3(0.3, 0.6, 0.1));
        let forme = select(min(clair * 0.80, 0.17), min(clair * 1.30, 0.30), est_quelquun(ici.a));
        c = mix(c, vec3(1.95, 0.50, 0.50) * forme * (1.0 - 0.94 * ferme) + vec3(0.0030, 0.0012, 0.0045), r.etat.x);
    }

    // La palette : la teinte la plus proche, sans tramage. Ce sont ses paliers qui dessinent les halos.
    let vu = clamp(select(1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3(0.0031308)), vec3(0.0), vec3(1.0));
    return vec4(textureLoad(table, vec3<i32>(floor(vu * 47.0 + 0.5)), 0).rgb, 1.0);
}
