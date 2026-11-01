"""Package native runners' binaries; never include user data or signing keys."""
import argparse, json, os, pathlib, plistlib, shutil, subprocess, sys, zipfile
root=pathlib.Path(__file__).resolve().parents[2]
parser=argparse.ArgumentParser()
parser.add_argument('platform')
parser.add_argument('--output-root',type=pathlib.Path,default=root/'native/output')
parser.add_argument('--publish-dir',type=pathlib.Path,default=root/'native/output/publish')
parser.add_argument('--rust-root',type=pathlib.Path,default=root)
parser.add_argument('--cargo-home',type=pathlib.Path)
parser.add_argument('--code-commit')
args=parser.parse_args()
platform=args.platform
windows=platform.startswith('windows');mac=platform.startswith('macos')
suffix='.exe' if windows else ''
out=args.output_root/platform
if out.exists() and any(out.iterdir()):
    parser.error('Package output is not empty. Choose a fresh --output-root; existing files may contain local data.')
rust_output='x86_64-pc-windows-msvc/release' if windows else 'release'
rust_binaries=[args.rust_root/f'native/frontend/target/{rust_output}/it-organizer-native{suffix}',args.rust_root/f'native/migration/target/{rust_output}/itop-legacy-import{suffix}',args.rust_root/f'native/migration/target/{rust_output}/itop-key-export{suffix}',args.rust_root/f'native/migration/target/{rust_output}/itop-team-crypto{suffix}']
if any(marker in rust_binaries[0].read_bytes() for marker in [b'ITOP_UI_CLIPBOARD_TEST',b'ui-test-passphrase-only',b'ITOP_UI_TEAM_CONFIG',b'ITOP_UI_COMPARISON_CONFIG',b'ITOP_UI_LARGE_RPC_REPORT',b'ITOP_UI_SYSTEM_THEME_CONFIG']):
    parser.error('UI-test frontend must never be distributed.')
if windows:subprocess.run([sys.executable,str(root/'native/scripts/check-windows-runtime.py'),*map(str,rust_binaries)],check=True)
out.mkdir(parents=True,exist_ok=True)
app=out/'IT-Organizer Pro.app' if mac else out/'IT-Organizer-Pro'
binaries=app/'Contents/MacOS' if mac else app
binaries.mkdir(parents=True,exist_ok=True)
for path in args.publish_dir.iterdir():
    if path.is_file() and path.suffix != '.pdb': shutil.copy2(path,binaries/path.name)
for source,name in zip(rust_binaries,['IT-Organizer-Pro','itop-legacy-import','itop-key-export','itop-team-crypto']):shutil.copy2(source,binaries/(name+suffix))
if not windows and not mac:
    shutil.copy2(root/'assets/app-icon/icon-256.png',binaries/'icon.png')
shutil.copy2(root/'native/README.md',out/'LIESMICH.md')
for name in ['MANUAL-ACCEPTANCE.md','VALIDATION.md']:shutil.copy2(root/'native'/name,out/name)
shutil.copy2(root/'docs/NATIVE-1.1.0-TESTLAB.md',out/'TESTLAB.md')
validation=out/'VALIDATION.md'
validation.write_text(validation.read_text().replace('../docs/NATIVE-1.1.0-TESTLAB.md','TESTLAB.md'))
licenses=out/'licenses';licenses.mkdir(exist_ok=True)
for name in ['LICENSE','SourceCodePro-LICENSE.md','UnicodeFallback-OFL.txt','NotoEmoji-OFL.txt']:shutil.copy2(root/'assets/fonts'/name,licenses/name)
if mac:
    resources=app/'Contents/Resources';resources.mkdir(exist_ok=True)
    shutil.copy2(root/'assets/app-icon/it-organizer.icns',resources/'icon.icns')
    with (app/'Contents/Info.plist').open('wb') as stream:
        plistlib.dump(dict(CFBundleExecutable='IT-Organizer-Pro',CFBundleIdentifier='de.stickelbroeck.itorganizer.native',CFBundleName='IT-Organizer Pro',CFBundleVersion='1.1.0',CFBundleShortVersionString='1.1.0',CFBundlePackageType='APPL',CFBundleIconFile='icon.icns',NSHighResolutionCapable=True,LSMinimumSystemVersion='13.0'),stream)
    # Signing the main executable also seals its bundle. Sign all nested code first,
    # then sign the bundle (and its main executable) once, independently of directory order.
    for file in sorted(binaries.iterdir()):
        if file.suffix=='.dylib' or file.name in ['Organizer.Backend','itop-legacy-import','itop-key-export','itop-team-crypto']:
            subprocess.run(['codesign','--force','--sign','-',str(file)],check=True)
    subprocess.run(['codesign','--force','--sign','-',str(app)],check=True)
    subprocess.run(['codesign','--verify','--deep','--strict',str(app)],check=True)
(out/'build-status.json').write_text(json.dumps(dict(version='1.1.0',platform=platform,manualPlatformTest=False,publisherSignature='ad-hoc; not notarized' if mac else 'unsigned',architecture='C#/.NET 10 backend; Rust/egui frontend'),indent=2))
commit=args.code_commit or subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
(out/'BUILD-INFO.json').write_text(json.dumps(dict(codeCommit=commit,platform=platform,completionScope='development-preview',completePlatformAcceptance=False),indent=2)+'\n')
license_env=dict(os.environ)
if args.cargo_home:license_env['CARGO_HOME']=str(args.cargo_home)
subprocess.run([sys.executable,str(root/'native/scripts/collect-licenses.py'),str(licenses/'THIRD-PARTY-NOTICES.txt')],check=True,env=license_env)
with zipfile.ZipFile(out.with_suffix('.zip'),'w',zipfile.ZIP_DEFLATED) as archive:
    for path in out.rglob('*'):
        if path.is_file():archive.write(path,path.relative_to(out.parent))
