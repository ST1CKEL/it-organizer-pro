"""Package native runners' binaries; never include user data or signing keys."""
import json, os, pathlib, plistlib, shutil, subprocess, sys, zipfile
root=pathlib.Path(__file__).resolve().parents[2]
platform=sys.argv[1]
windows=platform.startswith('windows');mac=platform.startswith('macos')
suffix='.exe' if windows else ''
out=root/'native/output'/platform
out.mkdir(parents=True,exist_ok=True)
app=out/'IT-Organizer Pro.app' if mac else out/'IT-Organizer-Pro'
binaries=app/'Contents/MacOS' if mac else app
binaries.mkdir(parents=True,exist_ok=True)
for path in (root/'native/output/publish').iterdir():
    if path.is_file() and path.suffix != '.pdb': shutil.copy2(path,binaries/path.name)
rust_output='x86_64-pc-windows-msvc/release' if windows else 'release'
rust_binaries=[root/f'native/frontend/target/{rust_output}/it-organizer-native{suffix}',root/f'native/migration/target/{rust_output}/itop-legacy-import{suffix}',root/f'native/migration/target/{rust_output}/itop-key-export{suffix}',root/f'native/migration/target/{rust_output}/itop-team-crypto{suffix}']
if windows:subprocess.run([sys.executable,str(root/'native/scripts/check-windows-runtime.py'),*map(str,rust_binaries)],check=True)
for source,name in zip(rust_binaries,['IT-Organizer-Pro','itop-legacy-import','itop-key-export','itop-team-crypto']):shutil.copy2(source,binaries/(name+suffix))
shutil.copy2(root/'native/README.md',out/'LIESMICH.md')
for name in ['MANUAL-ACCEPTANCE.md','VALIDATION.md']:shutil.copy2(root/'native'/name,out/name)
shutil.copy2(root/'docs/NATIVE-1.1.0-TESTLAB.md',out/'TESTLAB.md')
validation=out/'VALIDATION.md'
validation.write_text(validation.read_text().replace('../docs/NATIVE-1.1.0-TESTLAB.md','TESTLAB.md'))
licenses=out/'licenses';licenses.mkdir(exist_ok=True)
for name in ['LICENSE','SourceCodePro-LICENSE.md']:shutil.copy2(root/'assets/fonts'/name,licenses/name)
if mac:
    resources=app/'Contents/Resources';resources.mkdir(exist_ok=True)
    shutil.copy2(root/'src-tauri/icons/icon.icns',resources/'icon.icns')
    with (app/'Contents/Info.plist').open('wb') as stream:
        plistlib.dump(dict(CFBundleExecutable='IT-Organizer-Pro',CFBundleIdentifier='de.stickelbroeck.itorganizer.native',CFBundleName='IT-Organizer Pro',CFBundleVersion='1.1.0',CFBundleShortVersionString='1.1.0',CFBundlePackageType='APPL',CFBundleIconFile='icon.icns',NSHighResolutionCapable=True,LSMinimumSystemVersion='13.0'),stream)
    for file in binaries.iterdir():
        if file.suffix=='.dylib' or file.name in ['IT-Organizer-Pro','Organizer.Backend','itop-legacy-import','itop-key-export','itop-team-crypto']:
            subprocess.run(['codesign','--force','--sign','-',str(file)],check=True)
    subprocess.run(['codesign','--force','--deep','--sign','-',str(app)],check=True)
    subprocess.run(['codesign','--verify','--deep','--strict',str(app)],check=True)
(out/'build-status.json').write_text(json.dumps(dict(version='1.1.0',platform=platform,manualPlatformTest=False,publisherSignature='ad-hoc; not notarized' if mac else 'unsigned',architecture='C#/.NET 10 backend; Rust/egui frontend'),indent=2))
subprocess.run([sys.executable,str(root/'native/scripts/collect-licenses.py'),str(licenses/'THIRD-PARTY-NOTICES.txt')],check=True)
with zipfile.ZipFile(out.with_suffix('.zip'),'w',zipfile.ZIP_DEFLATED) as archive:
    for path in out.rglob('*'):
        if path.is_file():archive.write(path,path.relative_to(out.parent))
