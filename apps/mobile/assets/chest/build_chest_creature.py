"""Builds the creature chest (chest_creature.jpeg) in Blender, with its animations, and exports a GLB.

Run inside Blender:  exec(open(path).read())   or   blender -b -P build_chest_creature.py
Units are metres, Z up, the chest faces -Y. Origin = ground centre.
Parts (all rigid, no skeleton): Chest_Root > Body, Lid > (Ear_L, Ear_R, Lock), Glow_Disc, Glow_Shaft, Spark_1..6.
Clips (NLA tracks -> GLB animations): "Open" (shake, pop, burst, settle) and "Idle" (loop).
"""
import bpy, bmesh, math, json, os
from mathutils import Vector, Matrix, Euler

CHEST_DIR = globals().get("CHEST_DIR") or os.path.dirname(os.path.abspath(globals().get("__file__", ".")))
BLEND = os.path.join(CHEST_DIR, "chest_creature.blend")
GLB = os.path.join(CHEST_DIR, "export", "chest_creature.glb")
FPS = 30

# ---------------------------------------------------------------- measurements (metres)
# From chest_creature.jpeg: front face width ~ 1.0 m is the unit; the rest are ratios read off that image.
W, D = 1.0, 0.8            # body footprint (x, y)
FEET_H = 0.08              # paws lift the body
BODY_TOP = 0.58            # top of the teal rail
LID_A, LID_B = 0.40, 0.40  # lid arch half-depth and rise (a half-circle barrel)
LID_Z0 = BODY_TOP + 0.07   # arch springs above the cream skirt
HINGE = Vector((0.0, 0.42, BODY_TOP))  # inferred: the back of the chest is not visible in the reference

# ---------------------------------------------------------------- helpers
def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(((v + 0.055) / 1.055) ** 2.4 if v > 0.04045 else v / 12.92 for v in c)


def clean():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.actions, bpy.data.curves,
                 bpy.data.cameras, bpy.data.lights):
        for d in list(coll):
            coll.remove(d)
    for c in list(bpy.data.collections):
        bpy.data.collections.remove(c)


def material(name, hexcol, rough=0.5, metal=0.0, emit=None, strength=1.0, alpha=1.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value = (*srgb(hexcol), 1)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if emit:
        b.inputs["Emission Color"].default_value = (*srgb(emit), 1)
        b.inputs["Emission Strength"].default_value = strength
    if alpha < 1:
        b.inputs["Alpha"].default_value = alpha
        try:
            m.surface_render_method = "BLENDED"
        except Exception:
            m.blend_method = "BLEND"
    return m


def finish(bm, name, mat, bevel=0.0, seg=2, sharp=38):
    """bmesh -> object: optional bevel, smooth faces with sharp edges past an angle."""
    if bevel > 0:
        hard = [e for e in bm.edges if len(e.link_faces) != 2 or e.calc_face_angle(0.0) > math.radians(35)]
        bmesh.ops.bevel(bm, geom=hard, offset=bevel, offset_type="OFFSET", segments=seg,
                        profile=0.5, affect="EDGES", clamp_overlap=True)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    for e in bm.edges:
        if len(e.link_faces) == 2 and e.calc_face_angle(0.0) > math.radians(sharp):
            e.smooth = False
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat)
    ob = bpy.data.objects.new(name, me)
    COLL.objects.link(ob)
    return ob


def box(bm, c, s):
    r = bmesh.ops.create_cube(bm, size=1.0)
    for v in r["verts"]:
        v.co = Vector((v.co.x * s[0] + c[0], v.co.y * s[1] + c[1], v.co.z * s[2] + c[2]))


def sphere(bm, c, s, u=24, v=14):
    r = bmesh.ops.create_uvsphere(bm, u_segments=u, v_segments=v, radius=1.0)
    for vt in r["verts"]:
        vt.co = Vector((vt.co.x * s[0] + c[0], vt.co.y * s[1] + c[1], vt.co.z * s[2] + c[2]))


def cone(bm, base, rot, r1, r2, depth, bend=0.0, seg=20, caps=True):
    r = bmesh.ops.create_cone(bm, cap_ends=caps, cap_tris=False, segments=seg, radius1=r1, radius2=r2, depth=depth)
    m = Matrix.Translation(base) @ Euler(rot).to_matrix().to_4x4()
    for v in r["verts"]:
        t = (v.co.z + depth / 2) / depth
        v.co = m @ Vector((v.co.x, v.co.y + bend * t * t, v.co.z + depth / 2))


