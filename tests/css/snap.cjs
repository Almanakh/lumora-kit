// Measures in Chromium where a view with `scroll-snap-type` stops, and writes it to `snap.txt`:
//
//     node snap.cjs
//
// It needs `playwright`. A view 100 points high with six things in it is sent to every thirteenth point of its
// way; a line of the file is how it stops (the align, the strictness) and where it stood after each.
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const THINGS = [60, 90, 40, 250, 60, 30];
const STEP = 13;

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const lines = [];
  for (const align of ["start", "center", "end"]) {
    for (const type of ["mandatory", "proximity"]) {
      const things = THINGS.map((height) => `<div style="height:${height}px"></div>`).join("");
      await page.setContent(`<style>
        #view { height: 100px; width: 120px; overflow-y: scroll; scroll-snap-type: y ${type}; }
        #view > div { scroll-snap-align: ${align}; }
      </style><div id="view">${things}</div>`);
      const stops = await page.evaluate((step) => {
        const view = document.getElementById("view");
        const end = view.scrollHeight - view.clientHeight;
        const stops = [];
        for (let to = 0; to < end + step; to += step) {
          view.scrollTop = Math.min(to, end);
          stops.push(view.scrollTop);
        }
        return stops;
      }, STEP);
      lines.push(`${align} ${type} ${stops.join(" ")}`);
    }
  }
  fs.writeFileSync(path.join(__dirname, "snap.txt"), `${lines.join("\n")}\n`);
  await browser.close();
})();
