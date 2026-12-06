"use strict";

// ---------------- Pont avec le launcher (Rust) ----------------
const T = window.__TAURI__;
const invoke = T ? T.core.invoke : mockInvoke;
const listen = T ? T.event.listen : () => {};

const $ = (s) => document.querySelector(s);
const el = (tag, attrs = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") e.className = v;
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v !== false && v != null) e.setAttribute(k, v === true ? "" : v);
  }
  for (const k of kids.flat()) if (k != null) e.append(k.nodeType ? k : document.createTextNode(k));
  return e;
};

let state = { settings: {}, instances: [], accounts: { active: "", list: [] }, hasPvpMod: false };
let selected = localStorage.getItem("selected") || "";
let launching = false;
let running = new Set();
let profile = null; // skin du compte actif

// ---------------- Icones pixel (8x8) ----------------
const ICONS = {
  grass: ["gggggggg", "gGgggGgg", "ggdgggdg", "dddgdddd", "ddDddddD", "dDdddDdd", "ddddDddd", "dDdddddD"],
  dirt: ["ddDddddD", "dddddDdd", "dDdddddd", "ddddDddD", "Dddddddd", "dddDdddd", "dDddddDd", "ddddDddd"],
  stone: ["sssSssss", "sSssssSs", "ssssSsss", "sssssssS", "sSsssSss", "ssssssss", "ssSsssSs", "Sssssssss"],
  planks: ["pppppppp", "PPPPPPPP", "pppPpppp", "PPPPPPPP", "pppppppp", "PPPPPPPP", "pppppPpp", "PPPPPPPP"],
  tnt: ["rrrrrrrr", "rRrrRrrR", "wwwwwwww", "wkwkkwkw", "wwwwwwww", "rrRrrrRr", "rrrrrrrr", "RrrrRrrr"],
  diamond: ["sssssSss", "sSsbssss", "ssbBbsss", "sssbssSs", "sSsssbss", "ssssbBbs", "sbsssbss", "bBbsssss"],
  sword: ["......cC", ".....cCc", "....cCc.", ".h.cCc..", "..hCc...", "..Hh....", ".H.Hh...", "H......."],
  ember: ["..oo.o..", ".oyyoyo.", "oyrooryo", "oryyyyro", "ryywwyyr", "ryywwyyr", ".ryyyyr.", "..rrrr.."],
  nether: ["nnNnnnnN", "nNnnmnnn", "nnnNnnNn", "mnnnnnnn", "nnNnnmnn", "nnnnnNnn", "NnmnnnnN", "nnnNnnnn"],
  sand: ["aaaaAaaa", "aAaaaaaa", "aaaaaaAa", "aaAaaaaa", "aaaaaAaa", "Aaaaaaaa", "aaaAaaaA", "aaaaaaaa"],
};
const PAL = {
  g: "#5d9b3a", G: "#79c05a", d: "#866043", D: "#6b4a30", s: "#7d7d7d", S: "#686868", p: "#b8945f", P: "#9c7a48",
  r: "#c8382a", R: "#a32a1f", w: "#e8e8e8", k: "#333", b: "#5ee8e0", B: "#b6fff9", c: "#d8d8d8", C: "#ffffff",
  h: "#7a5230", H: "#5a3a20", o: "#f08a24", y: "#ffc83c", n: "#7a2a2a", N: "#5c1c1c", m: "#9a3a3a", a: "#dbcf9c", A: "#c8ba82",
};
function iconCanvas(name, cls = "icon") {
  const c = el("canvas", { class: cls, width: 8, height: 8 });
  const g = c.getContext("2d");
  (ICONS[name] || ICONS.grass).forEach((row, y) =>
    [...row].forEach((ch, x) => {
      if (PAL[ch]) { g.fillStyle = PAL[ch]; g.fillRect(x, y, 1, 1); }
    })
  );
  return c;
}

