// La matière de tout ce qui est modelé : la lumière par paliers, les ombres, les nuages qui passent, le vent, la neige, l'eau et les fenêtres.
// L'opacité ne sert pas à voir au travers : elle porte la hauteur, dont `ecran.wesl` tire les contours et les reflets.
import bevy_pbr::render::{
    clustered_forward,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings as scene,
    shadows::fetch_directional_shadow,
    view_transformations::position_world_to_clip,
};

struct Matiere {
    // Nuit, neige, vent, genre (0 solide, 1 sol, 2 eau, 3 gens, 4 fumée, 5 ombre posée).
    ciel: vec4<f32>,
    // Celui qu'on suit : sa place, avec entre les deux le rayon du jour qu'on ouvre devant lui, puis ce qu'un mètre de haut cache de sol. S'il est dans une pièce, ses bords ouest, est et sud, puis -1.
    heros: vec4<f32>,
    // La lumière d'en haut à gauche, du ciel, et celle que renvoie la terre ; puis ce que cachent les nuages, l'eau tombée, l'heure.
    soleil: vec4<f32>,
    zenith: vec4<f32>,
    rebond: vec4<f32>,
    // Ce dont on teint le tout : le rouge d'un blessé, le noir d'un toit brûlé. Puis 1 pour ce qui peut se trouver dans une pièce.
    teinte: vec4<f32>,
    // De combien l'image sera éclaircie ensuite, si l'on est entré quelque part, ce que l'œil a perdu des couleurs, et si c'est la lune qui éclaire.
    oeil: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> m: Matiere;
// Les lampes qui ne bougent pas, cuites d'avance : lanternes, fenêtres, pièces, et ce qui manque de ciel au pied des murs.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var lueurs: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var doux: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var peinture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var net: sampler;

const COTE: f32 = 120.0;
// Ce que font à l'écran un mètre de sol et un mètre de haut, et un mètre en gros pixels : les mêmes que dans `mod.rs`.
const SOL: f32 = 0.6;
const HAUT: f32 = 0.8;
const CASE_EN_PIXELS: f32 = 16.0;

fn hachage(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
/// À quel point il fait plein air ici : rien sous un toit, tout au milieu d'un pré.
fn ouvert(q: vec2<f32>) -> f32 {
    let t = vec2<f32>(textureDimensions(lueurs));
    return textureLoad(lueurs, vec2<i32>(clamp((q / COTE + 0.5) * t, vec2(0.0), t - 1.0)), 0).b;
}
fn bruit(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hachage(i), hachage(i + vec2(1.0, 0.0)), u.x), mix(hachage(i + vec2(0.0, 1.0)), hachage(i + vec2(1.0, 1.0)), u.x), u.y);
}
// Le temps avance par à-coups, comme une animation dessinée.
fn cran(n: f32) -> f32 { return floor(scene::globals.time * n) / n; }
// Le vent passe par rafales, qu'on voit courir sur les blés.
fn souffle(q: vec2<f32>) -> f32 {
    let t = cran(9.0);
    let rafale = bruit(q * 0.12 + vec2(-t * 0.9, t * 0.25));
    return m.ciel.z * (rafale * rafale * 1.5 + 0.12 * sin(t * 3.0 + q.x * 1.7 + q.y));
}
// Un escalier aux marches un peu usées : la lumière change par paliers, sans qu'un toit entier saute d'un ton à l'autre.
fn paliers(x: f32, n: f32) -> f32 { let v = x * n; return (floor(v) + smoothstep(0.60, 0.95, fract(v))) / n; }

