// Measures every rule of `effects.list` in Chromium and writes what it gives to `effects.txt`:
//
//     node effects.cjs
//
// It needs `playwright`. Colours are read off the page over white, so what lets through is measured too.
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const BOX = { width: 60, height: 40 };
// The places read in a gradient: every fourth point across and down, from the second.
const STEP = 4;
const PICTURE = { width: 24, height: 16 };
// The room around the picture of a filter.
const ROOM = 12;
const PAIRS = [
  ["rgb(200, 60, 20)", "rgb(40, 120, 220)"],
  ["rgb(40, 120, 220)", "rgb(200, 60, 20)"],
  ["rgb(250, 240, 200)", "rgb(20, 40, 30)"],
  ["rgb(20, 40, 30)", "rgb(250, 240, 200)"],
  ["rgb(128, 128, 128)", "rgb(255, 0, 90)"],
  ["rgb(0, 0, 0)", "rgb(255, 255, 255)"],
  ["rgb(255, 255, 255)", "rgb(0, 0, 0)"],
  ["rgb(90, 200, 110)", "rgb(90, 200, 110)"],
  ["rgba(200, 60, 20, 0.6)", "rgb(40, 120, 220)"],
  ["rgb(200, 60, 20)", "rgba(40, 120, 220, 0.4)"],
  ["rgba(200, 60, 20, 0.6)", "rgba(40, 120, 220, 0.4)"],
];
const TIMES = Array.from({ length: 29 }, (_, at) => at * 50);

(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 400, height: 300 } });
  const reader = await browser.newPage();

  // The points of the page inside `clip` as hex.
  const read = async (clip, step = 1) => {
    const shot = (await page.screenshot({ clip: { x: 0, y: 0, ...clip } })).toString("base64");
    return reader.evaluate(async ([shot, step]) => {
      const picture = new Image();
      picture.src = `data:image/png;base64,${shot}`;
      await picture.decode();
      const canvas = new OffscreenCanvas(picture.width, picture.height);
      const context = canvas.getContext("2d");
      context.drawImage(picture, 0, 0);
      const { data } = context.getImageData(0, 0, picture.width, picture.height);
      let out = "";
      const from = Math.floor(step / 2);
      for (let y = from; y < picture.height; y += step) {
        for (let x = from; x < picture.width; x += step) {
          const at = 4 * (y * picture.width + x);
          for (const channel of data.slice(at, at + 3)) out += channel.toString(16).padStart(2, "0");
        }
      }
      return out;
    }, [shot, step]);
  };
  const show = (html, sheet = "") =>
    page.setContent(`<!doctype html><style>body { margin: 0 } div { position: absolute; left: 0; top: 0 } ${sheet}</style>${html}`);

  const kinds = {
    async gradient(rule) {
      await show(`<div style="width: ${BOX.width}px; height: ${BOX.height}px; background: ${rule}"></div>`);
      return read(BOX, STEP);
    },
    async mix(rule) {
      await show(`<div style="width: 4px; height: 4px; background: color-mix(${rule})"></div>`);
      return read({ width: 1, height: 1 });
    },
    async blend(rule) {
      const box = (at, more) => `position: absolute; left: ${at * 4}px; top: 0; width: 4px; height: 4px; ${more}`;
      const boxes = PAIRS.map(([below, above], at) =>
        `<div style="${box(at, "isolation: isolate")}">
           <div style="${box(0, `background: ${below}`)}"></div>
           <div style="${box(0, `background: ${above}; mix-blend-mode: ${rule}`)}"></div>
         </div>`);
      await show(boxes.join(""));
      return read({ width: 4 * PAIRS.length, height: 4 }, 4);
    },
    async filter(rule) {
      // The same picture is made by the test: a ramp of two colours, a hole, and an edge that lets through.
      await show(`<canvas width="${PICTURE.width}" height="${PICTURE.height}" style="position: absolute; left: ${ROOM}px; top: ${ROOM}px; filter: ${rule}"></canvas>`);
      await page.evaluate(({ width, height }) => {
        const context = document.querySelector("canvas").getContext("2d");
        const data = context.createImageData(width, height);
        for (let y = 0; y < height; y++) {
          for (let x = 0; x < width; x++) {
            const hole = x >= 8 && x < 12 && y >= 5 && y < 11;
            data.data.set([10 * x, 255 - 15 * y, 80, hole ? 0 : x >= 18 ? 128 : 255], 4 * (y * width + x));
          }
        }
        context.putImageData(data, 0, 0);
      }, PICTURE);
      return read({ width: PICTURE.width + 2 * ROOM, height: PICTURE.height + 2 * ROOM }, 2);
    },
    async animation(rule) {
      const [frames, timing] = rule.split(" | ");
      await show(`<div style="width: 40px; height: 4px; animation: ${timing} run paused"></div>`, `@keyframes run { ${frames} }`);
      const all = await page.evaluate((times) => {
        const box = document.querySelector("div");
        const [run] = box.getAnimations();
        return times.map((time) => {
          if (run) run.currentTime = time;
          return Number.parseFloat(getComputedStyle(box).width).toFixed(2);
        });
      }, TIMES);
      return all.join(" ");
    },
  };

  const list = fs.readFileSync(path.join(__dirname, "effects.list"), "utf8");
  const lines = [`# Chromium ${browser.version()}`];
  for (const line of list.split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const [kind, rule] = line.split("  ");
    lines.push(line, `  ${await kinds[kind](rule)}`);
  }
  fs.writeFileSync(path.join(__dirname, "effects.txt"), `${lines.join("\n")}\n`);
  await browser.close();
})();
