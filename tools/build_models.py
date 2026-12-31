import bpy, math, os
from mathutils import Vector

OUT = os.path.join(os.path.dirname(__file__), "..", "game-assets", "models")
os.makedirs(OUT, exist_ok=True)
bpy.ops.object.select_all(action='SELECT'); bpy.ops.object.delete(use_global=False)
for m in bpy.data.materials: bpy.data.materials.remove(m)

def mat(name, color, metallic=0.0, rough=0.55):
    m=bpy.data.materials.new(name); m.diffuse_color=(*color,1); m.use_nodes=True
    p=m.node_tree.nodes.get("Principled BSDF"); p.inputs["Base Color"].default_value=(*color,1)
    p.inputs["Metallic"].default_value=metallic; p.inputs["Roughness"].default_value=rough
    return m
MAT={
 "armor":mat("01 | Graphite ceramic armor",(0.055,.075,.085),.32,.42),
 "fabric":mat("02 | Charcoal tactical fabric",(.105,.13,.14),.0,.82),
 "metal":mat("03 | Gunmetal anodized steel",(.12,.15,.17),.82,.28),
 "edge":mat("04 | Brushed steel edges",(.34,.39,.4),.78,.24),
 "rubber":mat("05 | Textured black rubber",(.018,.022,.024),.0,.92),
 "orange":mat("06 | Signal orange",(.88,.19,.075),.12,.4),
 "glass":mat("07 | Optic glass",(.035,.22,.28),.72,.12),
 "skin":mat("08 | Neutral composite",(.42,.31,.24),.0,.72),
 "crate":mat("09 | Olive drab polymer",(.19,.23,.17),.12,.68),
 "concrete":mat("10 | Weathered concrete",(.28,.31,.31),.0,.9),
 "rust":mat("11 | Oxidized container paint",(.36,.105,.065),.22,.72),
 "blue":mat("12 | Industrial blue paint",(.07,.18,.24),.25,.62),
 "yellow":mat("13 | Hazard yellow",(.92,.56,.08),.18,.5),
 "glassdark":mat("14 | Dark smoked glass",(.025,.045,.052),.4,.2)
}
def bevel(obj, width=.06, seg=3):
    mod=obj.modifiers.new("Machined edge highlights","BEVEL"); mod.width=width; mod.segments=seg
    obj.modifiers.new("Weighted corner normals","WEIGHTED_NORMAL")
    return obj
def cube(name, loc, scale, material, b=.04):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc); o=bpy.context.object; o.name=name
    o.dimensions=scale; bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    o.data.materials.append(material)
    if b: bevel(o,min(b,min(scale)*.22),3)
    return o
def cyl(name, loc, radius, depth, material, rot=(0,0,0), verts=32):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot)
    o=bpy.context.object; o.name=name; o.data.materials.append(material); bevel(o,.018,2); return o
def sphere(name, loc, scale, material):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, location=loc); o=bpy.context.object
    o.name=name; o.scale=scale; bpy.ops.object.transform_apply(location=False, rotation=False, scale=True); o.data.materials.append(material); return o
def export(name, prefix):
    bpy.ops.object.select_all(action='DESELECT')
    objs=[o for o in bpy.context.scene.objects if o.name.startswith(prefix)]
    for o in objs: o.select_set(True)
    bpy.context.view_layer.objects.active=objs[0]
    bpy.ops.export_scene.gltf(filepath=os.path.join(OUT,name if name.lower().endswith(".glb") else name+".glb"), export_format='GLB', use_selection=True, export_apply=True)
    for o in objs: bpy.data.objects.remove(o, do_unlink=True)

