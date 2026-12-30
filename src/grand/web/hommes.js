// Les soldats, dessinés d'un coup : de loin un point, de près des épaules, une tête, une arme, un cheval.
//
// Repères : `new Hommes(p)` prépare les programmes ; `verser(ou, v, n)` range `n` hommes de quatre nombres : x et y en mètres autour du lieu, l'angle vers lequel il regarde, et un `code()` (arme, état, drap, hasard) ; `dessiner(ou, n, …)` les pose. Un mort ne bouge plus : on ne verse les morts qu'une fois.

/// Ce que chacun est en train de faire.
const DEBOUT = 0, COUCHE = 1, FRAPPE = 2, COURT = 3, SANS_ARME = 4, NOYE = 5;
const code = (arme, etat, drap, sait, hasard) => arme | etat << 3 | drap << 6 | sait << 11 | hasard << 12;

const HOMMES_V = COMMUN + PLACER_ICI + `
layout(location=0) in vec2 aC; layout(location=1) in vec4 aP;
uniform int uPasse; uniform float uGros; uniform vec3 uDraps[32];
out vec2 vM; flat out ivec4 vQ; flat out float vH, vP; flat out vec3 vD;
void main() {
  int c = int(aP.w); vQ = ivec4(c & 7, (c >> 3) & 7, (c >> 11) & 1, (c >> 6) & 31); vH = float((c >> 12) & 255) / 255.; vD = uDraps[vQ.w];
  vec2 av = vec2(cos(aP.z), sin(aP.z)), co = vec2(-av.y, av.x), demi, mil = vec2(0.); int arme = vQ.x, etat = vQ.y; bool couche = etat == 1 || etat == 5; vP = 1.;
  gl_Position = vec4(9.);
  if (uPasse == 0) { // l'ombre d'un homme, ou le sang sous un mort
    if (etat == 5) return; demi = couche ? vec2(1.15, .95) : arme == 6 ? vec2(1.5, .75) : vec2(.46, .5); mil = couche ? vec2(.1, 0.) : vec2(0.);
  } else if (uPasse == 1) { // le cheval
    if (arme != 6 || etat == 4 || etat == 5 || couche && vH > .4) return; demi = vec2(1.75, .8); if (couche) mil = vec2(-.4, 1.1); else mil = vec2(.25, 0.);
  } else if (uPasse == 2) { // l'arme
    if (etat >= 4 || etat == 3 && vH > .35 || couche && vH > .7) return;
    float l = arme == 0 ? 1.9 : arme == 1 ? 2.5 : arme == 2 ? 4.8 : arme == 3 ? 1. : arme == 6 ? 3.1 : arme == 7 ? 1.5 : 1.3;
    // Avant le choc on la porte droite : vue d'en haut, une pique n'est qu'un point.
    if (etat != 2 && !couche && arme != 4 && arme != 5) l *= .34;
    demi = arme == 4 || arme == 5 ? vec2(.55, .75) : vec2(l * .5, .17); mil = arme == 4 || arme == 5 ? vec2(.32, 0.) : couche ? vec2(.3, .8) : vec2(l * .5 - (arme == 3 ? 0. : l * .22), .33);
  } else demi = couche ? vec2(1.02, .5) : vec2(.34, .42);
  float m = uPx * 1000.;
  // De mi-hauteur, on force un peu le trait ; trop petit pour être vu, il garde un point d'écran, et pâlit.
  float fort = 1. + .55 * smoothstep(.07, .26, m); if (m > .30) fort = 1.; if (uPasse == 3 && !couche) { float g = max(uGros * m, .34); demi = max(demi, vec2(g)); vP = min(1., .40 / g * 1.25); } else if (uPasse == 3) { float g = max(uGros * m * .8, .5); demi = max(demi, vec2(g)); vP = min(1., .6 / g); }
  demi += m * .8; vM = mil + aC * demi;
  gl_Position = poser((aP.xy + (av * vM.x + co * vM.y) * fort) * .001);
}`;
const HOMMES_F = COMMUN + `
uniform int uPasse; uniform float uGros, uNuit; uniform vec4 uTrempe;
in vec2 vM; flat in ivec4 vQ; flat in float vH, vP; flat in vec3 vD; out vec4 sortie;
float m;
float rond(vec2 p, vec2 c, vec2 r) { vec2 q = (p - c) / r; float d = length(q); return clamp((1. - d) * min(r.x, r.y) / m + .5, 0., 1.); }
float trait(vec2 p, vec2 a, vec2 b, float r) { vec2 u = b - a, v = p - a; float k = clamp(dot(v, u) / dot(u, u), 0., 1.); return clamp((r - length(v - u * k)) / m + .5, 0., 1.); }
float de(float k) { return fract(sin(vH * 91.7 + k * 37.3) * 4375.5); }
void mettre(inout vec4 s, vec3 c, float a) { s = vec4(mix(s.rgb, c, a), a + s.a * (1. - a)); }
void main() {
  m = uPx * 1000.; vec2 p = vM; vec4 s = vec4(0.); int arme = vQ.x, etat = vQ.y; bool sait = vQ.z == 1, couche = etat == 1 || etat == 5;
  vec3 bois = vec3(.40, .29, .19), fer = vec3(.74, .77, .80), peau = mix(vec3(.82, .63, .48), vec3(.70, .50, .37), de(1.));
  if (uPasse == 0) {
    if (couche) { float r = length(p / vec2(1.1, .9)), a = atan(p.y, p.x), b = .52 + .20 * sin(a * 3. + vH * 40.) + .12 * sin(a * 7. + vH * 90.); sortie = vec4(.24, .045, .035, .62 * smoothstep(b + .12, b - .18, r) * step(m, .4)); return; }
    vec2 q = p - vec2(.0); float d = arme == 6 && etat != 4 ? length(q / vec2(1.4, .62)) : length(q / vec2(.40, .46)); sortie = vec4(.05, .05, .04, .42 * smoothstep(1., .55, d)); return;
  }
  if (uPasse == 1) {
    vec3 robe = vH < .3 ? vec3(.36, .22, .14) : vH < .55 ? vec3(.24, .17, .13) : vH < .75 ? vec3(.52, .34, .20) : vH < .9 ? vec3(.60, .58, .54) : vec3(.13, .12, .12);
    float k = 1. + .22 * dot(normalize(p + 1e-4), vec2(-.6, -.6));
    for (int i = 0; i < 4; i++) { vec2 c = vec2(i < 2 ? .55 : -.75, (i % 2 == 0 ? .24 : -.24)); if (couche) mettre(s, robe * .7, trait(p, c * vec2(1., .5), c + vec2(.1, .75), .07)); }
    mettre(s, robe * .82, trait(p, vec2(-1.0, 0.), vec2(-1.5, .10 * sin(vH * 9.)), .09));
    // La croupe, le ventre, les épaules, puis l'encolure et la tête.
    mettre(s, robe * k, trait(p, vec2(-.70, 0.), vec2(.35, 0.), .29)); mettre(s, robe * k * 1.03, rond(p, vec2(-.68, 0.), vec2(.40, .35))); mettre(s, robe * k * 1.05, rond(p, vec2(.38, 0.), vec2(.36, .31)));
    mettre(s, robe * .9, trait(p, vec2(.55, 0.), vec2(1.15, couche ? .25 : 0.), .155)); mettre(s, robe * 1.16, trait(p, vec2(1.2, couche ? .28 : 0.), vec2(1.62, couche ? .4 : .02), .115)); mettre(s, robe * .5, trait(p, vec2(.35, 0.), vec2(1.15, couche ? .22 : 0.), .035));
    mettre(s, vD * .82, rond(p, vec2(-.22, 0.), vec2(.36, .37)) * .95);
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
  if (m > .30) {
    // Un point : sa couleur, un peu de tête, et l'ombre de tous les autres.
    float r = max(uGros * m, .34), a = clamp((r - length(p)) / m + .5, 0., 1.); vec3 c = couche ? mix(drap * .42, vec3(.22, .08, .07), .45) : mix(drap, peau, .12); if (etat == 5) c = vec3(.10, .16, .20); sortie = vec4(c, a * vP * (couche ? .85 : 1.)); return;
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
    this.lots = {}; for (const k of ["vifs", "morts"]) this.lots[k] = this.lot();
    this.pre = g.createVertexArray(); g.bindVertexArray(this.pre); g.bindBuffer(g.ARRAY_BUFFER, this.carre); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0); g.bindVertexArray(null);
  }
  lot() {
    const g = this.g, vao = g.createVertexArray(), b = g.createBuffer(); g.bindVertexArray(vao);
    g.bindBuffer(g.ARRAY_BUFFER, this.carre); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
    g.bindBuffer(g.ARRAY_BUFFER, b); g.enableVertexAttribArray(1); g.vertexAttribPointer(1, 4, g.FLOAT, false, 16, 0); g.vertexAttribDivisor(1, 1); g.bindVertexArray(null);
    return { vao, b };
  }
  verser(ou, v, n) { const g = this.g; g.bindBuffer(g.ARRAY_BUFFER, this.lots[ou].b); g.bufferData(g.ARRAY_BUFFER, v.subarray(0, n * 4), ou === "morts" ? g.STATIC_DRAW : g.STREAM_DRAW); }
  /// Une image de la boue : le moment où l'herbe a cédé, combien, et le sang.
  salir(v, cote) { const g = this.g; this.tBoue = this.p.texture(cote, cote, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, v, true); }
  regler(u, vue, px, lieu) { const g = this.g; g.uniform2f(u.uEcran, this.p.toile.width, this.p.toile.height); g.uniform1f(u.uPx, px); g.uniform2f(u.uLieu, lieu[0] - vue.x, lieu[1] - vue.y); if (u.uKm) g.uniform2i(u.uKm, Math.floor(vue.x), Math.floor(vue.y)); }
  peindreLeSol(vue, px, lieu, axe, cote, minute) {
    if (!this.tBoue) return; const g = this.g, u = this.boue.u; g.useProgram(this.boue.p); this.regler(u, vue, px, lieu);
    g.uniform2f(u.uAxe, axe[0], axe[1]); g.uniform1f(u.uCote, cote); g.uniform1f(u.uMinute, minute); g.uniform2f(u.uPre, lieu[0], lieu[1]);
    g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tBoue); g.uniform1i(u.uBoue, 0); g.bindVertexArray(this.pre); g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
  }
  /// `draps` : jusqu'à trente-deux couleurs. `gros` : le rayon du plus petit point, en points d'écran.
  dessiner(ou, n, vue, px, lieu, draps, gros) {
    if (!n) return; const g = this.g, u = this.prog.u, m = px * 1000; g.useProgram(this.prog.p); this.regler(u, vue, px, lieu); g.uniform3fv(u["uDraps[0]"], draps); g.uniform1f(u.uGros, gros);
    g.bindVertexArray(this.lots[ou].vao);
    for (const passe of m < .30 ? [0, 1, 2, 3] : [3]) { g.uniform1i(u.uPasse, passe); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, n); }
    g.bindVertexArray(null);
  }
}
