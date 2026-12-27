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

const LOADER_LABEL = { vanilla: "Vanilla", optifine: "OptiFine", fabric: "Fabric", forge: "Forge", iris: "Iris & Sodium", pvp: "PvP Client" };
function instVersionLabel(i) {
  if (i.latest) return "Dernière version" + (i.mc_version ? ` (${i.mc_version})` : "");
  if (i.loader === "vanilla") return i.mc_version;
  if (i.loader === "pvp") return `Forge ${i.mc_version} + PvP Client`;
  if (i.loader === "iris") return `${i.mc_version} · Iris & Sodium (shaders)`;
  if (i.loader === "optifine") return `${i.mc_version} · OptiFine ${i.loader_version.replace(/^OptiFine_[^_]+_/, "").replace(/\.jar$/, "").replace(/_/g, " ")}`;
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
    const m = String(e).match(/MANUAL_NEEDED:(\[.*\])/s);
    if (m) manualNeeded(JSON.parse(m[1]), inst.id);
    else toast("Lancement impossible : " + e, true);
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
  const d = inst ? { ...inst, mods: [...(inst.mods || [])] } : { id: "", name: "", loader: "vanilla", mc_version: "", loader_version: "", version_type: "release", icon: "grass", ram: 0, jvm_args: "", latest: false, mods: [], optifine: "" };
  let nameTouched = !isNew;
  let view = isNew ? "all" : d.loader;
  const filters = { release: true, snapshot: false, old: false };

  const name = el("input", { type: "text", placeholder: "Nom de l'installation", value: d.name });
  name.addEventListener("input", () => { nameTouched = true; d.name = name.value; });
  const markIcon = () => icons.querySelectorAll("canvas").forEach((c, i) => c.classList.toggle("on", Object.keys(ICONS)[i] === d.icon));
  const icons = el("div", { class: "icons" }, ...Object.keys(ICONS).map((k) => {
    const c = iconCanvas(k, k === d.icon ? "on" : "");
    c.addEventListener("click", () => { d.icon = k; markIcon(); });
    return c;
  }));
  const views = ["all", "vanilla", "optifine", "iris", "fabric", "forge"].concat(state.hasPvpMod ? ["pvp"] : []);
  const VIEW_LABEL = { ...LOADER_LABEL, all: "Tous", optifine: "OptiFine" };
  const seg = el("div", { class: "seg" }, ...views.map((l) => el("button", { onclick: () => setView(l) }, VIEW_LABEL[l])));
  const search = el("input", { type: "search", placeholder: "Rechercher une version (ex : 1.8.9)" });
  const fbox = el("div", { class: "row" });
  const info = el("p", { class: "muted small", style: "margin:0" });
  const vlist = el("div", { class: "vlist" });
  const loaderSel = el("select");
  const loaderRow = el("label", { class: "field" }, "", loaderSel);
  const modsBox = el("div", { class: "field" });
  const ram = el("input", { type: "number", min: 0, step: 512, value: d.ram || "", placeholder: "défaut" });
  const jvm = el("input", { type: "text", value: d.jvm_args, placeholder: "ex : -Dfml.ignoreInvalidMinecraftCertificates=true" });

  ["release", "snapshot", "old"].forEach((k) => {
    const cb = el("input", { type: "checkbox" });
    cb.checked = filters[k];
    cb.addEventListener("change", () => { filters[k] = cb.checked; drawList(); });
    fbox.append(el("label", { class: "check" }, cb, { release: "Versions officielles", snapshot: "Snapshots", old: "Anciennes (beta/alpha)" }[k]));
  });
  search.addEventListener("input", () => drawList());
  loaderSel.addEventListener("change", () => { d.loader_version = loaderSel.value; autoName(); drawList(); });

  const INFO = {
    all: "Tape une version (ex : 1.8.9) pour voir tout ce qui existe pour elle : vanilla, OptiFine, Iris, Fabric, Forge...",
    vanilla: "Minecraft sans mods.",
    optifine: "OptiFine seul (sans Forge), comme avec son installateur. Sa licence interdit de le télécharger à ta place : au premier lancement, le launcher ouvre la page officielle, tu cliques sur Download, et il fait le reste tout seul.",
    iris: "Fabric + Sodium (FPS) + Iris (shaders), installés et mis à jour tout seuls. Mets tes shaders dans le dossier shaderpacks.",
    fabric: "Loader léger, idéal pour les versions récentes et les mods d'optimisation.",
    forge: "Le loader classique (1.7.10, 1.8.9, 1.12.2...). Tu peux ajouter OptiFine et des mods en dessous.",
    pvp: "Minecraft + Forge + ton mod PvP Client (Toggle Sprint/Sneak, CPS, Reach, Armor Status... et Old Animations en 1.8.9).",
  };

  function autoName() {
    if (nameTouched) return;
    if (d.loader === "pvp") d.name = "PvP Client " + d.mc_version;
    else if (d.latest) d.name = "Dernière version";
    else if (d.loader === "optifine") d.name = `OptiFine ${d.mc_version}`;
    else if (d.mc_version) d.name = d.loader === "vanilla" ? d.mc_version : `${LOADER_LABEL[d.loader]} ${d.mc_version}`;
    name.value = d.name;
  }

  let vanilla = null;
  const need = { all: ["optifine", "iris", "fabric", "forge"], vanilla: [], optifine: ["optifine"], iris: ["iris"], fabric: ["fabric"], forge: ["forge", "optifine"], pvp: ["optifine"] };
  async function setView(v) {
    view = v;
    seg.querySelectorAll("button").forEach((b, i) => b.classList.toggle("on", views[i] === v));
    info.textContent = INFO[v];
    if (v !== "all") setLoader(v, false);
    const pvp = v === "pvp";
    search.classList.toggle("hidden", pvp); fbox.classList.toggle("hidden", pvp);
    vlist.replaceChildren(el("p", { class: "muted", style: "padding:10px" }, "Chargement des versions..."));
    try {
      vanilla = vanilla || (await versions("vanilla"));
      await Promise.all(need[v].map((k) => versions(k).catch(() => null)));
      if (view === v) drawList();
    } catch (e) {
      vlist.replaceChildren(el("p", { class: "muted", style: "padding:10px" }, "Impossible de charger les versions : " + e));
    }
  }

  function setLoader(l, keepVersion = true) {
    if (d.loader !== l) { d.loader_version = ""; if (!keepVersion && l !== "vanilla") d.latest = false; }
    d.loader = l;
    if (l !== "vanilla") d.latest = false;
    if (l === "pvp") {
      if (!state.pvpVersions.includes(d.mc_version)) d.mc_version = state.pvpVersions[0];
      d.loader_version = state.pvpForge[d.mc_version]; d.version_type = "release";
    }
    if (isNew && ["grass", "sword", "diamond", "ember"].includes(d.icon)) d.icon = { pvp: "sword", iris: "diamond", optifine: "ember" }[l] || "grass";
    markIcon();
    autoName();
  }

  const typeOf = (id) => { const v = vanilla && vanilla.versions.find((x) => x.id === id); return v ? v.type : "snapshot"; };
  const dateOf = (id) => { const v = vanilla && vanilla.versions.find((x) => x.id === id); return v ? v.date : ""; };
  const passes = (id, q) => {
    if (q && !id.toLowerCase().includes(q)) return false;
    const t = typeOf(id);
    return t === "release" ? filters.release : t === "snapshot" ? filters.snapshot : filters.old;
  };
  function gameVersionsFor(l) {
    const c = versionCache[l];
    if (l === "vanilla") return vanilla.versions.map((v) => v.id);
    if (!c) return [];
    if (l === "optifine") return vanilla.versions.map((v) => v.id).filter((id) => c[id]);
    return c.game_versions;
  }
  const short = (l, v) => (l === "forge" ? v.split("-")[1] || v : l === "optifine" ? v.replace(/^OptiFine_[^_]+_/, "").replace(/\.jar$/, "").replace(/_/g, " ") : v);
  function loaderVersions(l, mc) {
    const c = versionCache[l];
    if (!c) return { list: [], rec: "" };
    if (l === "optifine") return { list: c[mc] || [], rec: (c[mc] || [])[0] };
    if (l === "fabric") return { list: c.loader_versions["*"], rec: c.recommended["*"] };
    if (l === "forge") return { list: c.loader_versions[mc] || [], rec: c.recommended[mc] };
    return { list: [], rec: "" };
  }

  function row(label, sub, on, click, badge) {
    return el("div", { class: "vitem" + (on ? " on" : ""), onclick: click },
      el("span", {}, label, badge ? el("span", { class: "badge " + badge[1] }, badge[0]) : null), el("span", { class: "d" }, sub));
  }

  function drawList() {
    if (view === "pvp") {
      vlist.replaceChildren(...state.pvpVersions.map((id) => row(id, id === "1.7.10" ? "Forge 10.13.4.1614" : "Forge 11.15.1.2318", d.mc_version === id, () => {
        d.mc_version = id; d.loader_version = state.pvpForge[id]; autoName(); drawList();
      })));
      drawMods();
      return;
    }
    const q = search.value.trim().toLowerCase();
    const rows = [];
    if (view === "all") {
      if (!q) {
        rows.push(el("p", { class: "muted", style: "padding:10px" }, "Tape une version dans la recherche (ex : 1.8.9, 1.20.1, 1.21)."));
      } else {
        for (const id of vanilla.versions.map((v) => v.id).filter((id) => passes(id, q)).slice(0, 12)) {
          rows.push(el("div", { class: "vgroup" }, id, el("span", { class: "d" }, dateOf(id))));
          const pick = (l, lv) => () => { setLoader(l); d.mc_version = id; d.version_type = typeOf(id); d.loader_version = lv; d.latest = false; autoName(); drawList(); };
          const is = (l, lv) => d.loader === l && d.mc_version === id && (lv === undefined || d.loader_version === lv);
          rows.push(row("Vanilla", "", is("vanilla"), pick("vanilla", "")));
          if ((state.pvpVersions || []).includes(id)) rows.push(row("PvP Client", "Forge + ton mod", is("pvp"), pick("pvp", state.pvpForge[id]), ["PvP", "pvp"]));
          for (const f of loaderVersions("optifine", id).list) rows.push(row("OptiFine " + short("optifine", f), "sans Forge", is("optifine", f), pick("optifine", f), ["OptiFine", "optifine"]));
          if ((versionCache.iris?.game_versions || []).includes(id)) rows.push(row("Iris & Sodium", "shaders + FPS", is("iris"), pick("iris", ""), ["Iris", "iris"]));
          if ((versionCache.fabric?.game_versions || []).includes(id)) { const r = loaderVersions("fabric", id).rec; rows.push(row("Fabric " + r, "conseillée", is("fabric"), pick("fabric", r), ["Fabric", "fabric"])); }
          const fg = loaderVersions("forge", id);
          for (const f of fg.list.slice(0, 15)) rows.push(row("Forge " + short("forge", f), f === fg.rec ? "★ conseillée" : "", is("forge", f), pick("forge", f), ["Forge", "forge"]));
          if (fg.list.length > 15) rows.push(el("div", { class: "vitem d" }, `+ ${fg.list.length - 15} autres versions de Forge dans l'onglet Forge`));
        }
        if (rows.length === 0) rows.push(el("p", { class: "muted", style: "padding:10px" }, "Aucune version ne correspond."));
      }
    } else {
      if (view === "vanilla" && !q) rows.push(row(el("b", {}, "Dernière version"), "toujours à jour", d.latest, () => { d.latest = true; d.mc_version = vanilla.latest; d.version_type = "release"; autoName(); drawList(); }, [vanilla.latest, ""]));
      for (const id of gameVersionsFor(view).filter((id) => passes(id, q)).slice(0, 400)) {
        const t = typeOf(id);
        rows.push(row(id, dateOf(id), !d.latest && d.mc_version === id, () => {
          d.latest = false; d.mc_version = id; d.version_type = t; d.loader_version = ""; autoName(); drawList();
        }, t !== "release" ? [t === "snapshot" ? "Snapshot" : t.replace("old_", ""), t === "snapshot" ? "snapshot" : ""] : null));
      }
      if (!rows.length) rows.push(el("p", { class: "muted", style: "padding:10px" }, "Aucune version avec ces filtres."));
    }
    vlist.replaceChildren(...rows);
    const on = vlist.querySelector(".on");
    if (on) on.scrollIntoView({ block: "nearest" });
    fillLoaderVersions();
    drawMods();
  }

  function fillLoaderVersions() {
    const show = ["fabric", "forge", "optifine"].includes(d.loader) && view !== "all";
    loaderRow.classList.toggle("hidden", !show);
    if (!show) return;
    loaderRow.firstChild.textContent = d.loader === "optifine" ? "Édition d'OptiFine" : "Version de " + LOADER_LABEL[d.loader];
    const { list, rec } = loaderVersions(d.loader, d.mc_version);
    loaderSel.replaceChildren(...list.slice(0, 80).map((v) => el("option", { value: v }, short(d.loader, v) + (v === rec ? "  ★ conseillée" : ""))));
    if (!list.length) loaderSel.append(el("option", { value: "" }, d.mc_version ? "Rien pour " + d.mc_version : "Choisis d'abord une version"));
    if (!d.loader_version || !list.includes(d.loader_version)) d.loader_version = rec || list[0] || "";
    loaderSel.value = d.loader_version;
  }

  // ---- choix des mods ----
  let modQuery = "", modTimer = null, modKey = "";
  const modSearch = el("input", { type: "search", placeholder: "Chercher un mod (ex : lithium, patcher...)" });
  const modList = el("div", { class: "vlist", style: "height:200px" });
  const chips = el("div", { class: "chips" });
  modSearch.addEventListener("input", () => { clearTimeout(modTimer); modTimer = setTimeout(() => { modQuery = modSearch.value; modKey = ""; drawMods(); }, 300); });
  const hasMod = (m) => d.mods.some((x) => x.id === m.id);
  const toggleMod = (m) => { if (hasMod(m)) d.mods = d.mods.filter((x) => x.id !== m.id); else d.mods.push({ id: m.id, slug: m.slug, title: m.title }); drawChips(); drawModRows(); };
  let lastHits = [];
  function drawChips() {
    const fixed = d.loader === "iris" ? ["Sodium", "Iris"] : [];
    chips.replaceChildren(
      ...fixed.map((t) => el("span", { class: "chip fixed" }, t + " (inclus)")),
      ...(d.optifine ? [el("span", { class: "chip" }, "OptiFine " + short("optifine", d.optifine), el("b", { onclick: () => { d.optifine = ""; drawChips(); drawModRows(); } }, " ✕"))] : []),
      ...d.mods.map((m) => el("span", { class: "chip" }, m.title, el("b", { onclick: () => toggleMod(m) }, " ✕"))),
      ...(fixed.length || d.optifine || d.mods.length ? [] : [el("span", { class: "muted small" }, "Aucun mod choisi.")]),
    );
  }
  function modRow(m, checked, onclick, extra) {
    return el("div", { class: "modrow", onclick },
      el("input", { type: "checkbox", checked: checked || false }),
      m.icon ? el("img", { src: m.icon, loading: "lazy" }) : el("div", { class: "noicon" }),
      el("div", { class: "grow" }, el("b", {}, m.title), extra ? el("span", { class: "badge" }, extra) : null, el("div", { class: "muted small" }, m.description || "")));
  }
  // un mod "maison" n'apparaît que s'il correspond à la recherche (titre, description, mots-clés)
  const matchQ = (m) => {
    const q = modQuery.trim().toLowerCase();
    if (!q) return true;
    const norm = (t) => (t || "").toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "");
    const hay = norm([m.title, m.description, m.keywords].join(" "));
    return norm(q).split(/\s+/).every((w) => hay.includes(w));
  };
  function drawModRows() {
    const rows = [];
    const mc = d.mc_version;
    if (["forge", "pvp"].includes(d.loader)) {
      const pvpOk = (state.pvpVersions || []).includes(mc) && d.loader === "forge";
      const add = (m, extra) => { if (matchQ(m)) rows.push(modRow(m, hasMod(m), () => toggleMod(m), extra)); };
      // 1. toggle sprint / sneak
      if (pvpOk) add({ id: "pvp:Toggle Sprint", title: "Toggle Sprint + Toggle Sneak", description: "R pour courir sans tenir Ctrl, G pour rester accroupi (module de ton PvP Client).", keywords: "togglesprint sprint sneak courir accroupi" }, "PvP Client");
      else if (["1.7.10", "1.8", "1.8.8", "1.8.9"].includes(mc) || lastHits.some((h) => h.slug === "better-sprinting"))
        add({ id: "better-sprinting", slug: "better-sprinting", title: "Better Sprinting", description: "Toggle sprint et toggle sneak, sprint dans toutes les directions (chylex).", keywords: "togglesprint sprint sneak courir accroupi" }, "toggle sprint");
      // 2. OptiFine
      const of = loaderVersions("optifine", mc);
      const ofm = { title: "OptiFine", description: "FPS, zoom (touche C), shaders, textures HD. Téléchargé depuis le site officiel au premier lancement.", keywords: "fps zoom shaders optimisation" };
      if (of.rec && matchQ(ofm)) rows.push(modRow(ofm, !!d.optifine, () => { d.optifine = d.optifine ? "" : of.rec; drawChips(); drawModRows(); }, short("optifine", of.rec)));
      // plein écran sans bordure du launcher (marche pour toutes les versions 1.7 à 1.12)
      if (/^1\.([7-9]|1[0-2])(\.|$)/.test(mc)) {
        const fs = { title: "Plein écran sans bordure (réglage du launcher)", description: "Le jeu s'ouvre en plein écran et reste en plein écran avec Alt+Tab. Vaut pour toutes tes installations 1.7 à 1.12.", keywords: "fullscreen plein ecran alt tab alttab borderless fenetre" };
        const on = state.settings.fullscreen && state.settings.borderless;
        if (matchQ(fs)) rows.push(modRow(fs, on, () => {
          state.settings.fullscreen = !on; state.settings.borderless = true;
          invoke("save_settings", { settings: state.settings }); bindSettings(); drawModRows();
        }, "launcher"));
      }
      // 3. les autres modules du PvP Client
      if (pvpOk) {
        for (const [name, desc, only, label, kw] of PVP_MODS) if (!only || only === mc) add({ id: "pvp:" + name, title: label || name, description: desc, keywords: kw }, "PvP Client");
      }
      // 4. mods de bspkrs (CurseForge, téléchargement manuel)
      if (["1.7.10", "1.8", "1.8.9"].includes(mc)) {
        add({ id: "cf:armorstatushud", title: "ArmorStatusHUD (bspkrs)", description: "Durabilité de l'armure et de l'objet en main. Téléchargé depuis CurseForge au premier lancement.", keywords: "armor armure hud" }, "bspkrs");
        if (mc === "1.7.10") add({ id: "cf:fullscreenwindowed", title: "Fullscreen Windowed (Borderless)", description: "F11 = plein écran sans bordure, tu restes en plein écran avec Alt+Tab. Téléchargé depuis CurseForge au premier lancement.", keywords: "fullscreen plein ecran alt tab alttab borderless fenetre f11" }, "CurseForge");
        add({ id: "cf:statuseffecthud", title: "StatusEffectHUD (bspkrs)", description: "Effets de potion à l'écran. Téléchargé depuis CurseForge au premier lancement.", keywords: "potion effets hud" }, "bspkrs");
      }
    }
    for (const m of lastHits) {
      if (d.loader === "iris" && ["sodium", "iris"].includes(m.slug)) continue;
      if (m.slug === "better-sprinting" && rows.length && ["forge", "pvp"].includes(d.loader)) continue;
      rows.push(modRow(m, hasMod(m), () => toggleMod(m), m.downloads ? fmtDl(m.downloads) : null));
    }
    modList.replaceChildren(...(rows.length ? rows : [el("p", { class: "muted", style: "padding:10px" }, "Aucun mod trouvé pour cette version.")]));
  }
  async function drawMods() {
    const modLoader = { fabric: "fabric", iris: "fabric", forge: "forge", pvp: "forge" }[d.loader];
    modsBox.classList.toggle("hidden", !modLoader || !d.mc_version);
    if (!modLoader || !d.mc_version) return;
    drawChips();
    const key = modLoader + d.mc_version + "|" + modQuery;
    if (key === modKey) return drawModRows();
    modKey = key;
    modList.replaceChildren(el("p", { class: "muted", style: "padding:10px" }, "Recherche des mods..."));
    try {
      const hits = await invoke("search_mods", { query: modQuery, loader: modLoader, mc: d.mc_version });
      if (modKey === key) { lastHits = hits || []; drawModRows(); }
    } catch (e) { lastHits = []; drawModRows(); }
  }
  modsBox.append(el("span", {}, "Mods à ajouter (les plus connus d'abord)"), chips, modSearch, modList);

  const save = el("button", { class: "btn green", onclick: async () => {
    d.name = name.value.trim() || d.name || d.mc_version;
    d.ram = parseInt(ram.value) || 0;
    d.jvm_args = jvm.value.trim();
    if (!d.mc_version && !d.latest) return toast("Choisis une version", true);
    if (["forge", "fabric", "optifine"].includes(d.loader) && !d.loader_version) return toast("Aucune version de " + VIEW_LABEL[d.loader] + " pour " + d.mc_version, true);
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
    info, fbox, search, vlist, loaderRow, modsBox,
    el("div", { class: "hint" }, "Tes touches, le plein écran, l'échelle de l'interface et le toggle sprint de Paramètres seront mis automatiquement dans cette installation. ",
      el("a", { href: "#", onclick: (e) => { e.preventDefault(); closeModal(); goTab("settings"); setTimeout(() => $(".keys-card").scrollIntoView({ behavior: "smooth" }), 50); } }, "Voir mes touches")),
    el("details", {}, el("summary", {}, "Options avancées"),
      el("div", { class: "body", style: "padding:10px 0 0" },
        el("label", { class: "field" }, "Mémoire (Mo, vide = paramètres généraux)", ram),
        el("label", { class: "field" }, "Arguments JVM en plus", jvm))),
  ], [el("button", { class: "btn", onclick: closeModal }, "Annuler"), save]);
  if (!isNew && d.mc_version) search.value = "";
  setView(view);
}
const PVP_MODS = [
  ["Borderless", "F11 = plein écran sans bordure : tu restes en plein écran quand tu fais Alt+Tab.", "1.7.10", "Plein écran sans bordure (Borderless)", "fullscreen plein ecran alt tab alttab borderless fenetre f11"],
  ["FOV", "Garde le FOV du sprint sans qu'il bouge avec Vitesse, zoom de l'arc, FOV forcé.", null, null, "fov champ de vision zoom"],
  ["Old Animations", "Animations PvP de la 1.7 : blockhit, manger/boire/arc, sneak doux, armure rouge.", "1.8.9"],
  ["CPS", "Tes clics par seconde (gauche et droit).", null, null, "clics click hud"],
  ["Reach Display", "Distance de ton dernier coup."],
  ["Armor Status", "Durabilité de l'armure et de l'objet en main, flèches avec un arc."],
  ["Potion Effects", "Tes effets de potion et leur durée."],
  ["Chat", "Fond du chat transparent ou à l'opacité réglable, touche H pour cacher/afficher le chat.", null, null, "chat transparent opacite fond"],
  ["Sidebar", "Déplacer ou cacher le scoreboard, cacher les chiffres rouges."],
  ["Fullbright", "Luminosité au maximum."],
  ["Low Fire", "Feu plus bas quand tu brûles."],
];
const fmtDl = (n) => (n >= 1e6 ? (n / 1e6).toFixed(n >= 1e7 ? 0 : 1) + " M" : n >= 1e3 ? Math.round(n / 1e3) + " k" : n) + " téléch.";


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
  $("#s-borderless").checked = s.borderless;
  $("#s-borderless").onchange = (e) => { s.borderless = e.target.checked; save(); };
  $("#s-fullscreen").checked = s.fullscreen;
  $("#s-fullscreen").onchange = (e) => { s.fullscreen = e.target.checked; save(); };
  $("#s-onlaunch").value = s.on_launch;
  $("#s-onlaunch").onchange = (e) => { s.on_launch = e.target.value; save(); };
  $("#about").textContent = `Kalipso Launcher ${state.version} · Données : ${state.root} · Projet non officiel, sans lien avec Mojang ou Microsoft.`;
}
$("#open-root").addEventListener("click", () => invoke("open_folder", { kind: "root" }));

