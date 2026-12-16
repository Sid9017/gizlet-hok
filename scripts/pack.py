"""Write a Gizlet package from an explicitly staged directory."""
import hashlib
import json
from pathlib import Path
import sys
import tomllib
import zipfile


def package(target, source, spec_path):
    with spec_path.open('rb') as spec:
        metadata = tomllib.load(spec)
    entry, = [p for p in metadata['packages'] if p['target'] == target]
    properties = ('id', 'name', 'names', 'version', 'kind', 'description', 'descriptions', 'runtime', 'color')
    manifest = {'schema': 3, **{key: metadata[key] for key in properties}, **entry, 'icon': 'icon.png'}
    if not source.joinpath(entry['entry']).is_file():
        raise SystemExit(f"Missing package entry {entry['entry']}")
    files = {p.relative_to(source).as_posix(): p.read_bytes() for p in source.rglob('*') if p.is_file()}
    files['icon.png'] = (spec_path.parent / metadata['icon']).read_bytes()
    files['manifest.json'] = (json.dumps(manifest, ensure_ascii=False, indent=2) + '\n').encode()
    checksums = ''.join(f'{hashlib.sha256(data).hexdigest()}  {name}\n' for name, data in sorted(files.items()))
    output = Path('dist') / '{id}-{version}-{target}-{tier}.gzl'.format(**manifest)
    output.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(output, 'w', zipfile.ZIP_DEFLATED, allowZip64=False) as archive:
        for name, data in sorted(files.items()):
            info = zipfile.ZipInfo(name)
            mode = 0o755 if name == entry['entry'] and target != 'wasm32-unknown-emscripten' else 0o644
            info.external_attr = mode << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, data)
        archive.writestr('CHECKSUMS', checksums)
    print(output)


if __name__ == '__main__':
    package(sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3] if len(sys.argv) > 3 else "gizlet.toml"))
