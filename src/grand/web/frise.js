// La frise : combien ils étaient, combien sont morts, et l'année où l'on est.
//
// Repères : `Frise.dessiner(date)` ; on glisse dessus pour changer d'année. La hauteur suit la racine du nombre : sans cela, les cinq premiers siècles seraient une ligne plate.

const Frise = {
  toile: $("#frise"), l: 0, h: 0, fond: null, survol: null, grands: [],
  preparer() {
    // Les plus lourds événements de chaque demi-siècle, pour les repères.
    const par = new Map();
    for (let i = 0; i < M.e_id.length; i++) { if (M.e_poids[i] < 54) continue; const k = Math.floor(M.e_date[i] / 600); const v = par.get(k); if (!v || M.e_poids[v] < M.e_poids[i]) par.set(k, i); }
    this.grands = [...par.values()];
    const c = this.toile, viser = e => { const r = c.getBoundingClientRect(); const h = Seance || Scene || M, fin = h === M ? M.fin : h.bout; return h.debut + borner((e.clientX - r.left - 12) / (r.width - 24), 0, 1) * (fin - h.debut); };
    let tient = false;
    c.addEventListener("pointerdown", e => { tient = true; c.setPointerCapture(e.pointerId); if (!Seance) horloge().arreter(); horloge().aller(viser(e)); });
    c.addEventListener("pointermove", e => { this.survol = viser(e); if (tient) horloge().aller(this.survol); this.sale = true; sale = true; });
    c.addEventListener("pointerup", () => { tient = false; }); c.addEventListener("pointercancel", () => { tient = false; });
    c.addEventListener("pointerleave", () => { this.survol = null; sale = true; });
    c.setAttribute("aria-valuemax", an(M.fin));
  },
  x(d) { return 12 + (d - M.debut) / (M.fin - M.debut) * (this.l - 24); },
  tailler() {
    const r = this.toile.getBoundingClientRect(); this.l = r.width; this.h = r.height;
    this.toile.width = Math.round(r.width * V.ratio); this.toile.height = Math.round(r.height * V.ratio); this.fond = null;
  },
  /// Ce qui ne change pas : la courbe, les morts, les siècles.
  peindreLeFond() {
    const f = this.fond = document.createElement("canvas"); f.width = this.toile.width; f.height = this.toile.height;
    const p = f.getContext("2d"), { l, h } = this; p.scale(V.ratio, V.ratio);
    const sol = h - 15, haut = sol - 6, max = Math.sqrt(Math.max(...E.compte, 1)), y = n => sol - Math.sqrt(n) / max * haut;
    p.beginPath(); p.moveTo(this.x(M.debut), sol);
    for (let k = 0; k < M.c_date.length; k++) p.lineTo(this.x(M.c_date[k]), y(E.compte[k]));
    p.lineTo(this.x(M.fin), y(E.compte[E.compte.length - 1])); p.lineTo(this.x(M.fin), sol); p.closePath(); p.fillStyle = "#2b3a4b"; p.fill();
    p.beginPath(); for (let k = 0; k < M.c_date.length; k++) p.lineTo(this.x(M.c_date[k]), y(E.compte[k])); p.strokeStyle = "#8ea0b2"; p.lineWidth = 1.2; p.stroke();
    // Combien ils sont dans l'autre monde.
    const g = Autre.gens; if (g.length > 1) { p.beginPath(); for (const [d, n] of g) p.lineTo(this.x(Math.min(d, M.fin)), Math.max(y(n), 1)); p.strokeStyle = "#7fd6e4"; p.lineWidth = 1.6; p.stroke(); }
    // Ce qu'un lieu a su du monde : tout en haut, il en connaîtrait tous les villages.
    const q = Croire.q; if (q) { p.beginPath(); for (const [d, n] of q.part) p.lineTo(this.x(d), sol - n * haut); p.strokeStyle = "#e0bd7c"; p.lineWidth = 1.8; p.stroke(); }
    // Ce que le monde a sur le cœur : quand on cherche ce qui couve, on voit venir les mauvaises années.
    if (Calques.poudre) { const v = Braises.annees(), m = Math.sqrt(Math.max(1, ...v.map(x => x[1]))); let avant = 0; p.beginPath(); for (const [d, n] of v) { if (d - avant > 12) p.moveTo(this.x(d), sol); p.lineTo(this.x(d), sol - Math.sqrt(n) / m * haut); avant = d; } p.strokeStyle = "#ff7a2e"; p.lineWidth = 1.4; p.stroke(); }
    // Les morts de chaque année, à la même échelle que les vivants : on voit ce qu'une peste enlève.
    p.fillStyle = "#ff8a5c"; const w = Math.max((l - 24) / M.morts_an.length, 1);
    for (let a = 1; a < M.morts_an.length; a++) { const n = M.morts_an[a]; if (n < 20) continue; const t = Math.sqrt(n) / max * haut; p.globalAlpha = borner(.35 + n / 40000, .35, 1); p.fillRect(this.x(DEBUT + (a - 1) * 12), sol - t, w, t); }
    p.globalAlpha = 1; p.fillStyle = "#9aa7b4"; p.font = `11px ${OUTIL}`; p.textAlign = "center"; p.textBaseline = "alphabetic";
    const pas = l < 620 ? 200 : 100; for (let a = pas; a < an(M.fin); a += pas) { const x = this.x(DEBUT + (a - 1) * 12); p.fillText(a, x, h - 3); p.fillRect(x, sol, 1, 3); }
  },
  dessiner(d) {
    if (!this.l) this.tailler(); if (!this.fond) this.peindreLeFond();
    const p = this.toile.getContext("2d"), { l, h } = this; p.setTransform(1, 0, 0, 1, 0, 0); p.clearRect(0, 0, this.toile.width, this.toile.height);
    const autre = Seance || (Scene?.frise ? Scene : null); if (autre) { p.scale(V.ratio, V.ratio); autre.frise(p, l, h); return; }
    p.drawImage(this.fond, 0, 0); p.scale(V.ratio, V.ratio);
    const x = this.x(d), sol = h - 15;
    p.fillStyle = "rgba(15,23,32,.55)"; p.fillRect(x, 0, this.x(M.fin) - x, sol);
    p.fillStyle = "#e9c46a"; p.fillRect(x - .75, 0, 1.5, sol); p.beginPath(); p.arc(x, sol, 4.5, 0, 7); p.fill();
    const montre = this.survol; if (montre !== null) {
      const a = an(montre), i = this.pire(a), su = Croire.vue ? Croire.q.part.findLast(x => x[0] <= montre) : null, feu = Calques.poudre ? Braises.annees().find(x => x[0] > montre - 12 && x[0] <= montre) : null, s = feu ? `${a} · ${feu[2]} frontière${feu[2] > 1 ? "s" : ""} où l'on s'en veut` : su ? `${a} · on connaît ${Math.round(su[1] * 100)} villages sur cent ${Croire.q.a}` : i < 0 ? `${a}` : `${a} · ${milliers(M.e_morts[i])} morts ${M.e_lieu[i] === NUL ? "" : "autour de " + M.noms_lieux[M.e_lieu[i]]}`; p.font = `600 12px ${OUTIL}`; const w = p.measureText(s).width + 14, q = borner(this.x(montre), w / 2 + 4, l - w / 2 - 4);
      p.fillStyle = "#e8e4da"; p.fillRect(this.x(montre) - .5, 0, 1, sol); p.fillStyle = "#1e2a38"; p.fillRect(q - w / 2, 0, w, 19); p.fillStyle = "#e8e4da"; p.textAlign = "center"; p.textBaseline = "middle"; p.fillText(s, q, 10);
    }
  },
  /// L'événement le plus meurtrier d'une année.
  pire(a) { const bas = apres(M.e_date, DEBUT + (a - 1) * 12 - 1), haut = apres(M.e_date, DEBUT + a * 12 - 1); let m = -1; for (let i = bas; i < haut; i++) if (M.e_morts[i] > 99 && (m < 0 || M.e_morts[i] > M.e_morts[m])) m = i; return m; },
};
