"use strict";

const pages = [...document.querySelectorAll("article")];
const side = document.querySelector(".side");
const menu = document.querySelector(".menu");
const finder = document.querySelector(".finder");
const field = finder.querySelector("input");
const list = finder.querySelector("ul");
const title = page => page.querySelector("h1, h2")?.textContent.trim() || page.id;
// Accent- and case-insensitive: "edicion" finds "Edición".
const plain = text => text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
const index = pages.map(page => {
  // The body without the heading and its section label, one space between blocks.
  const body = [...page.children].filter(block => !block.matches("h1, .kicker"));
  const text = body.map(block => block.textContent).join(" ").replace(/\s+/g, " ").trim();
  return { id: page.id, title: title(page), text, plainTitle: plain(title(page)), plainText: plain(text) };
});

function show() {
  const at = Math.max(0, pages.findIndex(page => "#" + page.id === location.hash));
  document.title = `${title(pages[at])} · Open Definitive Video Editor`;
  document.documentElement.classList.add("ready");
  pages.forEach((page, i) => page.classList.toggle("on", i === at));
  side.querySelectorAll("a").forEach(link => {
    if (link.hash === "#" + pages[at].id) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  });
  for (const [selector, step, label] of [[".prev", -1, "← "], [".next", 1, " →"]]) {
    const link = document.querySelector(selector);
    const other = pages[at + step];
    link.textContent = other ? (step < 0 ? label + title(other) : title(other) + label) : "";
    if (other) link.href = "#" + other.id;
    else link.removeAttribute("href");
  }
  side.classList.remove("open");
  menu.setAttribute("aria-expanded", "false");
  scrollTo(0, 0);
}

let selected = 0;

function select(at) {
  const links = list.querySelectorAll("a");
  if (!links.length) return;
  selected = (at + links.length) % links.length;
  links.forEach((link, i) => link.setAttribute("aria-selected", i === selected));
  links[selected].scrollIntoView({ block: "nearest" });
}

// A piece of the page around the first match, with the match marked. Built from text nodes, so
// nothing typed is ever read as HTML.
function snippet(entry, query) {
  const small = document.createElement("small");
  const at = query ? entry.plainText.indexOf(query) : -1;
  if (at < 0) {
    small.textContent = entry.text.slice(0, 90).trim() + "…";
    return small;
  }
  const from = Math.max(0, at - 30);
  const mark = document.createElement("mark");
  mark.textContent = entry.text.slice(at, at + query.length);
  small.append((from ? "…" : "") + entry.text.slice(from, at), mark, entry.text.slice(at + query.length, at + query.length + 60) + "…");
  return small;
}

function search() {
  const query = plain(field.value.trim());
  const found = index
    .filter(entry => !query || entry.plainTitle.includes(query) || entry.plainText.includes(query))
    .sort((a, b) => b.plainTitle.includes(query) - a.plainTitle.includes(query));
  list.replaceChildren(...found.map(entry => {
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.href = "#" + entry.id;
    link.append(entry.title, snippet(entry, query));
    link.addEventListener("click", () => finder.close());
    item.append(link);
    return item;
  }));
  if (!found.length) {
    const item = document.createElement("li");
    item.className = "empty";
    item.textContent = "Sin resultados para «" + field.value + "»";
    list.append(item);
  }
  select(0);
}

function openFinder() {
  if (finder.open) return;
  field.value = "";
  finder.showModal();
  search();
  field.focus();
}

document.querySelector(".search-open").addEventListener("click", openFinder);
finder.addEventListener("click", event => { if (event.target === finder) finder.close(); });
field.addEventListener("input", search);
field.addEventListener("keydown", event => {
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    select(selected + (event.key === "ArrowDown" ? 1 : -1));
  } else if (event.key === "Enter") {
    event.preventDefault();
    list.querySelectorAll("a")[selected]?.click();
  }
});
addEventListener("keydown", event => {
  const typing = /INPUT|TEXTAREA/.test(document.activeElement.tagName);
  if (((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") || (event.key === "/" && !typing)) {
    event.preventDefault();
    openFinder();
  }
});

menu.addEventListener("click", () => menu.setAttribute("aria-expanded", side.classList.toggle("open")));

// Light unless the system or an earlier choice says dark. Storage may be blocked: then it lasts the visit.
function theme(value) {
  document.documentElement.dataset.theme = value;
  try { localStorage.setItem("theme", value); } catch { /* not remembered */ }
}
let saved = null;
try { saved = localStorage.getItem("theme"); } catch { /* storage blocked */ }
theme(saved ?? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light"));
document.querySelector(".theme").addEventListener("click", () => theme(document.documentElement.dataset.theme === "dark" ? "light" : "dark"));

addEventListener("hashchange", show);
show();

const samples = document.querySelectorAll(".sound-previews audio");
for (const sample of samples) {
  sample.addEventListener("play", () => {
    for (const other of samples) if (other !== sample) other.pause();
  });
  const preview = sample.closest("details");
  preview.addEventListener("toggle", () => { if (!preview.open) sample.pause(); });
}
addEventListener("hashchange", () => { for (const sample of samples) sample.pause(); });
