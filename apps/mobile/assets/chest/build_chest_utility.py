"""Builds the utility chest (reference/chest_utility.jpeg) with its animations and exports export/chest_utility.glb.

Run inside Blender: exec(open(path).read()). Width 1.0 m is the unit, read off the reference; the back and the hinge are
inferred. Same node names and clips as the other chests; instead of a padlock the two front latches flip open and
the top handle swings.
"""
import os
CHEST_DIR = globals().get("CHEST_DIR") or os.path.dirname(os.path.abspath(globals().get("__file__", ".")))
exec(compile(open(os.path.join(CHEST_DIR, "chest_lib.py"), encoding="utf-8").read(), "chest_lib.py", "exec"), globals())

BLEND = os.path.join(CHEST_DIR, "chest_utility.blend")
GLB = os.path.join(CHEST_DIR, "export", "chest_utility.glb")

begin("ChestUtility")
HX, HY = 0.5, 0.36            # half width and depth
Z_FOOT, Z_SEAM, Z_TOP = 0.035, 0.45, 0.62
HINGE = Vector((0.0, HY + 0.02, Z_SEAM))               # inferred

M = {
    "wood_a": material("Wood_A", "#D58E52", 0.55),
    "wood_b": material("Wood_B", "#CC8546", 0.55),
    "wood_c": material("Wood_C", "#DB9A5E", 0.55),
    "cream": material("Cream", "#F1E3C3", 0.5),
    "teal": material("Teal", "#86BDB5", 0.55),
    "gold": material("Gold", "#DDAA33", 0.36, 0.6),
    "leather": material("Leather", "#C98750", 0.7),
    "lining": material("Lining", "#4B2A1B", 0.8),
    "foot": material("Foot", "#B8693B", 0.6),
    "glow": material("Glow", "#FFD35A", 0.5, 0.0, "#FFC83D", 4.0),
    "shaft": material("Shaft", "#FFE28A", 0.5, 0.0, "#FFD35A", 1.5, 0.16),
}
WOODS = [M["wood_a"], M["wood_b"], M["wood_c"]]


def cap(parts, c, size, rivets=()):
    bm = bmesh.new(); box(bm, c, size)
    parts.append(finish(bm, "cap", M["gold"], 0.035, 4))
    for p, face in rivets:
        bm = bmesh.new()
        sphere(bm, p, (0.016, 0.012, 0.016) if face == "y" else (0.012, 0.016, 0.016), 12, 8)
        parts.append(finish(bm, "rivet", M["gold"]))


def corner(parts, zc, h, sx, sy, big=False):
    w = 0.15 if big else 0.12
    cx, cy = sx * (HX - w / 2 + 0.02), sy * (HY - w / 2 + 0.02)
    cap(parts, (cx, cy, zc), (w, w, h),
        [((cx, sy * (HY + 0.02), zc), "y"), ((sx * (HX + 0.02), cy, zc), "x")])


# ---------------------------------------------------------------- body
body_parts = []
bm = bmesh.new(); box(bm, (0, 0, 0.23), (0.86, 0.60, 0.26))
body_parts.append(finish(bm, "core", M["lining"]))                   # top of it is the pit floor, z = 0.36
for sx in SX:
    for sy in SX:
        bm = bmesh.new(); cyl(bm, (sx * 0.43, sy * 0.30, 0.02), 0.045, 0.04, "Z", 20)
        body_parts.append(finish(bm, "foot", M["foot"], 0.008, 2))
        bm = bmesh.new(); box(bm, (sx * (HX - 0.035), sy * (HY - 0.035), (Z_FOOT + Z_SEAM) / 2), (0.07, 0.07, Z_SEAM - Z_FOOT))
        body_parts.append(finish(bm, "post", M["cream"], 0.016, 3))
