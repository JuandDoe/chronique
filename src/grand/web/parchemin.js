// Le parchemin : du papier, de l'encre, et des montagnes dessinées une par une. De près, on n'y trouve rien de plus que des fibres.
//
// Repères : `Feuille` sait où l'on a dessiné chaque chose : `vrai()` dit quel endroit du monde un point du papier montre, `fausser()` l'inverse. `FAUX` fait le même calcul dans les shaders. `PAPIER_F` peint le papier, les côtes, les pays et les signes ; `ENCRE_V` les rivières ; `Plumes` trace le reste sur le canevas : villes, rose des vents, serpents.

/// Le même bruit que `grain()` dans `terre.js`. Sans lui, un nom ne tomberait pas sur sa ville.
function bruit(x, y, o, g) {
  const pente = (a, b, u, v) => { let h = Math.imul(a, 0x9E3779B1) ^ Math.imul(b, 0x85EBCA77) ^ Math.imul(g, 0xC2B2AE3D); h ^= h >>> 15; h = Math.imul(h, 0x2C1B3C6D); h ^= h >>> 12; h = Math.imul(h, 0x297A2D39); h ^= h >>> 15; const t = (h & 0xFFFF) * 9.5873799e-5; return Math.cos(t) * u + Math.sin(t) * v; };
  const k = 2 ** o, a = Math.floor(x * k), b = Math.floor(y * k), u = x * k - a, v = y * k - b, lisse = t => t * t * t * (t * (t * 6 - 15) + 10), p = lisse(u), q = lisse(v);
  return entre(entre(pente(a, b, u, v), pente(a + 1, b, u - 1, v), p), entre(pente(a, b + 1, u, v - 1), pente(a + 1, b + 1, u - 1, v - 1), p), q) * 1.45;
}

const FAUX = `
uniform vec2 uIci; uniform float uFaux; uniform int uOct;
// Quel endroit du monde le papier montre ici. Plus c'est loin de chez soi, plus on se trompe.
vec2 vrai(vec2 f) {
  float d = length(vec2(uKm) - uIci + f), k = uFaux * smoothstep(20., uFaux * 12., d);
  return f + k * (vec2(grain(f, uOct, 201).x, grain(f, uOct, 202).x) + .14 * vec2(grain(f, uOct + 2, 203).x, grain(f, uOct + 2, 204).x));
}
`;

/// Une feuille où l'on a dessiné le monde de mémoire, en partant de chez soi.
class Feuille {
  constructor(l) {
    // `S` : ce que couvre un signe, en kilomètres. Une carte plus grande se dessine plus gros.
    this.S = 2 ** Math.round(Math.log2(F.l / 52)); this.c = this.S / 2; this.o = -Math.log2(this.c);
    const vague = Math.round(Math.log2(F.l / 6)); this.oct = -vague; this.faux = 2 ** vague * .19; this.ici = [M.lx[l], M.ly[l]];
    this.l = F.l / this.c; this.h = F.h / this.c;
  }
  vrai(x, y) {
    const o = this.oct, t = borner((Math.hypot(x - this.ici[0], y - this.ici[1]) - 20) / (this.faux * 12 - 20), 0, 1), k = this.faux * t * t * (3 - 2 * t); if (!k) return [x, y];
    return [x + k * (bruit(x, y, o, 201) + .14 * bruit(x, y, o + 2, 203)), y + k * (bruit(x, y, o, 202) + .14 * bruit(x, y, o + 2, 204))];
  }
  /// Où cet endroit est dessiné : on tâtonne jusqu'à ce que le papier le montre.
  fausser(x, y) { let u = x, v = y; for (let k = 0; k < 14; k++) { const [a, b] = this.vrai(u, v), c = x - a, d = y - b; u += c; v += d; if (Math.abs(c) + Math.abs(d) < .04) break; } return [u, v]; }