# High-detail operator: layered plate carrier, helmet, visor, pouches, gloves, boots and radio.
p="BOT_"
cube(p+"boots_L",(-.19,.12,0),(.28,.22,.42),MAT["rubber"])
cube(p+"boots_R",(.19,.12,0),(.28,.22,.42),MAT["rubber"])
cube(p+"shin_L",(-.19,.48,0),(.25,.55,.3),MAT["fabric"])
cube(p+"shin_R",(.19,.48,0),(.25,.55,.3),MAT["fabric"])
cube(p+"knee_L",(-.19,.73,-.17),(.29,.2,.13),MAT["armor"])
cube(p+"knee_R",(.19,.73,-.17),(.29,.2,.13),MAT["armor"])
cube(p+"thigh_L",(-.19,.94,0),(.32,.55,.38),MAT["fabric"])
cube(p+"thigh_R",(.19,.94,0),(.32,.55,.38),MAT["fabric"])
cube(p+"belt",(0,1.22,0),(.72,.16,.42),MAT["armor"])
cube(p+"torso_under",(0,1.58,0),(.83,.72,.42),MAT["fabric"])
cube(p+"front_plate",(0,1.62,-.235),(.62,.54,.12),MAT["armor"],.08)
cube(p+"back_plate",(0,1.62,.235),(.62,.54,.1),MAT["armor"],.06)
for x in [-.28,.28]:
    cube(p+"shoulder",(x,1.91,0),(.34,.3,.43),MAT["armor"],.09)
    cube(p+"upper_arm",(x*1.35,1.64,0),(.24,.48,.27),MAT["fabric"],.06)
    cube(p+"elbow",(x*1.35,1.39,-.02),(.25,.19,.27),MAT["armor"],.05)
    cube(p+"forearm",(x*1.35,1.18,-.03),(.22,.37,.24),MAT["fabric"],.05)
    cube(p+"glove",(x*1.35, .97,-.04),(.22,.17,.23),MAT["rubber"],.05)
cube(p+"neck",(0,2.02,0),(.22,.16,.22),MAT["fabric"])
sphere(p+"head",(0,2.25,0),(.24,.3,.22),MAT["skin"])
sphere(p+"helmet_shell",(0,2.43,.015),(.29,.24,.27),MAT["armor"])
cube(p+"helmet_rim",(0,2.31,-.01),(.55,.06,.48),MAT["metal"])
cube(p+"visor",(0,2.27,-.206),(.34,.12,.035),MAT["glassdark"],.025)
cube(p+"helmet_stripe",(0,2.61,-.015),(.07,.08,.28),MAT["orange"],.02)
cube(p+"radio",( .39,1.69,.06),(.13,.25,.18),MAT["armor"])
cyl(p+"antenna",(.42,1.88,.08),.012,.25,MAT["metal"])
for x in [-.22,0,.22]:
    cube(p+"mag_pouch",(x,1.48,-.31),(.16,.22,.12),MAT["crate"],.025)
cube(p+"shoulder_patch",(-.31,1.92,-.02),(.12,.13,.03),MAT["orange"],.02)
export("operator_tactical.glb",p)

# Detailed SF-556 carbine, longitudinal axis X, game-ready modular hard-surface silhouette.
p="RIFLE_"
cube(p+"receiver",(0,0,0),(1.0,.16,.18),MAT["metal"],.035)
cube(p+"upper_receiver",(.02,.105,0),(.72,.07,.17),MAT["edge"],.02)
cube(p+"handguard",(.58,.0,0),(.68,.18,.2),MAT["armor"],.035)
cube(p+"stock",(-.72,.0,0),(.48,.16,.19),MAT["rubber"],.045)
cube(p+"stock_cheek",(-.69,.105,0),(.34,.06,.16),MAT["fabric"],.02)
cyl(p+"barrel",(1.13,0,0),.045,.65,MAT["metal"],(0,math.pi/2,0))
cyl(p+"muzzle",(1.48,0,0),.065,.13,MAT["edge"],(0,math.pi/2,0))
for i in range(5): cube(p+"muzzle_slot",(1.49,-.035+i*.017,0),(.1,.008,.085),MAT["rubber"],.002)
cube(p+"magazine",(.12,-.22,0),(.22,.42,.13),MAT["metal"],.035)
cube(p+"mag_floor",(.12,-.43,0),(.23,.05,.14),MAT["rubber"],.012)
cube(p+"pistol_grip",(-.15,-.21,0),(.17,.38,.16),MAT["rubber"],.035)
cube(p+"trigger_guard",(.0,-.12,0),(.24,.035,.15),MAT["edge"],.01)
cube(p+"optic_mount",(.1,.18,0),(.28,.07,.14),MAT["metal"],.015)
cube(p+"optic_body",(.1,.29,0),(.25,.16,.19),MAT["armor"],.04)
cyl(p+"optic_lens",(.1,.29,-.105),.065,.018,MAT["glass"],(math.pi/2,0,0))
cube(p+"top_rail",(.15,.16,0),(.8,.035,.11),MAT["edge"],.008)
for i in range(8): cube(p+"rail_slot",( .38+i*.055,.18,0),(.025,.012,.12),MAT["rubber"],.002)
for i in range(4): cube(p+"handguard_vent",(.4+i*.1,-.097,0),(.055,.008,.09),MAT["rubber"],.004)
cube(p+"selector",(-.19,.055,-.1),(.1,.04,.025),MAT["orange"],.008)
export("sf556_rifle.glb",p)

