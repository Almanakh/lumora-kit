// Measures `pages.html`, `rules.html` and `random.html` in Chromium and writes where every box is to
// `chromium.txt`, `rules.txt` and `random.txt`:
//
//     node measure.cjs path/to/FiraSans-Regular.ttf
//
// It needs `playwright`. The font is the one iced embeds, so that words are as wide in both.
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const FILES = [
  { from: "pages.html", to: "chromium.txt", widths: [320, 480, 640, 768, 1024, 1280] },
  { from: "rules.html", to: "rules.txt", widths: [320, 1024] },
  { from: "random.html", to: "random.txt", widths: [320, 640, 1024] },
];

const font = fs.readFileSync(process.argv[2]).toString("base64");

const base = `
  @font-face { font-family: Kit; src: url(data:font/ttf;base64,${font}); }
  body { margin: 0; font: 14px/20px Kit; text-rendering: geometricPrecision; }
  div { box-sizing: border-box; }
  .row { display: flex; }
  .row > span { flex: 1 1 auto; min-width: 0; }
  .row::after { content: ""; flex: none; width: 20px; height: 24px; }
  .grow { flex: 1 1 0%; }
  .across { align-self: stretch; }
  .wide { justify-self: stretch; }
`;

(async () => {
  // Letters where they are and not on whole points: the window of a program has them so too.
  const browser = await chromium.launch({ args: ["--font-render-hinting=none"] });
  const page = await browser.newPage();
  for (const { from, to, widths } of FILES) {
    const source = fs.readFileSync(path.join(__dirname, from), "utf8");
    const pages = [...source.matchAll(/<page name="([^"]+)">([\s\S]*?)<\/page>/g)];
    const lines = [`# Chromium ${browser.version()}: x, y, width and height of every box in the order of the page`];
    for (const [, name, boxes] of pages) {
      await page.setContent(`<!doctype html><style>${base}</style>${boxes}`);
      await page.evaluate(async () => {
        // The words of a row take what the stone at its end leaves, be it less than their longest one.
        for (const row of document.querySelectorAll(".row")) {
          const words = document.createElement("span");
          words.append(...row.childNodes);
          row.append(words);
        }
        // Every `data-<width>` becomes a real rule of that width.
        const sheet = document.createElement("style");
        const all = [...document.querySelectorAll("div")];
        const rules = all.flatMap((box, at) => {
          box.classList.add(`box-${at}`);
          return [...box.attributes]
            .filter((other) => /^data-\d+$/.test(other.name))
            .map((other) => {
              const strong = other.value.split(";").map((rule) => rule.trim()).filter(Boolean);
              const text = strong.map((rule) => `${rule} !important`).join(";");
              const width = Number(other.name.slice(5));
              return { width, text: `@media (min-width: ${width}px) { .box-${at} { ${text} } }` };
            });
        });
        rules.sort((a, b) => a.width - b.width);
        sheet.textContent = rules.map((rule) => rule.text).join("\n");
        document.head.append(sheet);
        await document.fonts.ready;
      });
      for (const width of widths) {
        await page.setViewportSize({ width, height: 800 });
        const rects = await page.evaluate(() =>
          [...document.querySelectorAll("div")].map((box) => {
            const { x, y, width, height } = box.getBoundingClientRect();
            return [x, y, width, height].map((n) => Math.round(n * 100) / 100).join(" ");
          }),
        );
        lines.push(`${name} ${width}: ${rects.join(", ")}`);
      }
    }
    fs.writeFileSync(path.join(__dirname, to), `${lines.join("\n")}\n`);
  }
  await browser.close();
})();
