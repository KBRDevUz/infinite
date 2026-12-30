"use strict";
const byId = (id) => document.getElementById(id);
const forms = Array.from(document.querySelectorAll("form[data-event]"));
const buttons = Array.from(document.querySelectorAll("button"));
let busy = false;
async function invoke(path, body) {
  if (busy) return;
  const token = byId("token").value;
  if (!/^[A-Za-z0-9_-]{32,128}$/.test(token)) {
    byId("status").textContent = "Enter the local access token.";
    return;
  }
  busy = true;
  for (const button of buttons) button.disabled = true;
  byId("status").textContent = "Working…";
  try {
    const options = { method: body === undefined ? "GET" : "POST", headers: { Authorization: "Bearer " + token }, cache: "no-store", credentials: "omit", redirect: "error" };
    if (body !== undefined) {
      options.body = body;
      options.headers["Content-Type"] = "text/plain;charset=UTF-8";
    }
    const response = await fetch(path, options);
    if (!response.ok) throw new Error("Request failed (" + response.status + ")");
    byId("state").textContent = await response.text();
    byId("status").textContent = "Ready";
  } catch (error) {
    byId("status").textContent = String(error.message);
  } finally {
    busy = false;
    for (const button of buttons) button.disabled = false;
  }
}
byId("connect").addEventListener("click", () => invoke("/state"));
for (const form of forms) {
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const input = form.querySelector("input,select");
    invoke("/event/" + form.dataset.event, input.value);
  });
}
