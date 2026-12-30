// Les fiches : la page de n'importe qui, à droite de la carte. Et de quoi les trouver.
//
// Repères : `lire("p12")` ouvre une page et y mène la carte ; `rendre()` met en forme les blocs de `rendre.rs` ; `Gestes` dit ce que font les boutons d'une page.

const panneau = $("#fiche"), article = $("#fiche article");
const Pages = { pile: [], ici: null };
const Gestes = {};

/// La page qu'on lit est-elle celle de l'autre monde ? Ses noms y mènent tous.
let deLa = false;
const fabriquer = (nom, classe, texte) => { const e = document.createElement(nom); if (classe) e.className = classe; if (texte !== undefined) e.textContent = texte; return e; };
/// Un signe double ne commence jamais une ligne.
const serrer = s => s.replace(/ ([:;?!»])/g, "\u00a0$1").replace(/« /g, "«\u00a0");
/// Un texte à jetons devient du texte et des liens.
function phrase(ou, s) {
  let r = serrer(s);
  for (;;) {
    const i = r.indexOf("⟦"); if (i < 0) break;
    const j = r.indexOf("⟧", i), [tete, nom] = r.slice(i + 1, j).split("|");
    if (i) ou.append(r.slice(0, i));
    const autre = (tete[0] === "*") !== deLa, j_ = (autre ? "*" : "") + tete.replace("*", ""), a = fabriquer("a", autre ? "autre" : "", nom); a.href = "#" + j_; a.dataset.j = j_; ou.append(a);
    r = r.slice(j + 1);
  }
  if (r) ou.append(r);
  return ou;
}
/// Une courbe : l'aire, la ligne, et ce qu'on lit en la suivant du doigt.
function courbe(titre, v) {
  const f = fabriquer("figure", "courbe"), l = fabriquer("figcaption", "", titre), lu = fabriquer("span"); l.append(lu);
  const L = 360, H = 92, max = Math.max(...v.map(p => p[1]), 1), x = d => (d - v[0][0]) / Math.max(v[v.length - 1][0] - v[0][0], 1) * L, y = n => H - 3 - n / max * (H - 10);
  const trait = v.map((p, i) => (i ? "L" : "M") + x(p[0]).toFixed(1) + " " + y(p[1]).toFixed(1)).join("");
  f.innerHTML = `<svg viewBox="0 0 ${L} ${H}" preserveAspectRatio="none"><path class="aire" d="${trait}L${L} ${H}L0 ${H}Z"/><path class="ligne" d="${trait}"/><path class="curseur" d=""/></svg>`;
  f.prepend(l); const haut = v.reduce((a, b) => b[1] > a[1] ? b : a); const dire = p => lu.textContent = ` ${milliers(p[1])} en ${an(p[0])}`; dire(haut);
  const s = f.querySelector("svg");
  s.addEventListener("pointermove", e => { const r = s.getBoundingClientRect(), d = v[0][0] + (e.clientX - r.left) / r.width * (v[v.length - 1][0] - v[0][0]); const p = v.reduce((a, b) => Math.abs(b[0] - d) < Math.abs(a[0] - d) ? b : a); dire(p); f.querySelector(".curseur").setAttribute("d", `M${x(p[0])} 0V${H}`); });
  s.addEventListener("pointerleave", () => { dire(haut); f.querySelector(".curseur").setAttribute("d", ""); });
  s.addEventListener("click", e => { const r = s.getBoundingClientRect(); Temps.arreter(); Temps.aller(v[0][0] + (e.clientX - r.left) / r.width * (v[v.length - 1][0] - v[0][0])); });
  return f;
}
// Le signet appartient au lecteur. Sans stockage local, on garde au moins la place dans cet onglet.
const Signet = {
  n: 1,
  cle() { return "chronique/feuilleton/" + M.carnet; },
  lire(total) {
    try { this.n = Number(localStorage.getItem(this.cle())) || this.n; } catch {}
    return Number.isInteger(this.n) && this.n > 0 && this.n <= total ? this.n : 1;
  },
  noter(n) { this.n = n; try { localStorage.setItem(this.cle(), String(n)); } catch {} },
};
function rendre(f, j) {
  if (/^h[1-9]\d*$/.test(j)) Signet.noter(+j.slice(1));
  article.textContent = ""; deLa = j[0] === "*"; panneau.classList.toggle("la-bas", deLa);
  if (deLa) article.append(fabriquer("p", "ou", "Dans l'autre monde"));
  article.append(phrase(fabriquer("h1"), f.titre));
  if (f.sous) article.append(phrase(fabriquer("p", "sous"), f.sous));
  for (const b of f.blocs) {
    if (b[0] === "P") article.append(phrase(fabriquer("h2"), b[1]));
    else if (b[0] === "D") article.append(phrase(fabriquer("p"), b[1]));
    else if (b[0] === "F") article.append(phrase(fabriquer("p", "fort"), b[1]));
    else if (b[0] === "K") { const d = fabriquer("dl"); for (const [k, x] of b[1]) d.append(phrase(fabriquer("dt"), k), phrase(fabriquer("dd"), x)); article.append(d); }
    else if (b[0] === "L") { const u = fabriquer("ul"); for (const s of b[1]) u.append(phrase(fabriquer("li"), s)); article.append(u); }
    else if (b[0] === "T") { const o = fabriquer("ol", "fil"); let avant = null; for (const [d, s, p] of b[1]) { const li = fabriquer("li", p >= 60 ? "gros" : ""), t = fabriquer("button", "", an(d) === avant ? "" : an(d)); t.title = MOIS[((d % 12) + 12) % 12] + " " + an(d); t.addEventListener("click", () => { Temps.arreter(); Temps.aller(d); }); avant = an(d); li.append(t, phrase(fabriquer("span"), s)); o.append(li); } article.append(o); }
    else if (b[0] === "A") article.append(phrase(fabriquer("p", "double"), b[1]));
    else if (b[0] === "2") { const t = fabriquer("table"), h = t.insertRow(); for (const s of ["", "Ici", "Là-bas"]) h.append(fabriquer("th", "", s)); for (const x of b[1]) { const r = t.insertRow(); for (const s of x) phrase(r.insertCell(), s); } article.append(t); }
    else if (b[0] === "M") { const t = fabriquer("table"), h = t.insertRow(); for (const s of b[1]) h.append(fabriquer("th", "", s)); for (const x of b[2]) { const r = t.insertRow(); for (const s of x) phrase(r.insertCell(), s); } article.append(t); }
    else if (b[0] === "B") { const u = fabriquer("ul", "braises"); for (const [q, n, s] of b[1]) { const li = fabriquer("li"), j = fabriquer("i"); j.style.setProperty("--c", borner(n / 1000, .03, 1).toFixed(3)); li.append(phrase(fabriquer("strong"), q), j, phrase(fabriquer("span"), s)); u.append(li); } article.append(u); }
    else if (b[0] === "C") article.append(courbe(b[1], b[2]));
    else if (b[0] === "G" && b[1] === "feuilleton" && !deLa) {
      const n = Signet.lire(b[2]), g = fabriquer("button", "geste", n > 1 ? "Reprendre le feuilleton · épisode " + n : b[3]);
      g.addEventListener("click", () => {
        if (Seance) return Seance.sortir("h" + n);
        Scene?.sortir(); lire("h" + n, true);
      });
      article.append(g);
    }
    else if (b[0] === "G" && b[1] === "affiche") {
      const a = fabriquer("a", "geste", b[3]);
      a.href = (deLa ? Autre.la : ICI) + "/affiche.svg"; a.target = "_blank"; a.rel = "noopener"; article.append(a);
    }
    else if (b[0] === "G" && Gestes[b[1]] && !(deLa && !["cousins", "premiers"].includes(b[1]))) { const g = fabriquer("button", "geste", b[3]); g.addEventListener("click", () => Gestes[b[1]](b[2], j)); article.append(g); }
  }
  // On ne visite pas une maison de l'autre monde depuis celui-ci : on y passe.
  if (deLa && Autre.monde && /^\*[plefg]\d+$/.test(j)) { const g = fabriquer("button", "geste", "Passer dans ce monde-là"); g.addEventListener("click", passer); article.append(g); }
  deLa = false; panneau.scrollTop = 0;
}
async function demander(chemin, autre = false) { const r = await fetch((autre ? Autre.la : ICI) + chemin); return r.ok ? r.json() : null; }
/// Montre une page déjà reçue. `bouger` : la carte suit.
function montrerFiche(f, j, bouger) {
  if (DOUBLE) { parent.Monde.montrer(f, "*" + j); return; }
  if (Pages.ici && Pages.ici.j !== j) Pages.pile.push(Pages.ici);
  Pages.ici = { f, j }; $("#retour").hidden = !Pages.pile.length;
  rendre(f, j); panneau.hidden = false; document.body.classList.add("lit"); Frise.l = 0;
  choisi = j[0] === "f" ? +j.slice(1) : -1; sale = true;
  const ou = bouger && !Scene && !Seance && f.lieu !== null ? (j[0] === "*" ? Autre.monde?.ou(f.lieu) : f.lieu < M.lx.length ? [M.lx[f.lieu], M.ly[f.lieu]] : null) : null;
  if (bouger && !Scene && !Seance && f.date !== null && (ou || j[0] === "h")) { Temps.arreter(); Temps.aller(f.date); }
  if (ou) {
    // Sur un téléphone la fiche est sous la carte. Garder le lieu au-dessus de la frise.
    const large = pris(), bas = large ? 0 : panneau.offsetHeight + $("footer").offsetHeight;
    const e = Math.max(V.e, j[0] === "f" || j[0] === "g" ? 2.4 : 5);
    voler(ou[0] + large / 2 / e, ou[1] + bas / 2 / e, e, 1100); if (j[0] === "*" && Autre.x > .6) Autre.tirer(.5, 900);
  }
  retenir();
}
async function lire(j, bouger = false) {
  if (DOUBLE) { parent.Monde.lire("*" + j, bouger); return; }
  article.classList.add("vient");
  const f = await demander("/fiche/" + j.replace("*", ""), j[0] === "*");
  article.classList.remove("vient");
  if (f) montrerFiche(f, j, bouger);
}
function fermer() { if (DOUBLE) { parent.Monde.fermer(); return; } panneau.hidden = true; document.body.classList.remove("lit"); Frise.l = 0; Pages.pile = []; Pages.ici = null; choisi = -1; sale = true; retenir(); }

