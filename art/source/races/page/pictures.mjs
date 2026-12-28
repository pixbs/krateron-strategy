// node page/pictures.mjs   writes ../look: every model as the page draws it, from the front, the right, behind and the left. Needs ImageMagick.
import { execFileSync } from "node:child_process"; import { readFileSync } from "node:fs"; import { fileURLToPath } from "node:url"; import { Capital, W, H } from "./draw.js";
const look = fileURLToPath(new URL("../look/", import.meta.url)), read = kind => JSON.parse(readFileSync(new URL(`./${kind}.json`, import.meta.url))), VIEWS = [30, 120, 210, 300];
function sheet(file, rows, scale) {                                   // rows: lists of models; each model is drawn from all four sides
  const [w, h] = rows[0][0].size ?? [W, H], s = w * VIEWS.length * rows[0].length, out = Buffer.alloc(s * h * rows.length * 3);
  rows.forEach((models, r) => models.forEach((data, m) => { const model = new Capital(data), rgb = data.colours.map(v => [1, 3, 5].map(i => parseInt(v.slice(i, i + 2), 16)));
    VIEWS.forEach((yaw, k) => model.draw(yaw, 35.264).forEach((v, i) => out.set(rgb[v], ((r * h + (i / w | 0)) * s + (m * VIEWS.length + k) * w + i % w) * 3))); }));
  execFileSync("magick", ["-size", `${s}x${h * rows.length}`, "-depth", "8", "rgb:-", "-sample", scale, "-colors", "32", "-strip", look + file], { input: out });
}
const [capitals, towns, fields, patches] = ["capitals", "towns", "fields", "patches"].map(read);
for (const name of Object.keys(capitals)) if (name !== "base") sheet(`${name}.png`, [[capitals[name]], [towns[name]], [fields[name]]], "300%");
for (const name of Object.keys(patches)) sheet(`${name}-joined.png`, [[patches[name]]], "200%");
