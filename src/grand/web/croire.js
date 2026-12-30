// La carte qu'on croit : le monde tel qu'on se le raconte dans un village, sur un parchemin qu'on déroule par-dessus le vrai.
//
// Repères : le serveur dit qui a rapporté quoi, et quand (`croire.rs`). `Croyance.aller(date)` en tire, pour chaque lieu, le jour dont date ce qu'on en sait, et l'état du lieu ce jour-là : un village mort depuis y vit encore. `Croire` tient le rideau, la page et la souris ; `parchemin.js` dessine.

/// Ce qu'on sait d'un lieu quand personne n'a eu besoin de le raconter : on y va soi-même, ou l'on en tient le compte. Et ce qu'on ne sait pas.
const PRES = -1, A_NOUS = -2, RIEN = -3;

class Croyance {
  constructor(q) {
    Object.assign(this, q); const n = this.n = M.lx.length, c = this.lieu, f = this.feuille = new Feuille(c);
    Object.assign(this, { d: NaN, change: 0, ou: new Int32Array(n).fill(-1), rang: new Int32Array(n).fill(RIEN), quand: new Int32Array(n), tete: new Uint16Array(n).fill(NUL), gens: new Float32Array(n), vit: new Uint8Array(n) });
    // Les cases d'où l'on compte, comme dans `Carte::distance()`.
    const k = l => [M.lx[l] / F.pas | 0, M.ly[l] / F.pas | 0], [a, b] = k(c); this.km = Uint16Array.from({ length: n }, (_, l) => { const [x, y] = k(l); return Math.sqrt((x - a) ** 2 + (y - b) ** 2) * F.pas; });
    // Où chaque lieu est sur le papier, et les mailles qu'on dessine en parlant de lui.
    this.x = new Float32Array(n); this.y = new Float32Array(n); for (let l = 0; l < n; l++) [this.x[l], this.y[l]] = f.fausser(M.lx[l], M.ly[l]);
    Object.assign(this, f.signes()); this.papier = new Uint8Array(f.l * f.h * 4); this.siecles = this.par.length / n; this.noms = new Noms(this, this.x, this.y);
    // Les mailles qu'on noircit en parlant de chacun, et combien.
    const R = 2.3, ou = [], poids = []; this.debut = new Uint32Array(n + 1);
    for (let l = 0; l < n; l++) { const u = this.x[l] / f.c - .5, v = this.y[l] / f.c - .5; for (let j = Math.max(Math.ceil(v - R), 0); j <= Math.min(v + R, f.h - 1); j++) for (let i = Math.max(Math.ceil(u - R), 0); i <= Math.min(u + R, f.l - 1); i++) { const w = (1 - Math.hypot(i - u, j - v) / R) * 255; if (w > 0) { ou.push(4 * (j * f.l + i)); poids.push(w); } } this.debut[l + 1] = ou.length; }
    this.mailles = Uint32Array.from(ou); this.poids = Uint8Array.from(poids); this.dernier = new Int32Array(M.siege.length);
    this.verre = new Map(); for (let i = 0; i < M.v_case.length; i++) this.verre.set(M.v_case[i], M.v_date[i]);
    // Ce qu'ils ont su du monde, siècle après siècle.
    this.part = []; for (let d = M.fonde[c] + 1; d < Math.min(M.mort[c], M.fin); d += 60) { this.savoir(d); this.part.push([d, this.connus / Math.max(this.vrais, 1)]); }
  }
  /// L'état d'un lieu à une date : qui le tient, et combien ils y sont.
  teteEn(l, d) { let a = E.tDebut[l], b = E.tDebut[l + 1]; const bas = a; while (a < b) { const m = (a + b) >> 1; if (M.t_date[E.tOrdre[m]] <= d) a = m + 1; else b = m; } return a === bas ? NUL : M.t_tete[E.tOrdre[a - 1]]; }
  /// L'état noté d'un pays à une date, comme `Epoque.pays()`.
  paysEn(k, d) { let a = E.pDebut[k], b = E.pDebut[k + 1]; const bas = a, haut = b; while (a < b) { const m = (a + b) >> 1; if (M.p_date[E.pOrdre[m]] <= d) a = m + 1; else b = m; } return bas === haut ? -1 : E.pOrdre[Math.max(a - 1, bas)]; }
  /// Le nom d'un pays, tel qu'on l'appelait la dernière fois qu'on a su quelque chose de sa capitale.
  /// Si l'on n'a jamais entendu parler de sa capitale, on tient son nom d'un de ses villages.
  nomPays(k) { const s = M.siege[k], p = this.paysEn(k, this.rang[s] === RIEN ? this.dernier[k] || this.d : this.quand[s]); return p < 0 ? "" : M.noms_pays[M.p_nom[p]]; }

