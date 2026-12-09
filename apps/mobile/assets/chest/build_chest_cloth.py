"""Builds the cloth chest (reference/chest_cloth.jpeg) with its animations and exports export/chest_cloth.glb.

Run inside Blender: exec(open(path).read()). Measurements are metres read off the reference (front width 1.0 m is the
unit); the back side and the hinge are inferred. Same node names and clips as the other chests.
"""
import os
CHEST_DIR = globals().get("CHEST_DIR") or os.path.dirname(os.path.abspath(globals().get("__file__", ".")))
exec(compile(open(os.path.join(CHEST_DIR, "chest_lib.py"), encoding="utf-8").read(), "chest_lib.py", "exec"), globals())

BLEND = os.path.join(CHEST_DIR, "chest_cloth.blend")
GLB = os.path.join(CHEST_DIR, "export", "chest_cloth.glb")

begin("ChestCloth")
LID_A, LID_B, LID_Z0 = 0.40, 0.40, 0.65
HINGE = Vector((0.0, 0.42, 0.58))                      # inferred

M = {
    "wood": material("Wood", "#D9A066", 0.55),
    "fabric": material("Linen", "#E4D3B0", 0.95),
    "burlap": material("Burlap", "#D6C49C", 1.0),
    "strap": material("Strap", "#8EBBB5", 0.85),
    "brass": material("Brass", "#C9A24B", 0.4, 0.65),
    "lining": material("Lining", "#6E5240", 0.9),
    "dark": material("Keyhole", "#3A2A14", 0.6),
    "glow": material("Glow", "#FFD35A", 0.5, 0.0, "#FFC83D", 4.0),
    "shaft": material("Shaft", "#FFE28A", 0.5, 0.0, "#FFD35A", 1.5, 0.16),
}


def rivet(parts, p, face):
    """Brass dome rivet; `face` is the axis it faces: 'y' or 'x'."""
    bm = bmesh.new()
    sphere(bm, p, (0.017, 0.012, 0.017) if face == "y" else (0.012, 0.017, 0.017), 12, 8)
    parts.append(finish(bm, "rivet", M["brass"]))


def patch(parts, zc, h, sx, sy):
    """Padded linen corner patch with two brass rivets."""
    bm = bmesh.new(); box(bm, (sx * 0.46, sy * 0.365, zc), (0.13, 0.13, h))
    parts.append(finish(bm, "patch", M["fabric"], 0.04, 4))
    rivet(parts, (sx * 0.46, sy * 0.432, zc), "y")
    rivet(parts, (sx * 0.527, sy * 0.365, zc), "x")


# ---------------------------------------------------------------- body
body_parts = []
bm = bmesh.new(); box(bm, (0, 0, 0.30), (0.86, 0.66, 0.40))
body_parts.append(finish(bm, "core", M["lining"]))
for sx in SX:
    for sy in SX:
        bm = bmesh.new(); box(bm, (sx * 0.45, sy * 0.35, 0.335), (0.09, 0.09, 0.46))
        body_parts.append(finish(bm, "post", M["fabric"], 0.03, 3))
        bm = bmesh.new(); cyl(bm, (sx * 0.40, sy * 0.30, 0.035), 0.065, 0.07)
        body_parts.append(finish(bm, "foot", M["wood"], 0.012, 2))
for zc, h in ((0.10, 0.06), (0.555, 0.05)):             # wood base and top rails (the band under the lid)
    for sy in SX:
        bm = bmesh.new(); box(bm, (0, sy * 0.37, zc), (0.84, 0.06, h))
        body_parts.append(finish(bm, "rail", M["wood"], 0.01, 2))
    for sx in SX:
        bm = bmesh.new(); box(bm, (sx * 0.47, 0, zc), (0.06, 0.66, h))
        body_parts.append(finish(bm, "rail", M["wood"], 0.01, 2))
for sy in SX:                                           # quilted panels
    bm = bmesh.new(); quilt_panel(bm, (-0.41, sy * 0.37, 0.13), (0.82, 0, 0), (0, 0, 0.40), (0, sy, 0), 56, 28, 0.115, 0.022)
    body_parts.append(finish(bm, "quilt", M["fabric"]))
