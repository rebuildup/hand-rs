"""Package the built, self-contained viewer with its third-party notices."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

dest = Path('demo/hand-motion.zip')
dest.parent.mkdir(exist_ok=True)
with ZipFile(dest, 'w') as archive:
    for src in [Path('dist/hand-motion.html'), Path('LICENSE'), *sorted(Path('notices').glob('*'))]:
        if src.is_dir():
            continue
        path = src.name if src.suffix == '.html' else src.as_posix()
        entry = ZipInfo(path)
        entry.external_attr = 0o100644 << 16
        archive.writestr(entry, src.read_bytes(), compress_type=ZIP_DEFLATED, compresslevel=9)