// ---------------- Options du jeu + touches ----------------
const KEYS = [
  ["Déplacements", [["key.forward", "Avancer", "KeyW"], ["key.left", "Gauche", "KeyA"], ["key.back", "Reculer", "KeyS"], ["key.right", "Droite", "KeyD"], ["key.jump", "Sauter", "Space"], ["key.sneak", "S'accroupir", "ShiftLeft"], ["key.sprint", "Courir", "ControlLeft"]]],
  ["Actions", [["key.attack", "Attaquer / casser", "Mouse0"], ["key.use", "Utiliser / poser", "Mouse2"], ["key.pickItem", "Choisir le bloc", "Mouse1"], ["key.drop", "Jeter l'objet", "KeyQ"], ["key.inventory", "Inventaire", "KeyE"], ["key.swapOffhand", "Changer de main", "KeyF", "1.9"]]],
  ["Interface", [["key.chat", "Chat", "KeyT"], ["key.command", "Commande", "Slash"], ["key.playerlist", "Liste des joueurs", "Tab"], ["key.screenshot", "Capture d'écran", "F2"], ["key.togglePerspective", "Changer de vue", "F5"], ["key.fullscreen", "Plein écran", "F11"], ["key.advancements", "Progrès", "KeyL", "1.12"], ["key.socialInteractions", "Interactions sociales", "KeyP", "1.16"], ["key.saveToolbarActivator", "Sauver la barre (créatif)", "KeyC", "1.12"], ["key.loadToolbarActivator", "Charger la barre (créatif)", "KeyX", "1.12"]]],
  ["Barre d'objets", [1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => ["key.hotbar." + n, "Emplacement " + n, "Digit" + n])],
  ["OptiFine", [["of.key.zoom", "Zoom", "KeyC"]]],
];
let layoutMap = null;
const charOf = (code) => {
  if (layoutMap && layoutMap.get(code)) return layoutMap.get(code);
  const m = code.match(/^Key([A-Z])$/) || code.match(/^Digit(\d)$/);
  return m ? m[1].toLowerCase() : "";
};
const NAMES = { Mouse0: "Clic gauche", Mouse2: "Clic droit", Mouse1: "Clic molette", Mouse3: "Souris 4", Mouse4: "Souris 5", Space: "Espace", ShiftLeft: "Maj gauche", ShiftRight: "Maj droite", ControlLeft: "Ctrl gauche", ControlRight: "Ctrl droit", AltLeft: "Alt", AltRight: "Alt Gr", Tab: "Tab", Enter: "Entrée", Backspace: "Retour", CapsLock: "Verr. Maj", ArrowUp: "Haut", ArrowDown: "Bas", ArrowLeft: "Gauche", ArrowRight: "Droite", None: "Aucune" };
const keyLabel = (k) => (!k ? "—" : NAMES[k.code] || (/^F\d+$/.test(k.code) ? k.code : /^Numpad/.test(k.code) ? "Pavé " + k.code.slice(6) : (k.key || k.code).toUpperCase()));
const defaultKeys = () => Object.fromEntries(KEYS.flatMap(([, l]) => l).map(([id, , code]) => [id, { code, key: charOf(code) }]));

