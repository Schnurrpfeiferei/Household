# Paints the clothing textures into textures/, from the meshes in avatar3d.blend.
# Run it inside Blender with that file open (Text editor, "Run Script"). It uses the
# UVs the items already have and changes nothing in the .blend. A new item is painted alone by
# setting ONLY = {"item_name", ...} before running. To add a colour, add a
# line below, then add the item to export/manifest.json and src/preview/models.ts.

import bpy
import numpy as np

SIZE = 1024

# Tops: main colour, trim colour; optional stripes, pocket, print and print details.
BUNNY = {
    "top_bunny_tshirt": ("F2A0B5", "DB7F99", {}),
    "top_bunny_tshirt_mint": ("8FD3BC", "6FB7A0", {"face": "3F7A68"}),
    "top_bunny_tshirt_yellow": ("F6CF57", "DBB23C", {"face": "8A6414"}),
    "top_bunny_tshirt_stripes": ("F7F4EC", "D9584F", {"stripe": "D9584F", "face": "A33F38"}),
}
HOODIE = {
    "top_hoodie": ("5E93CE", "4676AE", {}),
    "top_hoodie_red": ("D9574E", "B63F38", {}),
    "top_hoodie_green": ("6FA66A", "558A51", {}),
    "top_hoodie_stripes": ("F3EBDD", "2F7F82", {"stripe": "2F7F82"}),
}
OPEN_HOODIE = {
    "top_open_hoodie": ("9A7BC6", "7C5FA8", {}),
    "top_open_hoodie_grey": ("A7ABB2", "83878F", {}),
    "top_open_hoodie_orange": ("E8883F", "C66B28", {}),
    "top_open_hoodie_teal": ("2F8C8F", "216D70", {}),
}
# Jeans: fabric, cuffs, stitching.
JEANS = {
    "bottom_jeans": ("4A6FA5", "8DAAD0", "E0A15A"),
    "bottom_jeans_black": ("34363D", "5A5E69", "B9BEC6"),
    "bottom_jeans_light": ("85ABD6", "C3D8EE", "F4F1EA"),
    "bottom_jeans_olive": ("7B8250", "A3A972", "E7D9A8"),
}
# Striped T-shirt: stripe colour, the cream between, and the ribbed collar and cuffs.
STRIPED = {
    "top_striped_tshirt": ("F6CF57", "F7F0DC", "E8B93A"),
    "top_striped_tshirt_blue": ("5E93CE", "F7F0DC", "4676AE"),
    "top_striped_tshirt_red": ("D9574E", "F7F0DC", "B63F38"),
    "top_striped_tshirt_green": ("6FA66A", "F7F0DC", "558A51"),
}
# Varsity jacket: body, sleeves and welts, stripes of the ribbing.
VARSITY = {
    "top_varsity_jacket": ("2E7D4F", "F0E8D2", "EFE6CE"),
    "top_varsity_jacket_red": ("B8423C", "F0E8D2", "EFE6CE"),
    "top_varsity_jacket_blue": ("3E6FB0", "F0E8D2", "EFE6CE"),
    "top_varsity_jacket_black": ("2E2F34", "F0E8D2", "EFE6CE"),
}
# Overalls: denim, rolled cuffs, brass buttons.
OVERALLS = {
    "bottom_overalls": ("4F7DB3", "7FA6D1", "C9A15A"),
    "bottom_overalls_light": ("86AAD2", "A9C4E3", "C9A15A"),
    "bottom_overalls_black": ("383A40", "55575E", "B9A27A"),
    "bottom_overalls_olive": ("6F7A4A", "8B9663", "D1B77C"),
}
# Cargo trousers: fabric, cuffs, stitching.
CARGO = {
    "bottom_cargo": ("D6C49A", "E8DBB8", "A98F5C"),
    "bottom_cargo_olive": ("6F7A4A", "959F6B", "D8CF9C"),
    "bottom_cargo_black": ("3A3B3F", "5C5E66", "B9BEC6"),
    "bottom_cargo_navy": ("34476B", "5A6F96", "C7D0E2"),
}
# Pleated skirt: cloth, waistband, stitching.
SKIRT = {
    "bottom_skirt": ("3F5FA6", "34509A", "E8EAF2"),
    "bottom_skirt_red": ("C0463F", "A5352F", "F3E3DF"),
    "bottom_skirt_black": ("34353B", "26272C", "B9BEC6"),
    "bottom_skirt_green": ("4E8F5C", "3F774B", "E4EFE3"),
}
# Shoes: main colour, second shade (sneaker collar), third shade (sneaker tongue).
BABY_SHOES = {
    "shoes_baby": "E9806E",
    "shoes_baby_blue": "6FA8DC",
    "shoes_baby_mint": "74C3A4",
    "shoes_baby_lilac": "A98BD0",
}
SNEAKERS = {
    "shoes_sneakers": ("E3A63A", "B97F22", "F0BE5C"),
    "shoes_sneakers_red": ("CF4F47", "A33730", "E57A72"),
    "shoes_sneakers_navy": ("3C5584", "2A3D63", "5C78AC"),
    "shoes_sneakers_black": ("37373C", "222226", "56565E"),
}


