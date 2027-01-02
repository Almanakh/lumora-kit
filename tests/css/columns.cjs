// Measures in Chromium how blocks that are not divided are spread over columns, and writes it to `columns.txt`:
//
//     node columns.cjs
//
// It needs `playwright`. A line of the file is the number of columns, the heights of the blocks, and how many
// blocks stand in each column that has one.
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

// The same numbers on every run.
let seed = 7;
const random = (from, to) => {
  seed = (seed * 48271) % 2147483647;
  return from + (seed % (to - from + 1));
};
const CASES = Array.from({ length: 80 }, () => ({
  count: random(2, 5),
  heights: Array.from({ length: random(3, 14) }, () => random(1, 12) * 10),
}));

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const lines = [];
  for (const { count, heights } of CASES) {
    const blocks = heights.map((height) => `<div style="height:${height}px"></div>`).join("");
    await page.setContent(`<style>
      #page { width: 600px; column-count: ${count}; column-gap: 0; }
      #page > div { break-inside: avoid; }
    </style><div id="page">${blocks}</div>`);
    const lefts = await page.evaluate(() =>
      Array.from(document.querySelectorAll("#page > div"), (block) => block.getBoundingClientRect().left),
    );
    const columns = [...new Set(lefts)].map((left) => lefts.filter((other) => other === left).length);
    lines.push(`${count}|${heights.join(" ")}|${columns.join(" ")}`);
  }
  fs.writeFileSync(path.join(__dirname, "columns.txt"), `${lines.join("\n")}\n`);
  await browser.close();
})();
