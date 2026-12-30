// Ils ne le savent pas encore : la nouvelle court de lieu en lieu, et tout ce qu'elle n'a pas atteint reste dans la nuit.
//
// Repères : `/nouvelle/E` donne le jour où chaque lieu l'apprend et de qui il la tient. Le voile (`VOILE_F`) assombrit ceux qui ignorent, les lueurs disent ceux qui savent ; les cavaliers se dessinent sur le canevas, le long des vraies routes. Le temps se compte en jours.

const VOILE_F = COMMUN + SOL + `
uniform usampler2D uCand; uniform sampler2D uSait; uniform float uJour, uVoir; out vec4 sortie;
void main() {
  vec2 e = gl_FragCoord.xy - uEcran * .5, f = uFr + vec2(e.x, -e.y) * uPx, q = f + vec2(grain(f, -3, 21).x, grain(f, -3, 22).x) * 3.;
  ivec2 c = clamp(ivec2(floor((vec2(uKm) + q) / 4.)), ivec2(0), textureSize(uCand, 0) / ivec2(2, 1) - 1); float s = 0., n = 0., pres = 1e6;
  for (int k = 0; k < 8; k++) {
    uint l = texelFetch(uCand, ivec2(c.x * 2 + (k >> 2), c.y), 0)[k & 3]; if (l == 65535u) break;
    vec4 v = texelFetch(uSait, ivec2(int(l) & 1023, int(l) >> 10), 0); if (v.w < .5) continue;
    float d = length(v.xy - vec2(uKm) - q), w = 1. / (d * d * d + .4); s += w * clamp(v.z, uJour - 1.6, uJour + 1.6); n += w; pres = min(pres, d);
  }
  // En mer, et là où personne n'habite, il fait un peu nuit partout.
  float j = n > 0. ? s / n - uJour + grain(f, -1, 23).x * .10 : 9., terre = smoothstep(30., 14., pres);
  float nuit = mix(.42, .76, terre) * smoothstep(-.10, .55, j), feu = exp(-pow((j + .05) / .16, 2.)) * terre, braise = smoothstep(-1.5, -.1, j) * step(j, -.0) * terre;
  vec3 col = mix(vec3(.020, .032, .060), vec3(1., .72, .30), clamp(feu * 1.2, 0., 1.)); float a = max(nuit, feu * .80);
  sortie = vec4(mix(col, vec3(1., .62, .24), braise * (1. - feu) * step(nuit, .02)), max(a, braise * .16) * uVoir);
}`;
const LUEUR_V = COMMUN + PLACER + `layout(location=0) in vec2 aP; layout(location=1) in vec2 aQ; uniform float uJour, uRatio, uVif; out float vA; out float vF;
void main() { float age = uJour - aQ.x; vF = exp(-max(age, 0.) * uVif); vA = age < 0. ? 0. : .55 + .45 * vF; float r = (1.3 + sqrt(aQ.y) * .022) * (1. + 1.5 * vF) + 1.; gl_Position = age < 0. ? vec4(9.) : placer(aP); gl_PointSize = 2. * r * uRatio; }`;
const LUEUR_F = COMMUN + `in float vA; in float vF; out vec4 sortie; void main() { float d = length(gl_PointCoord - .5) * 2.; sortie = vec4(mix(vec3(1., .80, .46), vec3(1., .95, .80), vF), vA * (smoothstep(1., .55, d) * .9 + .1 * smoothstep(1., 0., d))); }`;

/// « 1er jour », « 6e jour ».
const jourDit = t => { const n = Math.floor(t) + 1; return `${n}${n === 1 ? "er" : "e"} jour`; };