for sx in SX:
    bm = bmesh.new(); quilt_panel(bm, (sx * 0.44, -0.31, 0.13), (0, 0.62, 0), (0, 0, 0.40), (sx, 0, 0), 42, 28, 0.115, 0.022)
    body_parts.append(finish(bm, "quilt", M["fabric"]))
for sx in SX:
    for sy in SX:
        patch(body_parts, 0.49, 0.13, sx, sy)
        patch(body_parts, 0.155, 0.13, sx, sy)
for sx in (-0.21, 0.21):                                # teal straps, buckles and tails on the front of the body
    bm = bmesh.new(); box(bm, (sx, -0.41, 0.335), (0.10, 0.02, 0.46))
    body_parts.append(finish(bm, "strap", M["strap"], 0.006, 2))
    for dz, w in ((0.06, 0.14), (-0.06, 0.14)):         # buckle frame
        bm = bmesh.new(); box(bm, (sx, -0.438, 0.50 + dz * 0.5), (w, 0.03, 0.016))
        body_parts.append(finish(bm, "buckle", M["brass"], 0.005, 2))
    for dx in (-0.065, 0.065):
        bm = bmesh.new(); box(bm, (sx + dx, -0.438, 0.50), (0.016, 0.03, 0.076))
        body_parts.append(finish(bm, "buckle", M["brass"], 0.005, 2))
    bm = bmesh.new(); box(bm, (sx, -0.44, 0.50), (0.10, 0.026, 0.012))
    body_parts.append(finish(bm, "tongue", M["brass"], 0.004, 2))
    bm = bmesh.new(); box(bm, (sx, -0.432, 0.40), (0.13, 0.03, 0.03))        # strap keeper
    body_parts.append(finish(bm, "keeper", M["strap"], 0.008, 2))
    bm = bmesh.new(); box(bm, (sx, -0.436, 0.34), (0.10, 0.018, 0.17))       # strap tail
    body_parts.append(finish(bm, "tail", M["strap"], 0.015, 3))
bm = bmesh.new(); box(bm, (0, -0.41, 0.455), (0.17, 0.03, 0.16))           # linen flap behind the padlock
body_parts.append(finish(bm, "flap", M["fabric"], 0.04, 4))
body = join(body_parts, "Body")

# ---------------------------------------------------------------- lid
lid_parts = []


def ell_out(t):
    return LID_A * math.cos(t), LID_Z0 + LID_B * math.sin(t), math.cos(t), math.sin(t)


bm = bmesh.new(); quilt_barrel(bm, ell_out, -0.41, 0.41, 56, 60, 0.115, 0.02, fade=0.04)
lid_parts.append(finish(bm, "lid_quilt", M["fabric"]))
bm = bmesh.new(); arch_piece(bm, 0, math.pi, 0.80, 0.97, -0.43, 0.43, 28)
lid_parts.append(finish(bm, "liner", M["lining"]))
for sx in SX:
    bm = bmesh.new(); half_ellipse_slab(bm, sx * 0.43 - 0.01, 0.02, 0.9)
    lid_parts.append(finish(bm, "lid_end", M["burlap"]))
    bm = bmesh.new()
    x0, x1 = (0.425, 0.515) if sx > 0 else (-0.515, -0.425)
    arch_piece(bm, 0, math.pi, 0.86, 1.07, x0, x1, 28)                      # the wooden arch ribs
    lid_parts.append(finish(bm, "rib", M["wood"], 0.014, 3))
for sy in SX:
    bm = bmesh.new(); box(bm, (0, sy * 0.385, 0.615), (1.04, 0.07, 0.07))
    lid_parts.append(finish(bm, "skirt", M["fabric"], 0.014, 3))
for sx in SX:
    bm = bmesh.new(); box(bm, (sx * 0.485, 0, 0.615), (0.07, 0.70, 0.07))
    lid_parts.append(finish(bm, "skirt", M["fabric"], 0.014, 3))
for sx in SX:
    for sy in SX:
        patch(lid_parts, 0.62, 0.12, sx, sy)