  /// Pour chaque lieu, le jour dont date ce qu'on en croit. La même règle que `Loupe::vu()`.
  savoir(d) {
    const { n, lieu: c, ou, rang, quand, km, s_debut, s_date } = this, [i, j, t] = E.entreComptes(d), g = M.c_gens[(t > .5 ? j : i) * n + c], pres = 14 + Math.floor(Math.floor(Math.sqrt(g)) * 35 / 100);
    const h = this.teteEn(c, d), mien = h !== NUL && M.siege[h] === c ? h : -1; let connus = 0, vrais = 0;
    for (let l = 0; l < n; l++) {
      let k = ou[l]; const bas = s_debut[l], haut = s_debut[l + 1]; if (k < bas - 1 || k >= haut) k = bas - 1;
      while (k + 1 < haut && s_date[k + 1] <= d) k++; while (k >= bas && s_date[k] > d) k--; ou[l] = k;
      if (km[l] <= pres) { rang[l] = PRES; quand[l] = d - (km[l] >> 3); } else if (mien >= 0 && this.teteEn(l, d) === mien) { rang[l] = A_NOUS; quand[l] = d - d % 12 - 1; }
      else if (k >= bas && d - s_date[k] < this.oubli) { rang[l] = k; quand[l] = s_date[k]; } else rang[l] = RIEN;
      if (M.fonde[l] <= d && d < M.mort[l]) vrais++; if (rang[l] !== RIEN && M.fonde[l] <= quand[l] && quand[l] < M.mort[l]) connus++;
    }
    Object.assign(this, { connus, vrais });
  }
  aller(d) {
    // Avant qu'on s'y installe, il n'y a personne pour croire quoi que ce soit ; après le dernier, il reste sa dernière carte.
    const c = this.lieu, mois = borner(Math.floor(d), M.fonde[c] + 1, M.mort[c] - 1); if (mois === this.d) return false;
    const suite = mois > this.d && mois - this.d < 72, avant = suite ? [this.rang.slice(), this.quand.slice()] : null; this.d = mois; this.savoir(mois);
    const { n, rang, quand, vit, tete, gens, dernier } = this; dernier.fill(0); let vu = NaN, a, b, t;
    for (let l = 0; l < n; l++) {
      const q = quand[l]; vit[l] = rang[l] !== RIEN && M.fonde[l] <= q && q < M.mort[l] ? 1 : 0; if (!vit[l]) { gens[l] = 0; tete[l] = NUL; continue; }
      if (q !== vu) { vu = q; [a, b, t] = E.entreComptes(q); } gens[l] = Math.max(entre(M.c_gens[a * n + l], M.c_gens[b * n + l], t), 40); const h = tete[l] = this.teteEn(l, q); if (h !== NUL && q > dernier[h]) dernier[h] = q;
    }
    this.noircir(); this.change++; if (avant) this.arrivees(...avant); return true;
  }
  /// Ce qui se dessine sur chaque maille : là où l'on connaît quelqu'un, et d'une encre aussi vieille que la nouvelle.
  noircir() {
    const { papier: p, vit, quand, genre, taille, debut, mailles, poids, feuille: { l, h } } = this; for (let k = 0; k < l * h; k++) { p[4 * k] = 0; p[4 * k + 1] = 255; p[4 * k + 2] = genre[k]; p[4 * k + 3] = taille[k]; }
    for (let q = 0; q < this.n; q++) {
      if (!vit[q]) continue; const age = borner((this.d - quand[q]) / this.oubli, 0, 1) * 255;
      for (let i = debut[q]; i < debut[q + 1]; i++) { const k = mailles[i], w = poids[i]; if (w > p[k]) p[k] = w; if (w > 50 && age < p[k + 1]) p[k + 1] = age; }
    }
    // Le Verre avance, et eux le croient encore là où on le leur a dit.
    if (this.verre.size) for (let k = 0; k < l * h; k++) { if (p[4 * k] < 40) continue; const [a, b] = this.vraies(k), v = this.verre.get(b * (F.l / F.pas) + a); if (v !== undefined && v <= this.d - p[4 * k + 1] / 255 * this.oubli) p[4 * k + 2] = 9; }
  }
  /// La case du monde que montre une maille du papier.
  vraies(k) { if (!this.la) { const { l, h, c } = this.feuille; this.la = Array.from({ length: l * h }, (_, i) => { const [x, y] = this.feuille.vrai((i % l + .5) * c, ((i / l | 0) + .5) * c); return [borner(x / F.pas | 0, 0, F.l / F.pas - 1), borner(y / F.pas | 0, 0, F.h / F.pas - 1)]; }); } return this.la[k]; }
  /// Combien on en sait en un point du papier : de zéro à un.
  connu(x, y) { const { l, h, c } = this.feuille, i = x / c | 0, j = y / c | 0; return i < 0 || j < 0 || i >= l || j >= h ? 0 : this.papier[4 * (j * l + i)] / 255; }