def torus(bm, R, r, mat4, nu=36, nv=12):
    vs = []
    for i in range(nu):
        a = 2 * math.pi * i / nu
        for j in range(nv):
            b = 2 * math.pi * j / nv
            p = Vector(((R + r * math.cos(b)) * math.cos(a), (R + r * math.cos(b)) * math.sin(a), r * math.sin(b)))
            vs.append(bm.verts.new(mat4 @ p))
    for i in range(nu):
        for j in range(nv):
            bm.faces.new((vs[i * nv + j], vs[((i + 1) % nu) * nv + j],
                          vs[((i + 1) % nu) * nv + (j + 1) % nv], vs[i * nv + (j + 1) % nv]))


def tube(name, pts, r, mat):
    cu = bpy.data.curves.new(name, "CURVE")
    cu.dimensions = "3D"
    sp = cu.splines.new("POLY")
    sp.points.add(len(pts) - 1)
    for p, pt in zip(sp.points, pts):
        p.co = (*pt, 1)
    cu.bevel_depth = r
    cu.bevel_resolution = 3
    cu.use_fill_caps = True
    tmp = bpy.data.objects.new(name, cu)
    COLL.objects.link(tmp)
    bpy.context.view_layer.update()
    me = bpy.data.meshes.new_from_object(tmp.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(tmp)
    bpy.data.curves.remove(cu)
    for p in me.polygons:
        p.use_smooth = True
    me.materials.append(mat)
    ob = bpy.data.objects.new(name, me)
    COLL.objects.link(ob)
    return ob


def ell(theta, s=1.0):
    """Lid arch outline in (y, z): theta 0 = back, pi/2 = top, pi = front."""
    return LID_A * s * math.cos(theta), LID_Z0 + LID_B * s * math.sin(theta)


def arch_piece(bm, th0, th1, s_in, s_out, x0, x1, n):
    V = {}
    for i in range(n + 1):
        t = th0 + (th1 - th0) * i / n
        for j, s in enumerate((s_in, s_out)):
            y, z = ell(t, s)
            for k, x in enumerate((x0, x1)):
                V[i, j, k] = bm.verts.new((x, y, z))
    for i in range(n):
        for j in (0, 1):
            bm.faces.new((V[i, j, 0], V[i + 1, j, 0], V[i + 1, j, 1], V[i, j, 1]))
        for k in (0, 1):
            bm.faces.new((V[i, 0, k], V[i + 1, 0, k], V[i + 1, 1, k], V[i, 1, k]))
    for i in (0, n):
        bm.faces.new((V[i, 0, 0], V[i, 1, 0], V[i, 1, 1], V[i, 0, 1]))


def half_ellipse_slab(bm, x, thick, s):
    vs = [bm.verts.new((x, *ell(math.pi * i / 28, s))) for i in range(29)]
    f = bm.faces.new(vs)
    r = bmesh.ops.extrude_face_region(bm, geom=[f])
    nv = [g for g in r["geom"] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=(thick, 0, 0), verts=nv)


def join(obs, name):
    bpy.ops.object.select_all(action="DESELECT")
    for o in obs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = obs[0]
    bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    ob.data.name = name
    return ob


def set_origin(ob, p):
    p = Vector(p)
    ob.data.transform(Matrix.Translation(-p))
    ob.location = p


def parent(child, par):
    bpy.context.view_layer.update()
    child.parent = par
    child.matrix_parent_inverse = par.matrix_world.inverted()


# ---------------------------------------------------------------- scene
clean()
scene = bpy.context.scene
scene.name = "ChestCreature"
scene.unit_settings.system = "METRIC"
scene.render.fps = FPS
COLL = bpy.data.collections.new("Chest")
scene.collection.children.link(COLL)

M = {
    "wood_a": material("Wood_A", "#DA8A4A", 0.55),
    "wood_b": material("Wood_B", "#D78344", 0.55),
    "wood_c": material("Wood_C", "#E09754", 0.55),
    "inner": material("Inside", "#4B2A1B", 0.8),
    "cream": material("Cream", "#F4E5C2", 0.5),
    "teal": material("Teal", "#86BDB5", 0.55),
    "gold": material("Gold", "#DDAA33", 0.36, 0.6),
    "paw": material("Paw", "#C77A41", 0.6),
    "face": material("GoldFace", "#7A4A10", 0.5),
    "glow": material("Glow", "#FFD35A", 0.5, 0.0, "#FFC83D", 4.0),
    "shaft": material("Shaft", "#FFE28A", 0.5, 0.0, "#FFD35A", 1.5, 0.16),
}
WOODS = [M["wood_a"], M["wood_b"], M["wood_c"]]
SX = (-1, 1)

# ---------------------------------------------------------------- body
body_parts = []

bm = bmesh.new(); box(bm, (0, 0, 0.30), (0.86, 0.66, 0.40))
body_parts.append(finish(bm, "core", M["inner"]))

for sy in SX:                                   # teal posts
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * 0.45, sy * 0.35, 0.33), (0.10, 0.10, 0.50))
        body_parts.append(finish(bm, "post", M["teal"], 0.018, 3))
