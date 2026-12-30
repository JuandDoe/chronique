// Le film : mille ans vus par une seule famille, tels que `montage.rs` les a montés.
//
// Repères : `Seance` est le film qu'on regarde, ou rien. Tout se déduit de `t`, les secondes depuis le début : `poser()` trouve le plan, la date, l'endroit et la phrase, et l'on peut donc sauter n'importe où. Une `Piste` va d'un bout à l'autre de plusieurs plans sans s'arrêter entre eux. Dans une bataille ou une nouvelle qui court, le film tient `Scene` lui-même. Prendre la carte en main arrête le film ; le relancer la lui rend.

let Seance = null;
/// Où regarde la caméra : les sortes de `Cible`, dans l'ordre de `montage.rs`.
const POINT = 0, LIEU = 1, MAISON = 2, SUIVRE = 3, PRE = 4, HOMME = 5, HAUT_ = 6, TROUPE = 7, CHAMP = 8;

/// Une courbe qui passe par des points sans jamais les dépasser (Fritsch et Carlson, 1980) : le temps ne recule pas, la caméra n'a pas d'élan de trop.
function passerPar(x, y) {
  const n = x.length, d = [], m = new Array(n).fill(0);
  for (let i = 0; i < n - 1; i++) d.push((y[i + 1] - y[i]) / Math.max(x[i + 1] - x[i], 1e-6));
  for (let i = 1; i < n - 1; i++) m[i] = d[i - 1] * d[i] <= 0 ? 0 : 2 * d[i - 1] * d[i] / (d[i - 1] + d[i]);
  return u => {
    if (n < 2 || u <= x[0]) return y[0]; if (u >= x[n - 1]) return y[n - 1];
    let i = 0; while (i < n - 2 && u >= x[i + 1]) i++; const h = x[i + 1] - x[i], t = (u - x[i]) / h, a = t * t, b = a * t;
    return (2 * b - 3 * a + 1) * y[i] + (b - 2 * a + t) * h * m[i] + (3 * a - 2 * b) * y[i + 1] + (b - a) * h * m[i + 1];
  };
}

/// Plusieurs plans de carte d'affilée : une seule date qui court, une seule caméra qui vole.
class Piste {
  constructor(plans) {
    const t = [], v = [], ajouter = (o, u, x) => { if (o.length && u - o[o.length - 1][0] < .01) o[o.length - 1] = x; else o.push(x); };
    for (const p of plans) { for (const [u, d] of p.t) ajouter(t, p.u + u, [p.u + u, d]); for (const [u, ...q] of p.v) ajouter(v, p.u + u, [p.u + u, ...q]); }
    this.date = passerPar(t.map(x => x[0]), t.map(x => x[1])); this.vues = v;
    if (!v.length) return;
    this.haut = passerPar(v.map(x => x[0]), v.map(x => Math.log(x[4])));
    // D'un endroit au suivant, on glisse d'autant plus vite qu'on est haut : à l'écran, la vitesse est la même.
    this.pas = []; let a = null;
    for (const q of v) { if (q[1] === HAUT_) continue; if (a) { const n = 40, c = [0]; for (let i = 1; i <= n; i++) { const s = (i - .5) / n, u = entre(a[0], q[0], s); c.push(c[i - 1] + Math.exp(this.haut(u)) * Math.sin(Math.PI * s)); } this.pas.push({ a, b: q, c: c.map(x => x / c[n]) }); } else this.premiere = q; a = q; }
  }
  /// Entre quels deux endroits on est, et à quelle distance du premier.
  ou(u) {
    const p = this.pas; if (!p.length) return [this.premiere, this.premiere, 0];
    let i = 0; while (i < p.length - 1 && u >= p[i].b[0]) i++; const { a, b, c } = p[i], s = borner((u - a[0]) / Math.max(b[0] - a[0], 1e-6), 0, 1) * (c.length - 1), k = Math.min(Math.floor(s), c.length - 2);
    return [a, b, entre(c[k], c[k + 1], s - k)];
  }
}

