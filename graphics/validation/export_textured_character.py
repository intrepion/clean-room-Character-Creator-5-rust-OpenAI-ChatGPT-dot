"""One-command, non-overwriting optional texture export for Formwright projects.

This development exporter uses the original Rust GLBs and already available
NumPy/Pillow diagnostic tools. It does not modify the project or runtime.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
KINDS = {'static': 'export_character', 'rigged': 'export_rigged',
         'expression': 'export_expression_rigged'}
FINISHES = ('base', 'roughness', 'pigment', 'combined')


def rust_export(example, project, output):
    subprocess.run(['cargo', 'run', '--manifest-path',
                    str(ROOT / 'graphics' / 'Cargo.toml'), '--locked', '--release',
                    '--example', example, '--', str(project), str(output)],
                   cwd=ROOT, check=True, stdout=sys.stderr)


def build_pipeline(snapshot, scratch, kind, finish, compact):
    # Lazy imports make transaction tests independent of the image stack.
    from paint_atlas import export as paint
    from bake_skin_texture import bake
    from verify_baked_skin import verify as verify_bake
    from transfer_skin_atlas import transfer
    from verify_character_atlas import verify as verify_atlas
    from attach_character_skin import attach
    from verify_textured_character import verify as verify_texture
    from compact_character_textures import compact as pack
    from verify_compact_character import verify as verify_pack

    neutral = scratch / 'neutral.formwright'
    subprocess.run(['cargo', 'run', '--locked', '--quiet', '-p',
                    'formwright-headless', '--', 'new', str(neutral)],
                   cwd=ROOT, check=True, stdout=sys.stderr)
    neutral_glb = scratch / 'neutral.glb'
    canonical = scratch / 'canonical-paint.glb'
    tinted = scratch / 'tinted.glb'
    paint_tinted = scratch / 'paint-tinted.glb'
    baked = scratch / 'paint-baked.glb'
    original = scratch / 'character.glb'
    atlas = scratch / 'character-atlas.glb'
    textured = scratch / 'character-textured.glb'
    rust_export('export_body', neutral, neutral_glb)
    rust_export('export_tinted_cage', snapshot, tinted)
    paint(neutral_glb, tinted, paint_tinted)
    bake(paint_tinted, baked, complete_footprints=True)
    verify_bake(paint_tinted, baked)
    rust_export(KINDS[kind], snapshot, original)
    try:
        transfer(tinted, paint_tinted, original, atlas)
    except ValueError as error:
        if kind == 'static' and 'cut triangles do not match cage' in str(error):
            raise ValueError('Static texture transfer requires an unposed character; '
                             'choose --kind rigged or expression to retain a pose.') from error
        raise
    verify_atlas(original, atlas, paint_tinted)
    attach(original, atlas, paint_tinted, baked, textured)
    verify_texture(atlas, baked, textured)
    result = textured
    if finish != 'base':
        paint(neutral_glb, neutral_glb, canonical)
        result = scratch / f'character-{finish}.glb'
    if finish in ('pigment', 'combined'):
        from skin_mottling import bake as make_pigment
        from attach_skin_mottling import attach as add_pigment
        from verify_skin_mottling import verify_field, verify_character
        pigment = scratch / 'pigment-field.npz'
        pigmented = scratch / 'character-pigment.glb'
        make_pigment(canonical, pigment)
        verify_field(canonical, pigment)
        add_pigment(canonical, paint_tinted, pigment, atlas, baked, textured, pigmented)
        verify_character(textured, pigmented, canonical, pigment)
        if finish == 'pigment':
            result = pigmented
    if finish in ('roughness', 'combined'):
        from skin_roughness import bake as make_roughness
        from attach_skin_roughness import attach as add_roughness, attach_pigmented
        from verify_character_roughness import verify as verify_roughness
        roughness = scratch / 'roughness.png'
        make_roughness(canonical, roughness)
        if finish == 'combined':
            attach_pigmented(canonical, paint_tinted, roughness, atlas, baked, textured,
                             pigment, pigmented, result)
            verify_roughness(pigmented, result, roughness)
        else:
            add_roughness(canonical, paint_tinted, roughness, atlas, baked, textured, result)
            verify_roughness(textured, result, roughness)

    compacted = False
    if compact:
        packed = scratch / 'character-packed.glb'
        try:
            pack(result, packed)
        except ValueError as error:
            if str(error) != 'no net GLB size savings; keep the original' or os.path.lexists(packed):
                raise
        else:
            verify_pack(result, packed)
            result = packed
            compacted = True
    if kind != 'static':
        posed = scratch / 'posed-static.glb'
        rust_export('export_character', snapshot, posed)
        if kind == 'rigged':
            from verify_textured_rig_pose import verify as verify_pose
            verify_pose(posed, original, result)
        else:
            from verify_textured_expression import check as verify_expression
            verify_expression(posed, original, result)
    subprocess.run(['node', str(TOOLS / 'validate.mjs'), str(result)],
                   cwd=ROOT, check=True, stdout=sys.stderr)
    return result, {'compacted': compacted}


def export_project(project, output, kind, finish, compact, *, build=build_pipeline):
    project, output = Path(project), Path(output)
    if kind not in KINDS or finish not in FINISHES:
        raise ValueError('Unsupported export kind or finish')
    if output.suffix.lower() != '.glb':
        raise ValueError('Output must use a .glb extension')
    if os.path.lexists(output):
        raise FileExistsError(output)
    if not output.parent.is_dir():
        raise FileNotFoundError(output.parent)
    # Read exactly once; subsequent stages consume only the immutable copy.
    project_bytes = project.read_bytes()
    with tempfile.TemporaryDirectory(prefix='.formwright-texture-', dir=output.parent) as temp:
        scratch = Path(temp).resolve()
        snapshot = scratch / 'snapshot.formwright'
        snapshot.write_bytes(project_bytes)
        result, details = build(snapshot, scratch, kind, finish, compact)
        result = Path(result)
        if result.is_symlink() or result.resolve().parent != scratch or not result.is_file():
            raise ValueError('Exporter did not return an owned verified file')
        data = result.read_bytes()
        if not data.startswith(b'glTF'):
            raise ValueError('Verified output is not a GLB')
        with result.open('r+b') as file:
            os.fsync(file.fileno())
        # A hard link is an atomic no-replacement publication on a local
        # filesystem. It refuses a racing writer; no fallback may overwrite.
        os.link(result, output)
        return {**details, 'kind': kind, 'finish': finish, 'bytes': len(data),
                'project_sha256': hashlib.sha256(project_bytes).hexdigest(),
                'glb_sha256': hashlib.sha256(data).hexdigest()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('project', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--kind', choices=KINDS, default='rigged')
    parser.add_argument('--finish', choices=FINISHES, default='base')
    parser.add_argument('--compact', action='store_true')
    args = parser.parse_args()
    try:
        print(json.dumps(export_project(args.project, args.output, args.kind, args.finish, args.compact)))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f'Texture export failed: {error}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