for sx in (-0.21, 0.21):                                # the straps carry on over the lid
    bm = bmesh.new(); box(bm, (sx, -0.43, 0.615), (0.10, 0.02, 0.07))
    lid_parts.append(finish(bm, "strap", M["strap"], 0.006, 2))
    bm = bmesh.new(); arch_piece(bm, 0, math.pi, 1.03, 1.065, sx - 0.05, sx + 0.05, 28)
    lid_parts.append(finish(bm, "strap", M["strap"], 0.005, 2))
bm = bmesh.new(); box(bm, (0, -0.44, 0.655), (0.17, 0.03, 0.14))           # linen flap on the lid
lid_parts.append(finish(bm, "flap", M["fabric"], 0.04, 4))
HOOK = Vector((0, -0.452, 0.622))
bm = bmesh.new()
torus(bm, 0.03, 0.009, Matrix.Translation(HOOK) @ Matrix.Rotation(math.pi / 2, 4, "Y"), 28, 10)   # brass hasp ring
lid_parts.append(finish(bm, "hasp", M["brass"]))
for sx in (-0.25, 0.25):                                # hinge barrels (inferred)
    bm = bmesh.new(); box(bm, (sx, 0.44, 0.60), (0.14, 0.05, 0.07))
    lid_parts.append(finish(bm, "hinge", M["brass"], 0.02, 3))
lid = join(lid_parts, "Lid")
set_origin(lid, HINGE)

# ---------------------------------------------------------------- padlock (brass, with a keyhole) and its shackle
LOCK_C = Vector((0, -0.455, 0.46))
lock_parts = []
bm = bmesh.new(); box(bm, LOCK_C, (0.13, 0.05, 0.12))
lock_parts.append(finish(bm, "lock_body", M["brass"], 0.02, 4))
bm = bmesh.new()
cyl(bm, (0, LOCK_C.y - 0.027, 0.482), 0.012, 0.01, "Y", 16)
box(bm, (0, LOCK_C.y - 0.027, 0.448), (0.009, 0.01, 0.034))
lock_parts.append(finish(bm, "keyhole", M["dark"]))
lock = join(lock_parts, "Lock")
set_origin(lock, HOOK)
SY, SR, SC = -0.455, 0.045, 0.56
pts = [(-SR, SY, 0.36), (-SR, SY, SC)]
pts += [(SR * math.cos(math.radians(a)), SY, SC + SR * math.sin(math.radians(a))) for a in range(170, 9, -20)]
pts += [(SR, SY, SC), (SR, SY, 0.48)]
shackle = tube("Lock_Shackle", pts, 0.0105, M["brass"])
SHACKLE_P = Vector((-SR, SY, 0.36))
set_origin(shackle, SHACKLE_P)

# ---------------------------------------------------------------- glow
glow, shaft, sparks = make_glow(M, 0.515, 0.38, 0.28, 0.28, 0.42, 0.7)

# ---------------------------------------------------------------- hierarchy
root = bpy.data.objects.new("Chest_Root", None)
root.empty_display_type = "PLAIN_AXES"
root.empty_display_size = 0.2
COLL.objects.link(root)
bpy.context.view_layer.update()
for ob in [body, lid, lock, glow, shaft] + sparks:
    parent(ob, root)
parent(shackle, lock)
for ob in [body, lid, lock, shackle, glow, shaft] + sparks:
    for p in ob.data.polygons:
        p.use_smooth = True

# ---------------------------------------------------------------- animation
animate_common(root, lid, glow, shaft, sparks, open_deg=112)
padlock_clips(lock, shackle, HOOK, SHACKLE_P, land_y=-0.60, land_z=0.03)


def rest_pose():
    root.location, root.rotation_euler, root.scale = (0, 0, 0), (0, 0, 0), (1, 1, 1)
    lid.rotation_euler = (0, 0, 0)
    lock.location, lock.rotation_euler = HOOK, (0, 0, 0)
    shackle.location, shackle.rotation_euler = SHACKLE_P, (0, 0, 0)
    glow.scale = shaft.scale = (1, 1, 1)
    for sp, b in zip(sparks, SPARK):
        sp.location, sp.scale = b, (1, 1, 1)


review_rig(0.55)
finish_chest(BLEND, GLB, [rest_pose])