# Sidearm and field knife.
p="PISTOL_"
cube(p+"slide",(0,.1,0),(.55,.15,.14),MAT["metal"],.025)
cube(p+"slide_top",(0,.18,0),(.4,.035,.12),MAT["edge"],.01)
cube(p+"grip",(-.12,-.12,0),(.18,.4,.14),MAT["rubber"],.035)
cube(p+"magazine",(-.12,-.34,0),(.13,.12,.1),MAT["metal"],.015)
cube(p+"trigger",(.12,-.08,0),(.08,.14,.08),MAT["edge"],.02)
cyl(p+"barrel",(.3,.1,0),.04,.16,MAT["metal"],(0,math.pi/2,0))
export("sidearm.glb",p)
p="KNIFE_"
cube(p+"handle",(-.23,0,0),(.48,.11,.09),MAT["rubber"],.04)
cube(p+"guard",(.02,0,0),(.08,.2,.13),MAT["metal"],.02)
cube(p+"blade",(.34,0,0),(.62,.045,.12),MAT["edge"],.015)
cube(p+"blade_spine",(.34,.03,0),(.54,.018,.12),MAT["metal"],.006)
export("field_knife.glb",p)

# Industrial modular props: container, crate, drum, barricade and concrete cover.
p="PROP_"
cube(p+"container_body",(0,0,0),(6.0,2.45,2.45),MAT["rust"],.055)
for x in [-2.85,-2.45,-2.05,-1.65,-1.25,-.85,-.45,-.05,.35,.75,1.15,1.55,1.95,2.35,2.75]:
    cube(p+"container_rib",(x,0,-1.245),(.055,2.34,.045),MAT["edge"],.012)
for x in [-2.92,2.92]:
    cube(p+"corner_casting",(x,0,-1.28),(.16,2.5,.12),MAT["metal"],.02)
cube(p+"crate_body",(0,0,0),(1.35,1.15,1.15),MAT["crate"],.08)
for z in [-.48,.48]: cube(p+"crate_band",(0,z,-.59),(1.38,.07,.035),MAT["yellow"],.012)
for x in [-.5,.5]: cube(p+"crate_rib",(x,0,-.59),(.07,1.12,.035),MAT["metal"],.012)
cyl(p+"drum_body",(0,0,0),.48,1.05,MAT["blue"])
cyl(p+"drum_top",(0,.54,0),.46,.06,MAT["metal"])
for y in [-.32,.32]: cyl(p+"drum_rim",(0,y,0),.5,.055,MAT["edge"])
cube(p+"barricade",(0,0,0),(2.2,.9,.55),MAT["concrete"],.08)
for x in [-.65,-.2,.25,.7]: cube(p+"hazard_stripe",(x,.01,-.285),(.2,.82,.025),MAT["yellow"],.01)
export("industrial_props.glb",p)
print("STRIKE FORCE model pack exported to", OUT)

# Rebuild trigger: GLB exporter dependency fix.
