import {mkdir,copyFile,readFile,writeFile,cp,rm} from 'node:fs/promises';
const out=new URL('../web/public/',import.meta.url);await rm(out,{recursive:true,force:true});await mkdir(out,{recursive:true});
for(const name of ['index.html','styles.css','app.js','model.js','native.js','features.js','gate.js','web-bridge.js','transfers.js']){
 let text=await readFile(new URL('../'+name,import.meta.url),'utf8');text=text.replaceAll('"/assets/','"assets/').replaceAll("'/assets/","'assets/").replaceAll('href="/styles.css"','href="styles.css"').replaceAll('src="/app.js"','src="app.js"');await writeFile(new URL(name,out),text);
}
await cp(new URL('../assets/',import.meta.url),new URL('assets/',out),{recursive:true});
