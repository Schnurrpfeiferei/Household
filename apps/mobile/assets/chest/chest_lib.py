"""Shared pieces of the chest builds (cloth and utility chest; the creature chest has its own copy).

A chest script does:  exec(compile(open(".../chest_lib.py").read(), "chest_lib.py", "exec"), globals())
then model its parts, then calls `animate_common(...)`, its own latch clips and `finish_chest(...)`.
Units are metres, Z up, the chest faces -Y, origin at the ground centre. Every chest exports the same node names
(Chest_Root, Body, Lid, Glow_Disc, Glow_Shaft, Spark_1..6) and the same three clips (Open, Idle, OpenIdle),
so one piece of app code plays them all.
"""
import bpy, bmesh, math, json, os, struct, array
from mathutils import Vector, Matrix, Euler

FPS = 30
OPEN, I0, OFF = 1, 101, 200      # clip starts on the timeline: Open 1..96, Idle 101..161, OpenIdle 201..291
SX = (-1, 1)


# ---------------------------------------------------------------- generic helpers
def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(((v + 0.055) / 1.055) ** 2.4 if v > 0.04045 else v / 12.92 for v in c)


def begin(name):
    """Empty scene with one collection for the chest."""
    global SCENE, COLL
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.materials, bpy.data.actions, bpy.data.curves, bpy.data.cameras, bpy.data.lights):
        for d in list(coll):
            coll.remove(d)
    for c in list(bpy.data.collections):
        bpy.data.collections.remove(c)
    SCENE = bpy.context.scene
    SCENE.name = name
    SCENE.unit_settings.system = "METRIC"
    SCENE.render.fps = FPS
    COLL = bpy.data.collections.new("Chest")
    SCENE.collection.children.link(COLL)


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
    """bmesh -> object: optional bevel of the hard edges, smooth faces, sharp edges past an angle."""
    if bevel > 0:
        hard = [e for e in bm.edges if len(e.link_faces) != 2 or e.calc_face_angle(0.0) > math.radians(35)]
        bmesh.ops.bevel(bm, geom=hard, offset=bevel, offset_type="OFFSET", segments=seg, profile=0.5,
                        affect="EDGES", clamp_overlap=True)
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


def cyl(bm, c, r, h, axis="Z", seg=28):
    """Cylinder centred at c, radius r, length h along an axis."""
    res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=seg, radius1=r, radius2=r, depth=h)
    rot = {"Z": Matrix.Identity(3), "X": Matrix.Rotation(math.pi / 2, 3, "Y"), "Y": Matrix.Rotation(math.pi / 2, 3, "X")}[axis]
    for v in res["verts"]:
        v.co = Vector(c) + rot @ v.co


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


# ---------------------------------------------------------------- fabric: quilted panels
def quilt_value(u, v, cell):
    """0 on the stitched diamond seams, 1 in the middle of a puffed diamond."""
    a = math.sin(math.pi * (u + v) / cell)
    b = math.sin(math.pi * (u - v) / cell)
    return min(1.0, abs(a * b) ** 0.4 * 1.1)


def quilt_panel(bm, origin, du, dv, normal, nu, nv, cell, puff, fade=0.05):
    """A flat puffed panel: origin + u*du + v*dv, bulging along `normal`; flattens toward the edges."""
    du, dv, normal = Vector(du), Vector(dv), Vector(normal).normalized()
    grid = []
    for i in range(nu + 1):
        row = []
        for j in range(nv + 1):
            u, v = i / nu, j / nv
            x, y = u * du.length, v * dv.length
            e = min(1.0, min(x, du.length - x, y, dv.length - y) / fade)
            d = puff * quilt_value(x, y, cell) * e
            row.append(bm.verts.new(Vector(origin) + du * u + dv * v + normal * d))
        grid.append(row)
    for i in range(nu):
        for j in range(nv):
            bm.faces.new((grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]))


