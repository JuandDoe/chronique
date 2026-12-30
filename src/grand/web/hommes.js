// Les soldats, dessinés d'un coup : de loin un point, de près des épaules, une tête, une arme, un cheval.
//
// Repères : `new Hommes(p)` prépare les programmes ; `verser(ou, v, n)` range `n` hommes de quatre nombres : x et y en mètres autour du lieu, l'angle vers lequel il regarde, et un `code()` (arme, état, drap, hasard) ; `dessiner(ou, n, …)` les pose. Un mort ne bouge plus : on ne verse les morts qu'une fois.

/// Ce que chacun est en train de faire.
const DEBOUT = 0, COUCHE = 1, FRAPPE = 2, COURT = 3, SANS_ARME = 4, NOYE = 5, TENTE = 6, CHARIOT = 7, BETE = 8, PISTE = 9, ENGIN = 10;
/// Pour un engin de siège, `arme` dit lequel : 0 un trébuchet, 1 un abri roulant, 2 six mètres de palissade, 3 une tour.
/// Pour une tente, `arme` dit sa forme : 0 en toile, 1 ronde et en feutre. Pour une bête : 0 un mouton, 1 un bœuf, 2 un cheval que personne ne monte. Une piste est de l'herbe foulée : `hasard` mètres de long, `drap` fois deux de large, ronde si `sait`.
const code = (arme, etat, drap, sait, hasard) => arme | (etat & 7) << 3 | drap << 6 | sait << 11 | hasard << 12 | (etat >> 3) << 20;