class Nouvelle extends Tableau {
  constructor(d) {
    super(d.evt, [1 / 24, 1 / 8, 1 / 4, 1 / 2, 1, 2, 4], 2);
    this.d = d; this.jours = d.jours.map(j => j < 0 ? 1e6 : j / 100); this.dits = d.dits.map(([t, lieu, s]) => ({ t, lieu, s }));
    // Tous ceux qui l'apprendront, dans l'ordre, et la place qu'il faut à la carte pour les montrer.
    this.ordre = this.jours.map((j, l) => [j, l]).filter(x => x[0] < 1e5).sort((a, b) => a[0] - b[0]);
    let gens = 0, boite = [1e9, 1e9, -1e9, -1e9]; this.suite = this.ordre.map(([j, l]) => { gens += E.gens[l]; const [a, b, c, e] = boite; boite = [Math.min(a, M.lx[l]), Math.min(b, M.ly[l]), Math.max(c, M.lx[l]), Math.max(e, M.ly[l])]; return { j, gens, boite }; });
    this.tous = gens; this.bout = this.ordre[this.ordre.length - 1][0] + 1.2;
    let m = 0; this.allures.forEach((a, i) => { if (Math.abs(this.bout / a - 48) < Math.abs(this.bout / this.allures[m] - 48)) m = i; }); this.allure = m;
    // Ceux qui sont en route, rangés par leur départ : de qui, vers qui.
    this.courses = this.ordre.filter(([, l]) => d.par[l] !== l && d.par[l] !== NUL).map(([j, l]) => ({ de: this.jours[d.par[l]], a: j, par: d.par[l], vers: l })).sort((a, b) => a.a - b.a);
    this.long = Math.max(...this.courses.map(c => c.a - c.de), .1);
    // Combien de temps un chemin reste visible derrière le cavalier, et à quelle vitesse une lueur s'apaise.
    this.traine = 1.4; this.vif = 2.6;
  }
  nommer_(v) { return v < .05 ? "une heure par seconde" : v < .2 ? "trois heures par seconde" : v < .3 ? "six heures par seconde" : v < .6 ? "douze heures par seconde" : v === 1 ? "un jour par seconde" : `${v} jours par seconde`; }
  /// Combien le savent à ce moment-là : le rang du dernier qui l'a appris.
  rang(t) { let a = 0, b = this.suite.length; while (a < b) { const m = (a + b) >> 1; if (this.suite[m].j <= t) a = m + 1; else b = m; } return a - 1; }
  savent(t) { const r = this.rang(t); return r < 0 ? 0 : this.suite[r].gens; }
  avancer(dt) {
    super.avancer(dt); if (!this.suit || vol) return;
    // La carte recule à mesure que la nouvelle avance.
    const s = this.suite[Math.max(this.rang(this.t + .9), 0)].boite, marge = 34, cote = pris(), e = borner(Math.min((V.l - cote) / (s[2] - s[0] + 2 * marge), (V.h - 210) / (s[3] - s[1] + 2 * marge)), eTout(), 9);
    const k = 1 - Math.exp(-dt * 1.1), x = (s[0] + s[2]) / 2 + cote / 2 / e, y = (s[1] + s[3]) / 2 + 30 / e; if (Math.abs(e / V.e - 1) < .002 && Math.hypot(x - V.x, y - V.y) * V.e < 1) return;
    V.e *= (e / V.e) ** k; V.x = entre(V.x, x, k); V.y = entre(V.y, y, k); sale = true;
  }

  // ---------- Montrer ----------