def quilt_barrel(bm, ell_fn, x0, x1, nth, nx, cell, puff, th0=0.0, th1=math.pi, fade=0.05):
    """Puffed quilting wrapped around a lid arch: ell_fn(theta) -> (y, z, outward_y, outward_z)."""
    grid = []
    width = x1 - x0
    for i in range(nth + 1):
        t = th0 + (th1 - th0) * i / nth
        y, z, ny, nz = ell_fn(t)
        # arc length along the barrel for a square quilt cell
        arc = (th1 - th0) * i / nth
        row = []
        for j in range(nx + 1):
            x = x0 + width * j / nx
            s_arc = arc * 0.40
            e = min(1.0, min(j * width / nx, width - j * width / nx, min(arc, (th1 - th0) - arc) * 0.4) / fade)
            d = puff * quilt_value(s_arc, x - x0, cell) * e
            row.append(bm.verts.new((x, y + ny * d, z + nz * d)))
        grid.append(row)
    for i in range(nth):
        for j in range(nx):
            bm.faces.new((grid[i][j], grid[i + 1][j], grid[i + 1][j + 1], grid[i][j + 1]))


# ---------------------------------------------------------------- lid arch helpers (chest sets LID_A, LID_B, LID_Z0)
LID_A = LID_B = 0.4
LID_Z0 = 0.65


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


# ---------------------------------------------------------------- glow, shaft, sparks
SPARK = [(-0.22, -0.05, 0.55), (0.18, 0.1, 0.55), (-0.08, 0.15, 0.55), (0.25, -0.12, 0.55), (-0.3, 0.1, 0.55), (0.04, -0.18, 0.55)]


def make_glow(mats, pit_z, rx, ry, shaft_r1, shaft_r2, shaft_h):
    """Glow disc in the open chest, a see-through light shaft and six sparks (positions rebased to the pit)."""
    global GLOW_P, SPARK
    GLOW_P = Vector((0, 0, pit_z))
    bm = bmesh.new()
    r = bmesh.ops.create_circle(bm, cap_ends=True, segments=40, radius=1.0)
    for v in r["verts"]:
        v.co = Vector((v.co.x * rx, v.co.y * ry, 0))
    glow = finish(bm, "Glow_Disc", mats["glow"])
    glow.location = GLOW_P
    bm = bmesh.new()
    cone(bm, (0, 0, 0), (0, 0, 0), shaft_r1, shaft_r2, shaft_h, seg=40, caps=False)
    for v in bm.verts:
        v.co.x *= rx / ry
    shaft = finish(bm, "Glow_Shaft", mats["shaft"])
    shaft.location = GLOW_P + Vector((0, 0, 0.004))
    SPARK = [(x * rx / 0.38, y * ry / 0.28 if abs(y) < 0.2 else y, pit_z + 0.03) for x, y, _ in SPARK]
    sparks = []
    for i, p in enumerate(SPARK, 1):
        bm = bmesh.new()
        r = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=0.032)
        for v in r["verts"]:
            v.co.z *= 1.7
        s = finish(bm, f"Spark_{i}", mats["glow"])
        s.location = p
        sparks.append(s)
    return glow, shaft, sparks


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
    if not ad.nla_tracks:      # OpenIdle and Idle sit below Open, so in the saved .blend Open wins where they overlap
        for nm in ("OpenIdle", "Idle", "Open"):
            ad.nla_tracks.new().name = nm
    tr = next(t for t in ad.nla_tracks if t.name == clip)
    st = tr.strips.new(f"{clip}|{ob.name}", start, act)
    st.extrapolation = "NOTHING"
    return act


def deg(keys):
    return [(f, math.radians(v)) for f, v in keys]


def uni(keys):
    return {("scale", i): keys for i in range(3)}


def ihold(v):
    return [(I0, v), (I0 + 60, v)]


def hold(v):
    # a hair of movement in the middle: the glTF exporter drops channels that never change, and then the held
    # pose (latch open, lock on the ground) would fall back to the closed rest pose
    return [(1 + OFF, v), (46 + OFF, v + 1e-3), (91 + OFF, v)]


def wv(f):
    return 2 * math.pi * (f - 1) / 90


def samp(fn, step=9):
    return [(f + OFF, fn(f)) for f in range(1, 92, step)]