for zc in (0.125, 0.535):                       # bottom and top rails
    for sy in SX:
        bm = bmesh.new(); box(bm, (0, sy * 0.35, zc), (0.82, 0.10, 0.09))
        body_parts.append(finish(bm, "rail", M["teal"], 0.016, 3))
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * 0.45, 0, zc), (0.10, 0.62, 0.09))
        body_parts.append(finish(bm, "rail", M["teal"], 0.016, 3))
for i, zc in enumerate((0.22, 0.33, 0.44)):     # three planks per wall
    for sy in SX:
        bm = bmesh.new(); box(bm, (0, sy * 0.345, zc), (0.80, 0.06, 0.10))
        body_parts.append(finish(bm, "plank", WOODS[(i + (sy > 0)) % 3], 0.014, 3))
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * 0.445, 0, zc), (0.06, 0.60, 0.10))
        body_parts.append(finish(bm, "plank", WOODS[(i + 1 + (sx > 0)) % 3], 0.014, 3))


def corner_cap(zc, h, sx, sy, out):
    """Gold corner bracket with two rivets, appended to `out` objects."""
    bm = bmesh.new(); box(bm, (sx * 0.46, sy * 0.365, zc), (0.13, 0.13, h))
    out.append(finish(bm, "bracket", M["gold"], 0.036, 4))
    bm = bmesh.new()
    sphere(bm, (sx * 0.46, sy * 0.43, zc), (0.017, 0.012, 0.017), 12, 8)
    sphere(bm, (sx * 0.527, sy * 0.365, zc), (0.012, 0.017, 0.017), 12, 8)
    out.append(finish(bm, "rivet", M["gold"]))


for sx in SX:
    for sy in SX:
        corner_cap(0.49, 0.13, sx, sy, body_parts)
        corner_cap(0.145, 0.13, sx, sy, body_parts)

for sx in SX:                                   # paws
    for sy in SX:
        bm = bmesh.new()
        px, py = sx * 0.395, sy * 0.28
        sphere(bm, (px, py, 0.05), (0.11, 0.10, 0.08), 20, 12)
        for dx in (-0.05, 0.0, 0.05):
            sphere(bm, (px + dx, py - 0.085 + (0.012 if dx == 0 else 0), 0.038), (0.034, 0.034, 0.032), 12, 8)
        body_parts.append(finish(bm, "paw", M["paw"]))

body = join(body_parts, "Body")

# ---------------------------------------------------------------- lid
lid_parts = []
bm = bmesh.new(); arch_piece(bm, 0, math.pi, 0.80, 0.93, -0.43, 0.43, 28)
lid_parts.append(finish(bm, "liner", M["inner"]))
gap = 0.07
for k in range(6):                              # curved planks
    bm = bmesh.new()
    arch_piece(bm, k * math.pi / 6 + gap / 2, (k + 1) * math.pi / 6 - gap / 2, 0.88, 1.0, -0.435, 0.435, 6)
    lid_parts.append(finish(bm, "lid_plank", WOODS[k % 3], 0.008, 2))
for sx in SX:
    bm = bmesh.new(); half_ellipse_slab(bm, sx * 0.425 - 0.01, 0.02, 0.9)   # wooden end disc behind the band
    lid_parts.append(finish(bm, "lid_end", M["wood_b"]))
    bm = bmesh.new()
    x0, x1 = (0.425, 0.515) if sx > 0 else (-0.515, -0.425)
    arch_piece(bm, 0, math.pi, 0.86, 1.07, x0, x1, 28)                      # the fat cream arch bands
    lid_parts.append(finish(bm, "arch_band", M["cream"], 0.016, 3))
for sy in SX:                                   # cream skirt around the lid
    bm = bmesh.new(); box(bm, (0, sy * 0.385, 0.615), (1.04, 0.07, 0.07))
    lid_parts.append(finish(bm, "skirt", M["cream"], 0.014, 3))
for sx in SX:
    bm = bmesh.new(); box(bm, (sx * 0.485, 0, 0.615), (0.07, 0.70, 0.07))
    lid_parts.append(finish(bm, "skirt", M["cream"], 0.014, 3))
for sx in SX:
    for sy in SX:
        corner_cap(0.62, 0.12, sx, sy, lid_parts)
for sx in (-0.25, 0.25):                        # hinge barrels (inferred, back not shown)
    bm = bmesh.new(); box(bm, (sx, 0.44, 0.60), (0.14, 0.05, 0.07))
    lid_parts.append(finish(bm, "hinge", M["gold"], 0.02, 3))

# gold latch plate on the lid front, following the arch, and the hook ring under it
zc = 0.748
alpha = math.asin((zc - LID_Z0) / LID_B)
cy = -LID_A * math.cos(alpha)
n = Vector((0, -math.cos(alpha), math.sin(alpha)))
plate_c = Vector((0, cy, zc)) + n * 0.014
bm = bmesh.new(); box(bm, (0, 0, 0), (0.21, 0.028, 0.17))
for v in bm.verts:
    v.co = Matrix.Translation(plate_c) @ Matrix.Rotation(-alpha, 4, "X") @ v.co
