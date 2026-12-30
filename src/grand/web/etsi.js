// Et si : l'autre monde, celui où ce jour n'a pas eu lieu. On le regarde se refaire, puis on le pose sur le nôtre, derrière un rideau qu'on tire.
//
// Repères : `Autre.suivre()` demande au serveur où en est le calcul ; `Autre.ouvrir()` met l'autre monde dans un cadre par-dessus la carte, coupé au rideau (`Autre.x`, de 0 à 1). Les deux pages sont le même code : la nôtre conduit, l'autre suit (`window.Monde`). `Onde` montre le changement gagner la carte. Un nom qui commence par une étoile (`*p12`) est de l'autre monde ; `passer()` y va pour de bon, et l'on peut y effacer un jour de plus.

const Autre = {
  evt: -1, haut: false, mot: "", titre: "", depuis: 0, date: 0, gens: [], dits: [], cadre: null, x: 1, tient: false,
  /// L'adresse de l'autre monde. `haut` : celui dont on vient ; sinon celui qu'on a refait d'ici.
  get la() { return this.haut ? ICI.slice(0, -2) : ICI + "/2"; },
  /// Ce que l'autre page sait faire, une fois prête.
  get monde() { const m = this.cadre?.contentWindow?.Monde; return m && m.pret() ? m : null; },
  /// Ce point de l'écran est-il de l'autre côté du rideau ?
  sur(px) { return !!this.monde && !Scene && px > this.x * V.l; },

  // ---------- Refaire ----------

  async demander(e) {
    const s = await demander("/etsi/" + e); if (!s) return;
    if (this.evt !== e || !this.gens.length) { Object.assign(this, { evt: e, gens: [], dits: [] }); this.fermer(); }
    this.recevoir(s); Temps.arreter();
    montrerFiche({ titre: s.titre, sous: "On refait le monde depuis le débarquement, sans ce jour-là.", lieu: null, date: null, blocs: [] }, "etsi-" + e);
    this.ecrire(); await this.suivre();
    const f = await demander("/ecart"); if (!f || this.evt !== e) return;
    Temps.aller(this.depuis); this.ouvrir();
    Pages.pile = Pages.pile.filter(p => p.j !== "etsi-" + e); if (Pages.ici?.j === "etsi-" + e) Pages.ici = null;
    montrerFiche(f, "ecart"); if (f.lieu !== null) await voler(M.lx[f.lieu] + pris() / 2 / 3, M.ly[f.lieu], 3, 1600);
    await this.tirer((V.l - pris()) / 2 / V.l, 1400);
    // Et le temps repart de ce jour-là : on les voit se séparer.
    if (this.evt === e && !Scene && Temps.date === this.depuis) { Temps.vitesse = 36; Temps.dire(); Temps.jouer(); }
  },
  recevoir(s) { Object.assign(this, { evt: s.evt, haut: s.haut, mot: s.mot, titre: s.titre, depuis: s.depuis, date: s.date }); this.gens.push(...s.gens); this.dits.push(...s.dits); if (s.gens.length) { Frise.fond = null; sale = true; } },
  async suivre() {
    const e = this.evt;
    while (this.mot === "refait" || this.mot === "compare") {
      await new Promise(r => setTimeout(r, 300));
      const s = await demander(`/etsi?g=${this.gens.length}&d=${this.dits.length}`); if (!s || s.evt !== e || this.evt !== e) return;
      this.recevoir(s); this.ecrire();
    }
  },
  /// La page pendant le calcul : l'année où il en est, et ce qui ne se passe plus pareil, à mesure.
  ecrire() {
    if (Pages.ici?.j !== "etsi-" + this.evt) return;
    let b = article.querySelector(".refait");
    if (!b) { b = fabriquer("div", "refait"); b.append(fabriquer("strong"), fabriquer("p"), fabriquer("ol")); article.append(b); b.n = 0; }
    b.children[0].textContent = an(Math.max(this.date, DEBUT));
    b.children[1].textContent = this.mot === "rate" ? "Le monde ne s'est pas refait." : this.mot === "compare" ? "On relit les deux registres, vie par vie." : this.date <= this.depuis ? "Pour l'instant, tout est pareil." : `${milliers(this.gens[this.gens.length - 1]?.[1] || 0)} vivants`;
    // Les plus récents en haut.
    for (; b.n < this.dits.length; b.n++) { const [d, la, s] = this.dits[b.n], li = fabriquer("li", la ? "la" : "plus"); li.append(fabriquer("span", "", an(d)), phrase(fabriquer("p"), s)); b.children[2].prepend(li); }
  },

  // ---------- Le rideau ----------

  ouvrir() {
    if (this.cadre) return;
    const c = this.cadre = document.createElement("iframe"); c.id = "autre"; c.title = "L'autre monde"; c.src = this.la + "/"; c.tabIndex = -1;
    const r = this.rideau = fabriquer("div"); r.id = "rideau"; r.tabIndex = 0; r.setAttribute("role", "slider"); r.setAttribute("aria-label", "Rideau entre les deux mondes"); r.setAttribute("aria-valuemin", 0); r.setAttribute("aria-valuemax", 100);
    r.append(fabriquer("span", "ici", "Ici"), fabriquer("i"), fabriquer("span", "la", this.haut ? "Avec ce jour" : "Sans ce jour"));
    $("#carte").after(c, r); this.poser(this.x);
    r.addEventListener("pointerdown", e => { this.tient = true; r.setPointerCapture(e.pointerId); });
    r.addEventListener("pointermove", e => { if (this.tient) this.poser(e.clientX / V.l); });
    const lacher = () => { this.tient = false; if (this.x > .97) this.tirer(1, 160); else if (this.x < .03) this.tirer(0, 160); }; r.addEventListener("pointerup", lacher); r.addEventListener("pointercancel", lacher);
    r.addEventListener("keydown", e => { const k = { ArrowLeft: -.05, ArrowRight: .05, Home: -1, End: 1 }[e.key]; if (!k) return; e.preventDefault(); e.stopPropagation(); this.poser(this.x + k); });
    r.addEventListener("dblclick", () => this.tirer(this.x > .5 ? 0 : 1, 700));
  },
  fermer() { this.cadre?.remove(); this.rideau?.remove(); this.cadre = this.rideau = null; this.x = 1; },
  poser(x) { this.x = borner(x, 0, 1); if (!this.cadre) return; const px = this.x * V.l; this.cadre.style.clipPath = `inset(0 0 0 ${px}px)`; this.rideau.style.transform = `translateX(${px}px)`; this.rideau.classList.toggle("au-bord", this.x > .97 || this.x < .03); this.rideau.setAttribute("aria-valuenow", Math.round(this.x * 100)); sale = true; retenir(); },
  /// Mène le rideau quelque part, en douceur.
  tirer(x, duree) { const a = this.x, t0 = performance.now(); return new Promise(fini => { const pas = t => { const k = borner((t - t0) / duree, 0, 1); this.poser(entre(a, x, k * k * (3 - 2 * k))); if (k < 1) requestAnimationFrame(pas); else fini(); }; requestAnimationFrame(pas); }); },
  /// L'autre page se redessine dans la foulée de la nôtre : même date, même regard.
  mener() {
    const m = this.monde; if (this.cadre) this.cadre.hidden = this.rideau.hidden = !!Scene; if (!m || Scene || this.x >= .999) return;
    if (m.suivre({ x: V.x, y: V.y, e: V.e, date: Temps.date, joue: Temps.joue, vitesse: Temps.vitesse, hiver, calques: { ...Calques } })) sale = true;
  },
  /// Combien vivaient là-bas à cette date : le compte de l'autre page, ou ce qu'on a reçu pendant le calcul.
  population(d) { const g = this.gens; if (!g.length || d < g[0][0] || d > g[g.length - 1][0]) return null; let i = 1; while (i < g.length && g[i][0] < d) i++; if (i >= g.length) return g[g.length - 1][1]; const [a, x] = g[i - 1], [b, y] = g[i]; return entre(x, y, (d - a) / (b - a)); },
};