def animate_common(root, lid, glow, shaft, sparks, open_deg=112, ears=()):
    """Open / Idle / OpenIdle for the parts every chest has. The chest script adds its lock or latch clips itself."""
    k = open_deg / 112.0
    root_chans = {
        ("rotation_euler", 2): [(1, 0), (12, 0), (14, -.05), (17, .06), (20, -.07), (23, .08), (26, -.09), (29, .10),
                                (32, -.10), (35, .08), (38, -.04), (41, 0), (96, 0)],
        ("scale", 0): [(1, 1), (12, 1), (30, 1), (40, 1.07), (45, 1.07), (48, .94), (53, 1.03), (58, .99), (64, 1), (96, 1)],
        ("scale", 1): [(1, 1), (12, 1), (30, 1), (40, 1.07), (45, 1.07), (48, .94), (53, 1.03), (58, .99), (64, 1), (96, 1)],
        ("scale", 2): [(1, 1), (12, 1), (30, 1), (40, .88), (45, .88), (48, 1.12), (53, .97), (58, 1.01), (64, 1), (96, 1)],
        ("location", 2): [(1, 0), (45, 0), (50, .07), (56, 0), (96, 0)],
    }
    lid_keys = deg([(f, v * k) for f, v in [(1, 0), (14, 0), (16, -1.5), (20, 0), (24, -2.5), (28, 0), (32, -3.5), (36, 0),
                                            (40, -5), (44, -3), (47, -40), (50, -105), (54, -128), (60, -110), (66, -117),
                                            (72, -113), (80, -112), (96, -112)]])
    ear_keys = [(1, 0), (14, 0), (18, .12), (22, -.12), (26, .15), (30, -.15), (34, .18), (38, -.18), (42, 0),
                (50, -.5), (54, .35), (58, -.25), (62, .15), (66, -.08), (72, .04), (80, 0), (96, 0)]
    write_clip("Open", root, root_chans, OPEN)
    write_clip("Open", lid, {("rotation_euler", 0): lid_keys}, OPEN)
    for ob, shift in zip(ears, (0, 2)):
        write_clip("Open", ob, {("rotation_euler", 0): [(f + (shift if 1 < f < 96 else 0), v) for f, v in ear_keys]}, OPEN)
    write_clip("Open", glow, uni([(1, .001), (48, .001), (56, 1.1), (62, 1.0), (76, 1.08), (88, .96), (96, 1.0)]), OPEN)
    write_clip("Open", shaft, {("scale", 0): [(1, .001), (50, .001), (60, 1), (96, 1)],
                               ("scale", 1): [(1, .001), (50, .001), (60, 1), (96, 1)],
                               ("scale", 2): [(1, .001), (50, .001), (64, 1), (80, .9), (96, 1)]}, OPEN)
    for i, sp in enumerate(sparks):
        t0, b = 50 + 3 * i, SPARK[i]
        sc = [(1, .001), (t0, .001), (t0 + 5, 1), (t0 + 30, .001), (96, .001)]
        write_clip("Open", sp, {("scale", 0): sc, ("scale", 1): sc, ("scale", 2): sc,
                                ("location", 2): [(1, b[2]), (t0, b[2]), (t0 + 30, b[2] + .55 + .05 * i), (96, b[2] + .55 + .05 * i)],
                                ("location", 0): [(1, b[0]), (t0, b[0]), (t0 + 30, b[0] * 1.5), (96, b[0] * 1.5)]}, OPEN)

    # Idle: closed chest, 60 frames loop, everything else in its closed rest pose
    write_clip("Idle", root, {("location", 2): [(I0, 0), (I0 + 30, .008), (I0 + 60, 0)],
                              ("scale", 2): [(I0, 1), (I0 + 30, 1.015), (I0 + 60, 1)],
                              ("scale", 0): [(I0, 1), (I0 + 30, .992), (I0 + 60, 1)],
                              ("scale", 1): [(I0, 1), (I0 + 30, .992), (I0 + 60, 1)],
                              ("rotation_euler", 2): ihold(0.0)}, I0)
    write_clip("Idle", lid, {("rotation_euler", 0): ihold(0.0)}, I0)
    for ob, sh in zip(ears, (0, 6)):
        write_clip("Idle", ob, {("rotation_euler", 0): [(I0, 0), (I0 + 18 + sh, .09), (I0 + 30 + sh, -.07),
                                                        (I0 + 42 + sh, 0), (I0 + 60, 0)]}, I0)
    write_clip("Idle", glow, uni(ihold(.001)), I0)
    write_clip("Idle", shaft, uni(ihold(.001)), I0)
    for sp, b in zip(sparks, SPARK):
        write_clip("Idle", sp, {**uni(ihold(.001)), ("location", 0): ihold(b[0]), ("location", 2): ihold(b[2])}, I0)

    # OpenIdle: loops while the chest stays open (frame 91 == frame 1)
    OPEN_LID = math.radians(-open_deg)
    write_clip("OpenIdle", root, {
        ("location", 2): samp(lambda f: .010 * (1 - math.cos(wv(f))) / 2),
        ("scale", 2): samp(lambda f: 1 + .012 * (1 - math.cos(wv(f))) / 2),
        ("scale", 0): samp(lambda f: 1 - .006 * (1 - math.cos(wv(f))) / 2),
        ("scale", 1): samp(lambda f: 1 - .006 * (1 - math.cos(wv(f))) / 2),
        ("rotation_euler", 2): hold(0.0)}, 1 + OFF)
    write_clip("OpenIdle", lid, {("rotation_euler", 0): samp(lambda f: OPEN_LID + math.radians(2.5) * math.sin(wv(f)))}, 1 + OFF)
    for ob, ph in zip(ears, (0.0, 1.6)):
        write_clip("OpenIdle", ob, {("rotation_euler", 0): samp(lambda f, ph=ph: .12 * math.sin(2 * wv(f) + ph), 6)}, 1 + OFF)
    write_clip("OpenIdle", glow, uni(samp(lambda f: 1 + .09 * math.sin(2 * wv(f)), 6)), 1 + OFF)
    write_clip("OpenIdle", shaft, {
        ("scale", 0): samp(lambda f: 1 + .05 * math.sin(2 * wv(f) + 1), 6),
        ("scale", 1): samp(lambda f: 1 + .05 * math.sin(2 * wv(f) + 1), 6),
        ("scale", 2): samp(lambda f: 1 + .07 * math.sin(wv(f) + 2), 6)}, 1 + OFF)
    for i, sp in enumerate(sparks):
        b, ph = SPARK[i], i * 7.5

        def u_of(f, ph=ph):
            return ((f - 1 - ph) % 45) / 45.0

        def sc(f, u_of=u_of):
            return max(.001, math.sin(math.pi * u_of(f)) ** 1.5)
        keys = range(1, 92)
        write_clip("OpenIdle", sp, {
            ("scale", 0): [(f + OFF, sc(f)) for f in keys], ("scale", 1): [(f + OFF, sc(f)) for f in keys],
            ("scale", 2): [(f + OFF, sc(f)) for f in keys],
            ("location", 2): [(f + OFF, b[2] + (.50 + .06 * (i % 3)) * u_of(f)) for f in keys],
            ("location", 0): [(f + OFF, b[0] * (1 + .5 * u_of(f)) + .03 * math.sin(wv(f) * 2 + i)) for f in keys]}, 1 + OFF)


