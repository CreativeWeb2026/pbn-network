import { chromium } from "playwright";
import { mkdir } from "node:fs/promises";
import path from "node:path";

const OUT =
  process.env.SCREENSHOT_DIR ||
  "/cursor/stores/bc-2f152009-62e1-49ec-bde6-42644a81436f/media";
const BASE = process.env.UI_BASE || "http://127.0.0.1:4173";

await mkdir(OUT, { recursive: true });

const browser = await chromium.launch({
  headless: true,
  args: ["--font-render-hinting=none"],
});
const page = await browser.newPage({
  viewport: { width: 1440, height: 960 },
  deviceScaleFactor: 1,
});

async function shot(name) {
  const file = path.join(OUT, name);
  await page.waitForTimeout(350);
  await page.screenshot({ path: file, fullPage: false });
  console.log("wrote", file);
}

await page.goto(BASE, { waitUntil: "networkidle" });
await page.waitForSelector(".gate-card h1");
await shot("ui-vault.png");

await page.fill('input[type="password"]', "demo-pass-1234");
await page.click('button.primary[type="submit"]');
await page.waitForSelector(".shell .brand");
await page.waitForSelector("h1", { timeout: 5000 });
await shot("ui-campaigns.png");

await page.click('a[href="/campaigns/1"]');
await page.waitForSelector("h1");
await page.waitForTimeout(400);
await shot("ui-campaign-detail.png");

await page.click('a[href="/post-link"]');
await page.waitForSelector("h1");
await page.waitForTimeout(400);
await shot("ui-post-link.png");

await page.click('a[href="/vault"]');
await page.waitForSelector("h1");
await page.waitForTimeout(400);
await shot("ui-accounts.png");

await page.click('a[href="/import"]');
await page.waitForSelector("h1");
await page.waitForTimeout(300);
await shot("ui-import.png");

await browser.close();