Gestes.cousins = async (n, j) => { const e = j[0] === "*" ? "*" : "", p = j.slice(e.length + 1), f = await demander(`/cousins/${p}/${n}`, !!e); if (f) montrerFiche(f, `${e}cousins-${p}-${n}`); };
Gestes.premiers = async (n, j) => { const e = j[0] === "*" ? "*" : "", f = await demander("/premiers/" + n, !!e); if (f) montrerFiche(f, `${e}premiers-${n}`); };

function preparerLesFiches() {
  document.addEventListener("click", e => { const a = e.target.closest("a[data-j]"); if (!a) return; e.preventDefault(); $("#trouves").hidden = true; const j = a.dataset.j; if (Seance) { Seance.arreter(); lire(j); return; } const ici = !!Scene?.viser?.(j); if (j[0] === "j") return; if (Scene && !ici && "lefgh".includes(j[0])) Scene.sortir(); lire(j, !ici && "lefgpukh".includes(j.replace("*", "")[0])); });
  $("#fermer").addEventListener("click", fermer);
  $("#retour").addEventListener("click", () => { const p = Pages.pile.pop(); if (!p) return; Pages.ici = null; montrerFiche(p.f, p.j, p.j[0] === "h"); });
  const champ = $("#cherche input"), liste = $("#trouves"); let attend = 0, tour = 0;
  const vider = () => { liste.hidden = true; liste.textContent = ""; };
  champ.addEventListener("input", () => { clearTimeout(attend); const q = champ.value.trim(); if (q.length < 2) return vider(); attend = setTimeout(async () => {
    const n = ++tour, v = await demander("/cherche?q=" + encodeURIComponent(q)); if (n !== tour || !v) return;
    liste.textContent = "";
    for (const [s, dit] of v.slice(0, 9)) { const li = phrase(fabriquer("li"), s); if (dit) li.append(fabriquer("small", "", dit)); liste.append(li); }
    const li = fabriquer("li"), b = fabriquer("button", "", `Tous les « ${q} » du registre`); b.type = "button"; b.addEventListener("click", () => auRegistre(q)); li.append(b); liste.append(li);
    liste.hidden = false;
  }, 110); });
  $("#cherche").addEventListener("submit", e => { e.preventDefault(); const a = liste.querySelector("a"); if (a) a.click(); else auRegistre(champ.value.trim()); });
  champ.addEventListener("keydown", e => { if (e.key === "Escape") { vider(); champ.blur(); } });
  document.addEventListener("pointerdown", e => { if (!e.target.closest("#cherche")) liste.hidden = true; });
}
/// N'importe qui, parmi des millions : il suffit d'un prénom et d'un nom.
async function auRegistre(q) {
  if (q.length < 2) return; $("#trouves").hidden = true; article.classList.add("vient"); panneau.hidden = false; document.body.classList.add("lit");
  const r = await demander("/registre?q=" + encodeURIComponent(q)); article.classList.remove("vient");
  if (!r) return;
  const n = r.tous, dit = n === 0 ? "Personne ne s'est jamais appelé ainsi." : n === 1 ? "Une seule personne, en mille ans." : `${milliers(n)} personnes se sont appelées ainsi.` + (n > r.qui.length ? " En voici quelques-unes." : "");
  montrerFiche({ titre: q, sous: "au registre", lieu: null, date: null, blocs: [["F", dit], ["L", r.qui.map(([s, p]) => `${s}, ${p}`)]] }, "registre-" + q);
}