Gestes.etsi = e => Autre.demander(e);
/// Va vivre dans l'autre monde : même année, même endroit, et la page qu'on lisait.
function passer() { const j = Pages.ici?.j || ""; location.href = `${Autre.la}/#d=${an(Temps.date)}.${Math.floor(Temps.date % 12)}&x=${V.x.toFixed(1)}&y=${V.y.toFixed(1)}&e=${V.e.toPrecision(4)}${/^\*?[plefg]\d+$/.test(j) ? "&j=" + (j[0] === "*" ? j.slice(1) : "*" + j) : ""}`; }

// ---------- Suivre, quand on est l'autre ----------

window.Monde = {
  pret: () => document.body.dataset.pret === "1",
  suivre(o) { vol = null; Object.assign(V, { x: o.x, y: o.y, e: o.e }); Object.assign(Calques, o.calques); Temps.date = borner(o.date, M.debut, M.fin - .01); Temps.joue = o.joue; if (Temps.vitesse !== o.vitesse) { Temps.vitesse = o.vitesse; Temps.dire(); } hiver = o.hiver; sale = false; dessinerTout(); return sale || [...etiquettes.values()].some(e => e.voir < .98); },
  survoler: (x, y) => survoler(x, y), quitter: () => { $("#bulle").hidden = true; }, cliquer: (x, y) => cliquer(x, y),
  /// La page du cadre est prête : la nôtre se redessine, et l'emmène. Le compte de ses gens va sur la frise.
  reveiller: () => { sale = true; loinDuSol = false; if (Autre.monde) { Autre.gens = Autre.monde.comptes(); Frise.fond = null; } },
  comptes: () => Array.from(M.c_date, (d, k) => [d, E.compte[k]]),
  ou: l => l < M.lx.length ? [M.lx[l], M.ly[l]] : null, vise: () => carte.classList.contains("vise"),
  lire: (j, bouger) => lire(j, bouger), montrer: (f, j) => montrerFiche(f, j), fermer: () => fermer(),
};