// ---------------- Rendu de skin 2D ----------------
function loadImage(src) {
  return new Promise((ok, ko) => { const i = new Image(); i.onload = () => ok(i); i.onerror = ko; i.src = src; });
}
function drawSkin(canvas, img, slim, back) {
  const g = canvas.getContext("2d");
  g.imageSmoothingEnabled = false;
  g.clearRect(0, 0, canvas.width, canvas.height);
  const k = canvas.width / 16;
  const legacy = img.height === 32;
  const aw = slim ? 3 : 4;
  const part = (sx, sy, w, h, dx, dy, mirror = false) => {
    g.save();
    if (mirror) { g.translate((dx + w) * k, dy * k); g.scale(-1, 1); g.drawImage(img, sx, sy, w, h, 0, 0, w * k, h * k); }
    else g.drawImage(img, sx, sy, w, h, dx * k, dy * k, w * k, h * k);
    g.restore();
  };
  if (!back) {
    part(8, 8, 8, 8, 4, 0); part(20, 20, 8, 12, 4, 8);
    part(44, 20, aw, 12, 4 - aw, 8); part(4, 20, 4, 12, 4, 20);
    if (legacy) { part(44, 20, aw, 12, 12, 8, true); part(4, 20, 4, 12, 8, 20, true); }
    else { part(36, 52, aw, 12, 12, 8); part(20, 52, 4, 12, 8, 20); }
    part(40, 8, 8, 8, 4, 0);
    if (!legacy) { part(20, 36, 8, 12, 4, 8); part(44, 36, aw, 12, 4 - aw, 8); part(52, 52, aw, 12, 12, 8); part(4, 36, 4, 12, 4, 20); part(4, 52, 4, 12, 8, 20); }
  } else {
    part(24, 8, 8, 8, 4, 0); part(32, 20, 8, 12, 4, 8);
    part(44 + aw + 4, 20, aw, 12, 12, 8); part(12, 20, 4, 12, 8, 20);
    if (legacy) { part(44 + aw + 4, 20, aw, 12, 4 - aw, 8, true); part(12, 20, 4, 12, 4, 20, true); }
    else { part(36 + aw + 4, 52, aw, 12, 4 - aw, 8); part(28, 52, 4, 12, 4, 20); }
    part(56, 8, 8, 8, 4, 0);
    if (!legacy) { part(32, 36, 8, 12, 4, 8); part(44 + aw + 4, 36, aw, 12, 12, 8); part(52 + aw + 4, 52, aw, 12, 4 - aw, 8); part(12, 36, 4, 12, 8, 20); part(12, 52, 4, 12, 4, 20); }
  }
}
function headCanvas(img) {
  const c = el("canvas", { width: 8, height: 8 });
  const g = c.getContext("2d");
  if (img) { g.drawImage(img, 8, 8, 8, 8, 0, 0, 8, 8); g.drawImage(img, 40, 8, 8, 8, 0, 0, 8, 8); }
  else { g.fillStyle = "#555"; g.fillRect(0, 0, 8, 8); }
  return c;
}

// ---------------- Petits outils ----------------
function toast(msg, error = false) {
  const t = el("div", { class: "toast" + (error ? " error" : "") }, msg);
  $("#toasts").append(t);
  setTimeout(() => t.remove(), error ? 9000 : 4000);
}
function closeModal() { $("#modal-bg").classList.add("hidden"); $("#modal").innerHTML = ""; }
function openModal(title, body, buttons) {
  const m = $("#modal");
  m.innerHTML = "";
  m.append(el("h2", {}, title), el("div", { class: "body" }, body), el("div", { class: "foot" }, buttons));
  $("#modal-bg").classList.remove("hidden");
}
$("#modal-bg").addEventListener("mousedown", (e) => { if (e.target.id === "modal-bg") closeModal(); });
document.addEventListener("keydown", (e) => { if (e.key === "Escape") closeModal(); });

const LOADER_LABEL = { vanilla: "Vanilla", fabric: "Fabric", forge: "Forge", iris: "Iris & Sodium", pvp: "PvP Client" };
function instVersionLabel(i) {
  if (i.latest) return "Dernière version" + (i.mc_version ? ` (${i.mc_version})` : "");
  if (i.loader === "vanilla") return i.mc_version;
  if (i.loader === "pvp") return "Forge 1.8.9 + PvP Client";
  if (i.loader === "iris") return `${i.mc_version} · Iris & Sodium (shaders)`;
  const lv = i.loader === "forge" ? (i.loader_version.split("-")[1] || i.loader_version) : i.loader_version;
  return `${i.mc_version} · ${LOADER_LABEL[i.loader]} ${lv || ""}`.trim();
}
function timeAgo(t) {
  if (!t) return "Jamais lancée";
  const s = Date.now() / 1000 - t;
  if (s < 3600) return "Il y a " + Math.max(1, Math.round(s / 60)) + " min";
  if (s < 86400) return "Il y a " + Math.round(s / 3600) + " h";
  return "Il y a " + Math.round(s / 86400) + " j";
}
function activeAccount() { return state.accounts.list.find((a) => a.uuid === state.accounts.active); }

// ---------------- Onglets ----------------
document.querySelectorAll(".tab").forEach((b) =>
  b.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((x) => x.classList.toggle("active", x === b));
    document.querySelectorAll(".page").forEach((p) => p.classList.toggle("active", p.id === "page-" + b.dataset.tab));
    if (b.dataset.tab === "skins") renderSkins();
  })
);
function goTab(name) { document.querySelector(`.tab[data-tab=${name}]`).click(); }