  /// Ce qu'il y aurait à dessiner sur chaque maille, si on la connaissait : un genre et une taille.
  signes() {
    const { l, h, c } = this, n = l * h, genre = new Uint8Array(n), taille = new Uint8Array(n), mer = new Uint8Array(n), pas = F.pas, cl = F.l / pas;
    const de = k => { let x = Math.imul(k ^ 0x5bd1e995, 0x2C1B3C6D); x ^= x >>> 13; x = Math.imul(x, 0x297A2D39); return ((x ^ x >>> 15) >>> 0) / 4294967296; };
    for (let j = 0; j < h; j++) for (let i = 0; i < l; i++) {
      const k = j * l + i, [x, y] = this.vrai((i + .5) * c, (j + .5) * c); let haut = 0, terre = 0;
      for (let b = -1; b < 2; b++) for (let a = -1; a < 2; a++) { const u = borner(Math.round(x + a * c / 3), 0, F.l - 1), v = borner(Math.round(y + b * c / 3), 0, F.h - 1), z = F.z[v * F.l + u] / 4; haut = Math.max(haut, z); if (z > 0) terre++; }
      const b = F.biome[borner(y / pas | 0, 0, F.h / pas - 1) * cl + borner(x / pas | 0, 0, cl - 1)], q = de(k), damier = (i + j) % 2 === 0;
      if (terre < 3) { mer[k] = 1; genre[k] = terre === 0 && q < .15 ? 5 : 0; taille[k] = 128; continue; }
      if (terre < 7) continue;
      if (haut >= 820) { if (damier) { genre[k] = 2; taille[k] = borner((haut - 700) / 1700, 0, 1) * 255; } }
      else if (haut >= 430) { if (damier && q < .85) { genre[k] = 1; taille[k] = borner((haut - 300) / 600, 0, 1) * 255; } }
      else if ((b === 4 || b === 3) && q < .80) { genre[k] = b === 3 ? 4 : 3; taille[k] = q * 319; }
      else if (b === 7 && q < .6) { genre[k] = 6; taille[k] = q * 400; }
      else if (b === 9 && q < .5) { genre[k] = 7; taille[k] = 128; }
    }
    for (const [x, y] of F.volcans) { const [u, v] = this.fausser(x, y), k = borner(v / c | 0, 0, h - 1) * l + borner(u / c | 0, 0, l - 1); genre[k] = 8; taille[k] = 255; }
    return { genre, taille, mer };
  }
  /// Ce qu'il faut dire aux shaders pour qu'ils se trompent pareil.
  dire(g, u) { g.uniform2f(u.uIci, ...this.ici); g.uniform1f(u.uFaux, this.faux); g.uniform1i(u.uOct, this.oct); g.uniform1i(u.uO, this.o); if (u.uTaille) g.uniform2f(u.uTaille, F.l, F.h); }
}

// ---------- Le papier ----------