const HOMMES_V = COMMUN + PLACER_ICI + `
layout(location=0) in vec2 aC; layout(location=1) in vec4 aP;
uniform int uPasse; uniform float uGros, uClair; uniform vec3 uDraps[32];
out vec2 vM; flat out ivec4 vQ; flat out float vH, vP; flat out vec3 vD;
void main() {
  int c = int(aP.w); vQ = ivec4(c & 7, (c >> 3) & 7 | (c >> 17) & 8, (c >> 11) & 1, (c >> 6) & 31); vH = float((c >> 12) & 255) / 255.; vD = uDraps[vQ.w];
  vec2 av = vec2(cos(aP.z), sin(aP.z)), co = vec2(-av.y, av.x), demi, mil = vec2(0.); int arme = vQ.x, etat = vQ.y; bool couche = etat == 1 || etat == 5, tente = etat == 6, engin = etat == 10, char = etat == 7, bete = etat == 8, gros = bete && arme > 0; vP = 1.;
  gl_Position = vec4(9.);
  if (etat == 9) {
    float k = uPx * 1000.; if (uPasse != (k < .30 ? 0 : 3)) return;
    vP = float((c >> 12) & 255); demi = vec2(vP * .5, max(float(vQ.w) + 1., k * 1.7)); vH = demi.y; vM = aC * demi; gl_Position = poser((aP.xy + av * vM.x + co * vM.y) * .001); return;
  }
  // De loin, une colonne garde son grain : on en saute, plutôt que de tout fondre en un trait gris.
  if (uClair > 0. && uPx * 1000. > .8 && fract(vH * 13.7 + aP.x * .37) > .9 / (uPx * 1000.)) return;
  if (uPasse == 0) { // l'ombre d'un homme, ou le sang sous un mort
    if (etat == 5) return; if (engin) { demi = arme == 0 ? vec2(8.5, 4.2) : arme == 1 ? vec2(1.1, 2.2) : arme == 2 ? vec2(1.3, 3.2) : vec2(6., 6.); mil = vec2(arme == 3 ? 1.5 : .5, 0.); } else if (bete) { demi = gros ? vec2(1.4, .7) : vec2(.75, .5); mil = vec2(0.); } else if (tente || char) { demi = tente ? vec2(arme == 1 ? 3.6 : 2.5, arme == 1 ? 3.6 : 2.1) : vec2(1.9, 1.1); mil = vec2(0.); } else { demi = couche ? vec2(1.15, .95) : arme == 6 ? vec2(1.5, .75) : vec2(.46, .5); mil = couche ? vec2(.1, 0.) : vec2(0.); }
  } else if (uPasse == 1) { // le cheval
    if (!(arme == 6 || char || bete && arme == 2) || etat == 4 || etat == 5 || couche && vH > .4 || tente) return; demi = vec2(1.75, .8); mil = couche ? vec2(-.15, 1.1) : char ? vec2(3.1, 0.) : vec2(.25, 0.);
  } else if (uPasse == 2) { // l'arme
    if (etat >= 4 || etat == 3 && vH > .35 || couche && vH > .7) return;
    float l = arme == 0 ? 1.9 : arme == 1 ? 2.5 : arme == 2 ? 4.8 : arme == 3 ? 1. : arme == 6 ? 3.1 : arme == 7 ? 1.5 : 1.3;
    // Avant le choc on la porte droite : vue d'en haut, une pique n'est qu'un point.
    if (etat != 2 && !couche && arme != 4 && arme != 5) l *= .34;
    demi = arme == 4 || arme == 5 ? vec2(.55, .75) : vec2(l * .5, .17); mil = arme == 4 || arme == 5 ? vec2(.32, 0.) : couche ? vec2(.3, .8) : vec2(l * .5 - (arme == 3 ? 0. : l * .22), .33);
  } else demi = engin ? (arme == 0 ? vec2(8., 3.) : arme == 1 ? vec2(.7, 1.7) : arme == 2 ? vec2(.6, 3.1) : vec2(4.6, 3.4)) : tente ? (arme == 1 ? vec2(3., 3.) : vec2(2., 1.65)) : bete ? (gros ? vec2(1.35, .55) : vec2(.72, .42)) : char ? vec2(1.5, .95) : couche ? vec2(1.02, .5) : vec2(.34, .42);
  float m = uPx * 1000.;
  // De mi-hauteur, on force un peu le trait ; trop petit pour être vu, il garde un point d'écran, et pâlit.
  float fort = 1. + .55 * smoothstep(.07, .26, m); if (m > .30) fort = 1.; if (uPasse == 3 && bete && arme == 2 && m < .30) return; if (uPasse == 3 && engin) { float g = max(uGros * m * .5, .5); demi = max(demi, vec2(g)); vP = min(1., 1.4 / g); } else if (uPasse == 3 && (tente || char)) { float g = max(uGros * m, 1.2); demi = max(demi, vec2(g)); vP = min(1., 1.9 / g); } else if (uPasse == 3 && !couche) { float g = max(uGros * m, .34); demi = m > .30 && arme == 6 && !bete ? max(vec2(1.25, .5), vec2(g)) : max(demi, vec2(g)); vP = max(uClair * .9, min(1., .40 / g * 1.25)); } else if (uPasse == 3) { float g = max(uGros * m * .8, .5); demi = max(demi, vec2(g)); vP = min(1., .6 / g); }
  demi += m * .8; vM = mil + aC * demi;
  gl_Position = poser((aP.xy + (av * vM.x + co * vM.y) * fort) * .001);
}`;
const HOMMES_F = COMMUN + `
uniform int uPasse; uniform float uGros, uNuit, uT; uniform vec4 uTrempe;
in vec2 vM; flat in ivec4 vQ; flat in float vH, vP; flat in vec3 vD; out vec4 sortie;
float m;
float rond(vec2 p, vec2 c, vec2 r) { vec2 q = (p - c) / r; float d = length(q); return clamp((1. - d) * min(r.x, r.y) / m + .5, 0., 1.); }
float trait(vec2 p, vec2 a, vec2 b, float r) { vec2 u = b - a, v = p - a; float k = clamp(dot(v, u) / dot(u, u), 0., 1.); return clamp((r - length(v - u * k)) / m + .5, 0., 1.); }
float de(float k) { return fract(sin(vH * 91.7 + k * 37.3) * 4375.5); }
void mettre(inout vec4 s, vec3 c, float a) { s = vec4(mix(s.rgb, c, a), a + s.a * (1. - a)); }
void main() {
  m = uPx * 1000.; vec2 p = vM; vec4 s = vec4(0.); int arme = vQ.x, etat = vQ.y; bool sait = vQ.z == 1, couche = etat == 1 || etat == 5;
  vec3 bois = vec3(.40, .29, .19), fer = vec3(.74, .77, .80), peau = mix(vec3(.82, .63, .48), vec3(.70, .50, .37), de(1.));
  if (etat == 9) { float bord = vQ.z == 1 ? 1. - length(p / vec2(vP * .5, vH)) : 1. - abs(p.y) / vH; sortie = vec4(.31, .24, .16, .66 * smoothstep(0., .6, bord)); return; }
  if (etat == 10) {
    // Tout est en bois neuf, coupé la semaine d'avant dans le premier bois venu.
    vec3 neuf = mix(vec3(.62, .47, .29), vec3(.50, .37, .23), de(2.)); float o = uPasse == 0 ? 1. : 0.;
    if (arme == 0) {
      // La verge attend couchée vers l'arrière, une huche pleine de terre à l'autre bout. On lâche : elle passe par-dessus et la pierre part. Le reste du temps, on la ramène à la corde.
      float T = 9. + 5. * de(8.), x = mod(uT + vH * 40., T), a = x < .5 ? mix(.3, 2.3, smoothstep(0., .5, x)) : x < 2. ? mix(2.3, 1.75, smoothstep(.5, 2., x)) : mix(1.75, .3, smoothstep(2.6, T - 1.4, x));
      vec2 b = vec2(-cos(a) * 7., 0.), h = vec2(cos(a) * 1.7, 0.), l = o * sin(a) * vec2(1.6), q = p - o * vec2(.5);
      if (o < .5) { mettre(s, neuf * .8, trait(q, vec2(-3.2, 1.5), vec2(3.2, 1.5), .17)); mettre(s, neuf * .8, trait(q, vec2(-3.2, -1.5), vec2(3.2, -1.5), .17)); for (int k = -1; k < 2; k++) mettre(s, neuf * .72, trait(q, vec2(float(k) * 2.8, -2.2), vec2(float(k) * 2.8, 2.2), .15)); mettre(s, neuf * 1.05, trait(q, vec2(-2., 1.5), vec2(0., .75), .15)); mettre(s, neuf * 1.05, trait(q, vec2(2., 1.5), vec2(0., .75), .15)); mettre(s, neuf * .95, trait(q, vec2(-2., -1.5), vec2(0., -.75), .15)); mettre(s, neuf * .95, trait(q, vec2(2., -1.5), vec2(0., -.75), .15)); }
      else mettre(s, vec3(.05, .05, .04), .5 * max(trait(q, vec2(-3.2, 1.5), vec2(3.2, 1.5), .4), max(trait(q, vec2(-3.2, -1.5), vec2(3.2, -1.5), .4), trait(q, vec2(0., -1.6), vec2(0., 1.6), .5))));
      vec3 c = o > .5 ? vec3(.05, .05, .04) : neuf * 1.18; mettre(s, c, trait(p - l, h, b, .16 + .10 * sin(a)) * (1. - .55 * o));
      if (o < .5) { mettre(s, neuf * .9, trait(p, vec2(0., -.95), vec2(0., .95), .14)); vec2 r = abs(p - h) - vec2(.62, .72); mettre(s, mix(vec3(.34, .27, .20), neuf * .7, step(-.14, max(r.x, r.y))), clamp(-max(r.x, r.y) / m + .5, 0., 1.)); }
    } else if (arme == 1) { vec2 r = abs(p - o * vec2(.35)) - vec2(.22, 1.5); float a = clamp(-max(r.x, r.y) / m + .5, 0., 1.); mettre(s, o > .5 ? vec3(.05, .05, .04) : neuf * (.86 + .2 * step(.5, fract(p.y * 1.7))), a * (1. - .5 * o)); }
    else if (arme == 2) { float k = p.y * 2.2, d = length(vec2(p.x - o * .55, (fract(k) - .5) / 2.2 - o * .1)); mettre(s, o > .5 ? vec3(.05, .05, .04) : neuf * (.8 + .4 * de(9. + floor(k))), m > .16 ? clamp((.34 - abs(p.x - o * .6)) / m + .5, 0., 1.) * (o > .5 ? .4 : .85) : clamp((.23 - d) / m + .5, 0., 1.) * (1. - .5 * o)); }
    else { vec2 r = abs(p - o * vec2(2.2)) - vec2(2.3); float a = clamp(-max(r.x, r.y) / m + .5, 0., 1.), k = max(abs(p.x), abs(p.y)); if (o > .5) mettre(s, vec3(.05, .05, .04), a * .5); else { mettre(s, neuf * .75, trait(p, vec2(2.2, .8), vec2(4.3, .8), .6)); mettre(s, neuf * .75, trait(p, vec2(2.2, -.8), vec2(4.3, -.8), .6)); mettre(s, neuf * (.82 + .16 * step(.5, fract(p.y * 1.4))) * (1. - .3 * smoothstep(2.0, 2.3, k)), a); mettre(s, vec3(.12, .09, .07), clamp((.55 - max(abs(p.x + .9), abs(p.y))) / m + .5, 0., 1.)); mettre(s, vD, trait(p, vec2(-2.1, 2.1), vec2(-3.1, 2.6), .28)); } }
    s.a *= vP; sortie = s; return;
  }
  if (uPasse == 0) {
    if (etat == 8) { float d = length(p / (arme > 0 ? vec2(1.2, .55) : vec2(.62, .40))); sortie = vec4(.05, .05, .04, .42 * smoothstep(1.1, .5, d)); return; }
    if (etat == 6 && arme == 1) { sortie = vec4(.05, .05, .04, .5 * smoothstep(3.5, 2.5, length(p + vec2(-.3)))); return; }
    if (etat >= 6) { vec2 q = abs(p) - (etat == 6 ? vec2(1.7, 1.35) : vec2(1.2, .7)); float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.); sortie = vec4(.05, .05, .04, .45 * smoothstep(.7, -.2, d)); return; }
    if (couche) { float r = length(p / vec2(1.1, .9)), a = atan(p.y, p.x), b = .52 + .20 * sin(a * 3. + vH * 40.) + .12 * sin(a * 7. + vH * 90.); sortie = vec4(.24, .045, .035, .62 * smoothstep(b + .12, b - .18, r) * step(m, .4)); return; }
    vec2 q = p - vec2(.0); float d = arme == 6 && etat != 4 ? length(q / vec2(1.4, .62)) : length(q / vec2(.40, .46)); sortie = vec4(.05, .05, .04, .42 * smoothstep(1., .55, d)); return;
  }
  if (uPasse == 1) {
    p -= couche ? vec2(-.4, 1.1) : etat == 7 ? vec2(2.85, 0.) : vec2(0.);
    vec3 robe = vH < .3 ? vec3(.36, .22, .14) : vH < .55 ? vec3(.24, .17, .13) : vH < .75 ? vec3(.52, .34, .20) : vH < .9 ? vec3(.60, .58, .54) : vec3(.13, .12, .12);
    float k = 1. + .22 * dot(normalize(p + 1e-4), vec2(-.6, -.6));
    for (int i = 0; i < 4; i++) { vec2 c = vec2(i < 2 ? .55 : -.75, (i % 2 == 0 ? .24 : -.24)); if (couche) mettre(s, robe * .7, trait(p, c * vec2(1., .5), c + vec2(.1, .75), .07)); }
    mettre(s, robe * .82, trait(p, vec2(-1.0, 0.), vec2(-1.5, .10 * sin(vH * 9.)), .09));
    // La croupe, le ventre, les épaules, puis l'encolure et la tête.
    mettre(s, robe * k, trait(p, vec2(-.70, 0.), vec2(.35, 0.), .29)); mettre(s, robe * k * 1.03, rond(p, vec2(-.68, 0.), vec2(.40, .35))); mettre(s, robe * k * 1.05, rond(p, vec2(.38, 0.), vec2(.36, .31)));
    mettre(s, robe * .9, trait(p, vec2(.55, 0.), vec2(1.15, couche ? .25 : 0.), .155)); mettre(s, robe * 1.16, trait(p, vec2(1.2, couche ? .28 : 0.), vec2(1.62, couche ? .4 : .02), .115)); mettre(s, robe * .5, trait(p, vec2(.35, 0.), vec2(1.15, couche ? .22 : 0.), .035));
    if (etat != 8) mettre(s, vD * .82, rond(p, vec2(-.22, 0.), vec2(.36, .37)) * .95);
    sortie = s; return;
  }
  if (uPasse == 2) {
    if (arme == 4) { float d = length(p - vec2(-.10, 0.)); float a = clamp((.045 - abs(d - .66)) / m + .5, 0., 1.) * step(.05, p.x); mettre(s, bois * 1.1, a); mettre(s, vec3(.85), trait(p, vec2(.12, .60), vec2(.12, -.60), .012) * .6); }
    else if (arme == 5) { mettre(s, bois, trait(p, vec2(-.1, 0.), vec2(.75, 0.), .05)); mettre(s, fer * .7, trait(p, vec2(.62, .42), vec2(.62, -.42), .04)); }
    else {
      float l = arme == 0 ? 1.9 : arme == 1 ? 2.5 : arme == 2 ? 4.8 : arme == 3 ? 1. : arme == 6 ? 3.1 : 1.5; if (etat != 2 && !couche) l *= .34; float d = arme == 3 ? 0. : -l * .22, y = couche ? .8 : .33; float x = couche ? .3 - l * .5 : d;
      if (arme == 3) { mettre(s, fer, trait(p, vec2(x + .1, y), vec2(x + l, y), .032)); mettre(s, bois * .8, trait(p, vec2(x + .12, y - .11), vec2(x + .12, y + .11), .03)); }
      else { mettre(s, arme == 7 ? fer * .5 : bois, trait(p, vec2(x, y), vec2(x + l, y), arme == 7 ? .05 : .030)); if (arme == 0) { mettre(s, fer * .7, trait(p, vec2(x + l - .28, y + .1), vec2(x + l, y + .1), .02)); mettre(s, fer * .7, trait(p, vec2(x + l - .28, y - .1), vec2(x + l, y - .1), .02)); } else if (arme != 7) mettre(s, fer, trait(p, vec2(x + l - .22, y), vec2(x + l, y), .055)); }
    }
    // De loin, une forêt de lances n'est qu'un frémissement.
    s.a *= smoothstep(.16, .06, m); sortie = s; return;
  }
  vec3 drap = vD * (.86 + .28 * de(2.));
  if (etat == 8) {
    vec3 laine = arme == 0 ? mix(vec3(.80, .77, .70), vec3(.30, .26, .23), step(.88, de(3.))) : de(3.) < .5 ? vec3(.50, .30, .18) : de(3.) < .8 ? vec3(.30, .21, .16) : vec3(.72, .64, .54);
    if (m > .30) { float r = max(uGros * m, .34); sortie = vec4(laine * .95, clamp((r - length(p)) / m + .5, 0., 1.) * vP); return; }
    float jour = 1. - .30 * dot(p, vec2(.6));
    if (arme == 0) { mettre(s, laine * jour * (.93 + .10 * sin(p.x * 31. + vH * 50.) * sin(p.y * 37.) * step(m, .05)), rond(p, vec2(-.08, 0.), vec2(.50, .30))); mettre(s, vec3(.20, .16, .14), rond(p, vec2(.50, .06 * sin(vH * 30.)), vec2(.15, .10))); }
    else { mettre(s, laine * jour, rond(p, vec2(-.15, 0.), vec2(.95, .40))); mettre(s, mix(laine, vec3(.86, .80, .72), .8), rond(p, vec2(-.3 + .3 * de(5.), .12), vec2(.30, .16)) * step(.55, de(6.))); mettre(s, laine * .85, rond(p, vec2(.95, .05 * sin(vH * 30.)), vec2(.30, .17))); mettre(s, vec3(.84, .80, .70), trait(p, vec2(1.0, -.32), vec2(1.0, .32), .035)); }
    sortie = s; return;
  }
  if (etat >= 6 && m > .55) { float r = max(uGros * m, 1.2); sortie = vec4(etat == 6 ? mix(vec3(.82, .77, .64), vD, .18) : vec3(.52, .42, .30), clamp((r - length(p)) / m + .5, 0., 1.) * vP); return; }
  if (etat == 6 && arme == 1) { // Du feutre sur des perches, un trou pour la fumée, et des cordes autour.
    float r = length(p), b = 2.55 * (.85 + .2 * de(3.)), a = clamp((b - r) / m + .5, 0., 1.), t = atan(p.y, p.x); vec3 c = mix(mix(vec3(.80, .76, .68), vec3(.62, .55, .46), de(4.)), vD, .10) * (1.02 - .22 * dot(p, vec2(.7)) / b) * (1. - .10 * step(.92, abs(sin(t * 8.)))) * (1. - .22 * smoothstep(.06, .0, abs(r - b * .62)));
    c = mix(c, vec3(.10, .08, .07), clamp((.34 - r) / m + .5, 0., 1.)); c = mix(c, vD * .8, clamp((.42 - abs(p.y)) / m + .5, 0., 1.) * step(b * .74, p.x)); sortie = vec4(c, a); return;
  }
  if (etat == 6) { // Deux pans de toile, un piquet, et le noir de l'entrée.
    vec2 b = vec2(1.75, 1.35) * (.85 + .25 * de(3.)); float a = clamp(min(b.x - abs(p.x), b.y - abs(p.y)) / m + .5, 0., 1.); vec3 c = mix(vec3(.84, .79, .66), vD, .14 + .18 * step(.8, de(4.))) * (p.y > 0. ? .80 : 1.04) * (1. - .16 * smoothstep(.12, .0, abs(p.y)));
    c = mix(c, vec3(.13, .10, .08), smoothstep(m, -m, abs(p.y) - (p.x - b.x + .75) * .45) * step(b.x - .75, p.x)); sortie = vec4(c, a); return;
  }
  if (etat == 7) {
    mettre(s, vec3(.20, .15, .11), trait(p, vec2(.55, .78), vec2(-.25, .78), .09)); mettre(s, vec3(.20, .15, .11), trait(p, vec2(.55, -.78), vec2(-.25, -.78), .09)); mettre(s, bois, trait(p, vec2(1.1, .2), vec2(1.5, .2), .04)); mettre(s, bois, trait(p, vec2(1.1, -.2), vec2(1.5, -.2), .04));
    vec2 q = abs(p) - vec2(1.05, .55); float d = length(max(q, 0.)) + min(max(q.x, q.y), 0.) - .08; mettre(s, mix(vec3(.72, .66, .52), vec3(.42, .32, .22), step(.6, de(3.))) * (1. - .25 * abs(p.y)), clamp(-d / m + .5, 0., 1.)); sortie = s; return;
  }
  if (m > .30) {
    // Un point : sa couleur, un peu de tête, et l'ombre de tous les autres.
    float r = max(uGros * m, .34), a = clamp((r - length(p)) / m + .5, 0., 1.); if (arme == 6 && !couche) { vec2 z = max(vec2(1.25, .5), vec2(r)); a = clamp((1. - length(p / z)) * z.y / m + .5, 0., 1.); if (length(p) > r * 1.05) drap = mix(vec3(.44, .32, .21), vec3(.74, .63, .48), vH); } vec3 c = couche ? mix(drap * .42, vec3(.22, .08, .07), .45) : mix(drap, peau, .12); if (etat == 5) c = vec3(.10, .16, .20); sortie = vec4(c, a * vP * (couche ? .85 : 1.)); return;
  }
  if (etat == 5) { mettre(s, drap * .5 + vec3(.02, .06, .08), rond(p, vec2(0.), vec2(.40, .22)) * .7); sortie = s; return; }
  if (couche) {
    vec3 c = drap * .72, jambe = mix(vec3(.30, .25, .20), drap, .25) * .8; float g = de(3.) * .3, h = de(4.) - .5;
    mettre(s, jambe, trait(p, vec2(-.10, .09), vec2(-.92, .12 + g), .085)); mettre(s, jambe, trait(p, vec2(-.10, -.09), vec2(-.88, -.10 - h * .3), .085));
    mettre(s, c * .9, trait(p, vec2(.36, .20), vec2(.10 + h * .7, .44), .06)); mettre(s, c * .9, trait(p, vec2(.36, -.20), vec2(.62 + h * .4, -.42), .06));
    mettre(s, c, rond(p, vec2(.16, 0.), vec2(.40, .23))); mettre(s, sait ? fer * .62 : mix(vec3(.24, .16, .10), vec3(.62, .48, .28), de(5.)), rond(p, vec2(.70, h * .12), vec2(.145)));
    sortie = s; return;
  }
  float jour = 1. - .28 * dot(p, vec2(.6)); vec3 cuir = mix(vec3(.25, .17, .11), vec3(.58, .44, .26), de(5.));
  if (etat == 2) { mettre(s, drap * .85, trait(p, vec2(.0, .24), vec2(.34, .30), .075)); mettre(s, drap * .85, trait(p, vec2(.0, -.24), vec2(.24, -.12), .075)); }
  mettre(s, (sait ? mix(drap, fer * .75, .35) : drap) * jour, rond(p, vec2(0.), vec2(.20, .335)));
  // Un bouclier, pour ceux qui savent.
  if (sait && etat != 4 && (arme == 1 || arme == 3)) mettre(s, vD * 1.1, rond(p, vec2(.20, -.24), vec2(.09, .27)));
  mettre(s, sait || arme == 6 ? fer * (.8 + .3 * dot(p, vec2(-1.))) : arme == 0 || de(6.) > .5 ? cuir : fer * .55, rond(p, vec2(.03, 0.), vec2(.135)));
  sortie = s;
}`;