// ---------------- JOUER ----------------
const SHORTCUTS = [
  { name: "OptiFine", url: "https://optifine.net/downloads", color: "#c33", text: "Plus de FPS, zoom, shaders. Pour Forge ou seul." },
  { name: "Forge", url: "https://files.minecraftforge.net/", color: "#e6a35c", text: "Le loader de mods classique (1.8.9, 1.12, 1.20...)." },
  { name: "Fabric", url: "https://fabricmc.net/", color: "#dbd0b4", text: "Loader léger et rapide pour les versions récentes." },
  { name: "Iris Shaders", url: "https://www.irisshaders.dev/", color: "#a35ce6", text: "Shaders compatibles Sodium, sur Fabric." },
  { name: "Sodium", url: "https://modrinth.com/mod/sodium", color: "#5ce69a", text: "Énorme gain de FPS pour Fabric (versions récentes)." },
];
function renderShortcuts() {
  $("#shortcuts").replaceChildren(
    ...SHORTCUTS.map((s) =>
      el("div", { class: "shortcut", onclick: () => invoke("open_url", { url: s.url }).catch((e) => toast(e, true)) },
        el("b", {}, el("span", { class: "dot", style: `background:${s.color}` }), s.name, el("span", { class: "muted small" }, " ↗")),
        el("p", {}, s.text))
    )
  );
}

function sortedInstances() {
  return [...state.instances].sort((a, b) => (b.last_played || 0) - (a.last_played || 0) || a.name.localeCompare(b.name));
}
function currentInstance() {
  return state.instances.find((i) => i.id === selected) || sortedInstances()[0];
}
function instItem(i, cls) {
  return el("div", { class: cls }, iconCanvas(i.icon),
    el("div", { style: "min-width:0" }, el("div", { class: "inst-name" }, i.name), el("div", { class: "inst-ver" }, instVersionLabel(i))));
}
function renderPicker() {
  const cur = currentInstance();
  const pc = $("#picker-current");
  pc.replaceChildren();
  if (cur) { pc.append(...instItem(cur, "x").childNodes); $("#play-sub").textContent = instVersionLabel(cur); }
  else { pc.append(el("span", { class: "muted" }, "Aucune installation")); $("#play-sub").textContent = ""; }
  $("#picker-menu").replaceChildren(
    ...sortedInstances().map((i) => {
      const it = instItem(i, "picker-item");
      it.addEventListener("click", () => { selectInstance(i.id); $("#picker-menu").classList.add("hidden"); });
      return it;
    }),
    el("div", { class: "picker-item muted", onclick: () => { $("#picker-menu").classList.add("hidden"); editInstance(null); } }, "+ Nouvelle installation")
  );
  updatePlayButton();
}
function selectInstance(id) { selected = id; localStorage.setItem("selected", id); renderPicker(); }
$("#picker-current").addEventListener("click", (e) => { e.stopPropagation(); $("#picker-menu").classList.toggle("hidden"); });
document.addEventListener("click", () => $("#picker-menu").classList.add("hidden"));

function updatePlayButton() {
  const cur = currentInstance();
  const b = $("#play-btn");
  b.disabled = launching || !cur;
  b.querySelector("span").textContent = launching ? "LANCEMENT..." : cur && running.has(cur.id) ? "EN JEU" : "JOUER";
  const acc = activeAccount();
  $("#bottom-right").replaceChildren(
    ...(acc ? [el("div", {}, "Connecté en tant que"), el("b", {}, acc.name)]
      : [el("button", { class: "btn green", onclick: doLogin }, "Se connecter avec Microsoft")])
  );
  $("#hero-title").textContent = acc ? `Bon retour, ${acc.name} !` : "Bienvenue !";
  $("#hero-sub").textContent = acc ? "Choisis une installation en bas puis clique sur Jouer." : "Connecte-toi avec ton compte Microsoft pour jouer.";
}

async function play(id) {
  if (!activeAccount()) { await doLogin(); if (!activeAccount()) return; }
  const inst = state.instances.find((i) => i.id === id) || currentInstance();
  if (!inst || launching) return;
  selectInstance(inst.id);
  launching = true;
  updatePlayButton();
  showProgress("Préparation", 0, 1);
  try {
    await invoke("launch", { id: inst.id });
    running.add(inst.id);
    await refreshState();
  } catch (e) {
    toast("Lancement impossible : " + e, true);
  } finally {
    launching = false;
    hideProgress();
    updatePlayButton();
  }
}
$("#play-btn").addEventListener("click", () => play(selected));

function showProgress(stage, done, total) {
  $("#progress").classList.remove("hidden");
  const pct = total ? Math.round((done / total) * 100) : 0;
  $("#progress-bar").style.width = pct + "%";
  $("#progress-text").textContent = total > 1 ? `${stage} (${done}/${total})` : stage + "...";
}
function hideProgress() { $("#progress").classList.add("hidden"); }
listen("progress", (e) => { if (launching) showProgress(e.payload.stage, e.payload.done, e.payload.total); });
listen("game-state", (e) => {
  const p = e.payload;
  if (p.state === "running") running.add(p.id);
  if (p.state === "exited") {
    running.delete(p.id);
    if (p.crashed) {
      openModal("Le jeu s'est arrêté", [
        el("p", {}, `Minecraft s'est fermé avec le code ${p.code}. Voici la fin du journal :`),
        el("pre", {}, p.log || "(vide)"),
      ], [el("button", { class: "btn", onclick: () => invoke("open_folder", { kind: "root" }) }, "Ouvrir le dossier"), el("button", { class: "btn green", onclick: closeModal }, "OK")]);
    }
  }
  updatePlayButton();
  renderInstances();
});