function bindGameOptions() {
  const g = state.settings.game;
  const save = () => invoke("save_settings", { settings: state.settings }).catch((e) => toast(e, true));
  const chk = (id, k) => { $(id).checked = g[k]; $(id).onchange = (e) => { g[k] = e.target.checked; save(); }; };
  chk("#g-enabled", "enabled"); chk("#g-sprint", "toggle_sprint"); chk("#g-crouch", "toggle_crouch"); chk("#g-autojump", "auto_jump"); chk("#g-vsync", "vsync"); chk("#g-synckeys", "sync_keys");
  $("#g-gui").value = g.gui_scale; $("#g-gui").onchange = (e) => { g.gui_scale = +e.target.value; save(); };
  $("#g-lang").value = g.french ? "1" : "0"; $("#g-lang").onchange = (e) => { g.french = e.target.value === "1"; save(); };
  const slider = (id, k, fmt = (v) => v) => {
    const s = $(id), l = $(id + "-l");
    s.value = g[k]; l.textContent = fmt(g[k]);
    s.oninput = () => { g[k] = +s.value; l.textContent = fmt(g[k]); };
    s.onchange = save;
  };
  slider("#g-rd", "render_distance"); slider("#g-fps", "max_fps", (v) => (v >= 260 ? "Illimité" : v)); slider("#g-fov", "fov", (v) => (v === 70 ? "70 (normal)" : v === 110 ? "110 (Quake Pro)" : v));
  if (!g.keys || !Object.keys(g.keys).length) { g.keys = defaultKeys(); save(); }
  renderKeys();
}
function renderKeys() {
  const g = state.settings.game;
  const box = $("#keys");
  box.replaceChildren();
  for (const [title, list] of KEYS) {
    box.append(el("h4", {}, title));
    for (const [id, label, , since] of list) {
      const btn = el("button", { class: "keybtn" }, keyLabel(g.keys[id]));
      btn.addEventListener("click", (e) => { e.stopPropagation(); captureKey(id, btn); });
      box.append(el("div", { class: "keyrow" }, el("span", {}, label, since ? el("span", { class: "since" }, since + "+") : null), btn));
    }
  }
}
function captureKey(id, btn) {
  btn.classList.add("wait");
  btn.textContent = "Appuie...";
  const done = (bind) => {
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("mousedown", onMouse, true);
    if (bind) { state.settings.game.keys[id] = bind; invoke("save_settings", { settings: state.settings }); }
    renderKeys();
  };
  const onKey = (e) => {
    e.preventDefault(); e.stopPropagation();
    if (e.code === "Escape") return done(null);
    done({ code: e.code, key: e.key.length === 1 ? e.key.toLowerCase() : "" });
  };
  const onMouse = (e) => { e.preventDefault(); e.stopPropagation(); done({ code: "Mouse" + e.button, key: "" }); };
  window.addEventListener("keydown", onKey, true);
  setTimeout(() => window.addEventListener("mousedown", onMouse, true), 50);
}
$("#keys-reset").addEventListener("click", () => { state.settings.game.keys = defaultKeys(); invoke("save_settings", { settings: state.settings }); renderKeys(); toast("Touches remises par défaut"); });
$("#keys-apply").addEventListener("click", async () => {
  try { const n = await invoke("apply_options_all"); toast(`Réglages appliqués à ${n} installation(s). Les autres les recevront au premier lancement.`); }
  catch (e) { toast(e, true); }
});

