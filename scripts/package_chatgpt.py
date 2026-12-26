"""Package the Windows executables and the browser/native bridge together."""
from pathlib import Path
import hashlib
import sys
import zipfile

root = Path(__file__).resolve().parent.parent
build = Path(sys.argv[1] if len(sys.argv) > 1 else root / 'target/release').resolve()
source = root / 'integrations/chatgpt'
files = {
    'smooth.exe': build / 'smooth.exe',
    'smooth-chatgpt-bridge.exe': build / 'smooth-chatgpt-bridge.exe',
    'LICENSE': root / 'LICENSE',
}
for name in ('Install.ps1', 'Uninstall.ps1', 'README.md', 'origin.txt'):
    files[name] = source / name
for name in ('manifest.json', 'background.js', 'usage.js'):
    files[f'extension/{name}'] = source / 'extension' / name
sums = ''.join(f'{hashlib.sha256(path.read_bytes()).hexdigest()}  {name}\n' for name, path in sorted(files.items()))
with zipfile.ZipFile(build / 'smooth-chatgpt.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    for name, path in files.items():
        archive.write(path, name)
    archive.writestr('SHA256SUMS', sums)
print(build / 'smooth-chatgpt.zip')