def padlock_clips(lock, shackle, H, P, land_y, land_z, drop_from=47):
    """Open: the shackle lifts and swings open, the lock falls and lands face up. Idle: sways. OpenIdle: lies still."""
    shake = [(f, 0.07 * math.sin(f * 0.9) * (f - 14) / 26.0) for f in range(14, 41, 2)]
    d = drop_from - 47
    write_clip("Open", lock, {
        ("location", 0): [(1, H.x), (96, H.x)],
        ("location", 1): [(1, H.y), (47 + d, H.y), (53 + d, land_y - .06), (59 + d, land_y), (62 + d, land_y), (65 + d, land_y), (96, land_y)],
        ("location", 2): [(1, H.z), (47 + d, H.z), (53 + d, land_z + .36), (59 + d, land_z), (62 + d, land_z + .09), (65 + d, land_z), (96, land_z)],
        ("rotation_euler", 0): [(1, 0), (14, 0)] + shake + [(41, 0), (47 + d, 0), (53 + d, -.8), (59 + d, -math.pi / 2),
                                                           (62 + d, -1.50), (65 + d, -math.pi / 2), (96, -math.pi / 2)]}, OPEN)
    write_clip("Open", shackle, {
        ("location", 2): [(1, P.z), (38, P.z), (43, P.z + .12), (96, P.z + .12)],
        ("rotation_euler", 2): [(1, 0), (43, 0), (49, -3.2), (52, -2.95), (55, -3.05), (96, -3.05)]}, OPEN)
    write_clip("Idle", lock, {("rotation_euler", 0): [(I0, 0), (I0 + 15, .05), (I0 + 30, 0), (I0 + 45, -.05), (I0 + 60, 0)],
                              ("location", 0): ihold(H.x), ("location", 1): ihold(H.y), ("location", 2): ihold(H.z)}, I0)
    write_clip("Idle", shackle, {("location", 2): ihold(P.z), ("rotation_euler", 2): ihold(0.0)}, I0)
    write_clip("OpenIdle", lock, {("location", 0): hold(H.x), ("location", 1): hold(land_y), ("location", 2): hold(land_z),
                                  ("rotation_euler", 0): hold(-math.pi / 2)}, 1 + OFF)
    write_clip("OpenIdle", shackle, {("location", 2): hold(P.z + .12), ("rotation_euler", 2): hold(-3.05)}, 1 + OFF)