// ---------- Le changement qui court ----------

const ONDE_F = COMMUN + SOL + TERRAIN + `
uniform usampler2D uCand; uniform sampler2D uSait; uniform float uJour, uLarge; out vec4 sortie;
void main() {
  vec2 e = gl_FragCoord.xy - uEcran * .5, f = uFr + vec2(e.x, -e.y) * uPx, q = f + vec2(grain(f, -3, 21).x, grain(f, -3, 22).x) * 3.;
  ivec2 c = clamp(ivec2(floor((vec2(uKm) + q) / 4.)), ivec2(0), textureSize(uCand, 0) / ivec2(2, 1) - 1); float s = 0., n = 0., pres = 1e6;
  for (int k = 0; k < 8; k++) {
    uint l = texelFetch(uCand, ivec2(c.x * 2 + (k >> 2), c.y), 0)[k & 3]; if (l == 65535u) break;
    vec4 v = texelFetch(uSait, ivec2(int(l) & 1023, int(l) >> 10), 0); if (v.w > uJour) continue;
    float d = length(v.xy - vec2(uKm) - q), w = 1. / (d * d * d + .4); s += w * clamp((uJour - v.z) / uLarge, -1.5, 4.); n += w; pres = min(pres, d);
  }
  float j = n > 0. ? s / n + grain(f, -1, 23).x * .12 : -9., terre = smoothstep(15., 8., pres) * smoothstep(-6., 1., mesure(f).x);
  // Le front brille ; derrière, la terre a pris une autre lumière.
  float pris = smoothstep(-.05, .5, j) * terre, front = exp(-pow((j - .12) / .22, 2.)) * terre, traine = exp(-max(j, 0.) * 1.1) * step(0., j) * terre;
  vec3 col = mix(vec3(.10, .46, .58), vec3(.72, .98, 1.), clamp(front + traine * .35, 0., 1.));
  sortie = vec4(col, clamp(pris * .36 + front * .62 + traine * .16, 0., .92));
}`;

