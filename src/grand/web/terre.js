// La terre, peinte par la carte graphique : relief, saisons, pays à l'aquarelle, fleuves, villages, taches de peste et de feu.
//
// Repères : `Peintre.peindre(vue, etat)` fait une image. Le serveur donne un point par kilomètre ; `sol()` invente le reste, toujours pareil, jusqu'au mètre. Un pays s'arrête à mi-chemin de deux villages : `partage()` cherche les deux plus proches de chaque point.

const COMMUN = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D; precision highp usampler2D;
uniform ivec2 uKm; uniform vec2 uFr, uEcran; uniform float uPx;
`;
// Une place dans le monde devient une place à l'écran. On soustrait d'abord les entiers : à un mètre près, un flottant ne suffit plus.
const PLACER = `vec4 placer(vec2 km) { vec2 e = ((km - vec2(uKm)) - uFr) / uPx; return vec4(e.x * 2. / uEcran.x, -e.y * 2. / uEcran.y, 0., 1.); }
`;
const SOL = `
uint melange(ivec2 q, int g) { uint h = uint(q.x) * 0x9E3779B1u ^ uint(q.y) * 0x85EBCA77u ^ uint(g) * 0xC2B2AE3Du; h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15; return h; }
float alea(ivec2 q, int g) { return float(melange(q, g) & 0xFFFFu) / 65535.; }
vec2 vers(ivec2 q, int g) { float a = float(melange(q, g) & 0xFFFFu) * 9.5873799e-5; return vec2(cos(a), sin(a)); }
// La maille de l'octave o, là où l'on est : 2^o mailles par kilomètre.
void maille(vec2 f, int o, out ivec2 i, out vec2 u) {
  float k = exp2(float(o)); ivec2 b; vec2 q;
  if (o >= 0) { b = uKm << o; q = f * k; } else { int m = (1 << -o) - 1; b = uKm >> -o; q = (vec2(uKm & m) + f) * k; }
  i = ivec2(floor(q)); u = q - vec2(i); i += b;
}
// Un bruit doux, et sa pente : la valeur, puis ce qu'elle gagne par kilomètre.
vec3 grain(vec2 f, int o, int g) {
  ivec2 i; vec2 u; maille(f, o, i, u);
  vec2 w = u * u * u * (u * (u * 6. - 15.) + 10.), dw = 30. * u * u * (u * (u - 2.) + 1.);
  vec2 a = vers(i, g), b = vers(i + ivec2(1, 0), g), c = vers(i + ivec2(0, 1), g), d = vers(i + 1, g);
  float va = dot(a, u), vb = dot(b, u - vec2(1, 0)), vc = dot(c, u - vec2(0, 1)), vd = dot(d, u - 1.);
  float k = va - vb - vc + vd;
  return vec3(va + w.x * (vb - va) + w.y * (vc - va) + w.x * w.y * k, (a + w.x * (b - a) + w.y * (c - a) + w.x * w.y * (a - b - c + d) + dw * (w.yx * k + vec2(vb, vc) - va)) * exp2(float(o))) * 1.45;
}
`;
// La hauteur du sol et les rives : le fond s'en sert pour chaque point, et une maison pour savoir si elle a les pieds dans l'eau.
const TERRAIN = `
uniform sampler2D uZ, uLac; uniform int uLod;
// L'altitude mesurée, et sa pente en mètres par kilomètre : une surface lisse entre les points.
vec3 mesure(vec2 f) {
  float s = float(1 << uLod); ivec2 i; vec2 u;
  if (uLod == 0) { vec2 q = f - .5; i = ivec2(floor(q)); u = q - vec2(i); i += uKm; } else { vec2 q = (vec2(uKm) + f) / s - .5; i = ivec2(floor(q)); u = q - vec2(i); }
  vec2 v = 1. - u, u2 = u * u, v2 = v * v;
  vec2 w[4], d[4];
  w[0] = v2 * v / 6.; w[1] = (3. * u2 * u - 6. * u2 + 4.) / 6.; w[2] = (3. * v2 * v - 6. * v2 + 4.) / 6.; w[3] = u2 * u / 6.;
  d[0] = -v2 / 2.; d[1] = (3. * u2 - 4. * u) / 2.; d[2] = -(3. * v2 - 4. * v) / 2.; d[3] = u2 / 2.;
  ivec2 t = textureSize(uZ, uLod) - 1; vec3 r = vec3(0.);
  for (int b = 0; b < 4; b++) for (int a = 0; a < 4; a++) { float z = texelFetch(uZ, clamp(i + ivec2(a - 1, b - 1), ivec2(0), t), uLod).r; r += z * vec3(w[a].x * w[b].y, d[a].x * w[b].y, w[a].x * d[b].y); }
  return vec3(r.x, r.yz / s);
}
vec3 sol(vec2 f, out float raide) {
  vec3 z = mesure(f); raide = length(z.yz);
  float a = 2.6 + min(raide, 260.) * .30;
  if (z.x < 0.) a = min(a, 5.);
  for (int o = 0; o < 11; o++) { float fin = exp2(float(o)) * uPx; if (fin > .5) break; z += grain(f, o, 3) * a * smoothstep(.5, .2, fin); a *= .47; }
  return z;
}
// Un lac n'est connu qu'au kilomètre : quatre lectures bien placées lui rendent une rive.
float rive(vec2 p) {
  vec2 t = vec2(textureSize(uLac, 0)), q = p - .5, i = floor(q), u = q - i, v = 1. - u;
  vec2 a = v * v * v / 6., b = (3. * u * u * u - 6. * u * u + 4.) / 6., d = u * u * u / 6., c = 1. - a - b - d;
  vec2 g = a + b, h = c + d; vec4 k = vec4(i - .5 + b / g, i + 1.5 + d / h);
  k = vec4(k.xy + .0, k.zw) / vec4(t, t);
  return (texture(uLac, k.xy).r * g.x + texture(uLac, k.zy).r * h.x) * g.y + (texture(uLac, k.xw).r * g.x + texture(uLac, k.zw).r * h.x) * h.y;
}
`;
const FOND_V = `#version 300 es
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2. - 1., 0., 1.); }`;
const IMAGE_F = `#version 300 es
precision highp float; uniform sampler2D uImage; out vec4 sortie; void main() { sortie = vec4(texelFetch(uImage, ivec2(gl_FragCoord.xy), 0).rgb, 1.); }`;
const FOND_F = COMMUN + `
uniform sampler2D uSol, uLieux, uPays; uniform usampler2D uCand, uVerre, uBraises;
uniform vec2 uTaille; uniform float uDate, uHiver, uPays_, uVieux; uniform float uChoisi, uCouve, uFeu;
out vec4 sortie;
` + SOL + TERRAIN + `
vec3 aquarelle(float t) { int k = int(t); return texelFetch(uPays, ivec2(k & 1023, k >> 10), 0).rgb; }
// Ce que le ciel donne : la pluie de l'année, en millimètres, et la chaleur moyenne.
vec2 climat(vec2 f, float haut) {
  float froisse = grain(f, -2, 41).x + (uPx < .7 ? grain(f, 1, 42).x * .7 : 0.) + (uPx < .05 ? grain(f, 5, 43).x * .5 : 0.); vec2 c = texture(uSol, (vec2(uKm) + f) / uTaille).rg * 255.;
  return vec2(c.y * 13. * (1. + froisse * .16), c.x / 3. - 40. - haut * .006 + froisse * 1.1);
}
// Ce que les arbres prendraient si personne ne coupait rien.
float couvert(vec2 c) { return mix(mix(smoothstep(300., 380., c.x), smoothstep(560., 660., c.x), smoothstep(4., 6.2, c.y)), smoothstep(810., 910., c.x), smoothstep(12.8, 15.4, c.y)) * smoothstep(-1., 1.6, c.y); }
float defriche(vec2 f, float laboure) { return smoothstep(-.5, .6, laboure + grain(f, 0, 58).x * .7); }
// Combien de kilomètres jusqu'à la haie la plus proche : la même maille que les lopins, mais au pied d'un arbre.
float lisere(vec2 f) {
  ivec2 i; vec2 u; maille(f + vec2(grain(f, 1, 51).x, grain(f, 1, 52).x) * .16, 2, i, u); float d1 = 9., d2 = 9.;
  for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) { ivec2 j = i + ivec2(a, b); vec2 v = vec2(float(a), float(b)) + .15 + .7 * vec2(alea(j, 53), alea(j, 54)) - u; float d = dot(v, v); if (d < d1) { d2 = d1; d1 = d; } else d2 = min(d2, d); }
  return (sqrt(d2) - sqrt(d1)) * .25;
}
// Le pays d'en face, de l'autre côté de la frontière la plus proche : partage() le pose.
float face_ = -1.;
// À qui est ce point : la tête du pays, à combien de kilomètres est le village, combien ils y sont, et à combien est la frontière. Et de combien de kilomètres on est entré dans les champs de quelqu'un.
vec4 partage(vec2 f, out float laboure) {
  vec2 q = f + vec2(grain(f, -3, 21).x * 3. + grain(f, -1, 23).x * .8, grain(f, -3, 22).x * 3. + grain(f, -1, 24).x * .8);
  if (uPx < .25) q += vec2(grain(f, 1, 25).x, grain(f, 1, 26).x) * .16;
  ivec2 c = clamp(ivec2(vec2(uKm) + q) / 4, ivec2(0), textureSize(uVerre, 0) - 1);
  float d1 = 1e6, t1 = -1., g1 = 0.; float dd[8], tt[8]; int n = 0; laboure = -9.;
  for (int k = 0; k < 8; k++) {
    uint l = texelFetch(uCand, ivec2(c.x * 2 + (k >> 2), c.y), 0)[k & 3];
    if (l == 65535u) break;
    vec4 v = texelFetch(uLieux, ivec2(int(l) & 1023, int(l) >> 10), 0);
    if (v.z < 0.) continue;
    // Une grande ville laboure plus loin qu'un hameau.
    float r = length(v.xy - vec2(uKm) - q), d = r - min(sqrt(v.w) * .028, 4.2);
    laboure = max(laboure, 1.1 + min(sqrt(v.w) * .085, 9.) - r);
    dd[n] = d; tt[n] = v.z; n++;
    if (d < d1) { d1 = d; t1 = v.z; g1 = v.w; }
  }
  float bord = 60.;
  face_ = -1.; for (int k = 0; k < n; k++) if (tt[k] != t1) { float b = (dd[k] - d1) * .5; if (b < bord) { bord = b; face_ = tt[k]; } }
  return vec4(t1, d1, g1, bord);
}
// Ce que deux pays ont sur le cœur, de zéro à un. Deux : ils se battent. La table est faite dans couve.js.
float rancune(float a, float b) {
  uint x = uint(min(a, b)), y = uint(max(a, b)), h = (x * 40503u ^ y * 30011u) & 4095u;
  for (uint k = 0u; k < 6u; k++) { uint i = (h + k) & 4095u; uvec4 v = texelFetch(uBraises, ivec2(i & 63u, i >> 6), 0); if (v.a == 0u) return 0.; if (v.r == x && v.g == y) return float(v.b) * .001; }
  return 0.;
}
// Des braises le long de la frontière : elles respirent, et chaque flamme laisse la place à la suivante. d dit à combien de points d'écran elle est.
vec3 braises(vec3 col, vec2 f, float d, float c) {
  bool guerre = c > 1.5; float feu = guerre ? 1. : smoothstep(.02, .60, c), large = guerre ? 3.2 + 3.4 * uCouve : 1.7 + 3.6 * feu;
  if (d > large * 7.) return col;
  float k = -log2(uPx * 9.), o = floor(k), m = smoothstep(0., 1., k - o), t = floor(uFeu), v = smoothstep(0., 1., uFeu - t); int g = 91 + int(mod(t, 512.)), q = int(clamp(o, -4., 11.));
  float n = mix(mix(grain(f, q, g).x, grain(f, q, g + 1).x, v), mix(grain(f, q + 1, g).x, grain(f, q + 1, g + 1).x, v), m);
  float e = exp(-d / large) * (.82 + (guerre ? .95 : .7) * n) * mix(.55, 1.12, feu), fort = guerre ? mix(.62, 1., uCouve) : uCouve;
  col = mix(col, col * vec3(.34, .24, .22), exp(-d / (large * 2.4)) * feu * .75 * fort);
  vec3 b = mix(vec3(.45, .05, .02), vec3(1., .36, .07), smoothstep(.16, .62, e)); b = mix(b, vec3(1., .84, .46), smoothstep(.66, 1.12, e));
  return mix(col, b, smoothstep(.05, .5, e) * fort);
}
// Le verre se casse en facettes à toutes les échelles : d'aussi près qu'on regarde, il y en a de plus petites.
float facettes(vec2 f) {
  float k = -log2(uPx * 17.), o = floor(k), t = smoothstep(0., 1., k - o), s = 0.;
  for (int n = 0; n < 2; n++) {
    ivec2 i; vec2 u; maille(f, clamp(int(o) + n, -5, 11), i, u);
    float d1 = 9., d2 = 9.; ivec2 qui = i;
    for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) { ivec2 j = i + ivec2(a, b); vec2 v = vec2(float(a), float(b)) + vec2(alea(j, 84), alea(j, 85)) - u; float d = dot(v, v); if (d < d1) { d2 = d1; d1 = d; qui = j; } else if (d < d2) d2 = d; }
    float e = dot(vers(qui, 83), vec2(-.707)); s += (e * .5 + .28 * pow(max(e, 0.), 16.) + .22 * smoothstep(.10, .0, sqrt(d2) - sqrt(d1))) * (n == 0 ? 1. - t : t);
  }
  return s;
}
vec3 mer(float prof, float px) {
  float k = clamp(1. - prof / 2600., 0., 1.); k = k * k * k;
  vec3 m = mix(vec3(.045, .078, .115), vec3(.165, .275, .335), k);
  // Trois traits le long de la côte, comme sur les vieilles cartes.
  float d = max(prof - 7., 0.) / 3.5 / px;
  for (int i = 0; i < 3; i++) { float r = 4. + float(i * i) * 3.2 + float(i) * 4.; m += vec3(.07, .085, .085) * (1. - float(i) * .3) * smoothstep(1.3, .2, abs(d - r)); }
  return m;
}
void main() {
  vec2 e = gl_FragCoord.xy - uEcran * .5;
  vec2 f = uFr + vec2(e.x, -e.y) * uPx;
  vec2 p = vec2(uKm) + f;
  if (p.x < 0. || p.y < 0. || p.x >= uTaille.x || p.y >= uTaille.y) { sortie = vec4(.059, .09, .125, 1.); return; }
  float raide; vec3 z = sol(f, raide);
  float lac = rive(p) + (uPx < .6 ? grain(f, 0, 31).x * .10 + grain(f, 2, 32).x * .05 : 0.);
  bool eau = z.x <= 0. || lac > .5;
  vec3 col;
  if (z.x <= 0.) {
    col = mer(-z.x, uPx);
    vec2 h = min(p, uTaille - p); col = mix(vec3(.059, .09, .125), col, smoothstep(0., 46., min(h.x, h.y)));
    if (uVieux > 0.) col = mix(col, vec3(.70, .63, .49) * (1. - .25 * smoothstep(6., 0., -z.x / 3.5 / uPx)), uVieux);
  } else {
    vec2 ciel = climat(f, z.x); float mm = ciel.x, chaud = ciel.y;
    vec3 sable = vec3(.80, .70, .50), steppe = vec3(.68, .63, .40), pre = vec3(.53, .58, .32), bois = vec3(.31, .41, .22), sapin = vec3(.25, .34, .27);
    vec3 doux = mix(mix(mix(sable, steppe, smoothstep(150., 260., mm)), pre, smoothstep(320., 430., mm)), bois, smoothstep(540., 660., mm));
    vec3 sec = mix(mix(mix(sable, steppe, smoothstep(180., 290., mm)), vec3(.60, .57, .32), smoothstep(350., 450., mm)), bois * vec3(1.08, 1.05, .9), smoothstep(800., 920., mm));
    vec3 nord = mix(steppe * vec3(.92, .96, 1.), sapin, smoothstep(280., 380., mm));
    col = mix(mix(nord, doux, smoothstep(4., 6.2, chaud)), sec, smoothstep(12.8, 15.4, chaud));
    float foret = couvert(ciel);
    col = mix(vec3(.58, .57, .46), col, smoothstep(-1.2, 1.6, chaud));
    float pente = length(z.yz);
    float roche = smoothstep(60., 210., pente) * smoothstep(250., 1100., z.x) + smoothstep(230., 420., pente);
    col = mix(col, vec3(.50, .46, .41), clamp(roche, 0., .92)); foret *= 1. - clamp(roche * 1.3, 0., 1.);
    // Les champs : ce qu'on a défriché autour de chaque village, d'autant plus loin qu'ils sont nombreux.
    float laboure; vec4 q = partage(f, laboure);
    float champ = 0., haie = 9.;
    if (q.x >= 0. && uPx < 1.2) {
      champ = defriche(f, laboure) * (1. - clamp(roche * 2., 0., 1.));
      vec3 ble = vec3(.70, .63, .35);
      if (uPx < .11) {
        // De près, chaque lopin a son âge, son maître et son sens de labour.
        ivec2 i; vec2 u; maille(f + vec2(grain(f, 1, 51).x, grain(f, 1, 52).x) * .16, 2, i, u);
        float d1 = 9., d2 = 9.; ivec2 qui = i;
        for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) { ivec2 j = i + ivec2(a, b); vec2 v = vec2(float(a), float(b)) + .15 + .7 * vec2(alea(j, 53), alea(j, 54)) - u; float d = dot(v, v); if (d < d1) { d2 = d1; d1 = d; qui = j; } else if (d < d2) d2 = d; }
        float k = alea(qui, 55); vec2 sens = vers(qui, 56);
        ble = k < .34 ? vec3(.74, .65, .34) : k < .58 ? vec3(.55, .60, .30) : k < .8 ? vec3(.52, .43, .30) : vec3(.46, .56, .30);
        ble *= .93 + .14 * alea(qui, 57);
        float sillon = dot(f, sens) * 260.; if (uPx < .0016) ble *= 1. - .10 * smoothstep(.0016, .0006, uPx) * (.5 + .5 * sin(sillon * 6.28));
        // Un lopin se partage en lanières : la part de chacun, d'un bout à l'autre du champ.
        if (uPx < .02) { float w = dot(f, vec2(-sens.y, sens.x)) * 58., n = floor(w), x = fract(w); float h = alea(ivec2(int(n) + qui.x * 57, qui.y), 59); vec3 autre = h < .3 ? vec3(.74, .65, .34) : h < .55 ? vec3(.55, .60, .30) : h < .72 ? vec3(.52, .43, .30) : ble; ble = mix(ble, mix(ble, autre, .62) * (.94 + .12 * fract(h * 7.)), smoothstep(.02, .008, uPx)); ble *= 1. - .16 * smoothstep(.06 + uPx * 58., .0, min(x, 1. - x)) * smoothstep(.008, .003, uPx); }
        haie = (sqrt(d2) - sqrt(d1)) * .25; ble = mix(vec3(.27, .34, .18), ble, smoothstep(.0025, .006 + uPx, haie));
      }
      col = mix(col, ble, champ * mix(.30, .92, smoothstep(.8, .07, uPx))); foret *= 1. - champ;
    }
    // Les arbres, d'abord une laine, puis chacun le sien. Un arbre de loin en loin dans les prés, et davantage dans les haies.
    if (foret > .02) {
      float laine = 0., a = .5;
      for (int o = 0; o < 7; o++) { float fin = exp2(float(o)) * uPx; if (fin > .6) break; if (o > 1 || uPx > .2) laine += grain(f, o, 61).x * a * smoothstep(.6, .25, fin); }
      col *= 1. + foret * clamp(laine, -1., 1.) * .26;
    }
    if (uPx < .012) {
      ivec2 i; vec2 u; maille(f, 6, i, u); float t = 0., om = 0.;
      for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) {
        ivec2 j = i + ivec2(a, b); float r = .30 + .32 * alea(j, 62), le = alea(j, 65); vec2 v = vec2(float(a), float(b)) + .1 + .8 * vec2(alea(j, 63), alea(j, 64)) - u; float d = length(v) / r; if (d > 1.36) continue;
        // Il pousse ou non selon ce qu'il y a à son pied, pas selon ce que survole chaque feuille : sinon on le verrait coupé net.
        vec2 pied = f + v / 64., c = climat(pied, z.x); float ouvert = champ;
        if (champ > .01 && champ < .99) { float loin_; partage(pied, loin_); ouvert = defriche(pied, loin_); }
        float ici = ouvert > .5 ? smoothstep(.012, .004, lisere(pied)) * .55 : .05;
        if (le > max(couvert(c) * (1. - clamp(roche * 1.3, 0., 1.)) * (1. - ouvert) * .92, ici * smoothstep(-2., 4., c.y) * smoothstep(180., 420., c.x))) continue;
        om = max(om, smoothstep(1.15, .6, length(v - vec2(.16, .16)) / r)); if (uPx < .0009) d += .13 * grain(f, 9, 67).x + .08 * grain(f, 10, 68).x;
        t = max(t, smoothstep(1., .75, d) * (1. + dot(v, vec2(.7, .7)) / r * .35) * (.8 + .4 * alea(j, 66)));
      }
      float pres = smoothstep(.012, .005, uPx); col *= 1. - .45 * om * pres;
      if (uPx < .0009) t *= 1. + .26 * grain(f, 10, 69).x + .22 * grain(f, 11, 70).x + (uPx < .0002 ? .3 * grain(f, 13, 72).x : 0.);
      col = mix(col, vec3(.24, .35, .17) * t, pres * clamp(t * 1.6, 0., 1.) * .96);
    }
    // L'ombre : le soleil vient d'en haut à gauche, et plus on est loin, plus on exagère.
    float ex = mix(2.2, 9.5, smoothstep(-6., 1., log2(uPx)));
    vec3 n = normalize(vec3(-z.yz * ex * .001, 1.));
    float jour = dot(n, normalize(vec3(-.62, -.62, .78)));
    col *= clamp(.42 + jour * .78, .36, 1.32);
    // La neige descend en hiver et remonte au printemps.
    float neige = smoothstep(1.5, -2.5, chaud - 2. + uHiver * -9. + 3.);
    col = mix(col, vec3(.90, .92, .94) * clamp(.55 + jour * .60, .5, 1.05), clamp(neige, 0., 1.) * (1. - .35 * foret));
    // La nuit tombe sur la carte quand on cherche ce qui couve.
    if (uCouve > .5) col = mix(col, (col * .68 + dot(col, vec3(.3, .55, .15)) * .32) * .50, uPays_);
    // Les pays.
    if (q.x >= 0. && uPays_ > 0.) {
      float loin = 8. + min(sqrt(q.z) * .16, 9.), dedans = smoothstep(loin + 3., loin - 1., q.y);
      float bord = min(q.w, (loin + 1. - q.y) * .8) / uPx;
      // Comme sur un vieil atlas : une bande de lavis le long de la frontière, et presque rien au milieu.
      if (q.x < 65535.) {
        vec3 t = aquarelle(q.x);
        vec3 lave = t * (.40 + dot(col, vec3(.3, .55, .15)) * .95);
        float fort = .34 + .34 * exp(-max(bord, 0.) / 5.) + .10 * grain(f, -2, 71).x;
        if (uChoisi >= 0.) fort = q.x == uChoisi ? fort + .22 : fort * .35;
        col = mix(col, lave, clamp(fort, 0., 1.) * dedans * uPays_);
        col = mix(col, t * .26, smoothstep(1.3, .4, abs(q.w / uPx - .3)) * dedans * uPays_ * .8);
        if (uCouve > 0. && face_ >= 0. && face_ < 65535.) { float c = rancune(q.x, face_); if (c > 0.) col = mix(col, braises(col, f, max(q.w, 0.) / uPx, c), dedans * uPays_); }
      }
    }
    // Tout près, la terre a des mottes et l'herbe des brins.
    if (uPx < .0009) { float k = smoothstep(.0009, .0003, uPx); col *= 1. + k * (.10 * grain(f, 9, 101).x + .09 * grain(f, 11, 102).x); if (uPx < .00022) col *= 1. + smoothstep(.00022, .00007, uPx) * (.13 * grain(f, 13, 103).x + .10 * grain(f + vec2(grain(f, 11, 105).x) * .0002, 14, 104).x); }
    if (lac > .5) { col = mix(vec3(.17, .28, .34), vec3(.80, .86, .90), smoothstep(.8, 1., uHiver) * smoothstep(6., 2., chaud)) * (.92 + .16 * smoothstep(.5, .62, lac)); }
    if (uVieux > 0.) {
      vec3 v = vec3(.80, .73, .58) * (.80 + .24 * jour) * (1. - .10 * foret);
      if (q.x >= 0. && q.x < 65535.) { vec3 t = aquarelle(q.x); float b = q.w / uPx; v = mix(v, v * (.35 + t * .9), .30 + .45 * exp(-b / 6.)); v = mix(v, vec3(.25, .18, .12), smoothstep(1.4, .4, abs(b - .4)) * .8); }
      if (lac > .5) v = vec3(.62, .60, .50);
      if (z.x < 4.) v = mix(v, vec3(.30, .23, .16), .4);
      col = mix(col, v, uVieux);
    }
  }
  // Le Verre : une case, puis la suivante, et plus rien n'y bouge.
  { vec2 g = p / 4. - .5 + vec2(grain(f, -1, 81).x, grain(f, -1, 82).x) * .55; ivec2 i = ivec2(floor(g)); vec2 u = g - vec2(i); float s = 0.;
    for (int b = 0; b < 2; b++) for (int a = 0; a < 2; a++) { uint d = texelFetch(uVerre, clamp(i + ivec2(a, b), ivec2(0), textureSize(uVerre, 0) - 1), 0).r; if (d != 65535u && float(d) <= uDate) s += (a == 0 ? 1. - u.x : u.x) * (b == 0 ? 1. - u.y : u.y); }
    if (s > .4) { float e = facettes(f); vec3 v = vec3(.33, .50, .56) * (1. + .34 * e) + vec3(.55, .62, .62) * smoothstep(.62, 1., e) * .34; v = mix(v, vec3(.86, .95, .96), smoothstep(.10, .0, abs(s - .5)) * .55); col = mix(col, v, smoothstep(.42, .5, s) * .94); } }
  sortie = vec4(col, 1.);
}`;

// Un sommet sur deux est sur l'autre rive : `vB` va de l'une à l'autre, `vL` dit la demi-largeur en kilomètres. De près, le ruban déborde, et le bruit y découpe la berge.
const EAU_V = COMMUN + PLACER + `layout(location=0) in vec2 aP; layout(location=1) in vec2 aN; layout(location=2) in float aD; out float vA; out float vB; out float vL; out vec2 vF;
void main() { float km = .012 + sqrt(aD) * .0052, pres = smoothstep(.003, .001, uPx); vL = km; km += .010 * pres; float px = max(km / uPx, clamp(.35 + log2(max(aD, 9.) / 9.) * .20, .45, 1.9)); vB = (float(gl_VertexID & 1) * 2. - 1.) * km; vF = aP - vec2(uKm) + aN * km;
  vA = clamp(px, .0, 1.) * smoothstep(3.2, 1.1, uPx / (.25 + log2(max(aD, 9.) / 9.) * .22)); vec4 e = placer(aP); gl_Position = e + vec4(aN.x * px / uEcran.x, -aN.y * px / uEcran.y, 0., 0.) * (px < 1. ? 1. / px : 1.); }`;
const EAU_F = COMMUN + SOL + `uniform vec3 uTeinte; in float vA; in float vB; in float vL; in vec2 vF; out vec4 sortie;
void main() {
  if (uPx > .003) { sortie = vec4(uTeinte, vA); return; }
  float g = grain(vF, 5, 141).x * .55 + grain(vF, 7, 142).x * .3 + (uPx < .0006 ? grain(vF, 9, 143).x * .14 : 0.), d = (vL - abs(vB)) * 1000. + g * 7., pres = smoothstep(.003, .001, uPx), m = uPx * 1000.;
  // Du sable, puis l'eau peu profonde, puis le courant.
  float eau = smoothstep(-m, m, d), sable = smoothstep(-5. - m, -3., d + g * 3.);
  float onde = grain(vF, 6, 144).x * .5 + (uPx < .0012 ? grain(vF + vec2(grain(vF, 6, 145).x) * .006, 9, 146).x * .5 : 0.) + (uPx < .0002 ? grain(vF, 12, 147).x * .35 : 0.);
  vec3 c = mix(uTeinte * vec3(1.30, 1.22, 1.02), uTeinte * vec3(.78, .84, .92), smoothstep(0., 16., d)) * (1. + .16 * onde); c += .10 * smoothstep(1.8 + m, .2, abs(d - .6)) * (1. + g);
  sortie = mix(vec4(uTeinte, vA), vec4(mix(vec3(.55, .50, .35) * (1. + .2 * g), c, eau), max(eau, sable * .8) * vA), pres);
}`;
const TRAIT_F = COMMUN + `uniform vec3 uTeinte; in float vA; in float vB; out vec4 sortie; void main() { sortie = vec4(uTeinte, vA); }`;

// Une route ne se voit que si ses deux bouts vivent, et d'autant plus qu'ils sont gros.
const ROUTE_V = COMMUN + PLACER + `uniform sampler2D uLieux; layout(location=0) in vec2 aP; layout(location=1) in vec2 aN; layout(location=2) in vec2 aL; out float vA; out float vB;
vec4 lieu(float l) { int k = int(l); return texelFetch(uLieux, ivec2(k & 1023, k >> 10), 0); }
void main() { vec4 a = lieu(aL.x), b = lieu(aL.y); if (a.z < 0. || b.z < 0.) { gl_Position = vec4(9.); return; }
  float g = log2(max(min(a.w, b.w), 60.) / 60.), km = .0035 + .0011 * g, px = max(km / uPx, .75 + .10 * g);
  vA = smoothstep(.30 + .055 * g, .06 + .03 * g, uPx) * (.5 + .07 * g); vB = (aN.x == 0. && aN.y == 0.) ? 0. : 1.; vec4 e = placer(aP); gl_Position = e + vec4(aN.x * px / uEcran.x, -aN.y * px / uEcran.y, 0., 0.) * (vA <= .01 ? 0. : 1.); }`;

const POINT_V = COMMUN + PLACER + `layout(location=0) in vec2 aP; layout(location=1) in vec3 aQ; out vec3 vC; out float vR; uniform float uRatio;
void main() { float g = aQ.x; float r = clamp(.9 + log2(max(g, 60.) / 60.) * (uPx > 1. ? .42 : .66), .9, 9.) * (uPx > .16 ? 1. : 1.4); if (g <= 0. || (uPx > 1.1 && g < 150. * uPx)) { gl_Position = vec4(9.); return; }
  vR = r * uRatio; gl_PointSize = (vR + 1.) * 2.; vC = aQ; gl_Position = placer(aP); }`;
const POINT_F = COMMUN + `in vec3 vC; in float vR; out vec4 sortie; uniform float uFondu;
void main() { float d = length(gl_PointCoord - .5) * (vR + 1.) * 2.; float a = smoothstep(vR + .6, vR - .6, d); vec3 c = vC.y > 1.5 ? vec3(.96, .80, .46) : vec3(.95, .92, .85); float petit = smoothstep(900., 400., vC.x) * step(vC.y, 1.5); c = mix(vec3(.10, .09, .09), c, max(smoothstep(vR - .1, vR - 1.3, d), petit)); if (vC.z > 0.) c = mix(c, vec3(.55, .13, .10), .75); sortie = vec4(c, a * uFondu * mix(.96, .34, petit)); }`;

const TACHE_V = COMMUN + PLACER + `layout(location=0) in vec2 aC; layout(location=1) in vec4 aP; layout(location=2) in vec4 aT; out vec2 vC; out vec4 vT; out float vF, vL;
void main() { float r = max(aP.z / uPx, 3.); vL = 2.1 / r; vF = aP.w; vC = aC; vT = aT; gl_Position = placer(aP.xy) + vec4(aC * r * 2. / uEcran, 0., 0.); }`;
// Trois formes : un nuage (0), un anneau (1), une braise (2).
const TACHE_F = COMMUN + `in vec2 vC; in vec4 vT; in float vF, vL; out vec4 sortie;
void main() { float d = length(vC), a; if (vF < .5) a = pow(clamp(1. - d, 0., 1.), 1.4); else if (vF < 1.5) a = smoothstep(vL, vL * .35, abs(d - .86)); else a = smoothstep(.27, .17, d) + .42 * pow(clamp(1. - d, 0., 1.), 2.5); sortie = vec4(vT.rgb, clamp(vT.a * a, 0., 1.)); }`;

/// Seize couleurs de lavis : assez loin l'une de l'autre pour des voisins, assez sourdes pour laisser voir la terre.
const TEINTES = ["#c4524a", "#dd8d3e", "#e2c14a", "#93b850", "#4ea56c", "#3fa9a2", "#5296cf", "#5c6bc9", "#9163c6", "#c062b3", "#d46b86", "#a4714d", "#75998f", "#c6ad7c", "#86a9dc", "#a9bd66"];
const rvb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
/// Un jaune éclaire plus qu'un bleu : on rapproche leurs clartés, et on les rabat vers le gris.
const lavis = h => { const c = rvb(h), g = c[0] * .3 + c[1] * .55 + c[2] * .15; return c.map(x => Math.round(borner((g + (x - g) * .98) * (.45 + 72 / g), 0, 255))); };

/// Les routes, et par où passer de l'une à l'autre.
const Chemins = {
  lignes: [], bouts: null, faits: new Map(),
  /// Le chemin de `a` à `b`, en points de la carte : le plus court par les routes, ou tout droit s'il n'y en a pas (des bateaux).
  aller(a, b) {
    const cle = a * 65536 + b; let v = this.faits.get(cle); if (v) return v;
    if (this.faits.size > 4000) this.faits.clear();
    v = this.chercher(a, b); this.faits.set(cle, v); return v;
  },
  chercher(a, b) {
    if (!this.bouts) { this.bouts = Array.from({ length: M.lx.length }, () => []); for (let r = 0; r < F.r_a.length; r++) { const l = F.r_n[r]; this.bouts[F.r_a[r]].push([F.r_b[r], r, l]); this.bouts[F.r_b[r]].push([F.r_a[r], r, l]); } }
    const droit = [[M.lx[a], M.ly[a]], [M.lx[b], M.ly[b]]], loin = l => Math.hypot(M.lx[l] - M.lx[b], M.ly[l] - M.ly[b]), limite = loin(a) * 2.2 + 40;
    const cout = new Map([[a, 0]]), par = new Map(), file = [[loin(a), a]];
    while (file.length) {
      let m = 0; for (let i = 1; i < file.length; i++) if (file[i][0] < file[m][0]) m = i;
      const [, l] = file[m]; file[m] = file[file.length - 1]; file.pop(); if (l === b) break;
      const c = cout.get(l);
      for (const [v, r, long] of this.bouts[l]) { const n = c + long; if (n + loin(v) < limite && n < (cout.get(v) ?? 1e9)) { cout.set(v, n); par.set(v, [l, r]); file.push([n + loin(v), v]); } }
      if (cout.size > 900) return droit;
    }
    if (!par.has(b)) return droit;
    const pas = []; for (let l = b; l !== a;) { const [de, r] = par.get(l); pas.push(F.r_a[r] === de ? this.lignes[r] : [...this.lignes[r]].reverse()); l = de; }
    return pas.reverse().flatMap((v, i) => i ? v.slice(1) : v);
  },
};

class Peintre {
  constructor(toile) {
    const g = this.g = toile.getContext("webgl2", { antialias: false, alpha: false, powerPreference: "high-performance", preserveDrawingBuffer: true });
    if (!g) throw new Error("Ce navigateur n'a pas WebGL 2.");
    this.toile = toile;
    this.p = { fond: this.programme(FOND_V, FOND_F), eau: this.programme(EAU_V, EAU_F), route: this.programme(ROUTE_V, TRAIT_F), point: this.programme(POINT_V, POINT_F), tache: this.programme(TACHE_V, TACHE_F), rue: this.programme(RUE_V, RUE_F), maison: this.programme(MAISON_V, MAISON_F), image: this.programme(FOND_V, IMAGE_F) };
    this.vide = g.createVertexArray();
    g.pixelStorei(g.UNPACK_ALIGNMENT, 1);
    this.terre(); this.fleuves(); this.routes(); this.villages();
    // Un carré, et autant de taches qu'on veut.
    this.taches = g.createVertexArray(); g.bindVertexArray(this.taches);
    this.tampon([-1, -1, 1, -1, -1, 1, 1, 1], 0, 2);
    this.tacheB = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, this.tacheB);
    for (const [i, o] of [[1, 0], [2, 16]]) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, o); g.vertexAttribDivisor(i, 1); }
    g.bindVertexArray(null);
  }
  programme(v, f) {
    const g = this.g, p = g.createProgram();
    for (const [genre, s] of [[g.VERTEX_SHADER, v], [g.FRAGMENT_SHADER, f]]) { const x = g.createShader(genre); g.shaderSource(x, s); g.compileShader(x); if (!g.getShaderParameter(x, g.COMPILE_STATUS)) throw new Error(g.getShaderInfoLog(x)); g.attachShader(p, x); }
    g.linkProgram(p);
    if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error(g.getProgramInfoLog(p));
    const u = {}; for (let i = 0; i < g.getProgramParameter(p, g.ACTIVE_UNIFORMS); i++) { const n = g.getActiveUniform(p, i).name; u[n] = g.getUniformLocation(p, n); }
    return { p, u };
  }
  tampon(v, ou, n, genre) { const g = this.g, b = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, b); g.bufferData(g.ARRAY_BUFFER, v instanceof Array ? new Float32Array(v) : v, genre || g.STATIC_DRAW); g.enableVertexAttribArray(ou); g.vertexAttribPointer(ou, n, g.FLOAT, false, 0, 0); return b; }
  texture(l, h, interne, format, genre, v, doux) {
    const g = this.g, t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t);
    g.texImage2D(g.TEXTURE_2D, 0, interne, l, h, 0, format, genre, v);
    const f = doux ? g.LINEAR : g.NEAREST;
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, f); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAG_FILTER, f);
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE);
    return t;
  }
  terre() {
    const g = this.g, { l, h, pas } = F;
    // On écarte la côte de part et d'autre de zéro : lissée, elle reste où elle est.
    let z = new Float32Array(l * h); for (let i = 0; i < z.length; i++) z[i] = F.z[i] > 0 ? F.z[i] / 4 + 5 : F.z[i] / 4;
    this.tZ = this.texture(l, h, g.R32F, g.RED, g.FLOAT, z);
    let a = l, b = h;
    for (let n = 1; n < 4; n++) {
      const c = a >> 1, d = b >> 1, y = new Float32Array(c * d);
      for (let j = 0; j < d; j++) for (let i = 0; i < c; i++) y[j * c + i] = (z[2 * j * a + 2 * i] + z[2 * j * a + 2 * i + 1] + z[(2 * j + 1) * a + 2 * i] + z[(2 * j + 1) * a + 2 * i + 1]) / 4;
      g.texImage2D(g.TEXTURE_2D, n, g.R32F, c, d, 0, g.RED, g.FLOAT, y);
      [z, a, b] = [y, c, d];
    }
    g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MAX_LEVEL, 3); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.NEAREST_MIPMAP_NEAREST);
    const cl = this.cl = l / pas, ch = this.ch = h / pas, sol = new Uint8Array(cl * ch * 2);
    for (let i = 0; i < cl * ch; i++) { sol[2 * i] = F.chaud[i]; sol[2 * i + 1] = F.pluie[i]; }
    this.tSol = this.texture(cl, ch, g.RG8, g.RG, g.UNSIGNED_BYTE, sol, true);
    this.tLac = this.texture(l, h, g.R8, g.RED, g.UNSIGNED_BYTE, F.lac, true);
    this.tCand = this.texture(cl * 2, ch, g.RGBA16UI, g.RGBA_INTEGER, g.UNSIGNED_SHORT, M.cand);
    const v = new Uint16Array(cl * ch).fill(NUL); for (let i = 0; i < M.v_case.length; i++) v[M.v_case[i]] = M.v_date[i];
    this.tVerre = this.texture(cl, ch, g.R16UI, g.RED_INTEGER, g.UNSIGNED_SHORT, v);
    this.rang = Math.max(1, Math.ceil(M.lx.length / 1024));
    this.lieux = new Float32Array(1024 * this.rang * 4);
    this.tLieux = this.texture(1024, this.rang, g.RGBA32F, g.RGBA, g.FLOAT, this.lieux);
    const rp = Math.max(1, Math.ceil(M.siege.length / 1024)), c = new Uint8Array(1024 * rp * 4), k = TEINTES.map(lavis);
    for (let f = 0; f < M.teinte.length; f++) c.set(k[M.teinte[f] % 16], f * 4);
    this.tPays = this.texture(1024, rp, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, c);
  }
  /// Des lignes brisées deviennent des rubans : on adoucit les coins comme `adoucir()` dans `traces.rs`, et chaque point porte sa largeur ou ses bouts.
  rubans(lignes, tours) {
    const P = [], N = [], D = [];
    for (let v of lignes) {
      for (let t = 0; t < tours; t++) { const w = [v[0]]; for (let i = 0; i + 1 < v.length; i++) { const [a, b] = [v[i], v[i + 1]]; w.push(a.map((x, k) => x * .75 + b[k] * .25), a.map((x, k) => x * .25 + b[k] * .75)); } w.push(v[v.length - 1]); v = w; }
      for (let i = 0; i < v.length; i++) {
        const a = v[Math.max(i - 1, 0)], b = v[Math.min(i + 1, v.length - 1)], s = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, x = -(b[1] - a[1]) / s, y = (b[0] - a[0]) / s;
        const poser = q => { P.push(v[i][0], v[i][1]); N.push(x * q, y * q); D.push(...v[i].slice(2)); };
        if (i === 0) poser(1); poser(1); poser(-1); if (i === v.length - 1) poser(-1);
      }
    }
    const g = this.g, o = g.createVertexArray(); g.bindVertexArray(o);
    this.tampon(P, 0, 2); this.tampon(N, 1, 2); this.tampon(D, 2, D.length / (P.length / 2)); g.bindVertexArray(null);
    return [o, P.length / 2];
  }
  /// Un cours d'eau s'élargit en descendant.
  fleuves() {
    const lignes = []; let k = 0;
    for (const n of F.f_n) { const v = []; for (let i = 0; i < n; i++, k++) v.push([F.f_x[k] / 16, F.f_y[k] / 16, F.f_debit[k]]); lignes.push(v); }
    [this.eau, this.nEau] = this.rubans(lignes, 2);
  }
  /// Les routes, telles que `frayer()` les a trouvées. `Chemins` les garde : les armées y marchent.
  routes() {
    const adoucir = v => { const w = [v[0]]; for (let i = 0; i + 1 < v.length; i++) { const [a, b] = [v[i], v[i + 1]]; w.push(a.map((x, k) => x * .75 + b[k] * .25), a.map((x, k) => x * .25 + b[k] * .75)); } w.push(v[v.length - 1]); return w; };
    let k = 0; Chemins.lignes = [];
    for (let r = 0; r < F.r_n.length; r++) { const v = []; for (let i = 0; i < F.r_n[r]; i++, k++) v.push([F.r_x[k] / 16, F.r_y[k] / 16, F.r_a[r], F.r_b[r]]); Chemins.lignes.push(adoucir(v)); }
    [this.route, this.nRoute] = this.rubans(Chemins.lignes, 0);
  }
  villages() {
    const g = this.g, n = M.lx.length, p = new Float32Array(n * 2);
    for (let l = 0; l < n; l++) { p[2 * l] = M.lx[l]; p[2 * l + 1] = M.ly[l]; }
    this.points = g.createVertexArray(); g.bindVertexArray(this.points);
    this.tampon(p, 0, 2);
    this.q = new Float32Array(n * 3); this.qB = this.tampon(this.q, 1, 3, g.DYNAMIC_DRAW);
    g.bindVertexArray(null);
  }
  /// Ce qui change avec la date : qui tient quoi, combien ils sont, qui est assiégé.
  mettre(etat, sieges) {
    const g = this.g, { lieux, q } = this;
    const rois = new Set(); for (let l = 0; l < etat.n; l++) if (etat.tete[l] !== NUL) rois.add(M.siege[etat.tete[l]]);
    for (let l = 0; l < etat.n; l++) {
      const i = l * 4; lieux[i] = M.lx[l]; lieux[i + 1] = M.ly[l]; lieux[i + 2] = etat.vit[l] ? etat.tete[l] : -1; lieux[i + 3] = etat.gens[l];
      q[l * 3] = etat.gens[l]; q[l * 3 + 1] = rois.has(l) && etat.tete[l] !== NUL && M.siege[etat.tete[l]] === l ? 2 : 1; q[l * 3 + 2] = sieges.has(l) ? 1 : 0;
    }
    g.bindTexture(g.TEXTURE_2D, this.tLieux); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, 1024, this.rang, g.RGBA, g.FLOAT, lieux);
    g.bindBuffer(g.ARRAY_BUFFER, this.qB); g.bufferData(g.ARRAY_BUFFER, q, g.DYNAMIC_DRAW);
  }
  /// `vue` : le milieu (km), l'échelle (points d'écran par km) et la taille ; `r` : la date, la saison, les taches, et ce qu'on montre.
  peindre(vue, r) {
    const g = this.g, L = this.toile.width, H = this.toile.height, px = 1 / (vue.e * vue.ratio);
    // Tant que rien de tout cela ne change, la terre ne se repeint pas : on la garde en image, et les gens marchent dessus.
    const cle = [vue.x, vue.y, vue.e, L, H, r.hiver, r.pays, r.vieux, r.choisi, r.points, r.date, r.couve, Braises.d, E.change, Villes.arrivees, Malheur.ici ? Malheur.ici.evt + "/" + Malheur.ici.pret : "", r.taches, Croire.vue ? [Croire.x, Croire.q.change, Calques.pays] : ""].join();
    if (cle === this.cle && this.garde) { this.reposer(); this.vivants(vue, px); return; }
    const encore = cle === this.cle; this.cle = cle; this.garde = false;
    const kx = Math.floor(vue.x), ky = Math.floor(vue.y);
    g.viewport(0, 0, L, H); this.couper(L, H);
    const prendre = p => { g.useProgram(p.p); g.uniform2i(p.u.uKm, kx, ky); g.uniform2f(p.u.uFr, vue.x - kx, vue.y - ky); if (p.u.uEcran) g.uniform2f(p.u.uEcran, L, H); if (p.u.uPx) g.uniform1f(p.u.uPx, px); return p.u; };
    g.disable(g.BLEND);
    let u = prendre(this.p.fond);
    [["uZ", this.tZ], ["uSol", this.tSol], ["uLac", this.tLac], ["uLieux", this.tLieux], ["uPays", this.tPays], ["uCand", this.tCand], ["uVerre", this.tVerre], ["uBraises", Braises.poser(this)]].forEach(([n, t], i) => { g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, t); g.uniform1i(u[n], i); });
    g.activeTexture(g.TEXTURE0);
    g.uniform2f(u.uTaille, F.l, F.h); g.uniform1f(u.uDate, r.date); g.uniform1f(u.uHiver, r.hiver); g.uniform1f(u.uPays_, r.pays); g.uniform1f(u.uVieux, r.vieux || 0); g.uniform1f(u.uChoisi, r.choisi ?? -1); g.uniform1f(u.uCouve, r.couve || 0); g.uniform1f(u.uFeu, Braises.feu);
    g.uniform1i(u.uLod, borner(Math.floor(Math.log2(px) + .6), 0, 3));
    g.bindVertexArray(this.vide); g.drawArrays(g.TRIANGLES, 0, 3);
    g.enable(g.BLEND); g.blendFunc(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA);
    u = prendre(this.p.eau); const t = r.vieux > .5 ? [.42, .37, .29] : [.235, .385, .455]; g.uniform3f(u.uTeinte, ...t);
    g.bindVertexArray(this.eau); g.drawArrays(g.TRIANGLE_STRIP, 0, this.nEau);
    if (px < .5) { u = prendre(this.p.route); g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tLieux); g.uniform1i(u.uLieux, 0); const pres = borner((.004 - px) / .003, 0, 1); g.uniform3f(u.uTeinte, ...(r.vieux > .5 ? [.36, .25, .16] : [.86, .76, .58].map((c, i) => entre(c, [.64, .58, .47][i], pres)))); g.bindVertexArray(this.route); g.drawArrays(g.TRIANGLE_STRIP, 0, this.nRoute); }
    this.tacher(r.taches, prendre);
    Villes.peindre(this, vue, r, px);
    if (r.points > 0) { u = prendre(this.p.point); g.uniform1f(u.uRatio, vue.ratio); g.uniform1f(u.uFondu, r.points); g.bindVertexArray(this.points); g.drawArrays(g.POINTS, 0, M.lx.length); }
    g.disable(g.SCISSOR_TEST); if (Croire.vue) Croire.peindre(this, vue, r, prendre);
    g.bindVertexArray(null);
    if (encore) this.garder(L, H);
    this.vivants(vue, px);
  }
  /// Sous un parchemin, on ne peint pas la terre.
  couper(L, H) { const g = this.g; if (!Croire.vue) return; g.enable(g.SCISSOR_TEST); g.scissor(0, 0, Math.round(Croire.x * L), H); }
  /// Ceux qui bougent : les gens dans la rue, ou une armée dans un pré.
  vivants(vue, px) { const g = this.g; this.couper(this.toile.width, this.toile.height); g.enable(g.BLEND); g.blendFuncSeparate(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA, g.ONE, g.ONE); if (Scene) Scene.peindre?.(this, vue, px); else { Malheur.dessous(this, vue, px); Armees.peindre(this, vue, px); Gens.peindre(this, vue, px); Malheur.dessus(this, vue, px); } g.bindVertexArray(null); g.disable(g.SCISSOR_TEST); }
  garder(L, H) {
    const g = this.g; g.activeTexture(g.TEXTURE0);
    if (!this.image || this.imageL !== L || this.imageH !== H) { if (this.image) g.deleteTexture(this.image); this.image = this.texture(L, H, g.RGB8, g.RGB, g.UNSIGNED_BYTE, null); [this.imageL, this.imageH] = [L, H]; }
    g.bindTexture(g.TEXTURE_2D, this.image); g.copyTexSubImage2D(g.TEXTURE_2D, 0, 0, 0, 0, 0, L, H); this.garde = true;
  }
  reposer() { const g = this.g; g.disable(g.BLEND); g.viewport(0, 0, this.imageL, this.imageH); g.useProgram(this.p.image.p); g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.image); g.uniform1i(this.p.image.u.uImage, 0); g.bindVertexArray(this.vide); g.drawArrays(g.TRIANGLES, 0, 3); }
  /// Des ronds : x, y, rayon (km), forme, puis rouge, vert, bleu, force.
  tacher(v, prendre) {
    if (!v || !v.length) return;
    const g = this.g; prendre(this.p.tache);
    g.bindVertexArray(this.taches); g.bindBuffer(g.ARRAY_BUFFER, this.tacheB); g.bufferData(g.ARRAY_BUFFER, new Float32Array(v), g.STREAM_DRAW);
    g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, v.length / 8);
  }
}