  /// Par où l'on arrive de ce lieu, étape par étape, sur le papier.
  chemin(l, d) {
    const s = borner(Math.floor((d - DEBUT) / 1200), 0, this.siecles - 1) * this.n, v = [[this.x[l], this.y[l]]]; let k = l;
    for (let i = 0; i < 600; i++) { const q = this.par[s + k]; if (q === NUL || q === k) break; k = q; v.push([this.x[k], this.y[k]]); if (k === this.lieu) break; }
    return k === this.lieu ? v : [v[0], [this.x[this.lieu], this.y[this.lieu]]];
  }
  /// Tous les chemins par où quelqu'un est venu raconter ce qu'on croit : de quel lieu, vers lequel, et combien le trait se courbe.
  voies() {
    if (this.vues === this.change) return this.traits; const vus = new Set(), v = []; this.vues = this.change;
    for (let l = 0; l < this.n; l++) {
      const r = this.rang[l]; if (r < 0 || this.s_sorte[r] > 1) continue; const s = borner(Math.floor((this.quand[l] - DEBUT) / 1200), 0, this.siecles - 1) * this.n;
      for (let a = l, i = 0; i < 600 && a !== this.lieu; i++) { const b = this.par[s + a], cle = a * 65536 + b; if (b === NUL || b === a || vus.has(cle)) break; vus.add(cle); v.push([a, b, (des(cle)() - .5) * .34]); a = b; }
    }
    return this.traits = v;
  }
  /// Qui vient d'arriver, et ce qu'on ne savait pas avant lui.
  arrivees(rang, quand) {
    const par = new Map(); for (let l = 0; l < this.n; l++) { const r = this.rang[l]; if (r < 0 || r === rang[l] || !this.vit[l] || rang[l] !== RIEN && this.quand[l] - quand[l] < 240) continue; const q = this.s_qui[r], x = par.get(q) || { qui: q, date: this.quand[l], n: 0, loin: 0, lieu: l, sorte: this.s_sorte[r] }; x.n++; if (this.s_sorte[r] < 2 || this.km[l] > x.loin && x.sorte > 1) { x.lieu = l; x.loin = this.km[l]; x.sorte = this.s_sorte[r]; } par.set(q, x); }
    const x = [...par.values()].filter(x => x.n >= 5).sort((a, b) => b.n - a.n)[0]; if (x) Croire.arriver(x);
  }
}

