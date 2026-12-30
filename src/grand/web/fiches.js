// Les fiches : la page de n'importe qui, à droite de la carte. Et de quoi les trouver.
//
// Repères : `lire("p12")` ouvre une page et y mène la carte ; `rendre()` met en forme les blocs de `rendre.rs` ; `Gestes` dit ce que font les boutons d'une page.

const panneau = $("#fiche"), article = $("#fiche article");
const Pages = { pile: [], ici: null };
const Gestes = {};

const fabriquer = (nom, classe, texte) => { const e = document.createElement(nom); if (classe) e.className = classe; if (texte !== undefined) e.textContent = texte; return e; };
/// Un texte à jetons devient du texte et des liens.
function phrase(ou, s) {
  let r = s;
  for (;;) {
    const i = r.indexOf("⟦"); if (i < 0) break;
    const j = r.indexOf("⟧", i), [tete, nom] = r.slice(i + 1, j).split("|");
    if (i) ou.append(r.slice(0, i));
    const a = fabriquer("a", "", nom); a.href = "#" + tete; a.dataset.j = tete; ou.append(a);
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
function rendre(f, j) {
  article.textContent = "";
  article.append(phrase(fabriquer("h1"), f.titre));
  if (f.sous) article.append(phrase(fabriquer("p", "sous"), f.sous));
  for (const b of f.blocs) {
    if (b[0] === "P") article.append(phrase(fabriquer("h2"), b[1]));
    else if (b[0] === "D") article.append(phrase(fabriquer("p"), b[1]));
    else if (b[0] === "F") article.append(phrase(fabriquer("p", "fort"), b[1]));
    else if (b[0] === "K") { const d = fabriquer("dl"); for (const [k, x] of b[1]) d.append(phrase(fabriquer("dt"), k), phrase(fabriquer("dd"), x)); article.append(d); }
    else if (b[0] === "L") { const u = fabriquer("ul"); for (const s of b[1]) u.append(phrase(fabriquer("li"), s)); article.append(u); }
    else if (b[0] === "T") { const o = fabriquer("ol", "fil"); let avant = null; for (const [d, s, p] of b[1]) { const li = fabriquer("li", p >= 60 ? "gros" : ""), t = fabriquer("button", "", an(d) === avant ? "" : an(d)); t.title = MOIS[((d % 12) + 12) % 12] + " " + an(d); t.addEventListener("click", () => { Temps.arreter(); Temps.aller(d); }); avant = an(d); li.append(t, phrase(fabriquer("span"), s)); o.append(li); } article.append(o); }
    else if (b[0] === "C") article.append(courbe(b[1], b[2]));
    else if (b[0] === "G" && Gestes[b[1]]) { const g = fabriquer("button", "geste", b[3]); g.addEventListener("click", () => Gestes[b[1]](b[2], j)); article.append(g); }
  }
  panneau.scrollTop = 0;
}
async function demander(chemin) { const r = await fetch(chemin); return r.ok ? r.json() : null; }
/// Montre une page déjà reçue. `bouger` : la carte suit.
function montrerFiche(f, j, bouger) {
  if (Pages.ici && Pages.ici.j !== j) Pages.pile.push(Pages.ici);
  Pages.ici = { f, j }; $("#retour").hidden = !Pages.pile.length;
  rendre(f, j); panneau.hidden = false; document.body.classList.add("lit"); Frise.l = 0;
  choisi = j[0] === "f" ? +j.slice(1) : -1; sale = true;
  if (bouger && !Scene && f.lieu !== null && f.lieu < M.lx.length) {
    if (f.date !== null) { Temps.arreter(); Temps.aller(f.date); }
    const large = panneau.offsetWidth, e = Math.max(V.e, j[0] === "f" || j[0] === "g" ? 2.4 : 5);
    voler(M.lx[f.lieu] + large / 2 / e, M.ly[f.lieu], e, 1100);
  }
  retenir();
}
async function lire(j, bouger = false) {
  article.classList.add("vient");
  const f = await demander("/fiche/" + j);
  article.classList.remove("vient");
  if (f) montrerFiche(f, j, bouger);
}
function fermer() { panneau.hidden = true; document.body.classList.remove("lit"); Frise.l = 0; Pages.pile = []; Pages.ici = null; choisi = -1; sale = true; retenir(); }

Gestes.cousins = async (n, j) => { const f = await demander(`/cousins/${j.slice(1)}/${n}`); if (f) montrerFiche(f, `cousins-${j.slice(1)}-${n}`); };
Gestes.premiers = async n => { const f = await demander("/premiers/" + n); if (f) montrerFiche(f, "premiers-" + n); };

function preparerLesFiches() {
  document.addEventListener("click", e => { const a = e.target.closest("a[data-j]"); if (!a) return; e.preventDefault(); $("#trouves").hidden = true; const j = a.dataset.j, ici = !!Scene?.viser?.(j); if (j[0] === "j") return; if (Scene && !ici && "lefg".includes(j[0])) Scene.sortir(); lire(j, !ici && "lefgpu".includes(j[0])); });
  $("#fermer").addEventListener("click", fermer);
  $("#retour").addEventListener("click", () => { const p = Pages.pile.pop(); if (!p) return; Pages.ici = null; montrerFiche(p.f, p.j); });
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