lid_parts.append(finish(bm, "latch", M["gold"], 0.012, 3))
bm = bmesh.new()
for sx in SX:
    sphere(bm, plate_c + Vector((sx * 0.065, 0, 0.045)) + n * 0.015, (0.016, 0.016, 0.016), 12, 8)
lid_parts.append(finish(bm, "latch_rivet", M["gold"]))
HOOK = Vector((0, -0.442, 0.668))
bm = bmesh.new(); torus(bm, 0.03, 0.009, Matrix.Translation(HOOK) @ Matrix.Rotation(math.pi / 2, 4, "Y"), 28, 10)
lid_parts.append(finish(bm, "hook", M["gold"]))

lid = join(lid_parts, "Lid")
set_origin(lid, HINGE)

# ears (cream horns)
ears = []
for name, sx in (("Ear_L", -1), ("Ear_R", 1)):
    bm = bmesh.new(); cone(bm, (0, 0, 0), (0, 0, 0), 0.072, 0.010, 0.125, bend=0.03, seg=24)
    ob = finish(bm, name, M["cream"])
    ob.location = (sx * 0.28, 0.02, 1.03)
    ob.rotation_euler = (0, sx * 0.17, 0)
    ears.append(ob)

# ---------------------------------------------------------------- padlock: the cat head
HEAD = Vector((0, -0.47, 0.42))
gold_bits, dark_bits = [], []
bm = bmesh.new(); sphere(bm, HEAD, (0.145, 0.060, 0.108), 32, 18)
gold_bits.append(finish(bm, "cat_head", M["gold"]))
bm = bmesh.new()
for sx in SX:                                   # ears
    cone(bm, HEAD + Vector((sx * 0.085, 0.0, 0.075)), (-0.05, sx * 0.30, 0), 0.036, 0.006, 0.07, seg=16)
for sx in SX:                                   # spiky cheek fur
    for d in (0.55, 0.0, -0.55):
        cone(bm, HEAD + Vector((sx * 0.118, -0.002, -0.005 + d * 0.05)), (0, sx * (math.pi / 2 - d * 0.6), 0),
             0.020, 0.004, 0.05, seg=12)
gold_bits.append(finish(bm, "cat_fur", M["gold"]))
# a normal padlock shackle: an upside-down U, long left leg and short right leg sunk into the head
SY, SR, SC = -0.455, 0.06, 0.58
pts = [(-SR, SY, 0.30), (-SR, SY, SC)]
pts += [(SR * math.cos(math.radians(a)), SY, SC + SR * math.sin(math.radians(a))) for a in range(170, 9, -20)]
pts += [(SR, SY, SC), (SR, SY, 0.40)]
shackle = tube("Lock_Shackle", pts, 0.0125, M["gold"])
ey = HEAD.y - 0.0585
for sx in SX:                                   # closed happy eyes
    pts = [(sx * 0.052 + 0.024 * math.cos(math.radians(a)), ey, 0.432 + 0.020 * math.sin(math.radians(a)))
           for a in range(20, 161, 20)]
    dark_bits.append(tube("eye", pts, 0.0048, M["face"]))
for cxm in (-0.0145, 0.0145):                   # smiling mouth, two little arcs
    pts = [(cxm + 0.0145 * math.cos(math.radians(a)), ey + 0.001, 0.392 + 0.011 * math.sin(math.radians(a)))
           for a in range(190, 351, 20)]
    dark_bits.append(tube("mouth", pts, 0.0038, M["face"]))
bm = bmesh.new(); sphere(bm, (0, ey, 0.402), (0.017, 0.009, 0.011), 12, 8)
dark_bits.append(finish(bm, "nose", M["face"]))
lock = join(gold_bits + dark_bits, "Lock")
set_origin(lock, HOOK)
SHACKLE_P = Vector((-0.06, -0.455, 0.40))   # the shackle swings open about its left leg
set_origin(shackle, SHACKLE_P)

# ---------------------------------------------------------------- glow, light shaft and sparks
GLOW_P = Vector((0, 0, 0.518))
bm = bmesh.new()
r = bmesh.ops.create_circle(bm, cap_ends=True, segments=40, radius=1.0)
for v in r["verts"]:
    v.co = Vector((v.co.x * 0.38, v.co.y * 0.28, 0))
glow = finish(bm, "Glow_Disc", M["glow"])
glow.location = GLOW_P

bm = bmesh.new()
cone(bm, (0, 0, 0), (0, 0, 0), 0.28, 0.42, 0.7, seg=40, caps=False)
for v in bm.verts:
    v.co.x *= 1.25