def rgb(h):
    return np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])


def put(out, mask, colour):
    out[mask] = rgb(colour)


def islands(me):
    """The loose parts of a mesh, biggest first. Details are coloured by their place."""
    adj = [[] for _ in me.vertices]
    for e in me.edges:
        a, b = e.vertices
        adj[a].append(b)
        adj[b].append(a)
    seen, out = set(), []
    for i in range(len(me.vertices)):
        if i in seen:
            continue
        stack, comp = [i], []
        seen.add(i)
        while stack:
            v = stack.pop()
            comp.append(v)
            for w in adj[v]:
                if w not in seen:
                    seen.add(w)
                    stack.append(w)
        out.append(comp)
    return sorted(out, key=len, reverse=True)


def paint(name, o, colour):
    """Writes textures/<name>.png: every UV pixel gets colour(position, island)."""
    me = o.data
    island_of = np.zeros(len(me.vertices), int)
    for j, comp in enumerate(islands(me)):
        island_of[comp] = j
    if "part" in me.attributes:  # a mesh that names its parts: use those instead of the loose islands
        island_of = np.array([d.value for d in me.attributes["part"].data])
    me.calc_loop_triangles()
    uv = me.uv_layers.active.data
    pix, pos, isl = [], [], []
    for t in me.loop_triangles:
        U = np.array([uv[l].uv for l in t.loops]) * SIZE - 0.5
        P = np.array([me.vertices[v].co for v in t.vertices])
        d = (U[1, 1] - U[2, 1]) * (U[0, 0] - U[2, 0]) + (U[2, 0] - U[1, 0]) * (U[0, 1] - U[2, 1])
        if abs(d) < 1e-9:
            continue
        x0, y0 = np.floor(U.min(0)).astype(int) - 1
        x1, y1 = np.ceil(U.max(0)).astype(int) + 1
        gx, gy = np.meshgrid(np.arange(max(x0, 0), min(x1, SIZE - 1) + 1),
                             np.arange(max(y0, 0), min(y1, SIZE - 1) + 1))
        gx, gy = gx.ravel(), gy.ravel()
        a = ((U[1, 1] - U[2, 1]) * (gx - U[2, 0]) + (U[2, 0] - U[1, 0]) * (gy - U[2, 1])) / d
        b = ((U[2, 1] - U[0, 1]) * (gx - U[2, 0]) + (U[0, 0] - U[2, 0]) * (gy - U[2, 1])) / d
        c = 1 - a - b
        m = (a >= -0.02) & (b >= -0.02) & (c >= -0.02)
        if not m.any():
            continue
        pix.append(np.stack([gy[m], gx[m]], 1))
        pos.append(np.stack([a[m], b[m], c[m]], 1) @ P)
        isl.append(np.full(m.sum(), island_of[t.vertices[0]]))
    pix, pos, isl = np.concatenate(pix), np.concatenate(pos), np.concatenate(isl)

    img = np.zeros((SIZE, SIZE, 3))
    done = np.zeros((SIZE, SIZE), bool)
    img[pix[:, 0], pix[:, 1]] = colour(pos, isl)
    done[pix[:, 0], pix[:, 1]] = True
    for _ in range(12):  # bleed past the UV edges
        for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
            m = ~done & np.roll(done, step, axis)
            img[m] = np.roll(img, step, axis)[m]
            done |= m
    img[~done] = img[done].mean(0)

    out = bpy.data.images.new("paint_tmp", SIZE, SIZE, alpha=False)
    rgba = np.ones((SIZE, SIZE, 4), np.float32)
    rgba[:, :, :3] = img
    out.pixels.foreach_set(rgba.ravel())
    out.filepath_raw = bpy.path.abspath(f"//textures/{name}.png")
    out.file_format = "PNG"
    out.save()
    bpy.data.images.remove(out)