const PAPIER_F = COMMUN + `
uniform sampler2D uSu, uLieux, uPays; uniform usampler2D uCand; uniform vec2 uTaille; uniform float uBord, uRatio, uTeinter, uChoisi; uniform int uO;
out vec4 sortie;
` + SOL + TERRAIN + FAUX + `
// Une maille du papier en kilomètres, un point d'écran en mailles, et la couleur du papier et de l'encre à cet endroit.
float C, fin; vec3 PAP, ENC;
float trait(float d, float l) { return smoothstep(max(l, fin * .5) + fin * .55, max(l, fin * .5) - fin * .55, d); }
float segment(vec2 u, vec2 a, vec2 b) { vec2 q = u - a, v = b - a; return length(q - v * clamp(dot(q, v) / dot(v, v), 0., 1.)); }
void encrer(inout vec3 col, float k) { col = mix(col, ENC, clamp(k, 0., 1.)); }

// Un signe : \`q\` part de son pied, vers la droite et vers le haut, en mailles. Ce qui est devant cache ce qui est derrière.
void mont(vec2 q, float h, ivec2 j, inout vec3 col) {
  float w = h * .80, s = (alea(j, 251) - .5) * .5 * w; if (abs(q.x) > w + .1 || q.y < -.1 || q.y > h + .1) return;
  float y = clamp(q.y / h, 0., 1.), c = pow(y, .80), g = mix(-w, s, c), d = mix(w, s, c);
  // L'arête descend de travers. Elle sépare la lumière de l'ombre.
  float r = s + (1. - y) * w * (.05 + .35 * alea(j, 252)) + .045 * sin(q.y * 15. + alea(j, 253) * 6.) * (1. - y);
  if (q.y > 0. && q.x > g && q.x < d) { col = PAP * (q.x > r ? .87 : 1.03); if (q.x > r) encrer(col, .62 * trait(abs(fract((q.x * .55 + q.y) * 5.5) - .5) / 5.5, .012) * smoothstep(.0, .07, d - q.x)); }
  float p = h / length(vec2(h, w)), hors = max(q.y - h, 0.) + max(-q.y, 0.);
  encrer(col, trait(length(vec2((q.x - g) * p, hors)), .030)); encrer(col, trait(length(vec2((q.x - d) * p, hors)), .038));
  if (q.y > .16 * h && q.y < .95 * h) encrer(col, .7 * trait(abs(q.x - r) * .9, .014));
}
void colline(vec2 q, float h, ivec2 j, inout vec3 col) {
  float w = h * (1.25 + .4 * alea(j, 254)); vec2 e = q / vec2(w, h); if (abs(e.x) > 1.12 || q.y < -.06 || e.y > 1.15) return; float r = length(e);
  if (q.y > 0. && r < 1.) { col = PAP * (e.x > .2 ? .95 : 1.01); if (e.x > .3) encrer(col, .5 * trait(abs(fract(q.x * 7.) - .5) / 7., .010) * smoothstep(1., .8, r) * smoothstep(.2, .5, r)); }
  if (q.y > -.02) encrer(col, .9 * trait(abs(r - 1.) * mix(h, w, e.x * e.x), .024));
}
void arbre(vec2 q, float t, ivec2 j, inout vec3 col) {
  q /= t; if (abs(q.x) > .48 || q.y < -.08 || q.y > 1.1) return;
  encrer(col, trait(segment(q, vec2(0.), vec2(0., .45)) * t, .026));
  vec2 c = q - vec2(0., .68); float d = length(c) - .30 - .035 * cos(atan(c.y, c.x) * 5. + alea(j, 261) * 6.);
  if (d < 0.) col = PAP * vec3(.84, .90, .70) * (c.x - c.y * .4 > .06 ? .86 : 1.02);
  encrer(col, trait(abs(d) * t, .022));
}
void sapin(vec2 q, float t, ivec2 j, inout vec3 col) {
  q /= t; if (abs(q.x) > .42 || q.y < -.08 || q.y > 1.1) return;
  encrer(col, trait(segment(q, vec2(0.), vec2(0., .25)) * t, .026));
  float y = clamp((q.y - .2) / .85, 0., 1.), w = .34 * (1. - y) * (1.05 - .34 * fract(y * 2.999));
  if (q.y > .2 && q.y < 1.05 && abs(q.x) < w) col = PAP * vec3(.76, .85, .72) * (q.x > .04 ? .86 : 1.);
  if (q.y > .17 && q.y < 1.07) encrer(col, trait(abs(abs(q.x) - w) * .8 * t, .020));
}
void onde(vec2 q, inout vec3 col) { q.y -= .25; encrer(col, .62 * trait(abs(q.y - .06 * sin(q.x * 14.)) * .8, .016) * smoothstep(.44, .30, abs(q.x))); }
void dune(vec2 q, ivec2 j, inout vec3 col) { for (int n = 0; n < 4; n++) { vec2 c = vec2(alea(j, 271 + n) - .5, alea(j, 275 + n) * .7) * .9; encrer(col, .7 * trait(length(q - c), .020)); } }
void roseau(vec2 q, inout vec3 col) { for (int n = -1; n < 2; n++) { float x = float(n) * .16; encrer(col, .8 * trait(segment(q, vec2(x * .6, 0.), vec2(x, .42 - abs(x) * .7)), .016)); } encrer(col, .7 * trait(abs(q.y + .03) + max(abs(q.x) - .34, 0.), .014)); }
// Des éclats plantés dans la terre : ils ont entendu dire, et n'ont pas cru.
void eclat(vec2 q, ivec2 j, inout vec3 col) {
  for (int n = 0; n < 3; n++) {
    float x = (float(n) - 1.) * .30, h = .42 + .62 * alea(j, 281 + n), p = (alea(j, 284 + n) - .5) * .34; vec2 u = vec2(q.x - x - p * q.y / h, q.y); float w = .12 * (1. - clamp(u.y / h, 0., 1.)) + .012;
    if (u.y > 0. && u.y < h && abs(u.x) < w) col = PAP * (u.x > 0. ? vec3(.46, .68, .80) : vec3(.72, .92, 1.)); if (u.y > -.03 && u.y < h + .03) col = mix(col, mix(ENC, vec3(.14, .34, .46), .6), trait(abs(abs(u.x) - w), .012));
  }
}
void volcan(vec2 q, ivec2 j, inout vec3 col) {
  mont(q, 1.35, j, col); if (q.y > 1.02 && q.y < 1.40 && abs(q.x) < .22) col = mix(col, vec3(.70, .20, .10), .55 * smoothstep(1.02, 1.25, q.y));
  for (int n = 0; n < 4; n++) { vec2 c = q - vec2((alea(j, 291 + n) - .4) * .4 + float(n) * .10, 1.50 + float(n) * .20); float r = .12 + float(n) * .035, d = length(c) - r; if (d < 0.) col = PAP * .93; encrer(col, .8 * trait(abs(d), .018)); }
}

void main() {
  vec2 e = gl_FragCoord.xy - uEcran * .5, f = uFr + vec2(e.x, -e.y) * uPx, p = vec2(uKm) + f; C = exp2(-float(uO)); fin = uPx / C;
  // Le bord s'est usé, et la feuille jette une ombre sur la table.
  float dechire = C * (.26 * grain(f, uO + 1, 291).x + .14 * grain(f, uO + 3, 292).x + .32 * grain(f, uO - 2, 293).x);
  vec2 h = min(p, uTaille - p) + C * 1.5; float dehors = min(h.x, h.y) + dechire, x = (gl_FragCoord.x - uBord) / uRatio;
  if (dehors < 0.) { sortie = vec4(vec3(.02, .025, .03), .55 * smoothstep(-1.1 * C, 0., dehors)); return; }

  // Le papier : des fibres, des taches, les plis d'une carte qu'on a portée sur soi.
  float fibre = 0., a = .16; for (int o = uO + 1; o < uO + 15; o++) { float k = exp2(float(o)) * uPx; if (k > .5) break; fibre += grain(f, o, 211).x * a * smoothstep(.5, .25, k); a = min(a * 1.5, .42); }
  // De près, des poils dans la pâte.
  for (int o = uO + 3; o < uO + 10; o += 3) { float k = exp2(float(o)) * uPx; if (k > .22) break; ivec2 i; vec2 u; maille(f, o, i, u); float s = 0.; for (int b = -1; b < 2; b++) for (int c = -1; c < 2; c++) { ivec2 j = i + ivec2(c, b); vec2 d = vers(j, 214) * .55, m = vec2(float(c), float(b)) + vec2(alea(j, 215), alea(j, 216)) - u; s += (alea(j, 217) - .42) * smoothstep(.05 + k, .0, segment(vec2(0.), m - d, m + d)); } fibre += s * .8 * smoothstep(.22, .10, k); }
  float tache = grain(f, uO - 3, 212).x + .6 * grain(f, uO - 1, 213).x; vec2 m = uTaille / vec2(6., 4.), q = (fract(p / m + .5) - .5) * m / C; vec2 u = abs(q);
  PAP = vec3(.862, .790, .638) * (1. + .042 * fibre) * mix(vec3(1.), vec3(.93, .885, .80), clamp(tache * .9, 0., 1.));
  PAP *= 1. + .055 * sign(q.x) * exp(-u.x * 1.1) + .045 * sign(q.y) * exp(-u.y * 1.1);
  float use = max(smoothstep(.10, .0, u.x), smoothstep(.10, .0, u.y)); PAP = mix(PAP, vec3(.93, .875, .74), .45 * use);
  PAP *= mix(vec3(.66, .54, .38), vec3(1.), smoothstep(-.1, 2.6, dehors / C + .9 * tache));
  vec3 col = PAP; bool dedans = min(min(p.x, p.y), min(uTaille.x - p.x, uTaille.y - p.y)) > 0.;

  vec4 su = texture(uSu, p / uTaille); float connu = smoothstep(.10, .30, su.r + .10 * grain(f, uO, 221).x + .05 * grain(f, uO + 2, 222).x), age = su.g;
  // L'encre d'une nouvelle qu'on vient d'apprendre est noire ; celle d'il y a cent ans, on la devine.
  ENC = mix(mix(vec3(.095, .080, .080), vec3(.205, .135, .085), smoothstep(0., .035, age)), vec3(.545, .435, .305), smoothstep(.03, 1., age));
  vec2 v = vrai(f); vec3 z = mesure(v); float lac = rive(vec2(uKm) + v), bordLac = abs(lac - .5) / max(fwidth(lac), 1e-5) * fin;
  if (dedans && connu > .004) {
    bool eau = z.x <= 0. || lac > .5; vec3 c = col; float cote = abs(z.x) / max(length(z.yz), .6) / C, plume_ = .030 + .016 * grain(f, uO + 1, 223).x;
    if (!eau) {
      // À qui est la terre, d'après ce qu'on en sait.
      vec2 w = v + C * .30 * vec2(grain(f, uO, 224).x, grain(f, uO, 225).x); ivec2 i = clamp(ivec2(floor((vec2(uKm) + w) / 4.)), ivec2(0), textureSize(uCand, 0) / ivec2(2, 1) - 1);
      float d1 = 1e6, t1 = -1.; float dd[8], tt[8]; int n = 0;
      for (int k = 0; k < 8; k++) { uint l = texelFetch(uCand, ivec2(i.x * 2 + (k >> 2), i.y), 0)[k & 3]; if (l == 65535u) break; vec4 o = texelFetch(uLieux, ivec2(int(l) & 1023, int(l) >> 10), 0); if (o.z < 0.) continue; float d = length(o.xy - vec2(uKm) - w) - min(sqrt(o.w) * .028, 4.2); dd[n] = d; tt[n] = o.z; n++; if (d < d1) { d1 = d; t1 = o.z; } }
      float bord = 60.; for (int k = 0; k < n; k++) if (tt[k] != t1) bord = min(bord, (dd[k] - d1) * .5);
      if (t1 >= 0. && t1 < 65535. && uTeinter > 0.) {
        int k = int(t1); vec3 t = texelFetch(uPays, ivec2(k & 1023, k >> 10), 0).rgb; t = mix(vec3(1.), t / max(t.r, max(t.g, t.b)), .78);
        float la = smoothstep(17., 10., d1), fort = (.24 + .52 * exp(-bord / C * 1.7) + .10 * grain(f, uO - 1, 226).x) * (1. - .55 * age) * (uChoisi >= 0. ? (t1 == uChoisi ? 1.3 : .4) : 1.);
        c *= mix(vec3(1.), t, clamp(fort, 0., 1.) * la * uTeinter); PAP = mix(PAP, c, .75);
        // Une frontière, on la pointille : personne ne l'a jamais vue.
        vec2 g = p / C * 2.2; float tiret = smoothstep(-.25, .15, sin(g.x * 6.283) * sin(g.y * 6.283)); c = mix(c, vec3(.52, .15, .09), .75 * trait(bord / C, .030) * tiret * la * uTeinter * (1. - .5 * age));
      }
    } else {
      c *= mix(vec3(1.), vec3(.80, .865, .855), .55);
      // Au bord, la mer se hachure ; au large, on n'en dit rien.
      float loin = z.x <= 0. ? min(-z.x / 3.4 / C, cote * 1.6) : 9., r = p.y / C * 5.; int i = int(floor(r)), k = int(floor(p.x / C * .8 + float(i) * .37));
      encrer(c, .50 * trait(abs(fract(r) - .5) / 5., .010) * smoothstep(.0, .12, .20 + .62 * alea(ivec2(k, i), 231) - loin));
    }
    encrer(c, trait(cote, plume_ + (z.x <= 0. ? .006 : 0.))); if (z.x > 0.) encrer(c, trait(bordLac, plume_ * .8));
    // Les signes, du fond vers l'avant : une montagne cache ce qui est derrière elle.
    ivec2 i; vec2 g; maille(f + C * .045 * vec2(grain(f, uO + 2, 227).x, grain(f, uO + 2, 228).x), uO, i, g); ivec2 t = textureSize(uSu, 0);
    for (int b = -1; b < 3; b++) for (int k = -1; k < 2; k++) {
      ivec2 j = i + ivec2(k, b); if (j.x < 0 || j.y < 0 || j.x >= t.x || j.y >= t.y) continue;
      vec4 s = texelFetch(uSu, j, 0); int genre = int(s.b * 255. + .5); if (genre == 0 || s.r < .16) continue;
      vec2 pied = vec2(float(k), float(b)) + vec2(.5 + (alea(j, 241) - .5) * .44, .78 + .18 * alea(j, 242)) - g, o = vec2(-pied.x, pied.y);
      if (genre == 2) mont(o, .72 + .62 * s.a, j, c); else if (genre == 1) colline(o, .24 + .20 * s.a, j, c);
      else if (genre == 3 || genre == 4) { float h = .54 + .14 * alea(j, 243); if (alea(j, 244) < .6) { vec2 d = o + vec2(alea(j, 245) < .5 ? .36 : -.36, -.20); if (genre == 3) arbre(d, h * .92, j, c); else sapin(d, h * .95, j, c); } if (genre == 3) arbre(o, h, j, c); else sapin(o, h * 1.08, j, c); }
      else if (genre == 5) onde(o, c); else if (genre == 6) dune(o, j, c); else if (genre == 7) roseau(o, c); else if (genre == 8) volcan(o, j, c); else if (genre == 9) eclat(o, j, c);
    }
    col = mix(col, c, connu);
    // Là où l'encre s'arrête, le papier a bu.
    col *= 1. - .07 * smoothstep(.0, .5, connu) * smoothstep(1., .5, connu);
  }
  // Un cadre, tiré à la règle par quelqu'un de patient.
  vec2 k = min(p, uTaille - p) / C; float cadre = min(k.x, k.y); ENC = vec3(.26, .17, .10); encrer(col, .85 * trait(abs(cadre), .045)); encrer(col, .7 * trait(abs(cadre + .26), .018));
  col = mix(col, PAP * 1.05, .5 * use * step(0., cadre)); col *= .965 + .07 * fibre;

  // Le rouleau : ce qu'on n'a pas encore déroulé.
  if (uBord > 1.) {
    if (x < 24.) { float t = x / 24., r = sin(3.1416 * clamp(t * .94 + .03, 0., 1.)); col = vec3(.80, .725, .575) * (.40 + .68 * pow(r, .8)) * (1. + .10 * grain(vec2(x * .004, p.y), uO + 3, 295).x) + .10 * smoothstep(.16, .0, abs(t - .36)); col *= mix(.72, 1., smoothstep(.0, .07, t)); }
    else col *= mix(.58, 1., smoothstep(24., 58., x));
  }
  sortie = vec4(col, 1.);
}`;