shaft = finish(bm, "Glow_Shaft", M["shaft"])
shaft.location = GLOW_P + Vector((0, 0, 0.004))

sparks = []
SPARK = [(-0.22, -0.05, 0.55), (0.18, 0.1, 0.55), (-0.08, 0.15, 0.55), (0.25, -0.12, 0.55), (-0.3, 0.1, 0.55), (0.04, -0.18, 0.55)]
for i, p in enumerate(SPARK, 1):
    bm = bmesh.new()
    r = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.032)
    for v in r["verts"]:
        v.co.z *= 1.7
    s = finish(bm, f"Spark_{i}", M["glow"])
    s.location = p
    sparks.append(s)

# ---------------------------------------------------------------- hierarchy
root = bpy.data.objects.new("Chest_Root", None)
root.empty_display_type = "PLAIN_AXES"
root.empty_display_size = 0.2
COLL.objects.link(root)
bpy.context.view_layer.update()
for ob in [body, lid, lock, glow, shaft] + sparks:
    parent(ob, root)
for ob in ears:
    parent(ob, lid)
parent(shackle, lock)
for ob in [body, lid, lock, shackle, glow, shaft] + ears + sparks:
    for p in ob.data.polygons:
        p.use_smooth = True

# ---------------------------------------------------------------- animation
def fcurves_of(act):
    try:
        return list(act.fcurves)
    except AttributeError:
        out = []
        for ly in act.layers:
            for st in ly.strips:
                for cb in st.channelbags:
                    out += list(cb.fcurves)
        return out


def write_clip(clip, ob, chans, start):
    ad = ob.animation_data_create()
    act = bpy.data.actions.new(f"{clip}|{ob.name}")
    ad.action = act
    for (path, idx), keys in chans.items():
        for f, v in keys:
            getattr(ob, path)[idx] = v
            ob.keyframe_insert(data_path=path, index=idx, frame=f)
    ad.action = None
    if not ad.nla_tracks:      # Idle sits below Open, so in the saved .blend Open wins where both exist
        for nm in ("OpenIdle", "Idle", "Open"):
            ad.nla_tracks.new().name = nm
    tr = next(t for t in ad.nla_tracks if t.name == clip)
    st = tr.strips.new(f"{clip}|{ob.name}", start, act)
    st.extrapolation = "NOTHING"   # clips must not hold into each other
    return act


def rest(ob, loc, rot, scl):
    ob.location, ob.rotation_euler, ob.scale = loc, rot, scl


def deg(keys):
    return [(f, math.radians(v)) for f, v in keys]


def uni(keys):
    return {("scale", i): keys for i in range(3)}


# ---- Open: 1..96  (shake 12-41, pop 41, burst 47-54, settle to 80)
OPEN = 1
root_chans = {
    ("rotation_euler", 2): [(1, 0), (12, 0), (14, -.05), (17, .06), (20, -.07), (23, .08), (26, -.09), (29, .10),
                            (32, -.10), (35, .08), (38, -.04), (41, 0), (96, 0)],
    ("scale", 0): [(1, 1), (12, 1), (30, 1), (40, 1.07), (45, 1.07), (48, .94), (53, 1.03), (58, .99), (64, 1), (96, 1)],
    ("scale", 1): [(1, 1), (12, 1), (30, 1), (40, 1.07), (45, 1.07), (48, .94), (53, 1.03), (58, .99), (64, 1), (96, 1)],
    ("scale", 2): [(1, 1), (12, 1), (30, 1), (40, .88), (45, .88), (48, 1.12), (53, .97), (58, 1.01), (64, 1), (96, 1)],
    ("location", 2): [(1, 0), (45, 0), (50, .07), (56, 0), (96, 0)],
}
lid_keys = deg([(1, 0), (14, 0), (16, -1.5), (20, 0), (24, -2.5), (28, 0), (32, -3.5), (36, 0), (40, -5), (44, -3),
                (47, -40), (50, -105), (54, -128), (60, -110), (66, -117), (72, -113), (80, -112), (96, -112)])
ear_keys = [(1, 0), (14, 0), (18, .12), (22, -.12), (26, .15), (30, -.15), (34, .18), (38, -.18), (42, 0),
            (50, -.5), (54, .35), (58, -.25), (62, .15), (66, -.08), (72, .04), (80, 0), (96, 0)]
rest(root, (0, 0, 0), (0, 0, 0), (1, 1, 1))
write_clip("Open", root, root_chans, OPEN)
lid_act = write_clip("Open", lid, {("rotation_euler", 0): lid_keys}, OPEN)
lid_fc = next(fc for fc in fcurves_of(lid_act) if fc.data_path == "rotation_euler" and fc.array_index == 0)
for ob, shift in zip(ears, (0, 2)):
    base = ob.rotation_euler[1]
    write_clip("Open", ob, {("rotation_euler", 0): [(f + (shift if 1 < f < 96 else 0), v) for f, v in ear_keys]}, OPEN)
    ob.rotation_euler[0] = 0