def top(name, o, base, trim_colour, extra, hem_height, cuff_height, ribbed, parts):
    body = islands(o.data)[0]
    co = np.array([o.data.vertices[i].co for i in body])
    hem_z = co[:, 2].min() + hem_height

    def along_sleeve(P):
        return (np.abs(P[:, 0]) - 0.05) * 0.86 - (P[:, 2] - 0.85) * 0.51

    cuff_t = along_sleeve(co[np.abs(co[:, 0]) > 0.2]).max() - cuff_height

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(base), (len(P), 1))
        main = isl == 0
        if "stripe" in extra:
            # Everything that is cloth, also the pocket and the layer under the shoulders.
            put(out, np.mod(z, 0.056) < 0.026, extra["stripe"])
        elif "pocket" in extra:
            put(out, isl == 1, extra["pocket"])
        hem = main & (z < hem_z) & (np.abs(x) < 0.24)
        cuff = main & (np.abs(x) > 0.2) & (along_sleeve(P) > cuff_t)
        edge = hem | cuff
        put(out, edge, trim_colour)
        if ribbed:
            around = np.where(np.abs(x) > 0.2, np.arctan2(y, z - 0.74) * 0.07, np.arctan2(y, x) * 0.17)
            out[edge & (np.mod(around, 0.014) < 0.004)] *= 0.88
        for ids, part_colour in parts:
            put(out, np.isin(isl, ids), part_colour)
        return out

    paint(name, o, colour)


def jeans(name, o, fabric, cuffs, thread):
    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(fabric), (len(P), 1))
        twill = np.mod(x + y * 0.7 + z, 0.008) < 0.0035
        out[twill] *= 0.955
        main = isl == 0
        cuff = main & (z < 0.121)
        put(out, cuff, cuffs)
        out[cuff & twill] *= 0.955
        dashed = np.mod(z, 0.012) < 0.008
        stitch = main & (np.abs(z - 0.113) < 0.0018) & (np.mod(np.arctan2(y, x) * 0.19, 0.012) < 0.008)
        stitch |= main & (np.abs(y) < 0.0018) & (z < 0.47) & (z > 0.13) & (np.abs(x) > 0.11) & dashed
        stitch |= main & (y < -0.1) & (np.abs(x - 0.022) < 0.0018) & (z > 0.40) & (z < 0.50) & dashed
        put(out, stitch, thread)
        out[np.isin(isl, [1, 2, 3, 4])] *= 0.9  # belt loops
        put(out, np.isin(isl, [5, 6, 7, 8]), "C98850")  # rivets
        return out

    paint(name, o, colour)


ARM_D = np.array([0.107, 0.003, -0.097]) / np.linalg.norm([0.107, 0.003, -0.097])


def arm_s(P):
    """Distance along the arm from the shoulder joint, mirrored for the other side."""
    return (np.abs(P[:, 0]) - 0.165) * ARM_D[0] + (P[:, 1] - 0.005) * ARM_D[1] + (P[:, 2] - 0.815) * ARM_D[2]


def sleeve_part(P, x_wall):
    """The part of the surface that is sleeve: along the arm and clear of the side of the body."""
    s = arm_s(P)
    q = np.stack([np.abs(P[:, 0]) - 0.165, P[:, 1] - 0.005, P[:, 2] - 0.815], 1) - np.outer(s, ARM_D)
    return (s > 0.03) & (np.linalg.norm(q, axis=1) < 0.14) & (np.abs(P[:, 0]) > x_wall)


def loose_parts(o):
    """Per loose part (same order as islands()): size, centre, lowest and highest point."""
    co = np.array([v.co[:] for v in o.data.vertices])
    out = []
    for comp in islands(o.data):
        c = co[comp]
        out.append((len(comp), c.mean(0), c.min(0), c.max(0)))
    return out


def neck_distance(P):
    return np.hypot(P[:, 0], P[:, 1] - 0.0)


def striped(name, o, main, cream, trim):
    # One shell, so stripes, collar, sleeve cuffs and hem band are told apart by place.
    co = np.array([v.co[:] for v in o.data.vertices])
    s_max = arm_s(co[np.abs(co[:, 0]) > 0.25]).max()
    z_min = co[:, 2].min()

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(main), (len(P), 1))
        s = arm_s(P)
        sl = sleeve_part(P, 0.215)
        body_band = np.floor((z - z_min) / 0.047).astype(int) % 2 == 0
        sleeve_band = np.floor(s / 0.041).astype(int) % 2 == 0
        put(out, (~sl & body_band) | (sl & sleeve_band), cream)
        put(out, (neck_distance(P) < 0.125) & (z > 0.9), trim)         # collar
        put(out, sl & (s > s_max - 0.03), trim)                          # sleeve cuffs
        put(out, ~sl & (z < z_min + 0.022), cream)                       # hem band
        weave = np.mod(x * 1.3 + y + z * 0.9, 0.006) < 0.0025
        out[weave] *= 0.975
        return out

    paint(name, o, colour)