// ---------------- INSTALLATIONS ----------------
function renderInstances() {
  const q = $("#inst-search").value.toLowerCase();
  const fr = $("#f-release").checked, fs = $("#f-snapshot").checked, fm = $("#f-modded").checked;
  let list = state.instances.filter((i) => {
    if (q && !(i.name + " " + instVersionLabel(i)).toLowerCase().includes(q)) return false;
    if (i.loader !== "vanilla") return fm;
    if (i.version_type === "snapshot") return fs;
    return fr;
  });
  if ($("#inst-sort").value === "name") list.sort((a, b) => a.name.localeCompare(b.name));
  else list = sortedInstances().filter((i) => list.includes(i));
  const rows = list.map((i) => {
    const badges = [];
    if (i.loader !== "vanilla") badges.push(el("span", { class: "badge " + i.loader }, LOADER_LABEL[i.loader]));
    if (i.version_type === "snapshot") badges.push(el("span", { class: "badge snapshot" }, "Snapshot"));
    return el("div", { class: "inst-row", ondblclick: () => editInstance(i) },
      iconCanvas(i.icon),
      el("div", { class: "meta" },
        el("div", { class: "inst-name" }, i.name, ...badges),
        el("div", { class: "inst-ver" }, instVersionLabel(i), " · ", timeAgo(i.last_played))),
      el("div", { class: "actions" },
        el("button", { class: "btn small", onclick: () => invoke("open_folder", { kind: "instance", id: i.id }) }, "Dossier"),
        el("button", { class: "btn small", onclick: () => editInstance(i) }, "Modifier"),
        el("button", { class: "btn small", onclick: () => duplicate(i) }, "Dupliquer"),
        el("button", { class: "btn small red", onclick: () => removeInstance(i) }, "Supprimer")),
      el("button", { class: "btn green", onclick: () => play(i.id) }, running.has(i.id) ? "En jeu" : "Jouer"));
  });
  $("#inst-list").replaceChildren(...(rows.length ? rows : [el("p", { class: "muted" }, "Aucune installation ne correspond.")]));
}
["#inst-search", "#f-release", "#f-snapshot", "#f-modded", "#inst-sort"].forEach((s) => $(s).addEventListener("input", renderInstances));
$("#new-inst").addEventListener("click", () => editInstance(null));

async function duplicate(i) {
  const copy = { ...i, id: "", name: i.name + " (copie)", last_played: 0, installed_id: "" };
  await invoke("save_instance", { instance: copy });
  await refreshState();
}
function removeInstance(i) {
  const del = el("input", { type: "checkbox" });
  openModal("Supprimer l'installation", [
    el("p", {}, `Supprimer « ${i.name} » ?`),
    el("label", { class: "check" }, del, "Supprimer aussi ses fichiers (mondes, mods, captures...)"),
  ], [
    el("button", { class: "btn", onclick: closeModal }, "Annuler"),
    el("button", { class: "btn red", onclick: async () => {
      await invoke("delete_instance", { id: i.id, deleteFiles: del.checked });
      closeModal();
      await refreshState();
    } }, "Supprimer"),
  ]);
}

// --- Fenêtre création / modification ---
const versionCache = {};
async function versions(kind) {
  if (!versionCache[kind]) versionCache[kind] = await invoke("list_versions", { kind });
  return versionCache[kind];
}

