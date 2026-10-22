import { copyFile, mkdir, chmod, readdir, writeFile, rename } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
const root=fileURLToPath(new URL('../',import.meta.url));
if(process.platform!=='linux'){console.log('Direktstart-Paket wird auf dieser Plattform nicht erzeugt.');process.exit(0);}
const out=join(root,'output/linux');
await mkdir(out,{recursive:true});
const staged=join(out,`.IT-Organizer-Pro-${process.pid}.tmp`);
await copyFile(join(root,'src-tauri/target/release/it-organizer-pro'),staged);
await chmod(staged,0o755);
await rename(staged,join(out,'IT-Organizer-Pro'));
const rpms=await readdir(join(root,'src-tauri/target/release/bundle/rpm'));
for(const rpm of rpms.filter(name=>name.endsWith('.rpm'))){await copyFile(join(root,'src-tauri/target/release/bundle/rpm',rpm),join(out,rpm.replaceAll(' ','-')));}
const quoted = value => '"'+value.replace(/[\\"`$]/g,char=>'\\'+char)+'"';
const launcher=`[Desktop Entry]\nVersion=1.0\nType=Application\nName=IT-Organizer Pro\nComment=Server, Zugänge und Dokumentation auf deinem Gerät\nExec=${quoted(join(out,'IT-Organizer-Pro'))}\nIcon=${join(root,'src-tauri/icons/128x128.png')}\nTerminal=false\nCategories=Utility;\nStartupNotify=true\n`;
await writeFile(join(out,'IT-Organizer Pro.desktop'),launcher,{mode:0o755});
await writeFile(join(root,'IT-Organizer Pro.desktop'),launcher,{mode:0o755});
console.log(`Desktop-App und RPM bereit: ${out}`);