# ---------------------------------------------------------------- review rig, save, export
def review_rig(target_z, dist=4.6, lens=70):
    REV = bpy.data.collections.new("Review")
    SCENE.collection.children.link(REV)
    az, el = math.radians(36), math.radians(17)
    tgt = Vector((0, 0, target_z))
    cam_d = bpy.data.cameras.new("RefCam")
    cam_d.lens = lens
    cam = bpy.data.objects.new("RefCam", cam_d)
    cam.location = tgt + Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el))) * dist
    REV.objects.link(cam)
    cam.rotation_euler = (tgt - cam.location).to_track_quat("-Z", "Y").to_euler()
    SCENE.camera = cam
    SCENE.render.resolution_x = SCENE.render.resolution_y = 768
    for nm, rot, en in (("Key", (math.radians(48), 0, math.radians(30)), 2.6), ("Fill", (math.radians(60), 0, math.radians(-120)), 1.2)):
        ld = bpy.data.lights.new(nm, "SUN")
        ld.energy = en
        lo = bpy.data.objects.new(nm, ld)
        lo.rotation_euler = rot
        REV.objects.link(lo)
    w = SCENE.world or bpy.data.worlds.new("World")
    SCENE.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (1, 1, 1, 1)
    bg.inputs["Strength"].default_value = 0.9
    try:
        SCENE.view_settings.view_transform = "Standard"
    except Exception:
        pass


def finish_chest(blend, glb, rest_setters, markers=()):
    """Restore the rest pose, save the .blend, export the GLB and patch rest transforms and clip start times."""
    for fn in rest_setters:
        fn()
    SCENE.frame_start, SCENE.frame_end = 1, 291
    SCENE.frame_set(1)
    for f, nm in ((12, "shake"), (41, "pop"), (47, "burst"), (80, "settled"), (101, "Idle"), (201, "OpenIdle")) + tuple(markers):
        SCENE.timeline_markers.new(nm, frame=f)
    os.makedirs(os.path.dirname(glb), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    # rest pose of every node as glTF wants it (Y up)
    CONV = Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0))).to_4x4()
    REST = {}
    for ob in COLL.objects:
        lm = (ob.parent.matrix_world.inverted() if ob.parent else Matrix.Identity(4)) @ ob.matrix_world
        t, q, sc_ = (CONV @ lm @ CONV.inverted()).decompose()
        REST[ob.name] = ([t.x, t.y, t.z], [q.x, q.y, q.z, q.w], [sc_.x, sc_.y, sc_.z])
    bpy.ops.wm.save_as_mainfile(filepath=blend)   # saved before exporting: the exporter leaves the live scene disturbed
    for ob in COLL.objects:
        ob.select_set(True)
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB", use_selection=True, export_animations=True,
                              export_animation_mode="NLA_TRACKS", export_cameras=False, export_lights=False,
                              export_yup=True, export_apply=False)
    raw = open(glb, "rb").read()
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
    bl = struct.unpack("<I", raw[20 + jl:24 + jl])[0]
    bin_ = bytearray(raw[28 + jl:28 + jl + bl])
    done = set()
    for an in gj["animations"]:       # glTF clip times are frame / fps; shift every clip to start at t = 0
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
    open(glb, "wb").write(out)
    faces = sum(len(o.data.polygons) for o in COLL.objects if o.type == "MESH")
    print("built", len(COLL.objects), "objects; faces", faces, "->", glb)