function editInstance(inst) {
  const isNew = !inst;
  const d = inst ? { ...inst } : { id: "", name: "", loader: "vanilla", mc_version: "", loader_version: "", version_type: "release", icon: "grass", ram: 0, jvm_args: "", latest: false };
  let nameTouched = !isNew;
  const filters = { release: true, snapshot: false, old: false };

  const name = el("input", { type: "text", placeholder: "Nom de l'installation", value: d.name });
  name.addEventListener("input", () => { nameTouched = true; d.name = name.value; });
  const icons = el("div", { class: "icons" }, ...Object.keys(ICONS).map((k) => {
    const c = iconCanvas(k, k === d.icon ? "on" : "");
    c.addEventListener("click", () => { d.icon = k; icons.querySelectorAll("canvas").forEach((x) => x.classList.toggle("on", x === c)); });
    return c;
  }));
  const markIcon = () => icons.querySelectorAll("canvas").forEach((c, i) => c.classList.toggle("on", Object.keys(ICONS)[i] === d.icon));
  const loaders = ["vanilla", "iris", "fabric", "forge"].concat(state.hasPvpMod ? ["pvp"] : []);
  const seg = el("div", { class: "seg" }, ...loaders.map((l) => el("button", { class: l === d.loader ? "on" : "", onclick: () => setLoader(l) }, LOADER_LABEL[l])));
  const search = el("input", { type: "search", placeholder: "Rechercher une version (ex : 1.8.9)" });
  const fbox = el("div", { class: "row" });
  const vlist = el("div", { class: "vlist" }, el("p", { class: "muted", style: "padding:10px" }, "Chargement des versions..."));
  const loaderSel = el("select");
  const loaderRow = el("label", { class: "field" }, "Version du loader", loaderSel);
  const ram = el("input", { type: "number", min: 0, step: 512, value: d.ram || "" , placeholder: "défaut" });
  const jvm = el("input", { type: "text", value: d.jvm_args, placeholder: "ex : -Dfml.ignoreInvalidMinecraftCertificates=true" });

  ["release", "snapshot", "old"].forEach((k) => {
    const cb = el("input", { type: "checkbox" });
    cb.checked = filters[k];
    cb.addEventListener("change", () => { filters[k] = cb.checked; drawList(); });
    fbox.append(el("label", { class: "check" }, cb, { release: "Versions officielles", snapshot: "Snapshots", old: "Anciennes (beta/alpha)" }[k]));
  });
  search.addEventListener("input", () => drawList());
  loaderSel.addEventListener("change", () => { d.loader_version = loaderSel.value; autoName(); });

  function autoName() {
    if (nameTouched) return;
    if (d.loader === "pvp") d.name = "PvP Client 1.8.9";
    else if (d.latest) d.name = "Dernière version";
    else if (d.mc_version) d.name = d.loader === "vanilla" ? d.mc_version : `${LOADER_LABEL[d.loader]} ${d.mc_version}`;
    name.value = d.name;
  }

  let vanilla = null;
  async function setLoader(l) {
    d.loader = l;
    seg.querySelectorAll("button").forEach((b, i) => b.classList.toggle("on", loaders[i] === l));
    if (l !== "vanilla") d.latest = false;
    if (l === "pvp") {
      d.mc_version = "1.8.9"; d.loader_version = "1.8.9-11.15.1.2318-1.8.9"; d.version_type = "release";
      if (isNew && d.icon === "grass") d.icon = "sword";
      markIcon();
      search.classList.add("hidden"); fbox.classList.add("hidden"); loaderRow.classList.add("hidden");
      vlist.replaceChildren(el("div", { style: "padding:14px;line-height:1.6" },
        el("b", {}, "Minecraft 1.8.9 + Forge + ton mod PvP Client"), el("br"),
        "Old Animations (1.7), Toggle Sprint, CPS, Armor Status, Potion Effects...", el("br"),
        el("span", { class: "muted" }, "Pour OptiFine : télécharge OptiFine 1.8.9 HD U M5 et mets-le dans le dossier mods de l'installation (bouton Dossier).")));
      autoName();
      return;
    }
    search.classList.remove("hidden"); fbox.classList.remove("hidden");
    loaderRow.classList.toggle("hidden", l === "vanilla" || l === "iris");
    if (l === "iris" && isNew && d.icon === "grass") d.icon = "diamond";
    markIcon();
    vlist.replaceChildren(el("p", { class: "muted", style: "padding:10px" }, "Chargement des versions..."));
    try {
      vanilla = vanilla || (await versions("vanilla"));
      if (l !== "vanilla") await versions(l);
      if (d.loader === l) drawList();
    } catch (e) {
      vlist.replaceChildren(el("p", { class: "muted", style: "padding:10px" }, "Impossible de charger les versions : " + e));
    }
  }

  function typeOf(id) {
    const v = vanilla && vanilla.versions.find((x) => x.id === id);
    return v ? v.type : "snapshot";
  }

  function drawList() {
    const q = search.value.trim().toLowerCase();
    let items;
    if (d.loader === "vanilla") items = vanilla.versions.map((v) => ({ id: v.id, type: v.type, date: v.date }));
    else {
      const info = versionCache[d.loader];
      items = info.game_versions.map((id) => {
        const v = vanilla.versions.find((x) => x.id === id);
        return { id, type: v ? v.type : "snapshot", date: v ? v.date : "" };
      });
    }
    items = items.filter((v) => {
      if (q && !v.id.toLowerCase().includes(q)) return false;
      if (v.type === "release") return filters.release;
      if (v.type === "snapshot") return filters.snapshot;
      return filters.old;
    });
    const rows = [];
    if (d.loader === "iris") {
      rows.push(el("div", { class: "vitem", style: "cursor:default;color:var(--muted);font-size:12px" },
        "Fabric + Sodium (FPS) + Iris (shaders) installés et mis à jour tout seuls. Mets tes shaders dans le dossier shaderpacks."));
    }
    if (d.loader === "vanilla" && !q) {
      rows.push(el("div", { class: "vitem" + (d.latest ? " on" : ""), onclick: () => pick(null) },
        el("span", {}, el("b", {}, "Dernière version"), el("span", { class: "badge" }, vanilla.latest)), el("span", { class: "d" }, "toujours à jour")));
    }
    for (const v of items.slice(0, 400)) {
      rows.push(el("div", { class: "vitem" + (!d.latest && d.mc_version === v.id ? " on" : ""), onclick: () => pick(v) },
        el("span", {}, v.id, v.type !== "release" ? el("span", { class: "badge " + (v.type === "snapshot" ? "snapshot" : "") }, v.type === "snapshot" ? "Snapshot" : v.type.replace("old_", "")) : null),
        el("span", { class: "d" }, v.date)));
    }
    vlist.replaceChildren(...(rows.length ? rows : [el("p", { class: "muted", style: "padding:10px" }, "Aucune version avec ces filtres.")]));
    const on = vlist.querySelector(".on");
    if (on) on.scrollIntoView({ block: "nearest" });
    fillLoaderVersions();
  }

  function pick(v) {
    if (!v) { d.latest = true; d.mc_version = vanilla.latest; d.version_type = "release"; }
    else { d.latest = false; d.mc_version = v.id; d.version_type = v.type; }
    d.loader_version = "";
    drawList();
    autoName();
  }

  function fillLoaderVersions() {
    if (d.loader === "vanilla" || d.loader === "pvp" || d.loader === "iris") return;
    const info = versionCache[d.loader];
    const key = d.loader === "fabric" ? "*" : d.mc_version;
    const list = (info.loader_versions[key] || []).slice(0, 80);
    const rec = info.recommended[key];
    loaderSel.replaceChildren(...list.map((v) => el("option", { value: v }, (d.loader === "forge" ? v.split("-")[1] || v : v) + (v === rec ? "  ★ conseillée" : ""))));
    if (!list.length) loaderSel.append(el("option", { value: "" }, d.mc_version ? "Aucune version pour " + d.mc_version : "Choisis d'abord une version"));
    if (!d.loader_version || !list.includes(d.loader_version)) d.loader_version = rec || list[0] || "";
    loaderSel.value = d.loader_version;
  }

  const save = el("button", { class: "btn green", onclick: async () => {
    d.name = name.value.trim() || d.name || d.mc_version;
    d.ram = parseInt(ram.value) || 0;
    d.jvm_args = jvm.value.trim();
    if (!d.mc_version && !d.latest) return toast("Choisis une version", true);
    if ((d.loader === "forge" || d.loader === "fabric") && !d.loader_version) return toast("Aucune version de " + LOADER_LABEL[d.loader] + " pour " + d.mc_version, true);
    if (!d.name) return toast("Donne un nom à l'installation", true);
    try {
      const saved = await invoke("save_instance", { instance: d });
      closeModal();
      await refreshState();
      if (isNew) selectInstance(saved.id);
      toast(isNew ? "Installation créée" : "Installation modifiée");
    } catch (e) { toast(e, true); }
  } }, isNew ? "Créer" : "Enregistrer");

  openModal(isNew ? "Nouvelle installation" : "Modifier l'installation", [
    el("label", { class: "field" }, "Nom", name),
    el("label", { class: "field" }, "Icône", icons),
    el("label", { class: "field" }, "Type", seg),
    fbox, search, vlist, loaderRow,
    el("details", {}, el("summary", {}, "Options avancées"),
      el("div", { class: "body", style: "padding:10px 0 0" },
        el("label", { class: "field" }, "Mémoire (Mo, vide = paramètres généraux)", ram),
        el("label", { class: "field" }, "Arguments JVM en plus", jvm))),
  ], [el("button", { class: "btn", onclick: closeModal }, "Annuler"), save]);
  if (d.latest && vanilla) d.mc_version = vanilla.latest;
  setLoader(d.loader);
}

