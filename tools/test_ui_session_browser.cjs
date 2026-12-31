const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const fs = require("node:fs");
(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage();
    const node = (kind, text = "", extra = {}) => ({ kind, text, children: [], ...extra });
    let count = 0;
    const tree = () => node("column", "", {children: [
      node("text", String(count)),
      node("input", "Draft", {input: "save:string", value: ""}),
      node("timed-input", "Practice", {input: "timed:string", value: ""}),
      node("button", "Increase", {input: "inc:bool", variant: "primary"}),
    ]});
    await page.route("https://infinite.test/**", async route => {
      const path = new URL(route.request().url()).pathname;
      if (path === "/") return route.fulfill({contentType: "text/html", body: '<input id="token"><button id="connect">Connect</button><div id="state"></div><p id="status"></p><script src="/app.js"></script>'});
      if (path === "/app.js") return route.fulfill({contentType: "text/javascript", body: fs.readFileSync("assets/ui/app.js", "utf8")});
      if (path === "/event/inc") count++;
      if (path === "/event/timed") assert.match(route.request().postData(), /^\d{8}practice$/);
      return route.fulfill({contentType: "application/json", body: JSON.stringify(tree())});
    });
    await page.goto("https://infinite.test/");
    await page.locator("#token").fill("a".repeat(32));
    await page.locator("#connect").click();
    await page.locator('form[data-event="save"] input').fill("unsaved draft");
    await page.evaluate(() => {
      window.oldDraft = document.querySelector('form[data-event="save"] input');
      window.oldButton = [...document.querySelectorAll("#state button")].find(b => b.textContent === "Increase");
      window.oldDraft.focus();
      window.oldDraft.setSelectionRange(1, 4);
      window.oldButton.click();
    });
    await page.waitForFunction(() => document.querySelector(".inf-text")?.textContent === "1");
    const preserved = await page.evaluate(() => ({
      identity: window.oldDraft === document.querySelector('form[data-event="save"] input'),
      focused: document.activeElement === window.oldDraft,
      value: window.oldDraft.value,
      selection: [window.oldDraft.selectionStart, window.oldDraft.selectionEnd],
      button: window.oldButton.isConnected
    }));
    assert.deepEqual(preserved, {identity:true, focused:true, value:"unsaved draft", selection:[1,4], button:true});
    await page.locator('form[data-event="timed"] input').fill("practice");
    await page.locator('form[data-event="timed"] button').click();
    await page.waitForFunction(() => document.querySelector('form[data-event="timed"] input').value === "");
    assert.equal(await page.locator('form[data-event="save"] input').inputValue(), "unsaved draft");
    console.log("Reactive browser: retained controls, focus, selection, draft and timed reset passed.");
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
