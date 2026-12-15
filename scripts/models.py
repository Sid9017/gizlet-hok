"""Build the original Riftwatch miniatures with Blender's background runner.

Run: blender -b --python scripts/models.py -- /path/to/assets
"""
from math import pi
from pathlib import Path
import sys

import bpy
from mathutils import Vector

OUT = Path(sys.argv[sys.argv.index('--') + 1]).resolve()
OUT.mkdir(parents=True, exist_ok=True)


def material(name, rgb):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*rgb, 1)
    return mat


def colors():
    return {name: material(name, rgb) for name, rgb in {
        'linen': (0.79, 0.61, 0.40), 'sand': (0.52, 0.32, 0.17),
        'dark': (0.075, 0.12, 0.15), 'metal': (0.28, 0.37, 0.4),
        'pale': (0.91, 0.82, 0.58), 'blue': (0.18, 0.67, 0.68),
        'copper': (0.69, 0.36, 0.19), 'bright': (0.99, 0.65, 0.26),
        'green': (0.27, 0.43, 0.32), 'stone': (0.27, 0.31, 0.29),
    }.items()}


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    return colors()


def finish(name, scale, mat, rotation):
    obj = bpy.context.object
    obj.name = name
    obj.scale = scale
    obj.rotation_euler = rotation
    obj.data.materials.append(mat)
    return obj


def box(name, xyz, scale, mat, rotation=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=2, location=xyz)
    return finish(name, scale, mat, rotation)


def gem(name, xyz, scale, mat, rotation=(0, 0, 0)):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=1, location=xyz)
    return finish(name, scale, mat, rotation)


def taper(name, xyz, radius, height, mat, top=0, sides=6, rotation=(0, 0, 0)):
    bpy.ops.mesh.primitive_cone_add(vertices=sides, radius1=radius, radius2=top, depth=height, location=xyz)
    return finish(name, (1, 1, 1), mat, rotation)


def legs(m, heavy):
    w = .32 if heavy else .18
    for side in (-1, 1):
        y = side * (.34 if heavy else .23)
        box('Grave boot', (.13, y, .2), (w + .14, w * .67, .2), m['dark'])
        box('Shin plates', (.02, y, .54), (w, w * .62, .24), m['metal'])
        gem('Knee cap', (.18, y, .7), (w * .8, w, .18), m['copper' if heavy else 'sand'])


def kite():
    m = reset()
    legs(m, False)
    box('Belt', (0, 0, .85), (.23, .33, .1), m['dark'])
    gem('Gliders tunic', (0, 0, 1.19), (.32, .41, .47), m['linen'])
    gem('Hood', (.06, 0, 1.73), (.28, .31, .33), m['sand'])
    box('Glowing goggles', (.285, 0, 1.76), (.08, .24, .09), m['blue'])
    for side in (-1, 1):
        gem('Wing hinge', (-.22, side * .35, 1.30), (.27, .2, .2), m['copper'])
        gem('Canvas wing', (-.42, side * .58, 1.15), (.48, .40, .105), m['pale'], (side * .34, -.20, side * -.62))
        box('Sleeve', (.16, side * .42, 1.11), (.25, .13, .18), m['dark'], (0, .32, 0))
    box('Lance shaft', (.47, -.55, 1.06), (.56, .075, .075), m['metal'])
    gem('Lance prism', (.99, -.55, 1.06), (.30, .13, .17), m['blue'])
    gem('Coat tails', (-.21, 0, .69), (.37, .35, .2), m['sand'])
    export('kite')


def anvil():
    m = reset()
    legs(m, True)
    box('Utility sash', (0, 0, .81), (.37, .53, .17), m['dark'])
    gem('Iron cuirass', (0, 0, 1.25), (.51, .63, .56), m['metal'])
    gem('Chest sigil', (.44, 0, 1.31), (.17, .22, .27), m['bright'])
    box('Forge helmet', (.10, 0, 1.90), (.32, .36, .29), m['dark'])
    box('Helmet visor', (.405, 0, 1.93), (.09, .32, .075), m['bright'])
    for side in (-1, 1):
        gem('Copper pauldrons', (0, side * .57, 1.59), (.41, .37, .28), m['copper'])
        box('Gauntlet', (.22, side * .62, 1.10), (.30, .20, .23), m['metal'])
    box('Hammer haft', (.43, -.72, 1.24), (.10, .11, .64), m['sand'], (0, .45, 0))
    box('Cast iron hammer', (.68, -.73, 1.78), (.43, .28, .26), m['dark'])
    box('Hammer striking face', (.99, -.73, 1.78), (.17, .33, .29), m['copper'])
    export('anvil')


def spire():
    m = reset()
    taper('Gate foundation', (0, 0, .16), 1.38, .32, m['stone'], 1.18, 8)
    taper('Gate pedestal', (0, 0, .72), .84, 1.0, m['dark'], .58, 6)
    for side in (-1, 1):
        box('Tuning fork', (0, side * .63, 1.57), (.23, .20, 1.06), m['metal'], (side * .29, 0, .23))
    gem('Heartstone', (0, 0, 1.91), (.41, .41, .76), m['pale'])
    export('spire')


def export(name):
    # Bake a single key and fill into the vertex colors. Join for one draw call.
    light = Vector((.52, -.48, 1)).normalized()
    objects = list(bpy.context.scene.objects)
    for obj in objects:
        palette = obj.data.materials[0].diffuse_color
        paint = obj.data.color_attributes.new(name='Paint', type='FLOAT_COLOR', domain='CORNER')
        rotation = obj.rotation_euler.to_matrix()
        for face in obj.data.polygons:
            facing = max(0, (rotation @ face.normal).dot(light))
            brightness = .61 + .39 * facing
            for corner in face.loop_indices:
                paint.data[corner].color = (*(channel * brightness for channel in palette[:3]), 1)
        obj.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.join()
    mesh = bpy.context.object
    mesh.name = name.title()
    mesh.data.materials.clear()
    baked = bpy.data.materials.new('Painted metal and cloth')
    baked.use_nodes = True
    shader = baked.node_tree.nodes.get('Principled BSDF')
    color_node = baked.node_tree.nodes.new('ShaderNodeVertexColor')
    color_node.layer_name = 'Paint'
    baked.node_tree.links.new(color_node.outputs['Color'], shader.inputs['Base Color'])
    mesh.data.materials.append(baked)
    bpy.context.scene.cursor.location = (0, 0, 0)
    bpy.ops.object.origin_set(type='ORIGIN_CURSOR')
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    bpy.ops.export_scene.gltf(filepath=str(OUT / f'{name}.glb'), export_format='GLB', export_yup=True,
                              export_vertex_color='NAME', export_vertex_color_name='Paint')
    bpy.ops.wm.save_as_mainfile(filepath=str(OUT / f'{name}.blend'))


kite()
anvil()
spire()