// ---------------- SKINS ----------------
async function renderSkins() {
  renderSkinLibrary();
  if (!activeAccount()) {
    $("#skin-info").textContent = "Connecte-toi pour voir ton skin.";
    return;
  }
  if (!profile) await loadProfile();
  if (profile && profile.skin) {
    const img = await loadImage(profile.skin);
    drawSkin($("#skin-front"), img, profile.variant === "slim", false);
    drawSkin($("#skin-back"), img, profile.variant === "slim", true);
    $("#skin-info").textContent = `${profile.name} · modèle ${profile.variant === "slim" ? "fin (Alex)" : "classique (Steve)"}`;
  }
}
async function loadProfile() {
  try {
    profile = await invoke("skin_profile");
    renderAccount();
  } catch (e) {
    $("#skin-info").textContent = "Skin indisponible : " + e;
  }
}
$("#skin-refresh").addEventListener("click", async () => { profile = null; await renderSkins(); });

async function renderSkinLibrary() {
  const list = await invoke("skin_library");
  const cards = [];
  for (const s of list) {
    const c = el("canvas", { width: 64, height: 128 });
    if (s.data) loadImage(s.data).then((img) => drawSkin(c, img, s.variant === "slim", false));
    cards.push(el("div", { class: "skin-card" }, c, el("div", { class: "name" }, s.name), el("div", { class: "muted small" }, s.variant === "slim" ? "Fin" : "Classique"),
      el("div", { class: "row" },
        el("button", { class: "btn small green", onclick: () => applySkin(s.data, s.variant) }, "Utiliser"),
        el("button", { class: "btn small red", onclick: async () => { await invoke("skin_remove", { id: s.id }); renderSkinLibrary(); } }, "✕"))));
  }
  $("#skin-grid").replaceChildren(...(cards.length ? cards : [el("p", { class: "muted" }, "Ta bibliothèque est vide. Ajoute un skin (fichier PNG 64x64).")]));
}
async function applySkin(data, variant) {
  if (!activeAccount()) return toast("Connecte-toi d'abord", true);
  try {
    await invoke("skin_upload", { png: data, variant });
    toast("Skin changé ! Il apparaîtra en jeu dans quelques instants.");
    profile = null;
    renderSkins();
  } catch (e) { toast(e, true); }
}
$("#skin-new").addEventListener("click", () => {
  let data = "";
  const nm = el("input", { type: "text", placeholder: "Nom du skin" });
  const file = el("input", { type: "file", accept: "image/png" });
  const variant = el("select", {}, el("option", { value: "classic" }, "Classique (bras larges)"), el("option", { value: "slim" }, "Fin (bras fins)"));
  const prev = el("canvas", { width: 64, height: 128, style: "width:96px;height:192px;image-rendering:pixelated" });
  const redraw = async () => { if (data) drawSkin(prev, await loadImage(data), variant.value === "slim", false); };
  variant.addEventListener("change", redraw);
  file.addEventListener("change", () => {
    const f = file.files[0];
    if (!f) return;
    if (!nm.value) nm.value = f.name.replace(/\.png$/i, "");
    const r = new FileReader();
    r.onload = () => { data = r.result; redraw(); };
    r.readAsDataURL(f);
  });
  const add = async (use) => {
    if (!data) return toast("Choisis un fichier PNG", true);
    try {
      await invoke("skin_add", { name: nm.value || "Skin", variant: variant.value, png: data });
      closeModal();
      renderSkinLibrary();
      if (use) applySkin(data, variant.value);
    } catch (e) { toast(e, true); }
  };
  openModal("Nouveau skin", [
    el("div", { class: "row", style: "align-items:flex-start;gap:20px" },
      prev,
      el("div", { style: "display:flex;flex-direction:column;gap:10px;flex:1" },
        el("label", { class: "field" }, "Nom", nm), el("label", { class: "field" }, "Modèle", variant), el("label", { class: "field" }, "Fichier PNG (64x64)", file))),
  ], [el("button", { class: "btn", onclick: closeModal }, "Annuler"), el("button", { class: "btn", onclick: () => add(false) }, "Enregistrer"), el("button", { class: "btn green", onclick: () => add(true) }, "Enregistrer et utiliser")]);
});