/// Une rivière, sur le papier : là où l'on croit qu'elle passe.
const ENCRE_V = COMMUN + PLACER + SOL + FAUX + `
uniform sampler2D uSu; uniform vec2 uTaille; uniform int uO; layout(location=0) in vec2 aP; layout(location=1) in vec2 aN; layout(location=2) in float aD; out float vA; out float vAge;
void main() {
  // Un ruisseau que personne n'a remarqué n'a pas de largeur ; mais il reste à sa place, sinon le ruban traverserait la feuille.
  vec2 v = aP - vec2(uKm), f = v; for (int k = 0; k < (aD < 24. ? 2 : 6); k++) f += v - vrai(f);
  vec4 su = textureLod(uSu, clamp((vec2(uKm) + f) / uTaille, 0., 1.), 0.); vA = smoothstep(.14, .34, su.r) * step(24., aD); vAge = su.g;
  float C = exp2(-float(uO)), px = max(C * (.018 + .010 * log2(max(aD, 24.) / 24.)) / uPx, .55) * step(.001, vA); vec4 e = placer(vec2(uKm) + f); gl_Position = e + vec4(aN.x * px / uEcran.x, -aN.y * px / uEcran.y, 0., 0.) * 2.;
}`;
const ENCRE_F = COMMUN + `in float vA; in float vAge; out vec4 sortie; void main() { sortie = vec4(mix(vec3(.20, .27, .32), vec3(.50, .47, .40), smoothstep(.0, 1., vAge)), vA * mix(.92, .55, vAge)); }`;