class Film {
  constructor(d) {
    let u = 0; for (const p of d.plans) { p.u = u; u += p.dure; }
    Object.assign(this, { d, plans: d.plans, debut: 0, bout: u, t: 0, joue: false, allures: [.5, 1, 2, 4], allure: 1, k: -1, libre: false, retour: null, attend: false, vite: 0, date: d.plans[0].t[0][1], places: new Map(), prets: new Map(), chapitres: d.plans.filter(p => p.titre) });
    // Une piste par suite de plans de carte ; une bataille et une nouvelle ont leur propre temps.
    let suite = []; const finir = () => { if (suite.length) { const q = new Piste(suite); for (const p of suite) p.piste = q; } suite = []; };
    for (const p of d.plans) { const seul = p.q === "bataille" || p.q === "nouvelle"; if (seul) finir(); suite.push(p); if (seul) finir(); } finir();
    // Le fil : chacun, de sa naissance à celle de l'enfant par qui la suite passe.
    this.fil = []; d.famille.forEach(([, , ne, , , , jalons], k) => { const fin = d.famille[k + 1]?.[2] ?? 1e9; for (const [q, l] of jalons) if (q <= fin && (q < fin || k === d.famille.length - 1)) this.fil.push([Math.max(q, ne), l, k]); });
  }
  plan() { return this.plans[this.k]; }

  // ---------- Le temps ----------

  aller(t) { this.t = borner(t, 0, this.bout); this.saute = true; sale = true; }
  jouer() {
    if (this.t >= this.bout - .05) this.aller(0);
    if (this.libre) { this.libre = false; this.retour = { x: V.x, y: V.y, e: V.e, u: performance.now() }; } if (!panneau.hidden) fermer();
    this.joue = true; this.choisir(); $("#jouer").textContent = "Arrêter"; this.secouer(); sale = true;
  }
  arreter() { this.joue = false; $("#jouer").textContent = "Lire"; document.body.classList.remove("calme"); sale = true; retenir(); }
  regler(k) { this.allure = borner(this.allure + k, 0, this.allures.length - 1); this.dire(); }
  dire() { $("#vitesse").textContent = ["moitié moins vite", "à la vitesse du film", "deux fois plus vite", "quatre fois plus vite"][this.allure]; }
  /// On a pris la carte en main : le film attend.
  lacher() { if (this.joue) this.arreter(); this.libre = true; vol = null; }
  /// Les commandes s'effacent quand on ne touche plus à rien.
  secouer() { clearTimeout(this.repos); document.body.classList.remove("calme"); if (this.joue) this.repos = setTimeout(() => { if (Seance === this && this.joue) document.body.classList.add("calme"); }, 2300); }
  avancer(dt) {
    if (this.joue) {
      const suivant = this.t + dt * this.allures[this.allure], k = this.rang(suivant);
      // On n'entre pas dans une bataille avant que chacun ait repris sa place.
      if (k !== this.k && this.manque(k)) { this.attend = true; this.preparer(k); } else { this.attend = false; this.t = suivant; }
      if (this.t >= this.bout) { this.t = this.bout; this.poser(dt); this.finir(); return; }
      sale = true;
    }
    if (this.joue || this.saute || this.retour || this.k < 0) this.poser(dt);
  }
  /// Ce qui tombe sur la ville en ce moment, et depuis combien de secondes.
  effet() { const p = this.plan(), s = this.t - p?.u, x = p?.effets?.find(x => s >= x[0] && s < x[1]); return x ? { evt: p.evt, quoi: x[2], lieu: x[3], t: s - x[0], duree: x[1] - x[0] } : null; }
  rang(t) { let k = 0; while (k < this.plans.length - 1 && t >= this.plans[k + 1].u) k++; return k; }

  // ---------- Se préparer ----------

  manque(k) { const p = this.plans[k]; return (p.q === "bataille" || p.q === "nouvelle") && !this.prets.get(p.q + p.evt); }
  /// Va chercher ce dont un plan aura besoin. Rien ne se demande deux fois.
  preparer(k) {
    const p = this.plans[k]; if (!p || p.demande) return p?.demande; const cle = p.q + p.evt;
    return p.demande = (async () => {
      if (p.q === "bataille") { const j = new Journee(await prendre("/journee/" + p.evt)); this.prets.set(cle, j); this.caler(p, j); }
      else if (p.q === "nouvelle") this.prets.set(cle, await demander("/nouvelle/" + p.evt));
      else for (const [, g, l] of p.v) if (g === MAISON || g === SUIVRE) { if (!Villes.faites.get(l)) await Villes.demander(l); break; }
    })().catch(e => { p.demande = null; console.error(e); });
  }
  /// Le registre dit à quelle minute il tombe, la page à quelle seconde : le ralenti se cale sur elle.
  caler(p, j) { const i = j.par.get(p.qui); if (i === undefined || !p.m || j.chute[i] > 1e8) return; const k = j.chute[i] - p.m; for (const x of p.t) if (x[1] >= p.m) x[1] += k; p.piste = new Piste([p]); }