# the lock pops off its hook, drops in front of the chest and lands face up (it is a child of the root, not the lid)
H = HOOK
lock_loc = {
    ("location", 0): [(1, H.x), (96, H.x)],
    ("location", 1): [(1, H.y), (47, H.y), (53, -.56), (59, -.50), (62, -.50), (65, -.50), (96, -.50)],
    ("location", 2): [(1, H.z), (47, H.z), (53, .42), (59, .06), (62, .15), (65, .06), (96, .06)],
}
shake = [(f, 0.07 * math.sin(f * 0.9) * (f - 14) / 26.0) for f in range(14, 41, 2)]
lock_loc[("rotation_euler", 0)] = [(1, 0), (14, 0)] + shake + [(41, 0), (47, 0), (53, -.8), (59, -math.pi / 2),
                                                               (62, -1.50), (65, -math.pi / 2), (96, -math.pi / 2)]
write_clip("Open", lock, lock_loc, OPEN)
# the shackle lifts out of the body and swings open before the lock lets go
write_clip("Open", shackle, {
    ("location", 2): [(1, SHACKLE_P.z), (38, SHACKLE_P.z), (43, SHACKLE_P.z + .12), (96, SHACKLE_P.z + .12)],
    ("rotation_euler", 2): [(1, 0), (43, 0), (49, -3.2), (52, -2.95), (55, -3.05), (96, -3.05)],
}, OPEN)

write_clip("Open", glow, uni([(1, .001), (48, .001), (56, 1.1), (62, 1.0), (76, 1.08), (88, .96), (96, 1.0)]), OPEN)
write_clip("Open", shaft, {("scale", 0): [(1, .001), (50, .001), (60, 1), (96, 1)],
                           ("scale", 1): [(1, .001), (50, .001), (60, 1), (96, 1)],
                           ("scale", 2): [(1, .001), (50, .001), (64, 1), (80, .9), (96, 1)]}, OPEN)
for i, sp in enumerate(sparks):
    t0 = 50 + 3 * i
    b = SPARK[i]
    write_clip("Open", sp, {
        ("scale", 0): [(1, .001), (t0, .001), (t0 + 5, 1), (t0 + 30, .001), (96, .001)],
        ("scale", 1): [(1, .001), (t0, .001), (t0 + 5, 1), (t0 + 30, .001), (96, .001)],
        ("scale", 2): [(1, .001), (t0, .001), (t0 + 5, 1), (t0 + 30, .001), (96, .001)],
        ("location", 2): [(1, b[2]), (t0, b[2]), (t0 + 30, b[2] + .55 + .05 * i), (96, b[2] + .55 + .05 * i)],
        ("location", 0): [(1, b[0]), (t0, b[0]), (t0 + 30, b[0] * 1.5), (96, b[0] * 1.5)],
    }, OPEN)

# ---- Idle: loop, 60 frames. It starts at frame 1 like Open (glTF times are frame/fps), so the
# Open sits above Idle in the saved .blend; mute the Open track to preview Idle.
I0 = 101
def ihold(v):
    return [(I0, v), (I0 + 60, v)]


write_clip("Idle", root, {("location", 2): [(I0, 0), (I0 + 30, .008), (I0 + 60, 0)],
                          ("scale", 2): [(I0, 1), (I0 + 30, 1.015), (I0 + 60, 1)],
                          ("scale", 0): [(I0, 1), (I0 + 30, .992), (I0 + 60, 1)],
                          ("scale", 1): [(I0, 1), (I0 + 30, .992), (I0 + 60, 1)],
                          ("rotation_euler", 2): ihold(0.0)}, I0)
for ob, sh in zip(ears, (0, 6)):
    write_clip("Idle", ob, {("rotation_euler", 0): [(I0, 0), (I0 + 18 + sh, .09), (I0 + 30 + sh, -.07),
                                                    (I0 + 42 + sh, 0), (I0 + 60, 0)]}, I0)
# everything else sits in the closed rest pose, so Idle never depends on what played before it
write_clip("Idle", lock, {("rotation_euler", 0): [(I0, 0), (I0 + 15, .05), (I0 + 30, 0), (I0 + 45, -.05), (I0 + 60, 0)],
                          ("location", 0): ihold(HOOK.x), ("location", 1): ihold(HOOK.y), ("location", 2): ihold(HOOK.z)}, I0)
