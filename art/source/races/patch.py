# A patch of joined fields: seven fields in two colours, the capital and open land. usage: bash patch.sh <race> [patch | export-patch]
# patch: out/patch.png, from the front, from the right, from behind, from the left.   export-patch: its entry in page/patches.json.
# lab.py stays as it is; this file uses it.
import os, sys, json
_g = {"__name__": "lab", "__file__": os.path.abspath("lab.py")}; exec(compile(open("lab.py", encoding="utf-8").read(), "lab.py", "exec"), _g); globals().update({k: v for k, v in _g.items() if not k.startswith("__")})
L = L_
PATCH = [[L("land", 0), L("field", 0, "a", 1), L("field", 1, "a")],
         [L("capital", 0, "a"), L("field", 1, "a", 4), L("field", 0, "a", 2), L("field", 0, "b")],
         [L("field", 0, "a", 3), L("field", 1, "a", 5), L("land", 1)]]
ALONE_ = [[L("land", 0), L("land", 1)], [L("land", 1), L("field", 0, "a"), L("land", 0)], [L("land", 0), L("land", 1)]]
def scene(rows=PATCH): _start(); _g["_map"](rows); _finish_scene()
GROUNDS = dict(grass=("#4c8a4a", "#24553a"), rock=("#2a2740", "#17142b"), sand=("#d9a868", "#a06a48"))        # only to look at: other ground, in light and in shade
# Snow is a layer of its own: in the models of the races every top whose tone in the light is `snow`, and every face of the plain tone `snow`, is snow that lies there; the lines and the windows in that tone are paint.
# BARE: the tone of a top of each race where no snow lies.
BARE = {"white-shell": "frost", "saucer-monument": "frost", "stealth-keep": "shade", "desert-fortress": "pale", "tether": "pale"}
def cmd_ground():
    """Capital, town and both fields on grass, black rock and sand, without snow: every top whose tone in light is snow gets the race's own tone."""
    out = []; old = _g["setup"]; k = S.grid = 16
    for name, tones in GROUNDS.items():
        _g["setup"] = lambda n, g, pal, *a: old(n, g, {**dict(list(pal.items())[:8]), "lit": tones[0], "dim": tones[1], **dict(list(pal.items())[8:])}, *a)
        _start(); rows = [[L("town", 0, "a"), L("capital", 0, "a"), L("field", 0, "a"), L("field", 1, "a")]]; _g["_map"](rows); snow, bare = _idx("snow"), _idx(BARE[S.dir.rstrip("/")])
        for m in S.mats.values():
            if m.name in ("ice", "rock", "seam"): m.ramp = [_idx("night"), _idx("dim"), _idx("dim"), _idx("lit")]
            elif m.emit is None: m.ramp = [bare if c == snow and i >= len(m.ramp)/2 else c for i, c in enumerate(m.ramp)]
            elif m.emit == snow and m.name not in ("core", "slot"): m.emit = bare
        _finish_scene(); a = []
        for yaw in (30, 210): c, w, h = _frame(yaw, PITCH); idx, G = _picture("map", yaw, PITCH, 232, k/6, c, 96); a.append(_rgb(idx, G))
        out.append(np.concatenate(a, 1))
    _g["setup"] = old; _png(S.out + "ground.png", _up(np.concatenate(out, 0), 3)); return [dict(tiles=len(S.tiles))]
def cmd_patch():
    scene(); k = S.grid; out = []
    for yaw in (30, 120, 210, 300):
        c, w, h = _frame(yaw, PITCH); idx, G = _picture("map", yaw, PITCH, 232, k/6, c, 184); a = _rgb(idx, G); out.append(a)
        if yaw == 30: c, w, h = _frame(30, 50); idx, G = _picture("small", 30, 50, 130, 1.5, c, 110); _png(S.out + "patch-small.png", _up(_rgb(idx, G), 4))
    a = np.concatenate([np.concatenate(out[:2], 1), np.concatenate(out[2:], 1)], 0); _png(S.out + "patch.png", _up(a, 3)); return [dict(tiles=len(S.tiles), triangles=len(S.T))]