def varsity(name, o, body, sleeve, stripe):
    # Main shell: body, sleeves, ribbed collar, cuffs and hem. The small loose parts are the snaps.
    co = np.array([v.co[:] for v in o.data.vertices])
    s_max = arm_s(co[np.abs(co[:, 0]) > 0.3]).max()
    z_min = co[:, 2].min()

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(body), (len(P), 1))
        leather = np.mod(x * 90 + y * 70 + z * 110, 1.0) < 0.12
        out[leather] *= 0.96
        s = arm_s(P)
        sl = sleeve_part(P, 0.225)
        put(out, sl, sleeve)
        out[sl & leather] *= 0.96
        cuff = sl & (s > s_max - 0.05)
        hem = ~sl & (z < z_min + 0.03)
        collar = (neck_distance(P) < 0.13) & (z > 0.93)
        rib = cuff | hem | collar
        out[rib] = rgb(body) * 0.9
        stripes = cuff & ((np.abs(s - (s_max - 0.022)) < 0.005) | (np.abs(s - (s_max - 0.036)) < 0.005))
        stripes |= hem & (np.abs(z - (z_min + 0.016)) < 0.005)
        put(out, stripes, stripe)
        put(out, isl > 0, "A3A7AF")                                      # snaps
        # the letter C on the chest, on the character's left
        px, pz = x - 0.115, z - 0.745
        r = np.hypot(px, pz)
        ang = np.degrees(np.arctan2(pz, px))
        front = y < -0.1
        letter = front & (r < 0.030) & (r > 0.0165) & (np.abs(ang) > 40)
        put(out, letter, stripe)
        return out

    paint(name, o, colour)


def overalls(name, o, denim, cuffs, thread):
    # Loose parts: the bib and straps, the bib pocket, two hip pockets and the brass buttons.
    parts = loose_parts(o)
    button = np.array([p[0] < 90 and (p[3] - p[2]).max() < 0.04 and p[1][2] > 0.78 for p in parts])
    pocket = np.array([i > 0 and not button[i] and p[0] >= 90 and p[0] < 400 and i != 1 for i, p in enumerate(parts)])
    z_min = min(p[2][2] for p in parts)

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(denim), (len(P), 1))
        twill = np.mod(x + y * 0.7 + z, 0.008) < 0.0035
        out[twill] *= 0.95
        cuff = (isl == 0) & (z < z_min + 0.045)
        put(out, cuff, cuffs)
        out[cuff & twill] *= 0.955
        out[pocket[isl]] *= 0.95
        # worn denim: lighter over the knees and the seat
        wear = np.exp(-((z - 0.34) / 0.07) ** 2) * (y > 0) * 0.07
        out[:, :] = out * (1 - wear[:, None]) + wear[:, None] * np.array([0.8, 0.88, 0.96])
        dashed_z = np.mod(z, 0.012) < 0.008
        stitch = (isl == 0) & (np.abs(y) < 0.0018) & (z < 0.52) & (z > z_min + 0.06) & (np.abs(x) > 0.11) & dashed_z   # side seams
        put(out, stitch, thread)
        put(out, button[isl], "B58A4A")
        return out

    paint(name, o, colour)


def cargo(name, o, fabric, cuffs, thread):
    # Main shell: trousers, waistband, cuffs, pockets and flaps. The small loose parts are the belt loops.
    z_min = min(v.co.z for v in o.data.vertices)

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(fabric), (len(P), 1))
        twill = np.mod(x + y * 0.7 + z, 0.008) < 0.0035
        out[twill] *= 0.955
        cuff = (isl == 0) & (z < z_min + 0.06)
        put(out, cuff, cuffs)
        out[cuff & twill] *= 0.955
        out[isl > 0] *= 0.9                                             # belt loops
        dashed_z = np.mod(z, 0.012) < 0.008
        stitch = (isl == 0) & (np.abs(y) < 0.0018) & (z < 0.5) & (z > z_min + 0.08) & (np.abs(x) > 0.11) & dashed_z   # side seams
        stitch |= (isl == 0) & (np.abs(x - 0.0165) < 0.0015) & (y < -0.1) & (z > 0.4) & dashed_z                    # fly
        put(out, stitch, thread)
        return out

    paint(name, o, colour)