write_clip("Idle", lid, {("rotation_euler", 0): ihold(0.0)}, I0)
write_clip("Idle", shackle, {("location", 2): ihold(SHACKLE_P.z), ("rotation_euler", 2): ihold(0.0)}, I0)
write_clip("Idle", glow, uni(ihold(.001)), I0)
write_clip("Idle", shaft, uni(ihold(.001)), I0)
for sp, b in zip(sparks, SPARK):
    write_clip("Idle", sp, {**uni(ihold(.001)), ("location", 0): ihold(b[0]), ("location", 2): ihold(b[2])}, I0)

# ---- OpenIdle: loops while the chest stays open (90 frames, frame 91 == frame 1). Starts from the pose Open ends on.
OL = 90
OPEN_LID = math.radians(-112)


def wv(f):
    return 2 * math.pi * (f - 1) / OL


OFF = 200   # OpenIdle lives at frames 201..291 so no clip overlaps another on the timeline


def samp(fn, step=9):
    return [(f + OFF, fn(f)) for f in range(1, 92, step)]


def hold(v):
    # a hair of movement in the middle: the glTF exporter drops channels that never change, and then the
    # held pose (lock on the ground, shackle open) would fall back to the closed rest pose
    return [(1 + OFF, v), (46 + OFF, v + 1e-3), (91 + OFF, v)]


write_clip("OpenIdle", root, {
    ("location", 2): samp(lambda f: .010 * (1 - math.cos(wv(f))) / 2),
    ("scale", 2): samp(lambda f: 1 + .012 * (1 - math.cos(wv(f))) / 2),
    ("scale", 0): samp(lambda f: 1 - .006 * (1 - math.cos(wv(f))) / 2),
    ("scale", 1): samp(lambda f: 1 - .006 * (1 - math.cos(wv(f))) / 2),
    ("rotation_euler", 2): hold(0.0),
}, 1 + OFF)
write_clip("OpenIdle", lid, {("rotation_euler", 0): samp(lambda f: OPEN_LID + math.radians(2.5) * math.sin(wv(f)))}, 1 + OFF)
for ob, ph in zip(ears, (0.0, 1.6)):
    write_clip("OpenIdle", ob, {("rotation_euler", 0): samp(lambda f, ph=ph: .12 * math.sin(2 * wv(f) + ph), 6)}, 1 + OFF)
write_clip("OpenIdle", lock, {("location", 0): hold(H.x), ("location", 1): hold(-.50), ("location", 2): hold(.06),
                              ("rotation_euler", 0): hold(-math.pi / 2)}, 1 + OFF)
write_clip("OpenIdle", shackle, {("location", 2): hold(SHACKLE_P.z + .12), ("rotation_euler", 2): hold(-3.05)}, 1 + OFF)
write_clip("OpenIdle", glow, uni(samp(lambda f: 1 + .09 * math.sin(2 * wv(f)), 6)), 1 + OFF)
write_clip("OpenIdle", shaft, {
    ("scale", 0): samp(lambda f: 1 + .05 * math.sin(2 * wv(f) + 1), 6),
    ("scale", 1): samp(lambda f: 1 + .05 * math.sin(2 * wv(f) + 1), 6),
    ("scale", 2): samp(lambda f: 1 + .07 * math.sin(wv(f) + 2), 6),
}, 1 + OFF)
for i, sp in enumerate(sparks):                 # sparks keep rising and fading, two rounds per loop, staggered
    b = SPARK[i]
    ph = i * 7.5

    def u_of(f, ph=ph):
        return ((f - 1 - ph) % 45) / 45.0

    def sc(f, u_of=u_of):
        return max(.001, math.sin(math.pi * u_of(f)) ** 1.5)
    keys = range(1, 92)
    write_clip("OpenIdle", sp, {
        ("scale", 0): [(f + OFF, sc(f)) for f in keys], ("scale", 1): [(f + OFF, sc(f)) for f in keys],
        ("scale", 2): [(f + OFF, sc(f)) for f in keys],
        ("location", 2): [(f + OFF, b[2] + (.50 + .06 * (i % 3)) * u_of(f)) for f in keys],
        ("location", 0): [(f + OFF, b[0] * (1 + .5 * u_of(f)) + .03 * math.sin(wv(f) * 2 + i)) for f in keys],
    }, 1 + OFF)

# restore the rest pose
rest(root, (0, 0, 0), (0, 0, 0), (1, 1, 1))
lid.rotation_euler = (0, 0, 0)
lock.rotation_euler = (0, 0, 0)
lock.location = HOOK
shackle.location = SHACKLE_P
shackle.rotation_euler = (0, 0, 0)
glow.scale = shaft.scale = (1, 1, 1)
for sp, b in zip(sparks, SPARK):
    sp.location = b
    sp.scale = (1, 1, 1)

scene.frame_start, scene.frame_end = 1, 291
scene.frame_set(1)
for f, nm in ((12, "shake"), (41, "pop"), (47, "burst"), (80, "settled"), (101, "Idle"), (201, "OpenIdle")):
    scene.timeline_markers.new(nm, frame=f)