for i, zc in enumerate((0.115, 0.215, 0.315)):                         # three wood planks per wall
    for sy in SX:
        bm = bmesh.new(); box(bm, (0, sy * (HY - 0.03), zc), (0.86, 0.06, 0.094))
        body_parts.append(finish(bm, "plank", WOODS[(i + (sy > 0)) % 3], 0.012, 3))
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * (HX - 0.03), 0, zc), (0.06, 0.66, 0.094))
        body_parts.append(finish(bm, "plank", WOODS[(i + 1 + (sx > 0)) % 3], 0.012, 3))
for sy in SX:                                                          # cream bottom rail and teal top band
    bm = bmesh.new(); box(bm, (0, sy * (HY - 0.02), 0.058), (0.86, 0.04, 0.045))
    body_parts.append(finish(bm, "rail", M["cream"], 0.01, 2))
    bm = bmesh.new(); box(bm, (0, sy * (HY - 0.012), 0.405), (0.88, 0.024, 0.09))
    body_parts.append(finish(bm, "band", M["teal"], 0.008, 2))
for sx in SX:
    bm = bmesh.new(); box(bm, (sx * (HX - 0.02), 0, 0.058), (0.04, 0.66, 0.045))
    body_parts.append(finish(bm, "rail", M["cream"], 0.01, 2))
    bm = bmesh.new(); box(bm, (sx * (HX - 0.012), 0, 0.405), (0.024, 0.68, 0.09))
    body_parts.append(finish(bm, "band", M["teal"], 0.008, 2))
for sx in (-0.22, 0.22):                                               # teal front straps and the lower catch plates
    bm = bmesh.new(); box(bm, (sx, -HY - 0.004, (Z_FOOT + Z_SEAM) / 2), (0.07, 0.022, Z_SEAM - Z_FOOT))
    body_parts.append(finish(bm, "strap", M["teal"], 0.008, 2))
    cap(body_parts, (sx, -HY - 0.026, 0.30), (0.10, 0.026, 0.07))
    rivet_y = -HY - 0.045
    for dx in (-0.032, 0.032):
        bm = bmesh.new(); sphere(bm, (sx + dx, rivet_y, 0.30), (0.012, 0.01, 0.012), 10, 6)
        body_parts.append(finish(bm, "rivet", M["gold"]))
bm = bmesh.new(); box(bm, (0, -HY - 0.03, 0.14), (0.36, 0.05, 0.085))  # the wooden pull under a teal bar
body_parts.append(finish(bm, "pull", M["wood_a"], 0.012, 3))
bm = bmesh.new(); box(bm, (0, -HY - 0.045, 0.195), (0.40, 0.075, 0.026))
box(bm, (-0.19, -HY - 0.04, 0.17), (0.026, 0.065, 0.07)); box(bm, (0.19, -HY - 0.04, 0.17), (0.026, 0.065, 0.07))
body_parts.append(finish(bm, "bar", M["teal"], 0.006, 2))
for sx in SX:
    for sy in SX:
        corner(body_parts, 0.105, 0.12, sx, sy, big=True)
        corner(body_parts, 0.405, 0.085, sx, sy)
# side handle (+x): two brass plates, a brass loop and a leather grip
for dy in (-0.07, 0.07):
    bm = bmesh.new(); box(bm, (HX + 0.012, dy, 0.26), (0.03, 0.06, 0.07))
    body_parts.append(finish(bm, "plate", M["gold"], 0.01, 3))
bm = bmesh.new(); box(bm, (HX + 0.035, 0, 0.26), (0.026, 0.19, 0.03))
body_parts.append(finish(bm, "loop", M["gold"], 0.008, 3))
bm = bmesh.new(); box(bm, (HX + 0.035, 0, 0.235), (0.032, 0.15, 0.03))
body_parts.append(finish(bm, "grip", M["leather"], 0.012, 3))
body = join(body_parts, "Body")