  // ---------- Montrer ----------

  poser(dt = 0) {
    const saute = this.saute, k = this.rang(this.t); this.saute = false;
    if (k !== this.k) { if (this.manque(k)) { this.preparer(k)?.then(() => { this.saute = true; sale = true; }); return; } this.changer(k); }
    const p = this.plan(), s = this.t - p.u, d = p.piste.date(this.t), avant = p.piste.date(this.t - .25); this.vite = (d - avant) / Math.min(.25, Math.max(this.t, .01));
    // Le monde entier, ou une seule journée.
    if (p.q === "bataille") { const j = Scene; j.t = borner(d, j.debut, j.bout); j.souffle += dt * Math.min(1, this.vite * 6); this.date = j.d.date; }
    else if (p.q === "nouvelle") { Scene.t = borner(d, 0, Scene.bout); Scene.voir = doux(0, 1.4, s); this.date = Scene.d.date; }
    else { this.date = d; Temps.aller(d); Temps.vitesse = Math.max(this.vite, .01); Temps.joue = this.vite > .8; duree = borner(this.vite * 1.1, 10, 400); }
    this.regarder(p, dt, saute);
    this.ecrans(p, s); this.lire(p, s);
    // Ce qui vient : la journée suivante, et les gens de la rue où l'on va descendre.
    for (let i = k; i < Math.min(k + 5, this.plans.length); i++) if (this.plans[i].u - this.t < (this.plans[i].q === "bataille" ? 60 : 18)) this.preparer(i);
    this.peupler(k); sale = true;
  }
  /// Un plan finit, un autre commence.
  changer(k) {
    this.quitterLaScene(); this.k = k; const p = this.plan();
    if (p.q === "bataille") { Scene = this.prets.get(p.q + p.evt); Scene.suit = false; }
    else if (p.q === "nouvelle") { const d = this.prets.get(p.q + p.evt); E.aller(d.date); Temps.date = d.date; Scene = new Nouvelle({ ...d, dits: [] }); Scene.suit = false; Scene.toutes = 1; }
    this.choisir(); if (Scene) { Temps.joue = false; Temps.date = Scene.d.date; }
  }
  /// Celui qu'on suit. Pendant une pause, on a pu en choisir un autre : le film reprend le sien.
  choisir() { const p = this.plan(); if (!p) return; Gens.choisi = p.qui; if (p.q === "bataille" && Scene) Scene.choisi = Scene.par.get(p.qui) ?? -1; }
  quitterLaScene() { if (Scene?.tSait) { peintre.g.deleteTexture(Scene.tSait); } Scene = null; }
  /// Les gens d'une ville ne tiennent en mémoire qu'une ville à la fois : on les appelle juste avant d'y descendre.
  peupler(k) {
    if (Temps.joue && this.vite > 40 || Scene) return;
    for (const p of [this.plans[k], this.plans[k + 1]]) for (const [u, g, l, q] of p?.v || []) if (g === MAISON || g === SUIVRE) {
      const d = p.piste.date(p.u + u), loin = p.u + u - this.t; if (loin > 7 || loin < -2 && Gens.l === l || Gens.encours || Gens.l === l && Math.abs(Gens.d - d) < 6) return;
      if (Villes.faites.get(l)) Gens.chercher(l, Math.floor(d)).then(() => this.places.delete(q)); return;
    }
  }
  /// Où est une cible en ce moment, en kilomètres.
  viser([, g, a, b], dt, saute) {
    if (g === POINT) return [a, b];
    if (g === LIEU) return [M.lx[a], M.ly[a]];
    if (g === MAISON || g === SUIVRE) return this.chez(a, b, g, dt, saute);
    if (g === TROUPE) return this.marcher(b);
    if (g === CHAMP) { const j = this.prets.get("bataille" + b); return j ? j.lieu : [M.lx[a], M.ly[a]]; }
    const j = Scene; if (!(j instanceof Journee)) return [V.x, V.y];
    const i = g === HOMME ? j.par.get(b) : -1, o = g === PRE || i === undefined ? [a, g === PRE ? b : 0] : j.place_(i, j.t), [c, d] = j.d.vers; return [j.lieu[0] + (-d * o[0] + c * o[1]) * .001, j.lieu[1] + (c * o[0] + d * o[1]) * .001];
  }
  /// La porte de quelqu'un, ou lui dans la rue. Quand on ne sait pas encore, le milieu du village ; puis on y glisse.
  chez(l, qui, g, dt, saute) {
    const p = this.places.get(qui) || { x: 0, y: 0, neuf: true }, q = Gens.l === l ? Gens.tous.find(q => q.p[0] === qui) : null; this.places.set(qui, p);
    if (q) {
      // Il sort de chez lui quand on arrive devant sa porte.
      if (!q.sorti) { q.sorti = true; const dehors = q.tour - 2 * q.marche; q.phase = 1 + dehors * .4 / q.tour - (performance.now() / 1000 % q.tour) / q.tour - (q.but === "porte" ? .02 : -.004); }
      const o = g === SUIVRE && Gens.ou(q, performance.now() / 1000) || p.vu && g === SUIVRE && p.vu || q.la, k = saute || p.neuf && V.e < 300 ? 1 : 1 - Math.exp(-dt * 3); if (g === SUIVRE) p.vu = o; p.x += (o[0] - p.x) * k; p.y += (o[1] - p.y) * k; p.neuf = false;
    }
    return [M.lx[l] + p.x, M.ly[l] + p.y];
  }
  /// Où est une troupe à cette date, d'une halte à la suivante.
  marcher(e) {
    const a = Armees.toutes.find(a => a.evt === e); if (!a) return [V.x, V.y]; const v = a.v; let k = 0; while (k < v.length - 1 && v[k + 1][0] <= this.date) k++;
    const [t, l] = v[k], n = v[Math.min(k + 1, v.length - 1)], q = n[0] > t ? borner((this.date - t) / (n[0] - t), 0, 1) : 0; return [entre(M.lx[l], M.lx[n[1]], q), entre(M.ly[l], M.ly[n[1]], q)];
  }
  regarder(p, dt, saute) {
    if (this.libre || !p.piste.haut) return;
    const [a, b, q] = p.piste.ou(this.t), A = this.viser(a, dt, saute), B = b === a ? A : this.viser(b, dt, saute); let e = Math.min(V.l, V.h * 1.6) / Math.exp(p.piste.haut(this.t)), x = entre(A[0], B[0], q), y = entre(A[1], B[1], q);
    // Quand on rend la carte au film, il ne saute pas : il y revient.
    const r = this.retour; if (r) { const k = doux(0, 1100, performance.now() - r.u); x = entre(r.x, x, k); y = entre(r.y, y, k); e = r.e * (e / r.e) ** k; if (k >= 1) this.retour = null; }
    V.x = x; V.y = y; V.e = e; tenir();
  }