// ---------------- COMPTES ----------------
let profileImg = null;
async function renderAccount() {
  const acc = activeAccount();
  const box = $("#account");
  profileImg = profile && profile.skin ? await loadImage(profile.skin).catch(() => null) : null;
  box.replaceChildren(...(acc ? [headCanvas(profileImg), el("span", {}, acc.name)] : [el("button", { class: "btn green", onclick: doLogin }, "Se connecter")]));
  box.onclick = acc ? () => goTab("settings") : null;
  $("#accounts-list").replaceChildren(
    ...state.accounts.list.map((a) =>
      el("div", { class: "acc-row" }, headCanvas(a.uuid === state.accounts.active ? profileImg : null),
        el("div", { class: "grow" }, el("b", {}, a.name), a.uuid === state.accounts.active ? el("span", { class: "badge" }, "actif") : null),
        a.uuid !== state.accounts.active ? el("button", { class: "btn small", onclick: async () => { state.accounts = await invoke("switch_account", { uuid: a.uuid }); profile = null; afterAccountChange(); } }, "Utiliser") : null,
        el("button", { class: "btn small red", onclick: async () => { state.accounts = await invoke("logout", { uuid: a.uuid }); profile = null; afterAccountChange(); } }, "Déconnecter"))),
    ...(state.accounts.list.length ? [] : [el("p", { class: "muted" }, "Aucun compte. Minecraft Java demande un compte Microsoft qui possède le jeu.")])
  );
  updatePlayButton();
}
function afterAccountChange() { renderAccount(); if (activeAccount()) loadProfile(); }
async function doLogin() {
  try {
    toast("Une fenêtre Microsoft s'ouvre : connecte-toi dedans.");
    state.accounts = await invoke("login");
    profile = null;
    afterAccountChange();
    toast("Connecté en tant que " + activeAccount().name);
  } catch (e) {
    if (!String(e).includes("annul")) toast("Connexion impossible : " + e, true);
  }
}
$("#add-account").addEventListener("click", doLogin);