def skirt(name, o, cloth, band, thread):
    z_max = max(v.co.z for v in o.data.vertices)
    z_min = min(v.co.z for v in o.data.vertices)

    def colour(P, isl):
        x, y, z = P[:, 0], P[:, 1], P[:, 2]
        out = np.tile(rgb(cloth), (len(P), 1))
        weave = np.mod(x * 1.3 + y + z * 0.9, 0.006) < 0.0025
        out[weave] *= 0.97
        put(out, z > z_max - 0.03, band)
        dashed = np.mod(np.arctan2(y, x) * 0.19, 0.012) < 0.008
        put(out, (np.abs(z - (z_max - 0.032)) < 0.0015) & dashed, thread)
        put(out, np.abs(z - (z_min + 0.012)) < 0.0015, thread)
        return out

    paint(name, o, colour)


def baby_shoes(name, o, main):
    def colour(P, isl):
        z = P[:, 2]
        out = np.tile(rgb(main), (len(P), 1))
        put(out, np.isin(isl, [2, 3, 6, 7]), "F6EFE2")  # soles and toe caps
        sock = np.isin(isl, [4, 5])
        put(out, sock, "F7F6F2")
        put(out, sock & (z > 0.128) & (z < 0.140), main)
        put(out, (isl >= 8) & (isl <= 13), "FFFFFF")  # laces
        put(out, isl >= 14, "B9BEC6")  # eyelets
        return out

    paint(name, o, colour)


def sneakers(name, o, main, collar, tongue):
    def colour(P, isl):
        z = P[:, 2]
        out = np.tile(rgb(main), (len(P), 1))
        upper = np.isin(isl, [0, 1])
        put(out, upper & (z < 0.022), "F6F3EC")  # sole
        put(out, upper & (np.abs(z - 0.025) < 0.003), "6B5440")
        put(out, np.isin(isl, [2, 3]), collar)
        put(out, np.isin(isl, [4, 5]), tongue)
        put(out, (isl >= 6) & (isl <= 15), "FFFFFF")  # laces
        put(out, np.isin(isl, [16, 17]), "F6F3EC")  # side stripe
        return out

    paint(name, o, colour)


def run(only=None):
    """Paints every item, or only those named in `only`, so a new item does not repaint the old ones."""
    O = bpy.data.objects
    jobs = []
    for name, (base, trim, extra) in BUNNY.items():
        parts = [([2], "FFFFFF"), ([1], extra.get("face", "A84A66"))]
        jobs.append((name, top, (O["top_bunny_tshirt"], base, trim, extra, 0.025, 0.018, False, parts)))
    for name, (base, trim, extra) in HOODIE.items():
        parts = [([6, 7], "F7F7F4"), ([4, 5, 8, 9], "C3C8CF")]
        if "stripe" not in extra:
            extra = {"pocket": "%02X%02X%02X" % tuple(int(v * 255 * 0.93) for v in rgb(base))}
        jobs.append((name, top, (O["top_hoodie"], base, trim, extra, 0.04, 0.03, True, parts)))
    for name, (base, trim, extra) in OPEN_HOODIE.items():
        parts = [([5, 6], "F7F7F4"), ([1, 2, 7, 8, 9, 10, 11, 14], "C3C8CF")]
        jobs.append((name, top, (O["top_open_hoodie"], base, trim, extra, 0.035, 0.03, True, parts)))
    for table, fn, item in ((JEANS, jeans, "bottom_jeans"), (STRIPED, striped, "top_striped_tshirt"),
                            (VARSITY, varsity, "top_varsity_jacket"), (OVERALLS, overalls, "bottom_overalls"),
                            (CARGO, cargo, "bottom_cargo"), (SKIRT, skirt, "bottom_skirt"),
                            (SNEAKERS, sneakers, "shoes_sneakers")):
        for name, colours in table.items():
            jobs.append((name, fn, (O[item], *colours)))
    for name, main in BABY_SHOES.items():
        jobs.append((name, baby_shoes, (O["shoes_baby"], main)))
    for name, fn, args in jobs:
        if only is None or name in only:
            fn(name, *args)


run(globals().get("ONLY"))  # Blender's text editor runs it with no ONLY: everything
