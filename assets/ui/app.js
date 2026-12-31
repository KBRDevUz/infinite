"use strict";
const byId = (id) => document.getElementById(id);

let busy = false;
const models = new WeakMap();
async function invoke(path, body, submitted = null) {
  if (busy) return;
  const token = byId("token").value;
  if (!/^[A-Za-z0-9_-]{32,128}$/.test(token)) {
    byId("status").textContent = "Enter the local access token.";
    return;
  }
  busy = true;
  byId("state").setAttribute("aria-busy", "true");
  byId("status").textContent = "Working…";
  try {
    const options = { method: body === undefined ? "GET" : "POST", headers: { Authorization: "Bearer " + token }, cache: "no-store", credentials: "omit", redirect: "error" };
    if (body !== undefined) {
      options.body = body;
      options.headers["Content-Type"] = "text/plain;charset=UTF-8";
    }
    const response = await fetch(path, options);
    if (!response.ok) throw new Error("Request failed (" + response.status + ")");
    if (response.headers.get("Content-Type")?.startsWith("application/json")) {
      const tree = await response.json();
      const state = byId("state");
      const old = state.firstElementChild;
      const next = reconcile(old, tree, 0);
      if (next !== old) state.replaceChildren(next);
      // Passwords and completed timed exercises must be cleared on success,
      // while untouched inputs retain focus, draft, and selection.
      if (submitted) {
        const form = state.querySelector('form[data-event="' + submitted + '"]');
        const model = form && models.get(form);
        if (model && (model.kind === "timed-input" || model.kind === "password")) {
          const input = form.querySelector("input");
          if (input) input.value = "";
          if (model.kind === "timed-input") form.dataset.started = String(performance.now());
        }
      }
    } else {
      byId("state").textContent = await response.text();
    }
    byId("status").textContent = "Ready";
  } catch (error) {
    byId("status").textContent = String(error.message);
  } finally {
    busy = false;
    byId("state").removeAttribute("aria-busy");
  }
}