// ---------------- PARAMÈTRES ----------------
function bindSettings() {
  const s = state.settings;
  const save = () => invoke("save_settings", { settings: s }).catch((e) => toast(e, true));
  const ram = $("#s-ram");
  ram.value = s.max_ram;
  const ramText = () => ($("#ram-label").textContent = (s.max_ram / 1024).toFixed(1).replace(".0", "") + " Go");
  ramText();
  ram.oninput = () => { s.max_ram = +ram.value; ramText(); };
  ram.onchange = save;
  const auto = $("#s-java-auto"), java = $("#s-java");
  auto.checked = !s.java_path;
  java.value = s.java_path;
  java.classList.toggle("hidden", auto.checked);
  auto.onchange = () => { java.classList.toggle("hidden", auto.checked); if (auto.checked) { s.java_path = ""; java.value = ""; save(); } };
  java.onchange = () => { s.java_path = java.value.trim().replace(/^"|"$/g, ""); save(); };
  $("#s-jvm").value = s.jvm_args;
  $("#s-jvm").onchange = (e) => { s.jvm_args = e.target.value; save(); };
  $("#s-width").value = s.width; $("#s-height").value = s.height;
  $("#s-width").onchange = (e) => { s.width = +e.target.value || 1280; save(); };
  $("#s-height").onchange = (e) => { s.height = +e.target.value || 720; save(); };
  $("#s-fullscreen").checked = s.fullscreen;
  $("#s-fullscreen").onchange = (e) => { s.fullscreen = e.target.checked; save(); };
  $("#s-onlaunch").value = s.on_launch;
  $("#s-onlaunch").onchange = (e) => { s.on_launch = e.target.value; save(); };
  $("#about").textContent = `Ember Launcher ${state.version} · Données : ${state.root} · Projet non officiel, sans lien avec Mojang ou Microsoft.`;
}
$("#open-root").addEventListener("click", () => invoke("open_folder", { kind: "root" }));

// ---------------- Démarrage ----------------
async function refreshState() {
  state = await invoke("get_state");
  renderPicker();
  renderInstances();
}
(async function init() {
  renderShortcuts();
  await refreshState();
  bindSettings();
  renderAccount();
  if (activeAccount()) loadProfile();
  // précharge la liste des versions en arrière-plan (création d'installation instantanée)
  setTimeout(() => versions("vanilla").catch(() => {}), 800);
})();

// ---------------- Mode aperçu (navigateur, sans Tauri) ----------------
function mockInvoke(cmd, args) {
  const now = Date.now() / 1000;
  const db = (window.__mock = window.__mock || {
    settings: { java_path: "", max_ram: 4096, jvm_args: "-XX:+UseG1GC", width: 1280, height: 720, fullscreen: false, on_launch: "hide" },
    instances: [
      { id: "pvp-client", name: "PvP Client 1.8.9", loader: "pvp", mc_version: "1.8.9", loader_version: "1.8.9-11.15.1.2318-1.8.9", version_type: "release", icon: "sword", last_played: now - 3600 },
      { id: "latest-release", name: "Dernière version", loader: "vanilla", mc_version: "1.21.4", version_type: "release", icon: "grass", latest: true, last_played: now - 86400 * 3 },
      { id: "fabric", name: "Fabric 1.21.4", loader: "fabric", mc_version: "1.21.4", loader_version: "0.16.9", version_type: "release", icon: "diamond", last_played: 0 },
    ],
    accounts: { active: "a", list: [{ uuid: "a", name: "Calliste" }] },
  });
  const vs = [{ id: "1.21.4", type: "release", date: "2024-12-03" }, { id: "24w46a", type: "snapshot", date: "2024-11-13" }, { id: "1.20.1", type: "release", date: "2023-06-12" }, { id: "1.8.9", type: "release", date: "2015-12-09" }, { id: "b1.7.3", type: "old_beta", date: "2011-07-08" }];
  const r = {
    get_state: () => ({ ...db, hasPvpMod: true, version: "1.0.0", root: "C:\\Users\\toi\\AppData\\Roaming\\.emberlauncher" }),
    list_versions: () => args.kind === "vanilla" ? { versions: vs, latest: "1.21.4" }
      : args.kind === "iris" ? { game_versions: ["1.21.4", "1.20.1"] }
      : args.kind === "fabric" ? { game_versions: ["1.21.4", "24w46a", "1.20.1"], loader_versions: { "*": ["0.16.9", "0.16.8"] }, recommended: { "*": "0.16.9" } }
      : { game_versions: ["1.21.4", "1.20.1", "1.8.9"], loader_versions: { "1.20.1": ["1.20.1-47.3.0", "1.20.1-47.2.0"], "1.8.9": ["1.8.9-11.15.1.2318-1.8.9"], "1.21.4": ["1.21.4-54.0.12"] }, recommended: { "1.20.1": "1.20.1-47.3.0", "1.8.9": "1.8.9-11.15.1.2318-1.8.9", "1.21.4": "1.21.4-54.0.12" } },
    skin_library: () => [],
    skin_profile: () => ({ name: "Calliste", skin: "", variant: "classic" }),
    save_instance: () => { const i = { ...args.instance, id: args.instance.id || "new" + Math.random() }; db.instances = db.instances.filter((x) => x.id !== i.id).concat(i); return i; },
  };
  return Promise.resolve(r[cmd] ? r[cmd]() : null);
}
