"""Vertex colours on every material of an exported model.

Blender 5.2's glTF exporter writes a mesh's colours for its first material and plain white for the others: it looks the
others up under the attribute's own name where it wants 'COLOR_0' (primitive_extract.py, `materials_use_vc`). So `wire`
names the attribute that, and builds the multiply into every material, which export_vertex_color='MATERIAL' asks for.
Call it right before the export."""
import bpy


def wire():
    wears = set()
    for me in bpy.data.meshes:
        if me.users and me.color_attributes.active_color:
            me.color_attributes.active_color.name = 'COLOR_0'
            wears |= {m.name for m in me.materials if m is not None}
    for name in sorted(wears):
        nt = bpy.data.materials[name].node_tree
        bs = next((n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED'), None)
        if bs is None or any(n.type == 'VERTEX_COLOR' for n in nt.nodes):
            continue
        base = bs.inputs['Base Color']
        mix = nt.nodes.new('ShaderNodeMix')
        mix.data_type, mix.blend_type = 'RGBA', 'MULTIPLY'
        mix.inputs[0].default_value = 1.
        if base.links:
            nt.links.new(base.links[0].from_socket, mix.inputs[6])
        else:
            mix.inputs[6].default_value = base.default_value
        colour = nt.nodes.new('ShaderNodeVertexColor')
        colour.layer_name = 'COLOR_0'
        nt.links.new(colour.outputs[0], mix.inputs[7])
        nt.links.new(mix.outputs[2], base)