// Ce qu'une journée fait à un pré : l'herbe d'abord, puis plus rien.
const BOUE_V = COMMUN + PLACER_ICI + `uniform vec2 uAxe; uniform float uCote; layout(location=0) in vec2 aC; out vec2 vU, vF;
void main() { vec2 l = aC * uCote; vec2 k = (vec2(-uAxe.y, uAxe.x) * l.x + uAxe * l.y) * .001; vU = aC * .5 + .5; vF = k; gl_Position = poser(k); }`;
const BOUE_F = COMMUN + SOL + `uniform sampler2D uBoue; uniform float uMinute; uniform vec2 uPre; in vec2 vU, vF; out vec4 sortie;
void main() {
  vec4 b = texture(uBoue, vU); if (b.g < .004) { sortie = vec4(0.); return; }
  vec2 f = uPre - vec2(uKm) + vF; float g = grain(f, 5, 121).x * .5 + grain(f, 7, 122).x * .35 + (uPx < .0012 ? grain(f, 10, 123).x * .4 : 0.) + (uPx < .00016 ? grain(f, 13, 124).x * .35 : 0.);
  float t = smoothstep(b.r * 255. - 3., b.r * 255. + 14., uMinute), a = clamp(b.g * 1.5 + g * .30 * smoothstep(0., .2, b.g), 0., 1.) * t;
  vec3 c = mix(vec3(.40, .33, .22), vec3(.27, .21, .155), clamp(b.g + g * .5, 0., 1.)); c = mix(c, vec3(.25, .085, .065), clamp(b.b * 1.3 * smoothstep(b.r * 255., b.r * 255. + 40., uMinute) + g * .10, 0., .62) * step(.01, b.b));
  sortie = vec4(c * (1. + .22 * g), a * .82);
}`;