  preparer(p) {
    const g = p.g; this.voile = p.programme(FOND_V, VOILE_F); this.lueur = p.programme(LUEUR_V, LUEUR_F);
    const v = new Float32Array(1024 * p.rang * 4), pos = [], q = []; this.jours.forEach((j, l) => { v.set([M.lx[l], M.ly[l], j, E.vit[l]], l * 4); if (E.vit[l]) { pos.push(M.lx[l], M.ly[l]); q.push(j, E.gens[l]); } });
    this.tSait = p.texture(1024, p.rang, g.RGBA32F, g.RGBA, g.FLOAT, v); this.vao = g.createVertexArray(); g.bindVertexArray(this.vao); p.tampon(pos, 0, 2); p.tampon(q, 1, 2); g.bindVertexArray(null); this.n = pos.length / 2;
  }
  peindre(p, vue, px) {
    if (!this.voile) this.preparer(p); const g = p.g, kx = Math.floor(vue.x), ky = Math.floor(vue.y);
    const prendre = x => { g.useProgram(x.p); g.uniform2i(x.u.uKm, kx, ky); g.uniform2f(x.u.uFr, vue.x - kx, vue.y - ky); g.uniform2f(x.u.uEcran, p.toile.width, p.toile.height); g.uniform1f(x.u.uPx, px); g.uniform1f(x.u.uJour, this.t); return x.u; };
    let u = prendre(this.voile); g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, p.tCand); g.uniform1i(u.uCand, 0); g.activeTexture(g.TEXTURE1); g.bindTexture(g.TEXTURE_2D, this.tSait); g.uniform1i(u.uSait, 1); g.uniform1f(u.uVoir, this.voir ?? 1); g.activeTexture(g.TEXTURE0);
    g.bindVertexArray(p.vide); g.drawArrays(g.TRIANGLES, 0, 3);
    u = prendre(this.lueur); g.uniform1f(u.uRatio, vue.ratio); g.uniform1f(u.uVif, this.vif); g.bindVertexArray(this.vao); g.drawArrays(g.POINTS, 0, this.n);
  }
  /// Les cavaliers en route, et le chemin qu'ils viennent de faire. Les voiles vont tout droit.
  ecrire() {
    let neufs = 10; plume.lineCap = "round"; plume.lineJoin = "round";
    let i = 0, b = this.courses.length; while (i < b) { const m = (i + b) >> 1; if (this.courses[m].a < this.t - this.traine) i = m + 1; else b = m; }
    for (; i < this.courses.length; i++) {
      const c = this.courses[i]; if (c.a > this.t + this.long) break; if (c.de > this.t) continue;
      if (!c.v) { const la = Chemins.faits.has(c.par * 65536 + c.vers); if (la || neufs-- > 0) c.v = Chemins.aller(c.par, c.vers); }
      const v = c.v || [[M.lx[c.par], M.ly[c.par]], [M.lx[c.vers], M.ly[c.vers]]], q = borner((this.t - c.de) / Math.max(c.a - c.de, .01), 0, 1), vieux = borner(1 - (this.t - c.a) / this.traine, 0, 1);
      let long = 0; for (let j = 1; j < v.length; j++) long += lisser(v[j], v[j - 1]); let s = long * q, x = versX(v[0][0]), y = versY(v[0][1]);
      plume.beginPath(); plume.moveTo(x, y);
      for (let j = 1; j < v.length && s > 0; j++) { const l = lisser(v[j], v[j - 1]) || 1e-6, k = Math.min(s / l, 1); x = versX(entre(v[j - 1][0], v[j][0], k)); y = versY(entre(v[j - 1][1], v[j][1], k)); plume.lineTo(x, y); s -= l; }
      plume.strokeStyle = `rgba(255,206,120,${.62 * vieux})`; plume.lineWidth = q < 1 ? 1.5 : 1.1; plume.stroke();
      if (q < 1) { plume.beginPath(); plume.arc(x, y, 2.1, 0, 7); plume.fillStyle = "#fff3d2"; plume.fill(); }
    }
    this.montrerOu();
  }
  /// La place que prend le nom de l'endroit dont on parle : les autres noms l'évitent.
  boites() { const f = this.dit_(); return f && f.lieu !== NUL ? [[versX(M.lx[f.lieu]), versY(M.ly[f.lieu]) - 12, M.noms_lieux[f.lieu].length * 8.4 + 12, 48]] : []; }
  /// L'endroit dont on parle : un cercle, et son nom.
  montrerOu() {
    const f = this.dit_(); if (!f || f.lieu === NUL) return; const x = versX(M.lx[f.lieu]), y = versY(M.ly[f.lieu]), sait = this.jours[f.lieu] <= this.t;
    plume.beginPath(); plume.arc(x, y, 11, 0, 7); plume.strokeStyle = sait ? "#ffcf78" : "#dfe8f2"; plume.lineWidth = 1.6; plume.stroke(); ecrire(M.noms_lieux[f.lieu], x, y - 23, 17, { police: RECIT, coul: sait ? "#ffe0a4" : "#f3f7fb" });
  }
  dit_() { const dure = Math.max(this.allures[this.allure] * 4.6, .3); let m = null; for (const f of this.dits) if (f.t <= this.t && this.t < f.t + dure) m = f; return m || (this.t >= this.bout - .01 ? this.dits[this.dits.length - 1] : null); }
  sousTitre() { return this.dit_()?.s; }
  titre() { const n = this.savent(this.t); return [jourDit(this.t), `${milliers(n)} le savent, ${milliers(this.tous - n)} non`]; }
  /// La frise : ceux qui savent, jour après jour.
  frise(p, l, h) {
    const x = t => 12 + (t - this.debut) / (this.bout - this.debut) * (l - 24), sol = h - 15, haut = sol - 5;
    p.beginPath(); p.moveTo(x(0), sol); for (let i = 0; i <= 160; i++) { const t = this.bout * i / 160; p.lineTo(x(t), sol - this.savent(t) / this.tous * haut); } p.lineTo(x(this.bout), sol); p.closePath(); p.fillStyle = "rgba(233,196,106,.55)"; p.fill();
    p.font = `11px ${OUTIL}`; p.textAlign = "center"; p.textBaseline = "alphabetic"; p.fillStyle = "#9aa7b4"; const pas = Math.max(1, Math.ceil(this.bout / (l / 70))); for (let j = 0; j < this.bout; j += pas) { p.fillText(j ? `${j + 1}e jour` : "1er jour", Math.max(x(j), 34), h - 3); p.fillRect(x(j), sol, 1, 3); }
    this.curseur(p, x, sol); for (const f of this.dits) { p.beginPath(); p.arc(x(f.t), 5, 3, 0, 7); p.fillStyle = "#e8e4da"; p.globalAlpha = f.t <= this.t ? 1 : .5; p.fill(); } p.globalAlpha = 1; this.aiguille(p, x, sol);
    const s = Frise.survol; if (s !== null) { const f = this.dits.find(f => Math.abs(x(f.t) - x(s)) < 7); this.etiquette(p, x(s), l, sol, f ? f.s.replace(/⟦[^|]*\|([^⟧]*)⟧/g, "$1") : `${jourDit(s)} : ${milliers(this.savent(s))} le savent`); }
  }

  // ---------- Toucher ----------

  survoler(px, py) {
    const s = sous(px, py); if (!s || s.loin > 26) return null; const j = this.jours[s.lieu], n = Math.abs(j - this.t), jours = n < 1 ? "quelques heures" : n < 2 ? "un jour" : `${Math.floor(n)} jours`;
    return [M.noms_lieux[s.lieu], `${milliers(E.gens[s.lieu])} personnes`, j > 1e5 ? "N'en saura jamais rien" : j <= this.t ? `Le sait depuis ${jours}` : `L'apprendra dans ${jours}`];
  }
  cliquer(px, py) { const s = sous(px, py); if (s && s.loin < 26) lire("l" + s.lieu); }
  /// Un nom cliqué dans la page : on va où il est, au moment où l'on en parle. Un jour : on y va.
  viser(j) {
    if (j[0] === "j") { this.arreter(); this.aller(+j.slice(1) / 10); return true; }
    const f = this.dits.find(f => f.s.includes(`⟦${j}|`)); if (!f || f.lieu === NUL) return false; this.arreter(); this.aller(f.t + .01); this.lacher(); voler(M.lx[f.lieu] + pris() / 2 / 9, M.ly[f.lieu], 9, 900); return true;
  }
  adresse() { return `n=${this.evt}&t=${this.t.toFixed(2)}`; }
  toutVoir(duree) { this.lacher(); return toutVoir(duree); }
  sortir() { for (const t of [this.tSait]) if (t) peintre.g.deleteTexture(t); super.sortir(); }
}

Gestes.nouvelle = async (e, _, vite) => {
  const d = await demander("/nouvelle/" + e); if (!d) return null; Temps.arreter(); Temps.aller(d.date); E.aller(d.date);
  const n = new Nouvelle(d); n.entrer(d.date, d.page, "nouvelle-" + e, "Revenir aux années"); if (vite) return n;
  await voler(M.lx[d.lieu] + pris() / 2 / 8, M.ly[d.lieu], 8, 1500); if (Scene === n) n.jouer(); return n;
};