@vertex
fn vertex(brut: Vertex) -> VertexOutput {
    let v = decompress_vertex(brut, brut.instance_index);
    var out: VertexOutput;
    let monde = mesh_functions::get_world_from_local(brut.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(monde, vec4(v.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, brut.instance_index);
@if(VERTEX_COLORS) {
    out.color = v.color;
    let souple = clamp(1.0 - v.color.a, 0.0, 1.0);
    if souple > 0.0 { let k = souple * souffle(p.xz); p = vec4(p.x + k, p.y - abs(k) * 0.15, p.z, p.w); }
}
@if(VERTEX_UVS_A)
    out.uv = v.uv;
    // Une bouffée de fumée porte son âge.
    if m.ciel.w > 3.5 && m.ciel.w < 4.5 { out.uv.y = f32(mesh_functions::get_tag(brut.instance_index)) / 255.0; }
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
    return out;
}

// Les ombres des nuages : de grandes taches qui glissent sur le pays, là où le soleil passerait.
fn nuages(p: vec3<f32>, l: vec3<f32>) -> f32 {
    let q = p.xz - l.xz / max(l.y, 0.3) * p.y + vec2(-1.1, 0.35) * cran(6.0);
    let n = bruit(q * 0.041) * 0.58 + bruit(q * 0.105 + 7.0) * 0.26 + bruit(q * vec2(0.42, 0.70)) * 0.12 + bruit(q * vec2(1.6, 3.1)) * 0.04;
    // Deux tons francs, au bord brossé : adouci, il se cernerait d'un trait.
    return 1.0 - 0.24 * (step(0.55, n) + step(0.62, n));
}

// Des rangs qui se recouvrent, comme sur tous les toits : l'ombre du rang du dessus, le jour sur la lèvre de celui-ci.
fn rang(f: f32, h: f32, pv: f32, creux: f32, levre: f32) -> f32 {
    if f > h - 1.05 * pv { return creux; }
    if f < 1.0 * pv { return levre; }
    return 1.0;
}
// La mousse prend par tuiles et par brins entiers, d'abord vers l'égout, où l'eau s'attarde.
fn mousse(c: vec3<f32>, q: vec2<f32>, v: f32) -> vec3<f32> {
    let n = bruit(q * 0.42 + 3.0) * 0.62 + hachage(floor(q * 7.0) + 5.0) * 0.38 - 0.05 * min(v, 3.0);
    return select(c, dot(c, vec3(0.30, 0.55, 0.15)) * vec3(1.02, 1.12, 0.42), n > 0.66 && m.ciel.y < 0.5);
}
// La peau des choses, au pixel près : `u` court le long, `v` monte, `pu` et `pv` sont la taille d'un pixel. L'ordre est celui de `Peau`, dans `glaise.rs`.
fn peau(quoi: i32, c: vec3<f32>, u: f32, v: f32, pu: f32, pv: f32, ici: vec3<f32>) -> vec3<f32> {
    let i = floor(u * 16.0);
    // De loin, les rangs seraient plus fins qu'un pixel : on n'en garde que la couleur.
    let loin = pv > 0.13;
    switch quoi {
        case 1: { // La paille : des brins qui descendent.
            let l = hachage(vec2(i, floor(v * 2.6 + hachage(vec2(i, 3.0)) * 5.0)));
            return c * select(select(1.0, 0.84, l < 0.26), 1.18, l > 0.80);
        }
        case 2: { // Le bois debout.
            let l = hachage(vec2(i, floor(v * 1.7 + hachage(vec2(i, 5.0)) * 7.0)));
            return c * select(select(1.0, 0.86, l < 0.20), 1.12, l > 0.88);
        }
        case 3: { // Le bois couché.
            let j = floor(v * 14.0);
            let l = hachage(vec2(floor(u * 1.5 + hachage(vec2(j, 5.0)) * 7.0), j));
            return c * select(select(1.0, 0.86, l < 0.20), 1.12, l > 0.88);
        }
        case 4: { // Le crépi : des reprises, et l'humidité qui monte du pied.
            let n = bruit(vec2(u * 1.1, v * 1.6)) * 0.62 + bruit(vec2(u * 4.0, v * 6.0)) * 0.38;
            let pied = smoothstep(1.35, 0.35, v + n * 0.8);
            return mix(c * select(select(1.0, 0.90, n < 0.34), 1.07, n > 0.66), c * vec3(0.66, 0.62, 0.58), pied * 0.8);
        }
        case 5: { // La pierre taillée : des coups de ciseau.
            let l = hachage(vec2(floor(u * 8.0), floor(v * 9.0)));
            return c * select(select(1.0, 0.88, l < 0.12), 1.10, l > 0.90);
        }
        case 6: { // Les moellons : chacun sa longueur, son gris, son arête.
            if loin { return c * 0.9; }
            let h = 0.42;
            let r = floor(v / h);
            let f = v - r * h;
            let x = u / 0.66 + hachage(vec2(r, 1.0)) * 9.0;
            let k = floor(x);
            let coupe = 0.18 + 0.30 * hachage(vec2(k, r));
            let g = (x - k) * 0.66;
            let droite = (x - k) > coupe + 0.28;
            let id = vec2(k * 2.0 + select(0.0, 1.0, droite), r);
            let bord = select(g, g - (coupe + 0.28) * 0.66, droite);
            if f < pv || bord < pu { return c * vec3(0.56, 0.54, 0.60); }
            let s = hachage(id + 3.0);
            var ton = c * (0.86 + 0.28 * floor(s * 4.0) / 3.0);
            ton = select(ton, ton * vec3(1.10, 0.98, 0.84), hachage(id + 11.0) > 0.78);
            ton = select(ton, ton * vec3(0.90, 0.98, 1.10), hachage(id + 17.0) > 0.80);
            if f > h - pv || bord < 2.0 * pu { return ton * 1.16; }
            return ton;
        }
        case 8: { // Le chaume : de longues couches, dont le bas s'effiloche.
            if loin { return c; }
            let h = 0.86;
            let r = floor((v + 0.22 * hachage(vec2(floor(u * 8.0), 3.0))) / h);
            let f = v + 0.22 * hachage(vec2(floor(u * 8.0), 3.0)) - r * h;
            let l = hachage(vec2(i + r * 31.0, floor(v * 2.3 + hachage(vec2(i, r)) * 5.0)));
            var ton = c * select(select(1.0, 0.88, l < 0.28), 1.13, l > 0.80);
            if f > h - 1.6 * pv { ton = c * vec3(0.50, 0.46, 0.50); }
            else if f > h - 3.6 * pv && l < 0.62 { ton = c * vec3(0.74, 0.70, 0.72); }
            else if f < 1.6 * pv { ton = c * 1.24; }
            ton *= 0.92 + 0.16 * bruit(vec2(u * 0.5, v * 0.9));
            return mousse(ton, vec2(floor(u * 5.0) / 5.0, floor((v + l * 0.5) * 3.0) / 3.0) + ici.xz * 0.02, v);
        }
        case 9, 10, 11: { // Tuiles, ardoises, bardeaux : le même recouvrement, chacun sa taille et ses écarts.
            if loin { return c; }
            let tuile = quoi == 9;
            let h = select(select(0.44, 0.32, quoi == 10), 0.37, tuile);
            let w = select(select(0.24, 0.38, quoi == 10), 0.31, tuile);
            let r = floor(v / h);
            let f = v - r * h;
            let x = u / w + 0.5 * (r - 2.0 * floor(r * 0.5)) + select(0.0, hachage(vec2(r, 7.0)), quoi == 11);
            let k = floor(x);
            let g = (x - k) * w;
            let s = hachage(vec2(k, r));
            let ecart = select(0.13, 0.20, quoi == 11);
            var ton = c * (1.0 - ecart + 2.0 * ecart * floor(s * 5.0) / 4.0);
            if s > 0.985 { return c * 0.42; }
            ton *= rang(f, h, pv, 0.56, 1.18);
            // Une tuile a le bout rond, une ardoise le bout droit.
            if f < 1.0 * pv && tuile && (g < pu || g > w - pu) { ton = c * 0.52; }
            else if g < pu { ton *= 0.80; }
            return mousse(ton, vec2(k * w, r * h), v);
        }
        default: { return c; }
    }
}

// Des touffes de feuilles qui se chevauchent : claires dessus, sombres dessous. Celles du bord découpent la silhouette.
fn feuillage(c: vec3<f32>, n: vec3<f32>, ici: vec3<f32>) -> vec3<f32> {
    let q = vec2(ici.x, ici.y * HAUT - ici.z * SOL) * CASE_EN_PIXELS / vec2(5.4, 4.6);
    let i = floor(q);
    var proche = 9.0;
    var d = vec2(0.0);
    var qui = vec2(0.0);
    for (var b = -1; b <= 1; b++) { for (var a = -1; a <= 1; a++) {
        let k = i + vec2(f32(a), f32(b));
        let e = q - k - 0.5 - (vec2(hachage(k), hachage(k + 41.0)) - 0.5) * 0.8;
        // La touffe du dessous passe devant celle du dessus.
        let r = dot(e, e) + 0.16 * f32(b) + 0.10 * e.y;
        if r < proche { proche = r; d = e; qui = k; }
    } }
    let face = dot(n, vec3(0.0, SOL, HAUT));
    if face < 0.05 + 0.62 * min(dot(d, d), 0.7) { discard; }
    let t = n.y * 0.62 - n.x * 0.32 + n.z * 0.08 + d.y * 0.78 - d.x * 0.35 + (hachage(qui + 7.0) - 0.5) * 0.36;
    if t < -0.06 { return c * vec3(0.32, 0.42, 0.58); }
    if t < 0.34 { return c * vec3(0.54, 0.66, 0.74); }
    if t < 0.76 { return c * vec3(0.84, 0.90, 0.88); }
    if t < 1.06 { return c * vec3(1.14, 1.12, 0.92); }
    return c * vec3(1.48, 1.36, 0.96);
}
// Une jupe de sapin : `v` compte depuis son bord, qui pend en pointes claires.
fn aiguilles(c: vec3<f32>, n: vec3<f32>, v: f32, ici: vec3<f32>) -> vec3<f32> {
    let jupe = floor((ici.y - v) * 8.0 + 0.5);
    let x = floor(ici.x * CASE_EN_PIXELS) / 5.0 + hachage(vec2(jupe, 3.0)) * 9.0;
    let pointe = hachage(vec2(floor(x), jupe));
    let bord = abs(fract(x) * 2.0 - 1.0) * (0.14 + 0.24 * pointe);
    if v < bord { discard; }
    let brin = hachage(vec2(floor(ici.x * CASE_EN_PIXELS), floor(v * 5.0) + jupe));
    let t = 0.62 - (v - bord) * 0.95 - n.x * 0.30 + (brin - 0.5) * 0.42 + (pointe - 0.5) * 0.2;
    if t < 0.0 { return c * vec3(0.42, 0.52, 0.66); }
    if t < 0.34 { return c * vec3(0.72, 0.80, 0.86); }
    if t < 0.66 { return c; }
    return c * vec3(1.42, 1.32, 1.05);
}
// Le roc : des pans un peu inégaux, des fissures d'un pixel et leur lèvre claire, et la mousse qui descend du dos. `v` va de zéro au pied à un au sommet.
fn roc(c: vec3<f32>, n: vec3<f32>, v: f32, ici: vec3<f32>) -> vec3<f32> {
    let p = floor(vec2(ici.x, ici.y * HAUT - ici.z * SOL) * CASE_EN_PIXELS);
    let fin = hachage(p);
    let m = v * 0.62 + n.y * 0.50 + 0.70 * (bruit(p * vec2(0.13, 0.17) + 3.0) - 0.5) + 0.24 * (fin - 0.5);
    if v > 0.02 && m > 0.80 {
        let vert = select(select(vec3(0.060, 0.110, 0.034), vec3(0.098, 0.168, 0.046), m > 0.92), vec3(0.165, 0.245, 0.062), m > 1.08 && fin > 0.35);
        return vert * (0.86 + 0.20 * step(0.5, fin));
    }
    let veine = bruit(p * vec2(0.075, 0.115) + 17.0) + 0.22 * bruit(p * vec2(0.27, 0.21) + 5.0);
    let dessus = bruit((p + vec2(1.0, -1.0)) * vec2(0.075, 0.115) + 17.0) + 0.22 * bruit((p + vec2(1.0, -1.0)) * vec2(0.27, 0.21) + 5.0);
    if (veine > 0.60) != (dessus > 0.60) && bruit(p * 0.09 + 31.0) > 0.42 { return c * vec3(0.50, 0.48, 0.56); }
    var ton = c * select(select(1.0, 0.88, veine < 0.44), 1.10, veine > 0.76);
    ton = select(ton, ton * vec3(1.08, 0.98, 0.86), bruit(p * 0.05 + 47.0) > 0.62);
    return ton * select(select(1.0, 0.87, fin < 0.08), 1.12, fin > 0.93);
}
// Un pixel plus large que cela, en mètres, ne dessine plus un épi : il grésillerait.
const LOIN: f32 = 0.08;
// Un rang d'épis, trois pixels chacun : le jour à gauche, un creux à droite, et les tiges dessous. `v` va de zéro au pied à un à la cime, `pas` est la taille d'un pixel.
fn epis(c: vec3<f32>, v: f32, pas: vec2<f32>, penche: f32, ici: vec3<f32>) -> vec3<f32> {
    let pv = pas.y;
    let rang = floor(ici.z * 1.6 + 0.5);
    let x = floor((ici.x - penche) / max(pas.x * 0.999, 1.0 / CASE_EN_PIXELS)) + floor(hachage(vec2(rang, 5.0)) * 3.0);
    let k = floor(x / 3.0);
    let a = x - 3.0 * k;
    let s = hachage(vec2(k, rang));
    // Combien de pixels sous la pointe de cet épi.
    let d = floor((1.0 - v) / pv - select(4.0, 1.4, pas.x > LOIN) * s * s);
    if pas.x <= LOIN && (d < 0.0 || (d < 1.0 && a != floor(s * 7.0) - 2.0 * floor(s * 3.5)) || (a > 1.5 && d < 2.0)) { discard; }
    // La rafale couche les épis : ils montrent leur côté clair, et on la voit courir.
    let vague = souffle(ici.xz) / max(m.ciel.z, 0.3);
    let jour = 1.0 + 0.10 * step(0.50, vague) + 0.12 * step(0.86, vague) + 0.16 * (bruit(ici.xz * 0.30) - 0.5);
    // De loin, il ne reste que des rangs : une crête, un corps, un creux.
    if pas.x > LOIN { if d < 0.0 { discard; } return c * select(select(0.74, 0.92, d < 2.0), select(1.02, 1.16, s < 0.6), d < 1.0) * jour; }
    if a > 1.5 { return c * vec3(0.60, 0.58, 0.62) * jour; }
    if d < 5.0 { return c * select(0.96, 1.20, a < 0.5) * jour; }
    return c * select(0.62, 0.74, hachage(vec2(x, rang)) > 0.5) * (0.62 + 0.38 * v);
}

// Une flamme : des langues qui montent et se tordent, en quatre tons pleins, dix images par seconde. `u` va d'un bord à l'autre, `v` du pied à la pointe.
fn flamme(u: f32, v: f32, graine: f32) -> vec4<f32> {
    let t = cran(10.0) + graine * 40.0;
    // Étroite au pied, ventrue plus haut, et la pointe qui fouette.
    let x = u + (bruit(vec2(t * 1.7, v * 1.5 - t * 2.2)) - 0.5) * 1.7 * v + (bruit(vec2(t * 3.1 + 7.0, v * 4.0 - t * 4.0)) - 0.5) * 0.5 * v;
    let ventre = smoothstep(-0.30, 0.24, v) * pow(1.0 - v, 0.75) * 1.15;
    let n = bruit(vec2(x * 2.6 + graine * 31.0, v * 2.4 - t * 3.0)) * 0.6 + bruit(vec2(x * 5.5, v * 5.0 - t * 5.2)) * 0.4;
    let k = ventre - abs(x) * (0.92 + 0.35 * v) + (n - 0.5) * (0.30 + 0.75 * v);
    if k < 0.08 { return vec4(0.0); }
    if k < 0.23 { return vec4(1.35, 0.17, 0.04, 1.0); }
    if k < 0.47 { return vec4(2.3, 0.52, 0.07, 1.0); }
    if k < 0.76 { return vec4(2.8, 1.25, 0.20, 1.0); }
    return vec4(4.0, 2.6, 0.80, 1.0);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) devant: bool) -> FragmentOutput {
    let ici = in.world_position.xyz;
    let genre = m.ciel.w;
    let noir = m.ciel.x;
    var out: FragmentOutput;
    var n = normalize(in.world_normal);
    let cote = normalize(vec3(n.z, 0.0, -n.x) + vec3(1e-4, 0.0, 0.0));
    let long = dot(ici, cote);
    var monte = dot(ici, cross(n, cote));
    var quoi = 0;
@if(VERTEX_UVS_A) {
    quoi = i32(in.uv.x + 0.5);
    if quoi > 7 { monte = in.uv.y; }
}
    // La taille d'un pixel, prise dans le sens où elle compte : un mur en biais n'est pas un mur lointain.
    let pas = vec2(max(abs(dpdx(long)), abs(dpdy(long))), max(abs(dpdx(monte)), abs(dpdy(monte))));
    // Ce qui cache celui qu'on suit s'ouvre autour de lui. La trouée se déchire par touffes, et son bord est à l'ombre.
    var rebord = 1.0;
    if genre < 0.5 && ici.y > 0.9 && m.heros.w > 0.0 && m.heros.y > 0.0 && ici.z > m.heros.z + 0.5 {
        // Dans le plan de l'écran : `heros.w` vaut ce qu'un mètre de haut cache de sol.
        let q = vec2(ici.x, (ici.z - (ici.y - 1.0) * m.heros.w) * SOL);
        let r = length(q - vec2(m.heros.x, m.heros.z * SOL)) - m.heros.y - 0.50 * (bruit(q * 2.4) - 0.5) - 0.16 * (hachage(floor(q * 8.0)) - 0.5);
        if r < 0.0 { discard; }
        rebord = select(select(1.0, 0.72, r < 0.26), 0.44, r < 0.13);
    }
    // Rien ne cache la pièce où l'on se tient : ce qui se dresse devant s'arrête net à son bord.
    if m.heros.w < 0.0 && m.teinte.w < 0.5 && ici.x > m.heros.x && ici.x < m.heros.y && ici.z > m.heros.z - 0.05 && ici.z - ici.y * HAUT / SOL < m.heros.z + 0.35 { discard; }
@if(VERTEX_COLORS) {
@if(VERTEX_UVS_A) {
    if quoi == 15 {
        // Une lampe de nuit ne brûle que le soir.
        let f = flamme(in.color.r * 2.0 - 1.0, in.uv.y, in.color.g);
        if f.a < 0.5 || (in.color.a < 3.0 && noir < 0.12) { discard; }
        out.color = vec4(f.rgb / m.oeil.x, ici.y + 1.0);
        return out;
    }
}
}
    var teinte = vec3(1.0);
    var eclat = 0.0;
    var souple = 0.0;
@if(VERTEX_COLORS) {
    teinte = in.color.rgb;
    eclat = max(in.color.a - 1.0, 0.0);
    souple = clamp(1.0 - in.color.a, 0.0, 1.0);
}
    // Ce qui assombrit sans être là : on multiplie ce qui est dessous. Un rai de soleil l'éclaircit, tant qu'il y a du soleil.
    if genre > 4.5 && genre < 5.5 { out.color = vec4(mix(vec3(1.0), teinte, select(1.0, (1.0 - noir) * (1.0 - 0.7 * m.soleil.w), eclat > 0.5)), 1.0); return out; }

    let l = scene::lights.directional_lights[0].direction_to_light.xyz;
    let profond = dot(vec4(scene::view.view_from_world[0].z, scene::view.view_from_world[1].z, scene::view.view_from_world[2].z, scene::view.view_from_world[3].z), vec4(ici, 1.0));
    var hauteur = ici.y + 1.0;
    // Du sol qu'on a peint sans opacité : trop lisse, la neige n'y tient pas. À demi : dur, l'eau y reste.
    var sol = 1.0;
    if genre > 0.5 && genre < 1.5 {
@if(VERTEX_UVS_A) {
        let p = textureSampleLevel(peinture, net, in.uv, 0.0);
        teinte = p.rgb;
        sol = p.a;
}
        quoi = 0;
    }
    teinte *= m.teinte.rgb * rebord;

    // Combien de soleil arrive ici.
    let voute = nuages(ici, l);
    var clair = smoothstep(0.30, 0.70, fetch_directional_shadow(0u, in.world_position, n, profond, in.position.xy)) * voute;
    var face = dot(n, l);
    if souple > 0.0 { face = face * 0.75 + 0.25; }
    // Le sol garde sa part du soleil rasant : c'est là que les ombres s'allongent.
    if genre > 0.5 && genre < 1.5 { face = mix(face, 1.0, 0.45); }

    switch quoi {
        case 0: {}
        case 7: { teinte = feuillage(teinte, n, ici); }
        case 12: { teinte = aiguilles(teinte, n, monte, ici); }
        case 17: { teinte = roc(teinte, n, monte, ici); }
        case 13: { teinte = epis(teinte, monte, pas, souple * souffle(ici.xz), ici); if pas.x > LOIN { hauteur = 1.9; } }
        default: { teinte = peau(quoi, teinte, long, monte, pas.x, pas.y, ici); }
    }

    let eau = (genre > 1.5 && genre < 2.5) || quoi == 16;
    if eau {
        // L'eau : un fond sombre en grandes nappes, plus clair près du bord ; des rides d'un pixel de haut, qui glissent par rangs ; l'écume, qui va et vient.
        let t = cran(7.0);
        let q = ici.xz;
        var bord = 0.0;
@if(VERTEX_COLORS)
        bord = in.color.r;
        let px = floor(vec2(q.x, q.y * SOL) * CASE_EN_PIXELS);
        let large = bruit(q * vec2(0.09, 0.21) + vec2(t * 0.03, 0.0)) * 0.62 + bruit(q * vec2(0.31, 0.74) - vec2(t * 0.06, 0.0)) * 0.38;
        // De quel ton est l'eau ici, du plus sombre au plus clair.
        var ton = step(0.46, large) + step(0.50, bord + 0.5 * (large - 0.5)) + step(0.80, bord + 0.3 * (large - 0.5));
        // Une ride : un trait clair, son ombre dessous.
        let rang = floor(px.y / 4.0);
        let vague = bruit(vec2(q.x * 0.85 + rang * 7.3 + t * (0.22 + 0.16 * hachage(vec2(rang, 3.0))), rang * 3.1 + t * 0.24));
        let calme = 0.60 + 0.16 * bruit(q * vec2(0.13, 0.30) + 40.0);
        let ligne = px.y - rang * 4.0 - floor(hachage(vec2(rang, 9.0)) * 3.0);
        ton += select(0.0, 1.0, ligne == 0.0 && vague > calme) - select(0.0, 1.0, ligne == 1.0 && vague > calme + 0.05);
        // L'écume : une frange au bord, et une vaguelette qui vient mourir dessus.
        let houle = bord + 0.16 * (bruit(q * 1.5 + vec2(t * 0.25, 0.0)) - 0.5) + 0.035 * sin(t * 1.3 + 5.0 * bruit(q * 0.2));
        let onde = fract(bord * 1.9 - t * 0.09 + 0.7 * bruit(q * 0.30));
        if bord > 0.32 && bord < 0.86 && onde < 0.09 && bruit(q * 0.9 + 60.0) > 0.40 { ton = max(ton, 4.0); }
        if houle > 0.86 { ton = select(5.0, 6.0, houle > 0.92); }
        var c = vec3(0.005, 0.034, 0.052);
        if ton > 0.5 { c = vec3(0.012, 0.064, 0.086); }
        if ton > 1.5 { c = vec3(0.022, 0.104, 0.134); }
        if ton > 2.5 { c = vec3(0.046, 0.168, 0.194); }
        if ton > 3.5 { c = vec3(0.095, 0.265, 0.285); }
        if ton > 4.5 { c = vec3(0.190, 0.370, 0.375); }
        if ton > 5.5 { c = vec3(0.420, 0.560, 0.550); }
        // Des éclats de soleil naissent, s'ouvrent en croix et s'éteignent.
        let maille = vec2(23.0, 13.0);
        let e = floor(px / maille);
        let vie = scene::globals.time * 0.8 + hachage(e) * 17.0;
        let o = abs(px - e * maille - 2.0 - floor(vec2(hachage(e + floor(vie)), hachage(e + floor(vie) + 57.0)) * (maille - 4.0)));
        let age = fract(vie);
        if hachage(e + floor(vie) + 91.0) > 0.45 && bord < 0.7 && age < 0.40 && min(o.x, o.y) < 0.5 && max(o.x * 0.5, o.y) < select(0.4, 1.2, age > 0.10 && age < 0.28) { c = vec3(0.75, 0.82, 0.80); }
        teinte = c;
        // En crue, elle affleure.
        hauteur = select(-1.0, -2.0, ici.y > -0.2);
    } else if m.ciel.y > 0.0 && genre < 0.5 && eclat == 0.0 && m.teinte.w < 0.5 && quoi != 13 {
        // La neige se pose sur ce qui regarde le ciel ; plus c'est raide, plus elle en glisse par plaques. Elle ne tient pas sur un roseau.
        let trou = bruit(vec2(long * 0.55, monte * 1.1) + ici.z * 0.1) * 0.90 + hachage(floor(vec2(long * 8.0, monte * 7.0))) * 0.10;
        let pose = step(0.38, n.y) * step(trou, 0.52 + 0.55 * smoothstep(0.42, 0.95, n.y));
        teinte = mix(teinte, mix(vec3(0.50, 0.62, 0.80), vec3(0.60, 0.71, 0.86), step(0.36, bruit(vec2(long * 0.7, monte * 1.6)) * 0.7 + trou * 0.3)), pose * m.ciel.y);
    }

    // Sous la pluie, tout fonce ; l'eau reste dans les creux des chemins, et chaque goutte y fait son rond.
    let pluie = m.zenith.w * (1.0 - m.ciel.y);
    var mouille = vec3(0.0);
    if pluie > 0.0 && genre < 1.5 && m.teinte.w < 0.5 + genre {
        // Mouillé, tout est plus sombre, et plus coloré ; sauf la paille, qui brunit : sous un ciel froid, elle tournerait au vert.
        let paille = clamp((teinte.g - teinte.b) / max(teinte.r, 0.001) * 2.4 - 0.7, 0.0, 1.0) * step(teinte.g, teinte.r * 0.98);
        teinte = max(mix(vec3(dot(teinte, vec3(0.32, 0.56, 0.12))), teinte, 1.0 + (0.35 - 0.55 * paille) * pluie), vec3(0.0)) * (1.0 - 0.24 * pluie) * mix(vec3(1.0), vec3(1.10, 0.92, 0.90), paille * pluie);
        if genre > 0.5 && n.y > 0.9 && ouvert(ici.xz) > 0.25 {
            let q = ici.xz;
            if sol > 0.25 && sol < 0.75 && bruit(q * vec2(0.42, 0.62) + 3.0) * 0.66 + bruit(q * vec2(1.5, 2.3)) * 0.34 > 0.74 - 0.10 * pluie {
                teinte *= 0.42;
                mouille = m.zenith.rgb * 0.16;
                hauteur = -2.0;
            }
            let g = floor(q * 1.7);
            let vie = scene::globals.time * 1.7 + hachage(g) * 9.0;
            let o = (g + 0.2 + 0.6 * vec2(hachage(g + floor(vie)), hachage(g + floor(vie) + 31.0))) / 1.7;
            let rond = floor(fract(vie) * 5.0) * 0.045 + 0.03;
            if fract(vie) < 0.6 && hachage(g + floor(vie) + 77.0) < 0.55 * pluie && abs(length(q - o) - rond) < 0.036 { mouille += m.zenith.rgb * 0.22; }
        }
    }

    // Le jour, le ciel, la terre : trois lumières, trois couleurs. C'est leur écart qui fait bleuir les ombres.
    var cuit = textureSampleLevel(lueurs, doux, (ici.xz + n.xz * 0.45) / COTE + 0.5, 0.0);
    if genre > 0.5 && genre < 1.5 && cuit.b > 0.3 {
        // Dehors, l'ombre au pied des murs et le rond des lampes se perdent dans l'herbe : nets, ils feraient des cadres.
        let la = ici.xz * vec2(0.8, 1.5);
        let flou = textureSampleLevel(lueurs, doux, (ici.xz + 1.7 * (vec2(bruit(la), bruit(la + 40.0)) - 0.5) + 0.5 * (vec2(bruit(la * 3.1), bruit(la * 3.1 + 40.0)) - 0.5)) / COTE + 0.5, 0.0);
        if flou.b > 0.3 { cuit = flou; }
    }
    let vacille = 0.94 + 0.06 * sin(cran(8.0) * 9.0 + floor(ici.x * 0.2) * 3.0);
    let tuile = clamp((teinte.r - max(teinte.g, teinte.b)) / max(teinte.r, 0.001) * 2.0 - 0.7, 0.0, 1.0);
    // Ce qui vient du ciel, et ce qui vient tout droit du soleil ou de la lune.
    var lum = vec3(0.0);
    var droit = vec3(0.0);
    // Ce que donnent les hommes : lanternes, foyers, torches. Là, et là seulement, la nuit a des couleurs.
    var chaud = vec3(0.0);
    if m.teinte.w > 0.5 && ouvert(ici.xz) < 0.25 {
        // Sous un toit qu'on a levé : pas de soleil, mais le jour des fenêtres, couché sur le plancher, et le foyer. Un peu de clarté en haut à gauche garde aux meubles leur volume.
        let volume = 0.74 + 0.40 * paliers(clamp(dot(n, vec3(-0.45, 0.72, 0.53)), 0.0, 1.0), 4.0);
        lum = (mix(m.rebond.rgb, m.zenith.rgb, 0.4) * 0.62 + vec3(0.10, 0.075, 0.07)) * volume;
        lum += (m.soleil.rgb * 0.45 + m.zenith.rgb) * (1.0 - noir) * paliers(cuit.r, 5.0) * (0.10 + 0.90 * max(n.y, 0.0));
        chaud += vec3(1.62, 1.08, 0.62) * vacille * paliers(cuit.a, 8.0) * (0.70 + 0.30 * noir) * volume;
    } else {
        let bas = 1.0 - smoothstep(1.6, 4.6, ici.y);
        // Par paliers, sinon la neige se cerne de traits.
        let creux = 1.0 - floor((1.0 - cuit.b) * bas * 6.0 + 0.5) / 6.0 * step(0.3, cuit.b);
        // À l'heure dorée, une feuille jaunit sans rougir : elle garde sa part du soleil blanc.
        let vert = clamp((teinte.g - max(teinte.r, teinte.b)) / max(teinte.g, 0.001) * 2.4, 0.0, 1.0);
        // La tuile, elle, rosit : sous l'or du soir, elle prendrait feu.
        let couche = mix(m.soleil.rgb, vec3(0.94, 1.02, 1.02) * dot(m.soleil.rgb, vec3(0.3, 0.6, 0.1)), 0.80 * tuile);
        // Et l'ombre d'un nuage la fonce sans la bleuir.
        let soleil = mix(couche, vec3(1.03, 1.04, 0.70) * dot(m.soleil.rgb, vec3(0.3, 0.6, 0.1)), 0.58 * vert) * mix(vec3(1.0), vec3(1.16, 1.04, 0.52), vert * (1.0 - voute) * 1.6) * (0.45 + 0.55 * creux);
        // Au creux de la neige, l'ombre est bleue.
        let ombre = mix(mix(vec3(1.0), vec3(0.88, 0.98, 1.16), m.ciel.y), vec3(1.0), creux);
        droit = soleil * paliers(clamp(face, 0.0, 1.0), 5.0) * clair;
        lum = mix(m.rebond.rgb, m.zenith.rgb, n.y * 0.5 + 0.5) * creux * ombre;
        // Le jour, l'eau garde sa couleur : sous un ciel de neige, elle virerait au violet.
        if eau || genre > 2.5 {
            let k = 0.75 * (1.0 - noir) * (1.0 - 0.5 * clamp(m.soleil.r - m.soleil.b, 0.0, 1.0));
            lum = mix(lum, vec3(dot(lum, vec3(0.3, 0.6, 0.1))), k);
            droit = mix(droit, vec3(dot(droit, vec3(0.3, 0.6, 0.1))), k);
        }
        // Les lanternes et les fenêtres, qu'on allume le soir.
        chaud += noir * bas * vacille * step(0.32, cuit.b) * (vec3(3.4, 1.55, 0.52) * paliers(cuit.r, 7.0) + vec3(3.0, 1.60, 0.62) * paliers(cuit.g, 5.0));
    }
    var voile = 1.0;
@if(VERTEX_UVS_A) {
    if genre > 3.5 && genre < 4.5 {
        // La fumée : trois tons, et l'air qui la ronge par les bords à mesure qu'elle vieillit.
        let grain = bruit(vec2(ici.x, ici.y * HAUT - ici.z * SOL) * 5.0) * 0.6 + bruit(vec2(ici.x, ici.y * HAUT - ici.z * SOL) * 2.2 + 5.0) * 0.4;
        if dot(n, vec3(0.0, SOL, HAUT)) < 0.18 + in.uv.y * (0.2 + 1.0 * grain) { discard; }
        let t = n.y * 0.6 - n.x * 0.4 + (grain - 0.5) * 0.8;
        teinte *= select(select(0.66, 0.86, t > 0.05), 1.06, t > 0.42);
        droit = m.soleil.rgb * 0.42 * clair;
        lum = mix(m.rebond.rgb, m.zenith.rgb, 0.6);
        voile = 0.78 - 0.52 * in.uv.y;
    }
}
    if genre > 2.5 && genre < 3.5 {
        // Les gens se peignent comme des images : quatre tons, la lumière toujours en haut à gauche, et une seule clarté pour tout le corps, prise un pas devant eux. La nuit, on les voit mieux que le reste.
        let k = dot(n, vec3(-0.50, 0.856, 0.108));
        if quoi < 14 { teinte *= select(select(select(vec3(1.22, 1.18, 1.04), vec3(1.0), k < 0.88), vec3(0.74, 0.65, 0.74), k < 0.42), vec3(0.46, 0.36, 0.49), k < -0.02); }
        let vu = vec4(ici.x + l.x * 0.8, 0.9 + l.y * 0.8, ici.z + l.z * 0.8, 1.0);
        let jour = smoothstep(0.30, 0.70, fetch_directional_shadow(0u, vu, l, profond, in.position.xy)) * nuages(ici, l);
        // Le soleil dore la peau sans la brûler.
        let doux = mix(m.soleil.rgb, vec3(dot(m.soleil.rgb, vec3(0.3, 0.6, 0.1))), 0.62);
        if m.teinte.w < 0.5 || cuit.b > 0.25 {
            droit = doux * 0.62 * jour;
            // Sous un ciel tout bleu, une peau serait grise : de nuit, le leur l'est moins.
            let ciel = mix(m.rebond.rgb, m.zenith.rgb, 0.55);
            lum = mix(ciel, vec3(1.08, 1.0, 0.90) * dot(ciel, vec3(0.3, 0.6, 0.1)), 0.62 * noir) * (1.05 + 1.75 * noir);
        }
        chaud *= 0.85;
    } else if genre < 0.5 { let pied = 0.80 + 0.20 * smoothstep(0.0, 0.7, ici.y); lum *= pied; droit *= pied; chaud *= pied; }

    // Celles qui bougent : une torche qu'on porte, un toit qui brûle.
    let rangs = clustered_forward::unpack_clusterable_object_index_ranges(clustered_forward::view_fragment_cluster_index(in.position.xy, profond, true));
    for (var i = rangs.first_point_light_index_offset; i < rangs.first_spot_light_index_offset; i++) {
        let f = &scene::clustered_lights.data[clustered_forward::get_clusterable_object_id(i)];
        let v = (*f).position_radius.xyz - ici;
        let d2 = dot(v, v);
        let k = max(1.0 - d2 * (*f).color_inverse_square_range.w, 0.0);
        chaud += (*f).color_inverse_square_range.rgb * scene::view.exposure * select(1.0, 0.22, genre > 3.5) * paliers(k * k / (1.0 + d2 * 0.30) * select(0.4 + 0.6 * max(dot(n, normalize(v)), 0.0), 0.75, genre > 2.5), 8.0) * 0.35;
    }

    if eclat > 2.2 && eclat < 2.6 {
        // De jour, une vitre est sombre, et un pan de ciel y passe.
        let reflet = step(0.70, fract((ici.x + ici.y * 0.9) * 0.62)) * 0.55 + 0.25;
        teinte = mix(m.zenith.rgb * vec3(0.30, 0.36, 0.42) * reflet * (0.4 + dot(teinte, vec3(0.9))), teinte, clamp(noir * 1.6, 0.0, 1.0));
    }
    // Le soir, le soleil quitte le sol, puis les murs, et les toits en dernier ; le matin, il les touche d'abord.
    let couchant = clamp(max(m.rebond.w - 19.3, 6.1 - m.rebond.w) / 0.9, 0.0, 1.0);
    if m.oeil.w < 0.5 && couchant > 0.0 { droit *= smoothstep(-0.7, 0.7, select(ici.y, 0.9, genre > 2.5 && genre < 3.5) + 0.6 - 10.0 * couchant * couchant); }
    // À la lune, l'œil ne voit plus guère que du bleu, et du sarcelle là où c'est vert. Le soir, l'ombre y vient d'abord : le dernier soleil garde ses couleurs.
    let feuille = clamp((teinte.g - max(teinte.r, teinte.b)) / max(teinte.g, 0.001) * 2.4, 0.0, 1.0);
    let terne = mix(teinte, dot(teinte, vec3(0.32, 0.56, 0.12)) * mix(vec3(0.90, 0.98, 1.16), vec3(0.26, 1.08, 1.08), feuille), select((0.66 + 0.10 * feuille + 0.36 * (1.0 - noir)) * m.oeil.z * select(1.0, 0.20, genre > 2.5 && genre < 3.5), 0.0, eclat > 1.0));
    var c = terne * lum + mix(teinte, terne, m.oeil.w) * droit + teinte * chaud + mouille;
    // Entre l'or et le bleu, il y a du gris, bien peu de mauve : sauf sur ce qui l'est de soi-même. À la tombée du jour, la tuile y passerait par plaques.
    let mauve = min(c.r, c.b) - c.g;
    if mauve > 0.0 && genre < 3.5 && !eau && min(teinte.r, teinte.b) < teinte.g * 1.1 { c.g += mauve * mix(0.45 + 0.45 * tuile, 0.90, smoothstep(0.04, 0.25, chaud.r / max(chaud.r + lum.b, 0.001))); }
    if eclat > 0.8 && eclat < 1.0 {
        // La tranche d'un mur coupé : un trait de plume, que rien n'éclaire.
        c = teinte / m.oeil.x;
    } else if eclat > 0.3 && eclat < 0.7 {
        // Une fenêtre vue du dedans : c'est le jour qui la remplit, et la nuit elle est noire.
        c = teinte * (m.zenith.rgb * 1.5 + m.soleil.rgb * 0.22) + vec3(0.004, 0.006, 0.014);
    } else if eclat > 0.0 {
        // Jusqu'à 3, une fenêtre : elle s'allume le soir. Au-delà, un feu : il brûle toujours.
        let force = select(eclat * noir, eclat, eclat > 3.0);
        c += teinte * force * (0.92 + 0.08 * sin(cran(8.0) * 9.0 + ici.x * 3.0));
    }
    // Les gens portent leur hauteur vingt mètres plus haut : `ecran.wesl` les cerne à part.
    if genre > 2.5 && genre < 3.5 { hauteur += 20.0; }
    // Ce qui vole ne dit pas sa hauteur non plus : ni contour, ni ombre au pied.
    if genre > 5.5 { voile = 0.9999; }
    if voile < 1.0 { out.color = vec4(c, voile); return out; }
    out.color = vec4(c, hauteur);
    return out;
}
