#!/usr/bin/env node
// Opens Aymur in a browser nobody sees, does the steps and takes a picture. No window shows on the desktop.
//
//   scripts/screen.mjs <tab 0-5> <out.png> [--dark] [--lang pt-BR] [--size 1100x720] [steps...]
//
// Steps run in order: click:X,Y  type:TEXT  key:Tab  wait:MS  shot:FILE.png  wheel:X,Y,DY
// Needs gtk4-broadwayd, playwright-core (PLAYWRIGHT_CORE) and its Chromium headless shell (AYMUR_BROWSER).
import { spawn } from "node:child_process";
import { mkdtempSync, existsSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const flag = (name) => { const i = args.indexOf(name); if (i < 0) return false; args.splice(i, 1); return true; };
const option = (name, value) => { const i = args.indexOf(name); return i < 0 ? value : args.splice(i, 2)[1]; };
const dark = flag("--dark");
const lang = option("--lang", "en");
const [w, h] = option("--size", "1100x720").split("x").map(Number);
const data = mkdtempSync(join(tmpdir(), "aymur-"));
const [tab, out, ...steps] = args;
const cache = join(homedir(), ".cache/ms-playwright");
const shell = process.env.AYMUR_BROWSER ?? readdirSync(cache).filter((d) => d.startsWith("chromium_headless_shell"))
  .map((d) => join(cache, d, "chrome-headless-shell-linux64/chrome-headless-shell")).find(existsSync);
const { chromium } = createRequire(import.meta.url)(process.env.PLAYWRIGHT_CORE ?? "playwright-core");

// The title bar: points and pictures are of what is under them.
const LEFT = 0, TOP = 38;
const clip = { x: LEFT, y: TOP, width: w, height: h };
const n = 20 + (process.pid % 2000);
const quiet = { stdio: "ignore" };
const display = spawn("gtk4-broadwayd", ["--address", "127.0.0.1", "--port", String(8000 + n), `:${n}`], quiet);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
await sleep(500);
let failed = false, app;
const browser = await chromium.launch({ executablePath: shell });
try {
  const page = await browser.newPage({ viewport: { width: w, height: h + TOP } });
  await page.goto(`http://127.0.0.1:${8000 + n}/`);
  await sleep(700); // GTK asks the page how large the screen is before it opens the window.
  app = spawn(process.env.AYMUR_BIN ?? join(root, "nsh/target/debug/aymur"), [], {
    stdio: ["ignore", "inherit", "pipe"],
    env: {
      ...process.env, GDK_BACKEND: "broadway", BROADWAY_DISPLAY: `:${n}`, GSK_RENDERER: "broadway",
      AYMUR_DATA: data, AYMUR_CONFIG: data, AYMUR_LANG: lang, AYMUR_TAB: tab, AYMUR_APPEARANCE: dark ? "dark" : "light", AYMUR_SAMPLE: "1",
    },
  });
  // The first screen is 1024x768 whatever the page says: maximized, the window takes the real one.
  // GTK says hundreds of lines about keyboards it does not know in a browser.
  app.stderr.on("data", (d) => String(d).split("\n").filter((l) => l.trim() && !/G[tds]k-WARNING/.test(l)).forEach((l) => console.error(l)));
  await sleep(Number(process.env.AYMUR_SETTLE ?? 2500));
  await page.mouse.dblclick(300, 31); // The title bar.
  await sleep(900);
  for (const step of steps) {
    const at = step.indexOf(":"), kind = step.slice(0, at), value = step.slice(at + 1);
    if (kind === "click") { const [x, y] = value.split(",").map(Number); await page.mouse.move(x + LEFT, y + TOP); await sleep(60); await page.mouse.down(); await sleep(60); await page.mouse.up(); }
    else if (kind === "type") await page.keyboard.type(value, { delay: 30 });
    else if (kind === "key") await page.keyboard.press(value);
    else if (kind === "wheel") { const [x, y, dy] = value.split(",").map(Number); await page.mouse.move(x + LEFT, y + TOP); await page.mouse.wheel(0, dy); }
    else if (kind === "wait") await sleep(Number(value));
    else if (kind === "shot") await page.screenshot({ path: value, clip });
    else throw new Error(`unknown step ${step}`);
    await sleep(350);
  }
  await page.screenshot({ path: out, clip });
  if (app.exitCode !== null) throw new Error(`the app ended with ${app.exitCode}`);
  console.log(`ok ${out}`);
} catch (error) { failed = true; console.error(String(error)); }
finally { await browser.close(); app?.kill(); display.kill(); }
process.exit(failed ? 1 : 0);
