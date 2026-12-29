# lab.py: draws the towers and writes them as numbers. It is ../lab.py with two kinds of tile more, `tower` and `high`, and with what moves. Background Blender; run.sh starts it.
NAME = __name__; __name__ = "lab"; exec(compile(open("../lab.py", encoding="utf-8").read(), "lab.py", "exec")); __name__ = NAME
KINDS = ("tower", "high", *KINDS); LIMITS.update(tower=(14, 6000), high=(20, 9000))
_read, _numbers = _load, _cmd_export


def _load(path, base):
    """One style for all towers, beside this file. The high tower is built by the file of the tower."""
    return _read({S.dir + "style.py": "style.py", S.dir + "high.py": S.dir + "tower.py"}.get(path, path), base)


def _cmd_export(kind):
    """The numbers as ../lab.py writes them, then what moves: for each triangle and each line its group, 0 for what stands still; for each group its moves, the inmost first."""
    path, now = "page/towers.json", "page/%ss.json" % kind; read = lambda p: json.load(open(p, encoding="utf-8")) if os.path.exists(p) else {}
    every = read(path); _numbers(kind); name = S.dir.rstrip("/"); data = read(now)[name]; t = S.tiles[0]
    if now != path: os.remove(now)
    near = [i for i, q in enumerate(t.lines) if q[3] != "far"]; data["lines"] = [[*q, *getattr(t, "extra", {}).get(i, ())] for i, q in zip(near, data["lines"])]
    P = S.V[np.array(S.T)]; keep = np.linalg.norm(np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]), axis=1) > 1e-9
    data["part"] = [int(S.part_names[o].split()[0]) if S.part_names[o][0].isdigit() else 0 for o in np.array(S.TO)[keep]]; data["motion"] = t.motion
    every[name + ("-high" if kind == "high" else "")] = data
    with open(path, "w", encoding="utf-8", newline="\n") as f: json.dump(every, f, separators=(",", ":"))


def _main():
    """Each tower over its high tower, from six sides: out/<name>.png."""
    a = sys.argv[sys.argv.index("--") + 1:]; S.hero = "blue"; S.fast = False; os.makedirs("out", exist_ok=True)
    for name in (x for x in a if x != "export"):
        S.dir = name + "/"; S.out = "out/"; rows = []
        for kind in ("tower", "high"):
            try:
                _start(); t = _put(kind, 0); _finish_scene(); out = []; k = S.grid
                for yaw in (30, 90, 150, 210, 270, 0):
                    mid = np.array((0, 0, 4.4)) + _basis(yaw, PITCH)[1]*24/k; idx, G = _picture("hero" if yaw == 30 else "turn", yaw, PITCH, 5*k, k/6, tuple(mid), 5*k + 8); out.append(_rgb(idx, G))
                    if yaw == 30: q = _report(t, idx, G); print("REPORT", name, kind, "high", q["height"], "reach", q["reach"], "triangles", q["triangles"], "owner", q["owner_share"], q["warnings"], flush=True)
                rows.append(np.concatenate(out, 1))
                if "export" in a: _cmd_export(kind)
            except BaseException:
                import traceback; print("FAILED", name, kind, "\n".join(traceback.format_exc().splitlines())[-900:], flush=True); rows.append(np.zeros((88, 480, 3), np.uint8))
        _png(S.out + name + ".png", np.concatenate(rows, 0))


LAB = dict(globals())
if __name__ == "__main__": _main()