class Hommes {
  constructor(p) {
    const g = this.g = p.g; this.p = p; this.prog = p.programme(HOMMES_V, HOMMES_F); this.boue = p.programme(BOUE_V, BOUE_F);
    this.carre = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, this.carre); g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), g.STATIC_DRAW);
    this.lots = {}; for (const k of ["vifs", "morts", "marche"]) this.lots[k] = this.lot();
    this.pre = g.createVertexArray(); g.bindVertexArray(this.pre); g.bindBuffer(g.ARRAY_BUFFER, this.carre); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0); g.bindVertexArray(null);
  }
  lot() {
    const g = this.g, vao = g.createVertexArray(), b = g.createBuffer(); g.bindVertexArray(vao);
    g.bindBuffer(g.ARRAY_BUFFER, this.carre); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
    g.bindBuffer(g.ARRAY_BUFFER, b); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 4, g.FLOAT, false, 16, 0); g.vertexAttribDivisor(1, 1); g.bindVertexArray(null);
    return { vao, b };
  }
  oublier(ou) { const { vao, b } = this.lots[ou]; this.g.deleteVertexArray(vao); this.g.deleteBuffer(b); delete this.lots[ou]; }
  verser(ou, v, n) { const g = this.g; g.bindBuffer(g.ARRAY_BUFFER, this.lots[ou].b); g.bufferData(g.ARRAY_BUFFER, v.subarray(0, n * 4), ou === "vifs" || ou === "marche" ? g.STREAM_DRAW : g.STATIC_DRAW); }
  /// Une image de la boue : le moment où l'herbe a cédé, combien, et le sang.
  salir(v, cote) { const g = this.g; this.tBoue = this.p.texture(cote, cote, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, v, true); }
  regler(u, vue, px, lieu) { const g = this.g; g.uniform2f(u.uEcran, this.p.toile.width, this.p.toile.height); g.uniform1f(u.uPx, px); g.uniform2f(u.uLieu, lieu[0] - vue.x, lieu[1] - vue.y); if (u.uKm) g.uniform2i(u.uKm, Math.floor(vue.x), Math.floor(vue.y)); }
  peindreLeSol(vue, px, lieu, axe, cote, minute) {
    if (!this.tBoue) return; const g = this.g, u = this.boue.u; g.useProgram(this.boue.p); this.regler(u, vue, px, lieu);
    g.uniform2f(u.uAxe, axe[0], axe[1]); g.uniform1f(u.uCote, cote); g.uniform1f(u.uMinute, minute); g.uniform2f(u.uPre, lieu[0], lieu[1]);
    g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tBoue); g.uniform1i(u.uBoue, 0); g.bindVertexArray(this.pre); g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
  }
  /// `draps` : jusqu'à trente-deux couleurs. `gros` : le rayon du plus petit point, en points d'écran. `clair` : 1 si l'on peut en sauter, de loin.
  dessiner(ou, n, vue, px, lieu, draps, gros, clair = 0) {
    if (!n) return; const g = this.g, u = this.prog.u, m = px * 1000; g.useProgram(this.prog.p); this.regler(u, vue, px, lieu); g.uniform3fv(u["uDraps[0]"], draps); g.uniform1f(u.uGros, gros); g.uniform1f(u.uClair, clair); if (u.uT) g.uniform1f(u.uT, Machines.temps());
    g.bindVertexArray(this.lots[ou].vao);
    for (const passe of m < .30 ? [0, 1, 2, 3] : [3]) { g.uniform1i(u.uPasse, passe); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n); }
    g.bindVertexArray(null);
  }
}