# ---------------------------------------------------------------- lid (a tray: wood walls, a lining under the top)
lid_parts = []
bm = bmesh.new(); box(bm, (0, 0, 0.585), (0.90, 0.64, 0.02))
lid_parts.append(finish(bm, "lining", M["lining"]))
for i, zc in enumerate((0.555,)):
    for sy in SX:
        bm = bmesh.new(); box(bm, (0, sy * (HY - 0.03), zc), (0.86, 0.06, 0.07))
        lid_parts.append(finish(bm, "plank", WOODS[i + (sy > 0)], 0.012, 3))
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * (HX - 0.03), 0, zc), (0.06, 0.66, 0.07))
        lid_parts.append(finish(bm, "plank", WOODS[i + 1 + (sx > 0)], 0.012, 3))
bm = bmesh.new(); box(bm, (0, 0, Z_TOP - 0.012), (0.90, 0.64, 0.024))
lid_parts.append(finish(bm, "top", M["wood_c"], 0.008, 2))
for sy in SX:                                                          # teal lower band and cream top rim
    bm = bmesh.new(); box(bm, (0, sy * (HY - 0.012), 0.485), (0.88, 0.024, 0.07))
    lid_parts.append(finish(bm, "band", M["teal"], 0.008, 2))
    bm = bmesh.new(); box(bm, (0, sy * (HY - 0.03), Z_TOP - 0.01), (1.0, 0.06, 0.03))
    lid_parts.append(finish(bm, "rim", M["cream"], 0.01, 3))
for sx in SX:
    bm = bmesh.new(); box(bm, (sx * (HX - 0.012), 0, 0.485), (0.024, 0.68, 0.07))
    lid_parts.append(finish(bm, "band", M["teal"], 0.008, 2))
    bm = bmesh.new(); box(bm, (sx * (HX - 0.03), 0, Z_TOP - 0.01), (0.06, 0.66, 0.03))
    lid_parts.append(finish(bm, "rim", M["cream"], 0.01, 3))
for sx in (-0.22, 0.22):                                               # straps up the lid front and over the top
    bm = bmesh.new(); box(bm, (sx, -HY - 0.004, 0.535), (0.07, 0.022, 0.17))
    lid_parts.append(finish(bm, "strap", M["teal"], 0.008, 2))
    bm = bmesh.new(); box(bm, (sx, 0, Z_TOP + 0.001), (0.07, 0.74, 0.016))
    lid_parts.append(finish(bm, "strap", M["teal"], 0.006, 2))
    cap(lid_parts, (sx, -HY - 0.026, 0.505), (0.10, 0.026, 0.08))      # catch the lever hooks over
for sx in SX:
    for sy in SX:
        corner(lid_parts, 0.567, 0.10, sx, sy, big=True)
        corner(lid_parts, 0.485, 0.075, sx, sy)
for dx in (-0.15, 0.15):                                               # handle brackets
    cap(lid_parts, (dx, 0, Z_TOP + 0.014), (0.08, 0.075, 0.03))
for sx in (-0.25, 0.25):                                               # hinges (inferred)
    bm = bmesh.new(); box(bm, (sx, HY + 0.03, 0.47), (0.12, 0.04, 0.07))
    lid_parts.append(finish(bm, "hinge", M["gold"], 0.015, 3))
lid = join(lid_parts, "Lid")
set_origin(lid, HINGE)

# handle: brass U with a leather grip, swings about its brackets
HANDLE_P = Vector((0, 0, Z_TOP + 0.03))
handle_parts = []
pts = [(-0.14, 0, HANDLE_P.z), (-0.14, 0, HANDLE_P.z + 0.075), (-0.115, 0, HANDLE_P.z + 0.095),
       (0.115, 0, HANDLE_P.z + 0.095), (0.14, 0, HANDLE_P.z + 0.075), (0.14, 0, HANDLE_P.z)]
handle_parts.append(tube("hbar", pts, 0.014, M["gold"]))
bm = bmesh.new(); box(bm, (0, 0, HANDLE_P.z + 0.088), (0.22, 0.05, 0.04))
handle_parts.append(finish(bm, "grip", M["leather"], 0.016, 4))
handle = join(handle_parts, "Handle")
set_origin(handle, HANDLE_P)