class Onde extends Nouvelle {
  constructor(d) {
    super({ evt: d.evt, lieu: d.lieu, date: d.date, jours: d.mois.map(m => m < 0 ? -1 : m * 100), par: d.par, dits: d.dits });
    this.allures = [.5, 1, 2, 4, 8, 12, 24, 48]; this.bout = d.bout + 8; let m = 0; this.allures.forEach((a, i) => { if (Math.abs(this.bout / a - 52) < Math.abs(this.bout / this.allures[m] - 52)) m = i; }); this.allure = m;
    // Un fil part de là d'où vient le changement, et met peu de temps à arriver : on le voit, on ne l'attend pas.
    const dure = this.bout / 26; for (const c of this.courses) c.de = Math.max(c.de, c.a - dure); this.long = dure; this.traine = dure * 1.3; this.vif = 2.6 / dure; this.courses.sort((a, b) => a.a - b.a);
    // Combien de villages debout, et combien ont changé, tout au long.
    const N = this.N = 200; this.part = new Float32Array(N + 1); this.debout = new Uint32Array(N + 1); this.changes = new Uint32Array(N + 1);
    for (let k = 0; k <= N; k++) { const t = this.bout * k / N, q = d.date + t; let a = 0, b = 0; for (let l = 0; l < E.n; l++) if (M.fonde[l] <= q && q < M.mort[l]) { a++; if (this.jours[l] <= t) b++; } this.debout[k] = a; this.changes[k] = b; this.part[k] = b / Math.max(a, 1); }
  }
  nommer_(v) { return v < 1 ? "deux semaines par seconde" : v === 1 ? "un mois par seconde" : v < 12 ? `${v} mois par seconde` : v === 12 ? "un an par seconde" : `${v / 12} ans par seconde`; }
  aller(t) { super.aller(t); Temps.date = Math.min(this.d.date + this.t, M.fin - .01); }
  avancer(dt) { super.avancer(dt); Temps.date = Math.min(this.d.date + this.t, M.fin - .01); }
  rangDe(t) { return Math.round(borner(t / this.bout, 0, 1) * this.N); }
  titre() { const k = this.rangDe(this.t), n = this.changes[k], tous = this.debout[k]; return [String(an(Temps.date)), n >= tous * .995 ? "Plus un village n'est pareil" : `${milliers(n)} village${n > 1 ? "s" : ""} sur ${milliers(tous)} ${n > 1 ? "ne sont plus les mêmes" : "n'est plus le même"}`]; }
  preparer(p) {
    const g = p.g; this.voile = p.programme(FOND_V, ONDE_F); this.lueur = p.programme(LUEUR_V, LUEUR_F);
    const v = new Float32Array(1024 * p.rang * 4), pos = [], q = []; this.jours.forEach((j, l) => { v.set([M.lx[l], M.ly[l], j, M.fonde[l] - this.d.date], l * 4); if (j <= this.bout) { pos.push(M.lx[l], M.ly[l]); q.push(j, 160); } });
    this.tSait = p.texture(1024, p.rang, g.RGBA32F, g.RGBA, g.FLOAT, v); this.vao = g.createVertexArray(); g.bindVertexArray(this.vao); p.tampon(pos, 0, 2); p.tampon(q, 1, 2); g.bindVertexArray(null); this.n = pos.length / 2;
  }
  peindre(p, vue, px) { if (!this.voile) this.preparer(p); const g = p.g, u = this.voile.u; g.useProgram(this.voile.p); g.uniform1f(u.uLarge, Math.max(this.bout / 26, 2)); g.uniform1i(u.uLod, 0); g.uniform1i(u.uZ, 2); g.activeTexture(g.TEXTURE2); g.bindTexture(g.TEXTURE_2D, p.tZ); super.peindre(p, vue, px); }
  frise(p, l, h) {
    const x = t => 12 + t / this.bout * (l - 24), sol = h - 15, haut = sol - 5;
    p.beginPath(); p.moveTo(x(0), sol); for (let k = 0; k <= this.N; k++) p.lineTo(x(this.bout * k / this.N), sol - this.part[k] * haut); p.lineTo(x(this.bout), sol); p.closePath(); p.fillStyle = "rgba(110,205,222,.5)"; p.fill();
    p.font = `11px ${OUTIL}`; p.textAlign = "center"; p.textBaseline = "alphabetic"; p.fillStyle = "#9aa7b4"; const pas = 12 * Math.max(1, Math.ceil(this.bout / 12 / (l / 62))); for (let t = (12 - this.d.date % 12) % 12; t < this.bout; t += pas) { p.fillText(an(this.d.date + t), Math.max(x(t), 20), h - 3); p.fillRect(x(t), sol, 1, 3); }
    this.curseur(p, x, sol); for (const f of this.dits) { p.beginPath(); p.arc(x(f.t), 5, 3, 0, 7); p.fillStyle = "#e8e4da"; p.globalAlpha = f.t <= this.t ? 1 : .5; p.fill(); } p.globalAlpha = 1; this.aiguille(p, x, sol);
    const s = Frise.survol; if (s !== null) { const f = this.dits.find(f => Math.abs(x(f.t) - x(s)) < 7); this.etiquette(p, x(s), l, sol, f ? f.s.replace(/⟦[^|]*\|([^⟧]*)⟧/g, "$1") : `${an(this.d.date + s)} : ${Math.round(this.part[this.rangDe(s)] * 100)} villages sur cent ont changé`); }
  }
  survoler(px, py) {
    const s = sous(px, py); if (!s || s.loin > 26) return null; const j = this.jours[s.lieu], n = Math.abs(j - this.t), dure = n < 1 ? "quelques jours" : n < 24 ? `${Math.round(n)} mois` : `${Math.floor(n / 12)} ans`;
    return [M.noms_lieux[s.lieu], `${milliers(E.gens[s.lieu])} personnes`, j > 1e5 ? "Ne changera jamais" : j <= this.t ? `N'est plus le même depuis ${dure}` : `Pareil encore ${dure}`];
  }
  viser(j) { if (j[0] === "*") return false; return super.viser(j); }
  async apres() { const f = await demander("/ecart"); if (f) montrerFiche(f, "ecart"); }
  adresse() { return `o=${this.t.toFixed(1)}`; }
}
Gestes.onde = async (_, __, vite) => {
  const d = await demander("/onde"); if (!d) return null; Temps.arreter(); Temps.aller(d.date); E.aller(d.date);
  const n = new Onde(d); n.entrer(d.date, null, "", "Revenir aux deux mondes"); if (vite) return n;
  await voler(M.lx[d.lieu] + pris() / 2 / 7, M.ly[d.lieu], 7, 1500); if (Scene === n) n.jouer(); return n;
};