// ---------------- Mods à télécharger soi-même (OptiFine, bspkrs) ----------------
function manualNeeded(items, instId) {
  let timer = null;
  const found = new Set();
  const rows = items.map((it) => {
    const st = el("span", { class: "muted small" }, "⏳ en attente");
    const picker = el("input", { type: "file", accept: ".jar", class: "hidden" });
    picker.addEventListener("change", () => {
      const f = picker.files[0];
      if (!f) return;
      const r = new FileReader();
      r.onload = async () => {
        try { await invoke("manual_import", { id: it.id, name: f.name, data: r.result }); mark(it.id); }
        catch (e) { toast(e, true); }
      };
      r.readAsDataURL(f);
    });
    it.st = st;
    return el("div", { class: "manual-row" },
      el("div", { class: "grow" }, el("b", {}, it.title), el("br"), st),
      picker,
      el("button", { class: "btn small", onclick: () => picker.click() }, "J'ai le fichier..."),
      el("button", { class: "btn small green", onclick: () => invoke("manual_open_page", { id: it.id }) }, "Ouvrir la page"));
  });
  const mark = (id) => {
    found.add(id);
    const it = items.find((x) => x.id === id);
    if (it) { it.st.textContent = "✓ trouvé"; it.st.style.color = "var(--green-hi)"; }
    if (found.size === items.length) { clearInterval(timer); closeModal(); toast("Tout est là, lancement !"); play(instId); }
  };
  openModal("Fichiers à télécharger", [
    el("p", {}, "Ces mods interdisent aux launchers de les télécharger à ta place. Pour chacun : clique sur « Ouvrir la page », puis sur Download sur le site. Le launcher détecte les fichiers dans ton dossier Téléchargements et lance le jeu tout seul."),
    ...rows,
  ], [el("button", { class: "btn", onclick: () => { clearInterval(timer); closeModal(); } }, "Annuler")]);
  timer = setInterval(async () => {
    if ($("#modal-bg").classList.contains("hidden")) return clearInterval(timer);
    for (const it of items) if (!found.has(it.id) && (await invoke("manual_found", { id: it.id }))) mark(it.id);
  }, 2000);
}


