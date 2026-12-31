"use strict";
const byId = (id) => document.getElementById(id);

let busy = false;
async function invoke(path, body) {
  if (busy) return;
  const token = byId("token").value;
  if (!/^[A-Za-z0-9_-]{32,128}$/.test(token)) {
    byId("status").textContent = "Enter the local access token.";
    return;
  }
  busy = true;
  for (const button of document.querySelectorAll('button')) button.disabled = true;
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
      byId("state").replaceChildren(component(tree, 0));
    } else {
      byId("state").textContent = await response.text();
    }
    byId("status").textContent = "Ready";
  } catch (error) {
    byId("status").textContent = String(error.message);
  } finally {
    busy = false;
    for (const button of document.querySelectorAll('button')) button.disabled = false;
  }
}

function component(node, depth) {
  if (!node || depth > 8 || !Array.isArray(node.children)) throw new Error("Invalid UI model");
  let element;
  switch (node.kind) {
    case "row": case "column": case "grid": case "card":
      element = document.createElement("div");
      element.className = "inf-" + node.kind;
      for (const child of node.children) element.append(component(child, depth + 1));
      break;
    case "heading": case "text": case "badge": case "caption": case "callout":
      element = document.createElement(node.kind === "heading" ? "h3" : node.kind === "text" ? "p" : "span");
      element.className = "inf-" + node.kind;
      element.textContent = node.text;
      break;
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
      element.addEventListener("click", () => invoke("/event/" + id, "true"));
      break;
    }
    case "action": {
      const [id, kind] = node.input.split(":");
      if (!/^[A-Za-z0-9_]{1,64}$/.test(id)) throw new Error("Invalid UI action");
      element = document.createElement("form");
      element.dataset.event = id;
      const label = document.createElement("label");
      label.textContent = node.text;
      let input;
      if (kind === "bool") {
        input = document.createElement("select");
        for (const value of ["true", "false"]) {
          const option = document.createElement("option");
          option.value = value;
          option.textContent = value;
          input.append(option);
        }
      } else {
        input = document.createElement("input");
        input.type = "text";
        input.maxLength = 4096;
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
  return element;
}
byId("connect")?.addEventListener("click", () => invoke("/state"));
document.addEventListener("submit", (event) => {
  const form = event.target;
  if (!(form instanceof HTMLFormElement) || !form.matches("form[data-event]")) return;
  event.preventDefault();
  const input = form.querySelector("input,select");
  if (input) invoke("/event/" + form.dataset.event, input.value);
});
