import './check-licenses.mjs';
import { copyAssets, writeNotices } from './copy-assets.mjs';
import {mkdir,copyFile,readFile,writeFile,rm} from 'node:fs/promises';
const out=new URL('../web/public/',import.meta.url);await rm(out,{recursive:true,force:true});await mkdir(out,{recursive:true});
await copyFile(new URL('../../LICENSE',import.meta.url),new URL('LICENSE',out));
for(const name of ['index.html','styles.css','icons.js', 'app.js','model.js','native.js','features.js','gate.js','web-bridge.js','transfers.js',
 'theme.js','save-state.js','import-impact.js','workflows.js','productivity.js']){
 const source=await readFile(new URL('../'+name,import.meta.url),'utf8');
 const text=source.replaceAll('"/assets/','"assets/').replaceAll("'/assets/","'assets/").replaceAll('href="/styles.css"','href="styles.css"')
   .replaceAll('src="/app.js"','src="app.js"').replaceAll('src="/theme.js"','src="theme.js"');
 await writeFile(new URL(name,out),text);
}
await copyAssets(out);
await writeNotices(out);