function component(node, depth) {
  if (!node || depth > 8 || !Array.isArray(node.children)) throw new Error("Invalid UI model");
  let element;
  switch (node.kind) {
    case "row": case "column": case "grid": case "card": case "toolbar": case "navigation": case "list": case "panel":
      element = document.createElement("div");
      element.className = "inf-" + node.kind;
      for (const child of node.children) element.append(component(child, depth + 1));
      break;
    case "heading": case "text": case "badge": case "caption": case "callout": case "code": case "list-item":
      element = document.createElement(node.kind === "heading" ? "h3" : node.kind === "text" ? "p" : node.kind === "code" ? "code" : "span");
      element.className = "inf-" + node.kind;
      element.textContent = node.text;
      break;
    case "spacer": element = document.createElement("div"); element.className = "inf-spacer"; break;
    case "divider": element = document.createElement("hr"); break;
    case "progress":
      element = document.createElement("progress");
      element.max = 100;
      element.value = Number(node.text);
      element.setAttribute("aria-label", "Progress");
      break;
    case "button": {
      const [id, kind] = node.input.split(":");
      if (!/^[A-Za-z0-9_]{1,64}$/.test(id) || kind !== "bool") throw new Error("Invalid UI button");
      element = document.createElement("button");
      element.type = "button";
      element.textContent = node.text;
      element.className = "inf-button inf-" + node.variant;
      element.addEventListener("click", () => invoke("/event/" + id, "true"));
      break;
    }
    case "action": case "timed-input": case "input": case "checkbox": case "switch": case "select": case "slider": case "number": case "password": case "date": case "time": case "color": {
      const [id, kind] = node.input.split(":");
      if (!/^[A-Za-z0-9_]{1,64}$/.test(id)) throw new Error("Invalid UI action");
      element = document.createElement("form");
      element.dataset.event = id;
      if (node.kind === "timed-input") element.dataset.started = String(performance.now());
      const label = document.createElement("label");
      label.textContent = node.text;
      let input;
      if (node.kind === "select" || (kind === "bool" && ["action","input"].includes(node.kind))) {
        input = document.createElement("select");
        for (const value of node.kind === "select" ? node.options : ["true", "false"]) {
          const option = document.createElement("option");
          option.value = value;
          option.textContent = value;
          input.append(option);
        }
        if (node.value) input.value = node.value;
      } else {
        input = document.createElement("input");
        input.type = ({checkbox:"checkbox",switch:"checkbox",slider:"range",number:"number",password:"password",date:"date",time:"time",color:"color"})[node.kind] || "text";
        if (node.kind === "switch") input.className = "ui-switch";
        if (input.type === "checkbox") input.checked = node.value === "true";
        else input.value = node.value || "";
        if (input.type === "number" || input.type === "range") {input.min="0";input.max="100";input.step="1";}
        input.maxLength = node.kind === "timed-input" ? 4088 : 4096;
        if (kind === "int") input.inputMode = "numeric";
        if (kind === "float") input.inputMode = "decimal";
      }
      label.append(input);
      const submit = document.createElement("button");
      submit.type = "submit";
      submit.textContent = "Apply";
      element.append(label, submit);
      break;
    }
    default: throw new Error("Unknown UI component");
  }
  models.set(element, node);
  return element;
}
function sameIdentity(old, next) {
  return old && old.kind === next.kind && old.input === next.input &&
    old.variant === next.variant && JSON.stringify(old.options) === JSON.stringify(next.options);
}
function reconcile(element, node, depth) {
  if (!node || depth > 8 || !Array.isArray(node.children)) throw new Error("Invalid UI model");
  const old = element && models.get(element);
  if (!sameIdentity(old, node)) return component(node, depth);
  if (["row","column","grid","card","toolbar","navigation","list","panel"].includes(node.kind)) {
    const existing = Array.from(element.children);
    const used = new Set();
    for (let i = 0; i < node.children.length; i++) {
      const child = node.children[i];
      // Event controls keep their DOM identity even when siblings appear or disappear.
      let match = existing[i];
      if (child.input && !sameIdentity(match && models.get(match), child)) {
        match = existing.find(item => !used.has(item) && sameIdentity(models.get(item), child));
      }
      if (used.has(match)) match = undefined;
      const next = reconcile(match, child, depth + 1);
      if (match && next === match) used.add(match);
      const at = element.children[i];
      if (at !== next) element.insertBefore(next, at || null);
    }
    for (const child of existing) if (!used.has(child)) child.remove();
  } else if (["heading","text","badge","caption","callout","code","list-item","button"].includes(node.kind)) {
    if (old.text !== node.text) element.textContent = node.text;
  } else if (node.kind === "progress") {
    if (old.text !== node.text) element.value = Number(node.text);
  } else if (element instanceof HTMLFormElement) {
    const label = element.querySelector("label");
    if (old.text !== node.text && label?.firstChild?.nodeType === Node.TEXT_NODE) label.firstChild.nodeValue = node.text;
    const input = element.querySelector("input,select");
    if (input && old.value !== node.value) {
      if (input.type === "checkbox") input.checked = node.value === "true";
      else input.value = node.value || "";
    }
  }
  models.set(element, node);
  return element;
}
byId("connect")?.addEventListener("click", () => invoke("/state"));
document.addEventListener("submit", (event) => {
  const form = event.target;
  if (!(form instanceof HTMLFormElement) || !form.matches("form[data-event]")) return;
  event.preventDefault();
  const input = form.querySelector("input,select");
  if (input) {
    const value = input.type === "checkbox" ? String(input.checked) : input.value;
    const timing = form.dataset.started;
    const prefix = timing === undefined ? "" : String(Math.max(1, Math.min(99999999, Math.round(performance.now() - Number(timing))))).padStart(8, "0");
    invoke("/event/" + form.dataset.event, prefix + value, form.dataset.event);
  }
});