# ---------------------------------------------------------------- review rig (not exported)
REV = bpy.data.collections.new("Review")
scene.collection.children.link(REV)
az, el, dist = math.radians(36), math.radians(17), 4.6
tgt = Vector((0, 0, 0.55))
cam_d = bpy.data.cameras.new("RefCam")
cam_d.lens = 70
cam = bpy.data.objects.new("RefCam", cam_d)
cam.location = tgt + Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el))) * dist
REV.objects.link(cam)
cam.rotation_euler = (tgt - cam.location).to_track_quat("-Z", "Y").to_euler()
scene.camera = cam
scene.render.resolution_x = scene.render.resolution_y = 768
for nm, rot, en in (("Key", (math.radians(48), 0, math.radians(30)), 2.6), ("Fill", (math.radians(60), 0, math.radians(-120)), 1.2)):
    ld = bpy.data.lights.new(nm, "SUN")
    ld.energy = en
    lo = bpy.data.objects.new(nm, ld)
    lo.rotation_euler = rot
    REV.objects.link(lo)
w = scene.world or bpy.data.worlds.new("World")
scene.world = w
w.use_nodes = True
bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
bg.inputs["Color"].default_value = (1, 1, 1, 1)
bg.inputs["Strength"].default_value = 0.9
try:
    scene.view_settings.view_transform = "Standard"
except Exception:
    pass

# ---------------------------------------------------------------- save and export
os.makedirs(os.path.dirname(GLB), exist_ok=True)
bpy.ops.wm.save_as_mainfile(filepath=BLEND)
bpy.ops.object.select_all(action="DESELECT")
for ob in COLL.objects:
    ob.select_set(True)
scene.frame_set(1)
bpy.context.view_layer.update()
# rest pose of every node as glTF wants it (Y up); the exporter leaves the live scene sampled past the clips
CONV = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0))).to_4x4()
REST = {}
for ob in COLL.objects:
    lm = (ob.parent.matrix_world.inverted() if ob.parent else Matrix.Identity(4)) @ ob.matrix_world
    t, q, sc_ = (CONV @ lm @ CONV.inverted()).decompose()
    REST[ob.name] = ([t.x, t.y, t.z], [q.x, q.y, q.z, q.w], [sc_.x, sc_.y, sc_.z])
bpy.ops.wm.save_as_mainfile(filepath=BLEND)   # saved before exporting: the exporter leaves the live scene disturbed
bpy.ops.export_scene.gltf(filepath=GLB, export_format="GLB", use_selection=True, export_animations=True,
                          export_animation_mode="NLA_TRACKS", export_cameras=False, export_lights=False,
                          export_yup=True, export_apply=False)

import struct
raw = open(GLB, "rb").read()
jl = struct.unpack("<I", raw[12:16])[0]
gj = json.loads(raw[20:20 + jl])
for n in gj["nodes"]:
    if n["name"] in REST:
        t, q, sc_ = REST[n["name"]]
        for k in ("translation", "rotation", "scale"):
            n.pop(k, None)
        if any(abs(v) > 1e-6 for v in t):
            n["translation"] = [round(v, 6) for v in t]
        if abs(q[3]) < 1 - 1e-6:
            n["rotation"] = [round(v, 6) for v in q]
        if any(abs(v - 1) > 1e-6 for v in sc_):
            n["scale"] = [round(v, 6) for v in sc_]
# glTF clip times are frame / fps; shift every clip so it starts at t = 0
bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
bin_ = bytearray(raw[28 + jl:28 + jl + bl])
import array
done = set()
for an in gj["animations"]:
    ins = sorted({sm["input"] for sm in an["samplers"]})
    t0 = min(gj["accessors"][a]["min"][0] for a in ins)
    for a in ins:
        if a in done:
            continue
        done.add(a)
        ac = gj["accessors"][a]
        bv = gj["bufferViews"][ac["bufferView"]]
        off = bv.get("byteOffset", 0) + ac.get("byteOffset", 0)
        arr = array.array("f")
        arr.frombytes(bytes(bin_[off:off + ac["count"] * 4]))
        arr = array.array("f", [v - t0 for v in arr])
        bin_[off:off + ac["count"] * 4] = arr.tobytes()
        ac["min"], ac["max"] = [min(arr)], [max(arr)]
rest_chunks = raw[20 + jl:28 + jl] + bytes(bin_) + raw[28 + jl + bl:]
jb = json.dumps(gj, separators=(",", ":")).encode()
jb += b" " * (-len(jb) % 4)
out = struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(jb) + len(rest_chunks)) + struct.pack("<I4s", len(jb), b"JSON") + jb + rest_chunks
open(GLB, "wb").write(out)
tris = sum(len(o.data.polygons) for o in COLL.objects if o.type == "MESH")
print("built", len(COLL.objects), "objects; faces", tris, "->", GLB)