  // ---------- Écrire ----------

  /// Le noir, le titre et le générique.
  ecrans(p, s) {
    const f = $("#film"), noir = p.q === "carton" ? 1 - doux(p.dure - 1.5, p.dure, s) : p.q === "generique" ? .86 * doux(0, 2.5, s) : 0;
    f.querySelector(".noir").style.opacity = noir;
    const c = f.querySelector(".carton"); c.hidden = p.q !== "carton"; if (!c.hidden) p.dits.forEach(([de, a, x], i) => { const h = c.children[i]; if (h.textContent !== x) h.textContent = x; h.style.opacity = Math.min(doux(de, de + 1.4, s), 1 - doux(a - .9, a, s)); });
    const g = f.querySelector(".defile"); g.hidden = p.q !== "generique";
    if (!g.hidden) { if (!g.childElementCount) for (const [a, b] of this.d.generique) { const li = fabriquer("li"); li.append(phrase(fabriquer("span"), a), fabriquer("small", "", b)); g.append(li); } g.style.transform = `translateY(${entre(V.h, -g.offsetHeight, s / p.dure)}px)`; }
  }
  /// La phrase du moment, en fondu.
  lire(p, s) {
    const c = $("#dit"), o = c.firstElementChild, d = p.q === "carton" ? null : p.dits.find(d => s >= d[0] && s < d[1] + .36); c.hidden = !d; if (!d) return;
    if (o.dataset.s !== d[2]) { o.dataset.s = d[2]; o.textContent = ""; phrase(o, d[2]); } o.classList.toggle("eux", d[3] === 1); o.style.opacity = this.joue ? Math.min(doux(d[0], d[0] + .35, s), 1 - doux(d[1], d[1] + .35, s)) : 1;
  }
  titre() { const p = this.plan(); if (p?.q === "carton" || p?.q === "generique" || this.date < M.debut) return ["", ""]; return Scene ? Scene.titre() : null; }
  /// La place du nom sur le fil : les autres l'évitent.
  boites() { const f = this.fil_; return f && f.voir > .1 ? [[f.x, f.y - 21, f.s.length * 8.6 + 14, 24], [f.x, f.y, 18, 18]] : []; }
  /// Le fil d'or : de village en village, d'un parent à son enfant.
  suivreLeFil() {
    const p = this.plan(), d = this.date, v = this.fil, voir = this.k < 2 || p.q === "generique" || p.q === "bataille" ? 0 : 1 - doux(70, 190, V.e); this.fil_ = null; if (voir <= 0) return; let n = 0; while (n < v.length - 1 && v[n + 1][0] <= d) n++;
    const ici = l => [versX(M.lx[l]), versY(M.ly[l])], arc = (a, b, q) => { const [x0, y0] = ici(a), [x1, y1] = ici(b), mx = (x0 + x1) / 2 - (y1 - y0) * .16, my = (y0 + y1) / 2 + (x1 - x0) * .16, cx = entre(x0, mx, q), cy = entre(y0, my, q), ex = entre(cx, entre(mx, x1, q), q), ey = entre(cy, entre(my, y1, q), q); plume.beginPath(); plume.moveTo(x0, y0); plume.quadraticCurveTo(cx, cy, ex, ey); return [ex, ey]; };
    plume.lineCap = "round"; const tracer = (a, vif) => { plume.strokeStyle = `rgba(20,14,6,${.45 * a * voir})`; plume.lineWidth = 4.6; plume.stroke(); plume.strokeStyle = `rgba(255,${Math.round(204 + 20 * vif)},${Math.round(96 + 50 * vif)},${a * voir})`; plume.lineWidth = 1.9; plume.stroke(); };
    for (let i = 1; i <= n; i++) if (v[i][1] !== v[i - 1][1]) { const k = Math.exp(-(d - v[i][0]) / 1100); arc(v[i - 1][1], v[i][1], 1); tracer(.22 + .68 * k, k); }
    // On ne sait que les jours où ils sont quelque part ; entre deux, on les fait partir au dernier moment.
    let [x, y] = ici(v[n][1]); const s = v[n + 1]; if (s && s[1] !== v[n][1]) { const long = Math.min(30, (s[0] - v[n][0]) * .6), q = doux(s[0] - long, s[0], d); if (q > 0) { [x, y] = arc(v[n][1], s[1], q); tracer(.9, 1); } }
    const [, nom, ne] = this.d.famille[v[n][2]], mois = Math.floor(d - ne), a = Math.floor(mois / 12), age = mois < 12 ? "nouveau-né" : a === 1 ? "un an" : `${a} ans`, femme = this.d.famille[v[n][2]][4];
    this.fil_ = { x, y, voir, s: `${nom}, ${mois < 12 && femme ? "nouveau-née" : age}` };
  }
  ecrireLeFil() {
    const f = this.fil_; if (!f) return; const g = plume.createRadialGradient(f.x, f.y, 0, f.x, f.y, 17); g.addColorStop(0, `rgba(255,220,130,${.6 * f.voir})`); g.addColorStop(1, "rgba(255,220,130,0)"); plume.fillStyle = g; plume.fillRect(f.x - 17, f.y - 17, 34, 34);
    plume.globalAlpha = f.voir; plume.beginPath(); plume.arc(f.x, f.y, 4.6, 0, 7); plume.fillStyle = "#ffe09a"; plume.fill(); plume.strokeStyle = "rgba(40,24,6,.8)"; plume.lineWidth = 1.4; plume.stroke(); plume.globalAlpha = 1; ecrire(f.s, f.x, f.y - 21, 17, { police: RECIT, coul: "#ffe6ae", voir: f.voir });
  }
  /// La frise du film : la courbe des vivants, étirée là où l'on s'arrête, et le nom des chapitres.
  frise(p, l, h) {
    const x = t => 12 + t / this.bout * (l - 24), sol = h - 15, haut = sol - 18;
    if (!this.courbe) { this.courbe = []; let d = 0; for (let i = 0; i <= 300; i++) { const t = this.bout * i / 300, q = this.plans[this.rang(t)]; if (q.q !== "bataille" && q.q !== "nouvelle") d = q.piste.date(t); this.courbe.push([t, E.population(Math.max(d, M.debut))]); } this.plus = Math.sqrt(Math.max(...this.courbe.map(c => c[1]))); }
    p.beginPath(); p.moveTo(x(0), sol); for (const [t, n] of this.courbe) p.lineTo(x(t), sol - Math.sqrt(n) / this.plus * haut); p.lineTo(x(this.bout), sol); p.closePath(); p.fillStyle = "#2b3a4b"; p.fill();
    const c = this.chapitres, s = Frise.survol, sous = s === null ? null : c.findLast(q => q.u <= s) || c[0], ici = c.findLast(q => q.u <= this.t) || c[0]; p.font = `11px ${OUTIL}`; p.textBaseline = "alphabetic"; let libre = -99;
    if (sous) { const f = c[c.indexOf(sous) + 1]?.u ?? this.bout; p.fillStyle = "rgba(233,196,106,.13)"; p.fillRect(x(sous.u), 0, x(f) - x(sous.u), sol); }
    for (const q of c) { p.fillStyle = q.u <= this.t ? "#e9c46a" : "#7d8b99"; p.fillRect(x(q.u) - .5, sol - haut - 4, 1, haut + 4); const a = String(an(this.arrivee(q))), w = p.measureText(a).width; if (x(q.u) > libre + 8 && q.q !== "generique") { p.textAlign = "left"; p.fillStyle = "#9aa7b4"; p.fillText(a, x(q.u), h - 3); libre = x(q.u) + w; } }
    p.fillStyle = "rgba(15,23,32,.55)"; p.fillRect(x(this.t), 0, x(this.bout) - x(this.t), sol); p.fillStyle = "#e9c46a"; p.fillRect(x(this.t) - .75, 0, 1.5, sol); p.beginPath(); p.arc(x(this.t), sol, 4.5, 0, 7); p.fill();
    const m = Math.floor((sous ? s : this.t) / 60), dit = `${(sous || ici).titre} · ${m} min ${String(Math.floor((sous ? s : this.t) % 60)).padStart(2, "0")}`; p.font = `600 12px ${OUTIL}`; const w = p.measureText(dit).width + 14, q = borner(x(sous ? s : this.t), w / 2 + 4, l - w / 2 - 4); p.fillStyle = sous ? "#e8e4da" : "rgba(30,42,56,.9)"; p.fillRect(q - w / 2, 0, w, 18); p.fillStyle = sous ? "#1e2a38" : "#e8e4da"; p.textAlign = "center"; p.textBaseline = "middle"; p.fillText(dit, q, 9.5);
  }
  /// L'année où un chapitre s'arrête : celle qu'on y va voir.
  arrivee(q) { const t = q.t; return t[t.length - 1][1] > M.debut - 1 ? t[t.length - 1][1] : M.debut; }