# ---------------------------------------------------------------- the two front latches (flip open about their foot)
latches = []
LATCH_PIV = []
for name, sx in (("Latch_L", -0.22), ("Latch_R", 0.22)):
    parts = []
    bm = bmesh.new(); box(bm, (sx, -HY - 0.058, 0.38), (0.085, 0.022, 0.15))
    parts.append(finish(bm, "lever", M["gold"], 0.012, 3))
    bm = bmesh.new(); box(bm, (sx, -HY - 0.075, 0.355), (0.05, 0.022, 0.07))
    parts.append(finish(bm, "grip", M["gold"], 0.008, 3))
    bm = bmesh.new(); box(bm, (sx, -HY - 0.056, 0.455), (0.07, 0.028, 0.018))
    parts.append(finish(bm, "hook", M["gold"], 0.006, 2))
    ob = join(parts, name)
    piv = Vector((sx, -HY - 0.048, 0.31))
    set_origin(ob, piv)
    latches.append(ob)
    LATCH_PIV.append(piv)

# ---------------------------------------------------------------- glow
glow, shaft, sparks = make_glow(M, 0.375, 0.38, 0.27, 0.28, 0.42, 0.7)

# ---------------------------------------------------------------- hierarchy
root = bpy.data.objects.new("Chest_Root", None)
root.empty_display_type = "PLAIN_AXES"
root.empty_display_size = 0.2
COLL.objects.link(root)
bpy.context.view_layer.update()
for ob in [body, lid, glow, shaft] + latches + sparks:
    parent(ob, root)
parent(handle, lid)
for ob in [body, lid, handle, glow, shaft] + latches + sparks:
    for p in ob.data.polygons:
        p.use_smooth = True

# ---------------------------------------------------------------- animation
OPEN_DEG = 105
animate_common(root, lid, glow, shaft, sparks, open_deg=OPEN_DEG)
LATCH_OPEN = 1.45
for ob, t0 in zip(latches, (38, 41)):
    rattle = [(f, 0.03 * math.sin(f * 1.1 + t0) * (f - 14) / 20.0) for f in range(14, t0, 2)]
    write_clip("Open", ob, {("rotation_euler", 0): [(1, 0), (14, 0)] + rattle + [(t0, 0), (t0 + 4, 1.62), (t0 + 7, 1.36),
                                                                                (t0 + 10, 1.52), (t0 + 16, LATCH_OPEN), (96, LATCH_OPEN)]}, OPEN)
    write_clip("Idle", ob, {("rotation_euler", 0): ihold(0.0)}, I0)
    write_clip("OpenIdle", ob, {("rotation_euler", 0): samp(lambda f, t0=t0: LATCH_OPEN + 0.035 * math.sin(wv(f) * 2 + t0), 6)}, 1 + OFF)
# the handle swings loose when the lid bursts open
write_clip("Open", handle, {("rotation_euler", 0): [(1, 0), (14, 0), (18, .05), (24, -.05), (30, .06), (36, -.05), (44, 0),
                                                    (50, .55), (54, -.40), (58, .26), (62, -.14), (66, .07), (72, 0), (96, 0)]}, OPEN)
write_clip("Idle", handle, {("rotation_euler", 0): ihold(0.0)}, I0)
write_clip("OpenIdle", handle, {("rotation_euler", 0): samp(lambda f: .06 * math.sin(2 * wv(f) + .5), 6)}, 1 + OFF)


def rest_pose():
    root.location, root.rotation_euler, root.scale = (0, 0, 0), (0, 0, 0), (1, 1, 1)
    lid.rotation_euler = (0, 0, 0)
    handle.rotation_euler = (0, 0, 0)
    for ob in latches:
        ob.rotation_euler = (0, 0, 0)
    glow.scale = shaft.scale = (1, 1, 1)
    for sp, b in zip(sparks, SPARK):
        sp.location, sp.scale = b, (1, 1, 1)


review_rig(0.45, dist=4.8)
finish_chest(BLEND, GLB, [rest_pose])