// ---------- À la plume ----------

const ROUGE = "#8c2f1c", BRUN = "#3a2516", PEAU = "#dccaa0";
/// La couleur d'une encre vieille de `a` mois.
const encre = a => { const t = Math.sqrt(borner(a / 1200, 0, 1)); return `rgb(${[[40, 134], [27, 108], [18, 76]].map(([x, y]) => Math.round(entre(x, y, t))).join()})`; };
const Plumes = {
  /// Une forme fermée : du papier dedans, un trait autour.
  forme(points, dedans, trait_ = BRUN, l = 1.2) { const p = plume; p.beginPath(); points.forEach(([x, y], i) => i ? p.lineTo(x, y) : p.moveTo(x, y)); p.closePath(); if (dedans) { p.fillStyle = dedans; p.fill(); } p.strokeStyle = trait_; p.lineWidth = l; p.stroke(); },
  /// Un lieu : une maison, un clocher, ou des murs et des tours. `t` : sa largeur, en points d'écran.
  bourg(x, y, t, rang, e, roi) {
    const l = borner(t * .055, .7, 2.2), P = (a, b) => [x + a * t, y - b * t];
    const tour = (a, w, h, toit, rouge) => { this.forme([P(a - w / 2, 0), P(a - w / 2, h), P(a + w / 2, h), P(a + w / 2, 0)], PEAU, e, l); this.forme([P(a - w * .68, h), P(a, h + toit), P(a + w * .68, h)], rouge ? ROUGE : "#b98a5a", e, l); };
    plume.lineJoin = "round";
    if (rang === 1) tour(0, .62, .30, .34);
    else if (rang === 2) { tour(.26, .24, .58, .46, true); tour(-.14, .56, .30, .28); }
    else {
      if (rang > 3) { tour(-.24, .20, .80, .34); tour(.27, .20, .74, .32, true); } tour(0, .30, rang > 3 ? 1.02 : .84, .44, true); tour(-.50, .22, .56, .28, true); tour(.50, .22, .56, .28, true);
      const c = []; for (let k = 0; k <= 12; k++) { const a = -.62 + k * 1.24 / 12, h = k % 2 ? .30 : .38; c.push(P(a, h), P(a + 1.24 / 12, h)); } c.pop(); this.forme([P(-.62, 0), ...c, P(.62, 0)], PEAU, e, l);
      plume.beginPath(); plume.arc(...P(0, .10), t * .08, Math.PI, 0); plume.lineTo(...P(.08, 0)); plume.lineTo(...P(-.08, 0)); plume.closePath(); plume.fillStyle = e; plume.fill();
    }
    if (roi) { const h = rang > 3 ? 1.46 : rang > 2 ? 1.28 : 1.04, a = rang === 2 ? .26 : 0; plume.beginPath(); plume.moveTo(...P(a, h)); plume.lineTo(...P(a, h + .36)); plume.strokeStyle = e; plume.lineWidth = l; plume.stroke(); this.forme([P(a, h + .36), P(a + .34, h + .26), P(a, h + .16)], ROUGE, e, l * .8); }
  },
  rose(x, y, r) {
    const p = plume, br = (n, k, long, large) => { for (let i = 0; i < n; i++) { const a = (i + k) * 2 * Math.PI / n, c = Math.cos(a), s = Math.sin(a), pointe = [x + c * long, y + s * long]; for (const q of [-1, 1]) this.forme([[x, y], pointe, [x + Math.cos(a + q * Math.PI / n) * large, y + Math.sin(a + q * Math.PI / n) * large]], q > 0 ? BRUN : PEAU, BRUN, .8); } };
    p.strokeStyle = BRUN; for (const [k, l] of [[.74, 1.1], [.68, .6], [.30, .6]]) { p.beginPath(); p.arc(x, y, r * k, 0, 7); p.lineWidth = l; p.stroke(); }
    for (let i = 0; i < 72; i++) { const a = i * Math.PI / 36, k = i % 9 ? .71 : .66; p.beginPath(); p.moveTo(x + Math.cos(a) * r * k, y + Math.sin(a) * r * k); p.lineTo(x + Math.cos(a) * r * .74, y + Math.sin(a) * r * .74); p.lineWidth = .6; p.stroke(); }
    br(8, .5, r * .52, r * .13); br(4, 0, r * .92, r * .17);
    ecrire("N", x, y - r * 1.08, r * .26, { police: RECIT, coul: ROUGE, bord: "rgba(225,208,168,.7)", gras: 600 });
  },
  /// Trois petites vagues.
  vagues(x, y, t) { const p = plume; p.beginPath(); for (let k = 0; k < 3; k++) { p.moveTo(x + (k - 1.5) * t, y); p.quadraticCurveTo(x + (k - 1) * t - t * .25, y - t * .34, x + (k - .5) * t, y); } p.strokeStyle = BRUN; p.lineWidth = 1; p.globalAlpha = .75; p.stroke(); p.globalAlpha = 1; },
  /// Un serpent de mer : on ne voit que ce qui dépasse.
  serpent(x, y, t) {
    const p = plume, corps = "#a9b08a"; p.lineWidth = 1.2; p.strokeStyle = BRUN;
    for (const [a, r, k] of [[1.36, .20, .09], [.86, .30, .13], [.16, .40, .17]]) {
      p.beginPath(); p.arc(x + a * t, y, r * t, Math.PI, 0); p.arc(x + a * t, y, (r - k) * t, 0, Math.PI, true); p.closePath(); p.fillStyle = corps; p.fill(); p.stroke();
      p.beginPath(); for (let i = 1; i < 10; i++) { const q = Math.PI + i * Math.PI / 10; p.moveTo(x + a * t + Math.cos(q) * r * t, y + Math.sin(q) * r * t); p.lineTo(x + a * t + Math.cos(q + .07) * (r + .055) * t, y + Math.sin(q + .07) * (r + .055) * t); p.lineTo(x + a * t + Math.cos(q + .14) * r * t, y + Math.sin(q + .14) * r * t); } p.stroke();
    }
    // Le cou, puis la gueule.
    p.beginPath(); p.moveTo(x - .62 * t, y); p.bezierCurveTo(x - .78 * t, y - .38 * t, x - .40 * t, y - .60 * t, x - .56 * t, y - .86 * t); p.bezierCurveTo(x - .66 * t, y - 1.02 * t, x - .92 * t, y - 1.00 * t, x - 1.20 * t, y - .82 * t);
    p.lineTo(x - .98 * t, y - .80 * t); p.lineTo(x - 1.14 * t, y - .66 * t); p.bezierCurveTo(x - .92 * t, y - .68 * t, x - .80 * t, y - .66 * t, x - .76 * t, y - .60 * t); p.bezierCurveTo(x - .74 * t, y - .42 * t, x - 1.00 * t, y - .30 * t, x - .86 * t, y); p.closePath(); p.fillStyle = corps; p.fill(); p.stroke();
    p.beginPath(); p.arc(x - .76 * t, y - .87 * t, .035 * t, 0, 7); p.fillStyle = BRUN; p.fill(); p.beginPath(); p.moveTo(x - 1.02 * t, y - .76 * t); p.quadraticCurveTo(x - 1.24 * t, y - .74 * t, x - 1.38 * t, y - .62 * t); p.moveTo(x - 1.24 * t, y - .73 * t); p.lineTo(x - 1.40 * t, y - .75 * t); p.strokeStyle = ROUGE; p.stroke(); p.strokeStyle = BRUN;
    p.beginPath(); p.moveTo(x - .60 * t, y - .94 * t); p.lineTo(x - .44 * t, y - 1.12 * t); p.lineTo(x - .52 * t, y - .84 * t); p.lineTo(x - .34 * t, y - .90 * t); p.lineTo(x - .50 * t, y - .70 * t); p.stroke();
    for (const [a, b] of [[-.74, .05], [.16, .06], [.92, .05], [1.42, .04]]) this.vagues(x + a * t, y + b * t, .20 * t);
  },
  baleine(x, y, t) {
    const p = plume; p.strokeStyle = BRUN; p.lineWidth = 1.2; p.beginPath(); p.moveTo(x - .95 * t, y); p.bezierCurveTo(x - 1.02 * t, y - .62 * t, x - .22 * t, y - .72 * t, x + .42 * t, y - .20 * t); p.bezierCurveTo(x + .62 * t, y - .06 * t, x + .80 * t, y - .14 * t, x + .86 * t, y - .40 * t);
    p.bezierCurveTo(x + .70 * t, y - .50 * t, x + .66 * t, y - .62 * t, x + .72 * t, y - .74 * t); p.bezierCurveTo(x + .86 * t, y - .66 * t, x + .94 * t, y - .62 * t, x + .98 * t, y - .52 * t); p.bezierCurveTo(x + 1.06 * t, y - .60 * t, x + 1.20 * t, y - .60 * t, x + 1.30 * t, y - .62 * t); p.bezierCurveTo(x + 1.24 * t, y - .44 * t, x + 1.12 * t, y - .36 * t, x + 1.02 * t, y - .34 * t); p.bezierCurveTo(x + 1.00 * t, y - .10 * t, x + .84 * t, y + .04 * t, x + .60 * t, y); p.closePath(); p.fillStyle = "#9fa79c"; p.fill(); p.stroke();
    p.beginPath(); p.moveTo(x - .93 * t, y - .14 * t); p.quadraticCurveTo(x - .62 * t, y - .24 * t, x - .44 * t, y - .12 * t); for (let k = 0; k < 6; k++) { p.moveTo(x - (.90 - k * .08) * t, y - (.17 + .015 * k) * t); p.lineTo(x - (.89 - k * .08) * t, y - .09 * t); } p.stroke(); p.beginPath(); p.arc(x - .52 * t, y - .27 * t, .035 * t, 0, 7); p.fillStyle = BRUN; p.fill();
    p.beginPath(); for (const k of [-1, -.4, .4, 1]) { p.moveTo(x - .40 * t, y - .56 * t); p.bezierCurveTo(x - .40 * t, y - .90 * t, x - (.40 - k * .12) * t, y - 1.06 * t, x - (.40 - k * .30) * t, y - (.88 - Math.abs(k) * .10) * t); } p.stroke();
    for (const [a, b] of [[-.72, .06], [-.05, .08], [.62, .07]]) this.vagues(x + a * t, y + b * t, .20 * t);
  },
  nef(x, y, t) {
    const p = plume; p.strokeStyle = BRUN; p.lineWidth = 1.2;
    p.beginPath(); p.moveTo(x - .04 * t, y - .20 * t); p.lineTo(x - .02 * t, y - 1.28 * t); p.stroke();
    p.beginPath(); p.moveTo(x - .44 * t, y - 1.10 * t); p.quadraticCurveTo(x - .02 * t, y - 1.18 * t, x + .42 * t, y - 1.06 * t); p.bezierCurveTo(x + .62 * t, y - .84 * t, x + .58 * t, y - .56 * t, x + .44 * t, y - .42 * t); p.quadraticCurveTo(x + .04 * t, y - .56 * t, x - .42 * t, y - .40 * t); p.bezierCurveTo(x - .28 * t, y - .62 * t, x - .28 * t, y - .88 * t, x - .44 * t, y - 1.10 * t); p.closePath(); p.fillStyle = "#eadcb8"; p.fill(); p.stroke();
    p.beginPath(); p.moveTo(x + .10 * t, y - 1.12 * t); p.quadraticCurveTo(x + .26 * t, y - .80 * t, x + .10 * t, y - .50 * t); p.moveTo(x - .34 * t, y - .78 * t); p.quadraticCurveTo(x + .16 * t, y - .86 * t, x + .56 * t, y - .74 * t); p.strokeStyle = ROUGE; p.lineWidth = Math.max(t * .10, 1); p.stroke(); p.strokeStyle = BRUN; p.lineWidth = 1.2;
    p.beginPath(); p.moveTo(x - .70 * t, y - .34 * t); p.quadraticCurveTo(x - .64 * t, y + .02 * t, x - .36 * t, y + .06 * t); p.lineTo(x + .40 * t, y + .06 * t); p.quadraticCurveTo(x + .68 * t, y - .02 * t, x + .76 * t, y - .40 * t); p.quadraticCurveTo(x + .54 * t, y - .20 * t, x + .30 * t, y - .20 * t); p.lineTo(x - .34 * t, y - .20 * t); p.quadraticCurveTo(x - .54 * t, y - .20 * t, x - .70 * t, y - .34 * t); p.closePath(); p.fillStyle = "#a57b4e"; p.fill(); p.stroke();
    p.beginPath(); p.moveTo(x - .58 * t, y - .12 * t); p.lineTo(x + .60 * t, y - .12 * t); p.moveTo(x - .50 * t, y - .03 * t); p.lineTo(x + .52 * t, y - .03 * t); p.lineWidth = .7; p.stroke(); this.forme([[x - .02 * t, y - 1.28 * t], [x + .30 * t, y - 1.35 * t], [x - .02 * t, y - 1.42 * t]], ROUGE, BRUN, .9);
    for (const [a, b] of [[-.50, .14], [.06, .17], [.60, .13]]) this.vagues(x + a * t, y + b * t, .20 * t);
  },
  /// Un cartouche : un titre dans un ruban de papier.
  cartouche(x, y, l, h, titre, sous) {
    const p = plume, a = x - l / 2, b = y - h / 2; for (const [m, e] of [[0, 1.6], [h * .07, .7]]) { p.beginPath(); p.rect(a + m, b + m, l - 2 * m, h - 2 * m); if (!m) { p.fillStyle = "rgba(231,216,178,.86)"; p.fill(); } p.strokeStyle = BRUN; p.lineWidth = e; p.stroke(); }
    for (const [u, v] of [[a, b], [a + l, b], [a, b + h], [a + l, b + h]]) { p.beginPath(); p.arc(u, v, h * .10, 0, 7); p.fillStyle = PEAU; p.fill(); p.stroke(); p.beginPath(); p.arc(u, v, h * .035, 0, 7); p.fillStyle = ROUGE; p.fill(); }
    const tenir = (s, t, style = "") => { p.font = `${style} 400 ${t}px ${RECIT}`; return Math.min(t, t * (l * .86) / p.measureText(s).width); }, sans = { police: RECIT, bord: "rgba(0,0,0,0)" };
    ecrire(titre, x, y - h * .15, tenir(titre, h * .34), { ...sans, coul: ROUGE }); ecrire(sous, x, y + h * .20, tenir(sous, h * .21, "italic"), { ...sans, coul: BRUN, style: "italic" });
  },
};