// ---------------- Démarrage ----------------
async function refreshState() {
  state = await invoke("get_state");
  renderPicker();
  renderInstances();
}
(async function init() {
  renderShortcuts();
  await refreshState();
  if (navigator.keyboard && navigator.keyboard.getLayoutMap) layoutMap = await navigator.keyboard.getLayoutMap().catch(() => null);
  bindSettings();
  bindGameOptions();
  renderAccount();
  if (activeAccount()) loadProfile();
  // précharge la liste des versions en arrière-plan (création d'installation instantanée)
  setTimeout(() => versions("vanilla").catch(() => {}), 800);
})();

// ---------------- Mode aperçu (navigateur, sans Tauri) ----------------
function mockInvoke(cmd, args) {
  const now = Date.now() / 1000;
  const db = (window.__mock = window.__mock || {
    settings: { java_path: "", max_ram: 4096, jvm_args: "-XX:+UseG1GC", width: 1280, height: 720, fullscreen: false, on_launch: "hide", borderless: true, game: { enabled: true, keys: {}, gui_scale: 2, toggle_sprint: true, toggle_crouch: false, auto_jump: false, french: true, render_distance: 12, max_fps: 260, vsync: false, fov: 70, sync_keys: true } },
    instances: [
      { id: "pvp-client", name: "PvP Client 1.8.9", loader: "pvp", mc_version: "1.8.9", loader_version: "1.8.9-11.15.1.2318-1.8.9", version_type: "release", icon: "sword", last_played: now - 3600 },
      { id: "latest-release", name: "Dernière version", loader: "vanilla", mc_version: "1.21.4", version_type: "release", icon: "grass", latest: true, last_played: now - 86400 * 3 },
      { id: "fabric", name: "Fabric 1.21.4", loader: "fabric", mc_version: "1.21.4", loader_version: "0.16.9", version_type: "release", icon: "diamond", last_played: 0 },
    ],
    accounts: { active: "a", list: [{ uuid: "a", name: "Calliste" }] },
  });
  const vs = [{ id: "1.21.4", type: "release", date: "2024-12-03" }, { id: "24w46a", type: "snapshot", date: "2024-11-13" }, { id: "1.20.1", type: "release", date: "2023-06-12" }, { id: "1.8.9", type: "release", date: "2015-12-09" }, { id: "b1.7.3", type: "old_beta", date: "2011-07-08" }];
  const r = {
    get_state: () => ({ ...db, hasPvpMod: true, pvpVersions: ["1.8.9", "1.7.10"], pvpForge: { "1.8.9": "1.8.9-11.15.1.2318-1.8.9", "1.7.10": "1.7.10-10.13.4.1614-1.7.10" }, version: "1.0.0", root: "C:\\Users\\toi\\AppData\\Roaming\\.kalipsolauncher" }),
    list_versions: () => args.kind === "vanilla" ? { versions: vs, latest: "1.21.4" }
      : args.kind === "iris" ? { game_versions: ["1.21.4", "1.20.1"] }
      : args.kind === "optifine" ? { "1.8.9": ["OptiFine_1.8.9_HD_U_M5.jar", "OptiFine_1.8.9_HD_U_L5.jar"], "1.20.1": ["OptiFine_1.20.1_HD_U_I6.jar"] }
      : args.kind === "fabric" ? { game_versions: ["1.21.4", "24w46a", "1.20.1"], loader_versions: { "*": ["0.16.9", "0.16.8"] }, recommended: { "*": "0.16.9" } }
      : { game_versions: ["1.21.4", "1.20.1", "1.8.9"], loader_versions: { "1.20.1": ["1.20.1-47.3.0", "1.20.1-47.2.0"], "1.8.9": ["1.8.9-11.15.1.2318-1.8.9"], "1.21.4": ["1.21.4-54.0.12"] }, recommended: { "1.20.1": "1.20.1-47.3.0", "1.8.9": "1.8.9-11.15.1.2318-1.8.9", "1.21.4": "1.21.4-54.0.12" } },
    skin_library: () => [],
    search_mods: () => [{ id: "a", slug: "patcher", title: "Patcher", description: "Corrige des bugs et améliore les FPS", downloads: 2400000 }, { id: "b", slug: "lithium", title: "Lithium", description: "Optimise le serveur intégré", downloads: 30000000 }],
    skin_profile: () => ({ name: "Calliste", skin: "", variant: "classic" }),
    save_instance: () => { const i = { ...args.instance, id: args.instance.id || "new" + Math.random() }; db.instances = db.instances.filter((x) => x.id !== i.id).concat(i); return i; },
  };
  return Promise.resolve(r[cmd] ? r[cmd]() : null);
}