  // ---------- Entrer et sortir ----------

  entrer() {
    Temps.arreter(); if (Scene) Scene.sortir(); fermer(); Seance = this; document.body.classList.add("film"); $("#sortir").textContent = "Quitter le film"; $("#film").hidden = false; Frise.survol = null; this.dire(); $("#jouer").textContent = "Lire";
    this.bouge = () => this.secouer(); addEventListener("pointermove", this.bouge); addEventListener("keydown", this.bouge); sale = true;
  }
  /// On a tout vu : la page de l'enfant qui est au bout.
  finir() { const [qui] = this.d.famille[this.d.famille.length - 1]; this.sortir("p" + qui); }
  sortir(page = "x0") {
    clearTimeout(this.repos); removeEventListener("pointermove", this.bouge); removeEventListener("keydown", this.bouge); this.quitterLaScene(); Seance = null; document.body.classList.remove("film", "calme"); $("#film").hidden = true; $("#film .defile").textContent = ""; $("#dit").hidden = true; $("#dit p").className = ""; $("#dit p").style.opacity = ""; delete $("#dit p").dataset.s;
    Gens.choisi = 0; Temps.joue = false; Temps.vitesse = 72; Temps.dire(); $("#jouer").textContent = "Lire"; Frise.survol = null; sale = true; lire(page, page !== "x0").then(() => { if (page === "x0") toutVoir(1600); });
  }
  adresse() { return "f=" + this.t.toFixed(1); }
}

/// Dit quelque chose en bas de l'écran pendant qu'on attend.
function annoncer(s) { const p = $("#dit p"); p.textContent = s; delete p.dataset.s; p.style.opacity = 1; $("#dit").hidden = !s; }
Gestes.film = async (t, _, vite) => {
  annoncer(`On cherche une famille parmi ${milliers(M.nes)} vies.`);
  const d = await demander("/film"); annoncer(""); if (!d) return null;
  const f = new Film(d); f.entrer(); f.aller(+t || 0); if (vite) { await f.preparer(f.rang(f.t)); f.poser(); } else f.jouer(); return f;
};