def cmd_export():
    """As _cmd_export() of lab.py, for many tiles: every place is counted from the middle of the patch."""
    scene(); q = S.style; TOPS, ids = q["TOPS"], {m.name: m.id for m in S.mlist}; P = S.V[np.array(S.T)]; cr = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); size = np.linalg.norm(cr, axis=1)
    nz = np.abs(cr[:, 2])/np.maximum(size, 1e-12); rule = lambda m, key: TOPS.get(m.name, {}).get(key); poly, n, win = [], 0, []
    for o in S.parts:
        me = o.data; a = np.zeros(len(me.loop_triangles), int); me.loop_triangles.foreach_get("polygon_index", a); poly.append(a + n); n += len(me.polygons)
        win += [[round(v, 3) for v in (*f.center, *f.normal)] for f in me.polygons if me.materials[f.material_index].name == "slot"]
    F, M = np.concatenate(poly), S.TM.copy(); up = nz > .8; mid = P.mean(1); z = mid[:, 2]; mats = [S.mlist[m] for m in S.TM]; stone = np.array([m.emit is None for m in mats])
    seam = S.TM == ids["seam"]; M[seam] = np.where(z < .1, ids["ice"], ids["rock"])[seam]; trace = up & (S.TM == ids["glow"]) & (z < .1); loose = stone & np.array([bool(rule(S.mlist[m], "loose")) for m in M])
    flat = up & (stone & ~loose | np.array([bool(rule(S.mlist[m], "rim")) for m in M]) | trace); show = flat & np.array([bool(rule(S.mlist[m], "joint")) for m in M]); known, opened, back = ~trace, np.zeros(len(F), bool), np.full(len(F), -1); keys, cells, red, e = {}, [], [], 0
    for t in S.tiles:
        inv = np.linalg.inv(np.array(t.matrix)); local = lambda p: p @ inv[:3, :3].T + inv[:3, 3]; world = lambda p: np.array(t.matrix)[:3, :3] @ np.array((*p, 0))
        for s in getattr(t, "stands", ()):
            e += 1; i = np.nonzero(flat & np.isin(S.TO, [o for o in range(len(S.parts)) if S.parts[o].users_collection[0].name.startswith(t.kind)]))[0]; m_, p_ = local(mid[i]), np.stack([local(P[i, c]) for c in range(3)], 1)
            near = np.abs(m_[:, :2]).max(1) < TILE_R*1.6; i, m_, p_ = i[near], m_[near], p_[near]
            k = np.stack([s.column(m_*.1 + p_[:, c]*.9) for c in range(3)], 1); one = (k[:, 0] >= 0) & (k == k[:, :1]).all(1); i, k = i[one], k[one, 0]
            ok = np.isin(S.TO[i], s.parts); i, k = i[ok], k[ok]; name = lambda c: (s.comb.key, c) if s.comb.key else (e, c)
            for c in s.cells: keys.setdefault(name(c), n + len(keys))
            num = np.array([keys[name(c)] for c in s.cells]); F[i] = num[k]; known[i] = True
            pan = lambda m: m and TOPS.get(m, {}).get("rim") and S.mats[m].emit is None; show[i] = np.array([bool(s.joints) and c in s.paved and not pan(s.fill.get(c)) for c in s.cells])[k]; opened[i] = s.joints == "inner"
            low = s.tops[k] == 0; M[i[low]] = np.array([ids[s.fill.get(c, "ice")] for c in s.cells])[k[low]]; base = len(cells); cells += [[round(float(v), 3) for v in world(c - np.array(s.heart))[:2]] for c in s.cen]
            if s.tops.any(): back[i[low]] = base + k[low]
            who = dict(zip(s.cells, num)); red += [[int(who[c]), int(who[s.comb.nb(c, w)])] for c, w in s.veins]
    keep = size > 1e-9; flat &= known; light = np.array([S.part_names[o].startswith("Light") for o in S.TO]); g = flat + 2*(trace & known) + 4*show + 8*opened + 16*light + 32*stone
    mat_ = lambda m: dict(name=m.name, ramp=[m.ramp[round(i*(len(m.ramp) - 1)/3)] for i in range(4)], emit=m.emit, soft=bool(rule(m, "soft")), loose=bool(rule(m, "loose")), rim=bool(rule(m, "rim")),
                          rims=[_idx(c) for c in (rule(m, "rim") or "glacier shade").split()], joints=[_idx(c) for c in (rule(m, "joint") or "glacier shade").split()])
    own, rival = _idx("faction"), len(S.names) + 2; lines = []
    for t in S.tiles:
        for pts, col, below, only, wall, hide in getattr(t, "lines", ()):
            if only != "far": c = _idx(col); lines.append([[[round(float(v), 3) for v in t.world(*p)] for p in pts], rival if c == own and t.owned and t.owner != S.hero else c, _idx(below) if below else -1, [(w + t.rot) % 6 for w in wall], hide])
    data = dict(colours=[S.pal[c] for c in S.names + S.fac[S.hero]] + [S.pal[S.rival]], v=[round(float(v), 2) for v in S.V.ravel()], t=np.array(S.T)[keep].ravel().tolist(), m=M[keep].tolist(), f=F[keep].tolist(), g=g[keep].tolist(), c=back[keep].tolist(),
                cells=cells, red=red, mats=[mat_(m) for m in S.mlist], lines=lines, windows=win, size=[232, 192, 116, 120])
    path = "page/patches.json"; every = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {}; every[S.dir.rstrip("/")] = data
    with open(path + ".new", "w", encoding="utf-8") as f: json.dump(every, f, separators=(",", ":"))
    os.replace(path + ".new", path); return [dict(saved=path, triangles=len(data["m"]), lines=len(lines), kb=round(os.path.getsize(path)/1024))]
if __name__ == "__main__":
    a = sys.argv[sys.argv.index("--") + 1:]; S.dir = a[0].rstrip("/") + "/"; S.fast = False; S.out = S.dir + "out/"; os.makedirs(S.out + "native", exist_ok=True); S.hero = "blue"
    try:
        for q in dict(patch=cmd_patch, ground=cmd_ground, **{"export-patch": cmd_export})[a[1] or "patch"](): print("REPORT", json.dumps(q))
        print("REPORT done", flush=True)
    except BaseException:
        import traceback; print("FAILED", "\n".join(traceback.format_exc().splitlines())[-2600:], flush=True); os._exit(3)
