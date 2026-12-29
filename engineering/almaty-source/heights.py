"""Render the height sources in a sample of Almaty. Run from the almaty-3d root.
Map data © OpenStreetMap contributors, ODbL https://www.openstreetmap.org/copyright
Talentless Studio · MIT · tested with Blender 5.3.1 and almaty-3d 7999714.
"""
from pathlib import Path
import sys
import bpy

output = Path.cwd() / "height-sources.png"
if output.exists():
    raise FileExistsError(output)
sys.path.insert(0, str(Path.cwd() / "blender"))
from import_almaty import import_city, project

city = import_city(center=project(76.9575, 43.2451), radius=1500,
                   terrain=False, roads=False, water=False, parks=False)
mesh = city["buildings"].data
ids = mesh.attributes["building_id"].data
sources = mesh.attributes["source"].data
groups = [set(), set(), set()]
for name, color in [
    ("Height tag", (0.02, 0.55, 0.85, 1)),
    ("Floor count", (0.85, 0.85, 0.85, 1)),
    ("Estimate", (1.0, 0.22, 0.02, 1)),
]:
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = color
    mesh.materials.append(mat)

for face in mesh.polygons:
    source = sources[face.index].value
    face.material_index = source
    groups[source].add(ids[face.index].value)

print("Height tag, floor count, estimate:", [len(g) for g in groups])
assert len(mesh.materials) == 3
assert sum(map(len, groups)) == len(set.union(*groups))
print("Faces, distinct buildings:", len(mesh.polygons), len(set.union(*groups)))

import mathutils
sc = bpy.context.scene
obj = city["buildings"]
bpy.data.objects["Cube"].hide_render = True
cam = sc.camera
cam.data.type = "ORTHO"
cam.data.ortho_scale = 3280
cam.data.clip_end = 15000
target = sum((obj.matrix_world @ mathutils.Vector(p) for p in obj.bound_box), mathutils.Vector()) / 8
cam.location = target + mathutils.Vector((1700,-3500,3500))
cam.rotation_euler = (target-cam.location).to_track_quat("-Z","Y").to_euler()
sc.render.engine = "BLENDER_WORKBENCH"
sc.display.shading.color_type = "MATERIAL"
sc.display.shading.show_cavity = True
sc.display.shading.cavity_type = "WORLD"
sc.display.shading.show_specular_highlight = False
sc.world.color = (0.009,0.015,0.032)
sc.view_settings.view_transform = "Standard"
sc.render.resolution_x = 1600
sc.render.resolution_y = 1200
sc.render.resolution_percentage = 100
sc.render.filepath = str(output)
bpy.ops.render.render(write_still=True)
