// homes.js: the colours of the six planets, one for each race. A draft: where the game has its own, those count. Only the colours: ground, water and woods keep the shapes of the ice.
(() => {
const Planet = globalThis.Planet, NAMES = ["night", "dusk", "shade", "steel", "glacier", "pale", "frost", "snow"], PLACE = {night: 0, shade: 1, glacier: 2, snow: 3, dusk: 8, steel: 9, pale: 10, frost: 11};
/** tones: from dark to light. land, dark: the ground in the light and in the shade. water, plate: the sea and what floats on it. rim: the line round what stands on the ground. net: the borders of tiles on land and on water. house, unit: which tone takes the place of one that would be lost on this ground. */
const HOMES = {
  ice: {name: "Ice", tones: ["#0c0a1e", "#211f50", "#363a82", "#4a6896", "#5f98a8", "#8fbac4", "#c3dcdf", "#eff9f7"]},
  shell: {name: "White shell", tones: ["#090b10", "#1f2331", "#363d52", "#5f677a", "#8d96a6", "#b4bcc7", "#dbe0e5", "#fafcfe"], water: "night", plate: "dusk", net: ["pale", "dusk"]},
  saucer: {name: "Saucer", tones: ["#030f0c", "#0c2a22", "#1e4736", "#4e7155", "#82988e", "#b5b9aa", "#ccd39d", "#f8f9ec"], land: "frost", water: "night", plate: "dusk", rim: "steel", net: ["steel", "shade"], house: {frost: "snow"}, unit: {frost: "snow"}},
  keep: {name: "Stealth keep", tones: ["#08080e", "#3a1927", "#2f525f", "#5e8795", "#853a49", "#aecccd", "#dea388", "#f5fcfb"], land: "night", dark: "night", water: "glacier", plate: "dusk", rim: "dusk", net: ["shade", "night"], nightside: "dusk", house: {night: "dusk", dusk: "shade", shade: "steel", glacier: "steel", frost: "snow"}, unit: {night: "shade", dusk: "shade", shade: "steel", glacier: "pale", frost: "snow"}},
  fortress: {name: "Desert fortress", tones: ["#180814", "#39192b", "#672d3c", "#92574c", "#b88465", "#d4ae86", "#eed6ab", "#fdf7e7"], land: "frost", water: "shade", plate: "steel", net: ["glacier", "shade"], house: {frost: "snow"}, unit: {frost: "snow"}},
  tether: {name: "Tether", tones: ["#070f14", "#152832", "#284749", "#536b73", "#848a56", "#b1b685", "#dbdcc0", "#f8f4e8"], land: "pale", water: "dusk", plate: "shade", rim: "steel", net: ["steel", "dusk"], sky: "steel", nightside: "dusk", house: {frost: "snow", pale: "frost"}, unit: {frost: "snow", pale: "frost"}},
};
/** Seven tables of sixteen colours, for a pixel of the small picture says what it belongs to: 0 the sky, 16 the ground, 32 houses, 48 units, 64 water, 80 the net on land, 96 the net on water. In the first, 12 is the sky and 13 the side without sun. */
Planet.dyes = name => {
  const h = HOMES[name], colour = tone => h.tones[NAMES.indexOf(tone)], sides = Planet.PALETTE.slice(4, 8), table = (swap = {}) => { const t = Array(16).fill("#000000"); for (const n of NAMES) t[PLACE[n]] = colour(swap[n] || n); sides.forEach((c, i) => { t[4 + i] = c; }); return t; }, every = tone => tone ? Object.fromEntries(NAMES.map(n => [n, tone])) : {};
  const sky = table(); sky[12] = colour(h.sky || "glacier"); sky[13] = colour(h.nightside || "shade");
  return [sky, table({snow: h.land || "snow", shade: h.dark || "shade", glacier: h.rim || "glacier"}), table(h.house), table(h.unit), table({...every(h.water), ...(h.plate ? {snow: h.plate} : {})}), table(every(h.net?.[0])), table(every(h.net?.[1]))].flat();
};
/** A picture in the colours of the ice, in those of another planet. */
Planet.redyed = (image, name) => { const c = document.createElement("canvas"); c.width = image.width; c.height = image.height; const x = c.getContext("2d"); x.drawImage(image, 0, 0); const d = x.getImageData(0, 0, c.width, c.height), hex = s => [1, 3, 5].map(i => parseInt(s.slice(i, i + 2), 16)), from = HOMES.ice.tones.map(hex), to = HOMES[name].tones.map(hex);
  for (let i = 0; i < d.data.length; i += 4) { let best = -1, least = 1e9; from.forEach((q, k) => { const e = (q[0] - d.data[i])**2 + (q[1] - d.data[i + 1])**2 + (q[2] - d.data[i + 2])**2; if (e < least) { least = e; best = k; } }); d.data.set(to[best], i); } x.putImageData(d, 0, 0); return c; };
Object.assign(Planet, {HOMES, home: "fortress"});
})();