const Croire = {
  q: null, rideau: null, venu: null, vise: -1, lue: NaN, attend: 0, places: null, temoins: new Map(),
  get x() { return this.rideau ? this.rideau.x : 1; },
  /// La voit-on, en ce moment ?
  get vue() { return !!this.q && !Scene && this.x < .999; },
  sur(px) { return this.vue && px > this.x * V.l; },

  async ouvrir(l, vite) {
    if (this.q?.lieu !== l) { article.classList.add("vient"); const q = await prendre("/croire/" + l).catch(() => null); article.classList.remove("vient"); if (!q) return; this.fermer(); this.q = new Croyance(q); }
    const q = this.q; Temps.arreter(); Temps.aller(borner(Temps.date, M.fonde[l] + 1, M.mort[l] - 1)); E.aller(Temps.date); q.aller(Temps.date);
    if (!this.rideau) { this.rideau = new Rideau("parchemin", "Ce qui est", "Ce qu'on croit " + q.a, () => this.poser()); this.rideau.poser(1); document.body.classList.add("croit"); Frise.fond = null; }
    await this.lire(); if (vite) return; await this.regarder(1500); await this.rideau.tirer(0, 1900);
    // Le parchemin une fois déroulé, on en soulève un coin : dessous, c'est le vrai.
    await new Promise(r => setTimeout(r, 1700)); if (this.q === q && this.x === 0 && !this.rideau.touche) this.rideau.tirer(.36 * (V.l - pris()) / V.l, 1300);
  },
  fermer() { if (!this.q) return; this.rideau?.fermer(); Object.assign(this, { q: null, rideau: null, venu: null, vise: -1, places: null, lue: NaN }); document.body.classList.remove("croit"); this.poser(); Frise.fond = null; sale = true; retenir(); },
  /// L'année s'écrit à l'encre si le papier est dessous, et ne compte alors que ce qu'on y connaît.
  dessous: false,
  poser() { const c = this.q ? this.q.feuille.c : 0, d = this.vue && this.x < .02 && versX(-c) < 30 && versY(-c) < 20 && versX(F.l) > 380; if (d === this.dessous) return; this.dessous = d; document.body.classList.toggle("sur-papier", d); direOu(Temps.date); },
  /// Prend de la hauteur, juste assez pour voir où s'arrête ce qu'on sait.
  regarder(duree) {
    const { q } = this; let b = [q.x[q.lieu] - 60, q.y[q.lieu] - 45, q.x[q.lieu] + 60, q.y[q.lieu] + 45]; for (let l = 0; l < q.n; l++) if (q.vit[l]) b = [Math.min(b[0], q.x[l]), Math.min(b[1], q.y[l]), Math.max(b[2], q.x[l]), Math.max(b[3], q.y[l])];
    const cote = pris(), m = q.feuille.S * 3, e = borner(Math.min((V.l - cote) / (b[2] - b[0] + 2 * m), (V.h - 110) / (b[3] - b[1] + 2 * m)), Math.min((V.l - cote) / F.l, (V.h - 96) / F.h), 9);
    return voler(borner((b[0] + b[2]) / 2, 0, F.l) + cote / 2 / e, borner((b[1] + b[3]) / 2, 0, F.h) + 45 / e, e, duree);
  },
  /// La page : ce qu'on y croit, et ce qui est.
  async lire() { const q = this.q, d = q.d; this.lue = d; const f = await demander(`/croit/${q.lieu}/${d}`); if (f && this.q === q) montrerFiche(f, "croit-" + q.lieu); },
  /// Le temps a passé : la page se relit quand il s'arrête.
  suivre(d) {
    const { q } = this; if (!q) return; if (q.aller(d)) this.vise = -1; if (Temps.joue || Scene || q.d === this.lue || this.x >= .999 || Pages.ici?.j !== "croit-" + q.lieu) return;
    clearTimeout(this.attend); this.attend = setTimeout(() => { if (this.q === q && !Temps.joue && q.d !== this.lue && Pages.ici?.j === "croit-" + q.lieu) this.lire(); }, 420);
  },
  /// Ce que dit le témoin, demandé une fois.
  temoin(k) { const { q, temoins } = this, cle = `${q.s_qui[k]}/${q.s_sorte[k]}/${q.s_date[k]}`; if (!temoins.has(cle)) { temoins.set(cle, null); demander("/temoin/" + cle).then(s => { temoins.set(cle, (s || "").replace(/⟦[^|]*\|([^⟧]*)⟧/g, "$1")); sale = true; if (this.main) this.survoler(...this.main); }); } return temoins.get(cle); },
  arriver(x) { if (this.venu && performance.now() - this.venu.t < 1500 || Temps.vitesse > 130) return; x.k = this.q.ou[x.lieu]; x.t = performance.now(); this.temoin(x.k); this.venu = x; },

  // ---------- La souris ----------

  /// Le lieu connu le plus proche de ce point du papier.
  proche(px, py) { const { q } = this, [x, y] = monde(px, py); let m = -1, d = 1e9; for (let l = 0; l < q.n; l++) { if (!q.vit[l]) continue; const k = Math.hypot(q.x[l] - x, q.y[l] - y); if (k < d) { d = k; m = l; } } return m < 0 ? null : { lieu: m, loin: d }; },
  survoler(px, py) {
    this.main = [px, py]; const { q } = this, b = $("#bulle"), s = this.proche(px, py), [x, y] = monde(px, py), dit = []; let titre;
    if (x < 0 || y < 0 || x > F.l || y > F.h) { this.quitter(); return; }
    if (!s || q.connu(x, y) < .12 && s.loin * V.e > 12) { titre = "On n'en sait rien"; dit.push("Personne d'ici n'y est allé, ou personne ne s'en souvient."); if (this.vise !== -1) { this.vise = -1; sale = true; } }
    else {
      const l = s.lieu, k = q.rang[l], h = q.tete[l], pays = h === NUL ? "sans maître" : a_(q.nomPays(h)), g = q.gens[l]; titre = M.noms_lieux[l];
      dit.push(`${k === PRES || k === A_NOUS ? "" : "On y croit "}${milliers(g)} personnes, ${pays}.`, k === PRES ? l === q.lieu ? "C'est ici." : "On y va soi-même." : k === A_NOUS ? "Compté l'hiver dernier." : this.temoin(k) || "…");
      // Et ce qui est.
      const vrai = E.vit[l], t = E.tete[l], n = E.gens[l]; if (k >= 0) dit.push(!vrai ? `En vérité, il n'y a plus personne depuis ${an(M.mort[l])}.` : t !== h ? `En vérité, ${t === NUL ? "il n'est plus à personne" : "il est " + a_(E.nomPays(t))}.` : n > g * 2 || n * 2 < g ? `En vérité, ils sont ${milliers(n)}.` : "");
      if (this.vise !== l) { this.vise = l; sale = true; }
    }
    const t = fabriquer("strong", "", titre); b.replaceChildren(t, ...dit.filter(Boolean).map(s => fabriquer("span", s.startsWith("En vérité") ? "vrai" : "", s))); carte.classList.toggle("vise", this.vise >= 0); poserLaBulle(px, py);
  },
  quitter() { this.main = null; if (this.vise !== -1) { this.vise = -1; sale = true; } $("#bulle").hidden = true; carte.classList.remove("vise"); },
  cliquer(px, py) { this.survoler(px, py); if (this.vise >= 0) lire("l" + this.vise); else if (Pages.ici?.j !== "croit-" + this.q.lieu) this.lire(); },

  // ---------- Peindre ----------

  preparer(p) {
    const g = p.g, { l, h } = this.q.feuille; this.papier = p.programme(FOND_V, PAPIER_F); this.encre = p.programme(ENCRE_V, ENCRE_F);
    this.tSu = p.texture(l, h, g.RGBA8, g.RGBA, g.UNSIGNED_BYTE, null, true); this.lieux = new Float32Array(1024 * p.rang * 4); this.tLieux = p.texture(1024, p.rang, g.RGBA32F, g.RGBA, g.FLOAT, this.lieux);
  },
  /// Le papier, à droite du rideau, par-dessus la terre.
  peindre(p, vue, r, prendre_) {
    if (!this.papier) this.preparer(p); const g = p.g, { q } = this, L = p.toile.width, H = p.toile.height, x = Math.round(this.x * L);
    if (this.mise !== q || this.fraiche !== q.change) {
      this.mise = q; this.fraiche = q.change; g.bindTexture(g.TEXTURE_2D, this.tSu); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, q.feuille.l, q.feuille.h, g.RGBA, g.UNSIGNED_BYTE, q.papier);
      for (let l = 0; l < q.n; l++) { const i = 4 * l; this.lieux[i] = M.lx[l]; this.lieux[i + 1] = M.ly[l]; this.lieux[i + 2] = q.vit[l] ? q.tete[l] : -1; this.lieux[i + 3] = q.gens[l]; } g.bindTexture(g.TEXTURE_2D, this.tLieux); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, 1024, p.rang, g.RGBA, g.FLOAT, this.lieux);
    }
    g.enable(g.SCISSOR_TEST); g.scissor(x, 0, L - x, H); g.clearColor(.059, .09, .125, 1); g.clear(g.COLOR_BUFFER_BIT); g.enable(g.BLEND); g.blendFunc(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA);
    let u = prendre_(this.papier); [["uZ", p.tZ], ["uLac", p.tLac], ["uLieux", this.tLieux], ["uPays", p.tPays], ["uCand", p.tCand], ["uSu", this.tSu]].forEach(([n, t], i) => { g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, t); g.uniform1i(u[n], i); });
    // Une main ne suit pas une côte au kilomètre près.
    q.feuille.dire(g, u); g.uniform1i(u.uLod, borner(Math.round(Math.log2(q.feuille.S)) - 2, 1, 3)); g.uniform1f(u.uBord, x); g.uniform1f(u.uRatio, vue.ratio); g.uniform1f(u.uTeinter, Calques.pays ? 1 : 0); g.uniform1f(u.uChoisi, r.choisi ?? -1);
    g.bindVertexArray(p.vide); g.drawArrays(g.TRIANGLES, 0, 3);
    const r_ = x > 1 ? Math.round(24 * vue.ratio) : 0; g.scissor(x + r_, 0, Math.max(L - x - r_, 0), H); u = prendre_(this.encre); g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tSu); g.uniform1i(u.uSu, 0); q.feuille.dire(g, u); g.bindVertexArray(p.eau); g.drawArrays(g.TRIANGLE_STRIP, 0, p.nEau); g.disable(g.SCISSOR_TEST);
  },

  // ---------- Écrire ----------

  /// Où mettre les ornements : dans le blanc, et les serpents là où il y a vraiment la mer. Ils n'en bougent que si l'on apprend ce qu'il y a dessous.
  orner() {
    const { q } = this, { l, h, S, c } = q.feuille; if (this.places?.q === q && this.places.change === q.change) return; const s = new Float32Array((l + 1) * (h + 1)), m = new Float32Array((l + 1) * (h + 1));
    for (let j = 0; j < h; j++) for (let i = 0; i < l; i++) { const k = j * l + i, z = (j + 1) * (l + 1) + i + 1; s[z] = (q.papier[4 * k] > 30 ? 1 : 0) + s[z - 1] + s[z - l - 1] - s[z - l - 2]; m[z] = 1 - q.mer[k] + m[z - 1] + m[z - l - 1] - m[z - l - 2]; }
    const dans = (t, x, y, a, b) => { const i = borner(Math.floor((x - a / 2) / c), 0, l), j = borner(Math.floor((y - b / 2) / c), 0, h), u = borner(Math.ceil((x + a / 2) / c), 0, l), v = borner(Math.ceil((y + b / 2) / c), 0, h); return t[v * (l + 1) + u] - t[j * (l + 1) + u] - t[v * (l + 1) + i] + t[j * (l + 1) + i]; };
    const pris_ = [], libre = (x, y, a, b) => x - a / 2 > S * .4 && y - b / 2 > S * .4 && x + a / 2 < F.l - S * .4 && y + b / 2 < F.h - S * .4 && dans(s, x, y, a, b) === 0 && !pris_.some(p => Math.abs(p.x - x) < (p.a + a) / 2 && Math.abs(p.y - y) < (p.b + b) / 2);
    const vieux = this.places?.q === q ? this.places.v : {}, v = {}; this.places = { q, change: q.change, v };
    // De préférence là où l'on regarde quand on les pose.
    const g = pris(), [x0, y0] = monde(0, 0), [x1, y1] = monde(V.l - g, V.h - 100), vu = (x, y, a, b) => x - a / 2 > x0 && x + a / 2 < x1 && y - b / 2 > y0 && y + b / 2 < y1 && !(x - a / 2 < monde(430, 0)[0] && y - b / 2 < monde(0, 175)[1]);
    for (const [nom, a, b, eau] of [["cartouche", 10.5, 3.3, 0], ["rose", 5.2, 5.2, 0], ["serpent", 5.6, 3, 1], ["nef", 3.4, 3.6, 1], ["baleine", 4.4, 2.8, 1], ["serpent2", 5.6, 3, 1]]) {
      const A = a * S, B = b * S, garder = vieux[nom]; if (garder && libre(garder.x, garder.y, A, B)) { pris_.push(v[nom] = garder); continue; }
      let mieux = null, note = -1; for (let y = B / 2 + S / 2; y < F.h - B / 2; y += S) for (let x = A / 2 + S / 2; x < F.l - A / 2; x += S) {
        if (!libre(x, y, A, B) || eau && dans(m, x, y, A * 1.1, B * 1.1) > 0) continue; let large = 0; for (const g of [1.25, 1.6, 2.1, 2.8, 3.8]) { if (dans(s, x, y, A * g, B * g)) break; large++; }
        const coin = Math.hypot(x - F.l / 2, (y - F.h / 2) * 1.4) / F.l, seul = Math.min(...pris_.map(p => Math.hypot(p.x - x, p.y - y) / F.l), .5), n = large * .5 + (nom === "cartouche" ? coin * 3 : seul * 5) + bruit(x, y, -5, nom.length * 7) * .3 + (vu(x, y, A, B) ? 4 : 0); if (n > note) { note = n; mieux = { x, y, a: A, b: B }; }
      }
      if (mieux) pris_.push(v[nom] = mieux);
    }
  },
  /// Tout ce qui s'écrit à la plume, à droite du rideau.
  dessiner(boites, prendreLaPlace, net) {
    this.poser(); const { q } = this, p = plume, E_ = V.e, X = x => versX(x), Y = y => versY(y), papier = E_ / Math.min(V.l / F.l, V.h / F.h), gros = borner(papier, 1, 3.2) ** .55, d = q.d, bord = "rgba(222,205,164,.78)", libre = (...b) => prendreLaPlace([b]);
    p.save(); p.beginPath(); p.rect(this.x * V.l + (this.x > .001 ? 25 : 0), 0, V.l, V.h); p.clip(); p.lineJoin = "round"; this.orner();
    const dehors = (x, y, m) => x < -m || y < -m || x > V.l + m || y > V.h + m, { S } = q.feuille, o = this.places.v;
    if (o.cartouche) { const { x, y, a, b } = o.cartouche; boites.push([X(x), Y(y), a * E_, b * E_]); Plumes.cartouche(X(x), Y(y), a * E_, b * E_ * .94, "Le monde", `tel qu'on le croit ${q.a}, l'an ${an(d)}`); }
    for (const [nom, k, dy] of [["rose", .40, 0], ["serpent", .30, .22], ["serpent2", -.30, .22], ["nef", .42, .34], ["baleine", .34, .22]]) { const u = o[nom]; if (!u || dehors(X(u.x), Y(u.y), u.a * E_)) continue; boites.push([X(u.x), Y(u.y), u.a * E_, u.b * E_]); const f = nom.replace("2", ""), t = Math.abs(k) * (f === "rose" || f === "nef" ? u.b * .92 : u.a) * E_; p.save(); p.translate(X(u.x), Y(u.y + dy * u.b)); if (k < 0) p.scale(-1, 1); Plumes[f](0, 0, t); p.restore(); }
    // Par où ils sont venus raconter tout cela. Personne ne trace une route à la règle.
    p.beginPath(); for (const [a, b, k] of q.voies()) { const x = X(q.x[a]), y = Y(q.y[a]), u = X(q.x[b]), v = Y(q.y[b]); if (dehors(x, y, 60) && dehors(u, v, 60)) continue; p.moveTo(x, y); p.quadraticCurveTo((x + u) / 2 + (v - y) * k, (y + v) / 2 - (u - x) * k, u, v); }
    p.setLineDash([1.2 * gros, 3.4 * gros]); p.lineCap = "round"; p.strokeStyle = "rgba(120,52,28,.62)"; p.lineWidth = 1.05 * gros; p.stroke(); p.setLineDash([]);
    // Les lieux, du plus grand au plus petit ; ceux qui n'ont pas la place d'une maison gardent un point.
    const rois = new Set(); for (let l = 0; l < q.n; l++) if (q.vit[l] && q.tete[l] !== NUL) rois.add(M.siege[q.tete[l]]); const v = [], points = [], aNommer = [], seuil = E_ < 1.2 ? 2600 : E_ < 2.4 ? 1000 : E_ < 4 ? 420 : E_ < 7 ? 180 : 0;
    for (let l = 0; l < q.n; l++) { if (!q.vit[l]) continue; const x = X(q.x[l]), y = Y(q.y[l]); if (dehors(x, y, 40)) continue; const g = q.gens[l], roi = rois.has(l); if (l === q.lieu || roi || g > seuil) v.push([l === q.lieu ? 1e9 : g * (roi ? 3 : 1), l, x, y]); else points.push([l, x, y]); }
    v.sort((a, b) => b[0] - a[0]);
    for (const [, l, x, y] of v) {
      const g = q.gens[l], ici = l === q.lieu, roi = rois.has(l) && M.siege[q.tete[l]] === l, rang = g > 14000 ? 4 : g > 5000 ? 3 : g > 1100 || roi || ici ? 2 : 1, t = [0, 8, 13, 21, 29][rang] * gros * (ici ? [0, 1, 1.8, 1.5, 1.35][rang] : 1);
      if (aNommer.length < 260 && libre(x, y - t * .30, t * 1.35, t * 1.1)) { Plumes.bourg(x, y + t * .28, t, rang, encre(d - q.quand[l]), roi); aNommer.push([l, x, y + t * .28, t, rang, roi, ici]); } else points.push([l, x, y]);
    }
    p.fillStyle = "rgba(58,37,22,.8)"; p.beginPath(); for (const [l, x, y] of points) { const r = (.75 + Math.min(Math.sqrt(q.gens[l]) * .016, 1)) * gros; p.moveTo(x + r, y); p.arc(x, y, r, 0, 7); } p.fill();
    if (Calques.noms) {
      // Chez soi d'abord. Un nom qui ne tient pas dessous se met à côté.
      const nommer = ([l, x, y, t, rang, roi, ici]) => {
        const c = (ici ? 17 : [0, 10.5, 11.5, 13.5, 15.5][rang]) * gros ** .8, nom = M.noms_lieux[l], gras = ici || rang > 3 ? 600 : 400; p.font = `${gras} ${c}px ${RECIT}`; const w = p.measureText(nom).width;
        for (const [a, b] of [[x, y + c * .72], [x + t * .75 + w / 2, y - t * .3], [x - t * .75 - w / 2, y - t * .3], [x, y - t * 1.35 - c * .5]]) if (libre(a, b, w + 4, c * 1.05)) { ecrire(nom, a, b, c, { police: RECIT, gras, coul: roi || ici ? ROUGE : encre((d - q.quand[l]) * .8), bord }); return; }
      };
      if (aNommer[0]?.[6]) nommer(aNommer.shift());
      if (Calques.pays) { q.noms.placer(net); ecrirePays(q.noms, k => q.nomPays(k), prendreLaPlace, 1, { coul: "#7a2210", bord: "rgba(226,210,170,.80)", mini: 9.5 }); }
      aNommer.forEach(nommer);
    }
    this.partants(X, Y, dehors, prendreLaPlace, gros, bord); this.nouvelles(X, Y, gros, bord); p.restore();
  },
  /// Dans le blanc, le nom de ceux qui sont partis par là, écrit où ils sont vraiment allés.
  partants(X, Y, dehors, prendreLaPlace, gros, bord) {
    const { q } = this, { d } = q; let n = 0;
    for (let i = apres(q.p_date, d) - 1; i >= 0 && q.p_date[i] > d - 720 && n < 14; i--) {
      const l = q.p_lieu[i], x = X(q.x[l]), y = Y(q.y[l]); if (q.rang[l] !== RIEN || q.connu(q.x[l], q.y[l]) > .1 || dehors(x, y, 0)) continue;
      const t = 13 * gros ** .7, a = q.p_nom[i], b = `parti${q.p_e[i] ? "e" : ""} par là en ${an(q.p_date[i])}`; plume.font = `italic 400 ${t}px ${RECIT}`; const w = Math.max(plume.measureText(a).width, plume.measureText(b).width); if (!prendreLaPlace([[x, y, w + 14, t * 2.6]])) continue;
      const vieux = borner((d - q.p_date[i]) / 720, 0, 1), o = { police: RECIT, style: "italic", coul: encre(vieux * 900), bord, voir: 1 - .35 * vieux }; ecrire(a, x, y - t * .58, t, o); ecrire(b, x, y + t * .58, t * .92, o); n++;
    }
  },
  /// Une nouvelle arrive, ou l'on montre un lieu du doigt : le chemin qu'elle a pris se dessine.
  nouvelles(X, Y, gros, bord) {
    const { q, venu } = this, tracer = (l, d, part, a) => { const v = q.chemin(l, d).map(([x, y]) => [X(x), Y(y)]); let long = 0; for (let i = 1; i < v.length; i++) long += Math.hypot(v[i][0] - v[i - 1][0], v[i][1] - v[i - 1][1]); const p = plume; p.beginPath(); p.moveTo(...v[0]); for (let i = 1; i < v.length - 1; i++) p.quadraticCurveTo(v[i][0], v[i][1], (v[i][0] + v[i + 1][0]) / 2, (v[i][1] + v[i + 1][1]) / 2); p.lineTo(...v[v.length - 1]); p.setLineDash([long * part, long]); p.lineCap = "round"; p.strokeStyle = `rgba(150,36,16,${a})`; p.lineWidth = 2.1 * gros; p.stroke(); p.setLineDash([]); return v; };
    if (this.vise >= 0 && q.rang[this.vise] >= 0) tracer(this.vise, q.quand[this.vise], 1, .85);
    if (!venu) return; const age = (performance.now() - venu.t) / 1000; if (age > 4.2) { this.venu = null; return; } sale = true;
    const a = borner((4.2 - age) * 1.4, 0, 1), v = tracer(venu.lieu, venu.date, doux(0, 1.3, age), .9 * a), s = this.temoin(venu.k), t = 15 * gros ** .7; if (s) { const [qui, ...reste] = s.replace(/^D'après /, "").replace(/\.$/, "").split(", "); ecrire(qui, v[0][0], v[0][1] - t * 1.9, t, { police: RECIT, gras: 600, coul: ROUGE, bord, voir: a }); ecrire(reste.slice(1).join(", ") || reste[0], v[0][0], v[0][1] - t * .85, t * .84, { police: RECIT, style: "italic", coul: BRUN, bord, voir: a }); }
  },
};
/// « au royaume d'Orval », « à la ville libre d'Orval ».
const a_ = s => s.startsWith("le ") ? "au " + s.slice(3) : "à " + s;

Gestes.croire = (l, _, vite) => Croire.ouvrir(l, vite);
