function pickFile(accept=''){return new Promise(resolve=>{const input=document.createElement('input');input.type='file';input.accept=accept;input.onchange=()=>resolve(input.files[0]||null);input.oncancel=()=>resolve(null);input.click();});}
function download(bytes,name,type){const blob=new Blob([bytes],{type}),url=URL.createObjectURL(blob),a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);return true;}
function from64(value){const raw=atob(value);return Uint8Array.from(raw,c=>c.charCodeAt(0));}
function to64(buffer){let result='';const data=new Uint8Array(buffer);for(let i=0;i<data.length;i+=8192)result+=String.fromCharCode(...data.subarray(i,i+8192));return btoa(result);}
export async function webInvoke(command,args={}){
 if(command==='copy_text'){await navigator.clipboard.writeText(args.text);return;}
 if(command==='pick_text_file'){const file=await pickFile(args.kind==='ssh'?'':'.json');if(!file)return null;if(file.size>5_000_000)throw new Error('Datei ist zu groß.');return file.text();}
 if(command==='export_catalog')return download(args.json,'it-organizer-katalog.json','application/json');
 if(command==='export_text_file')return download(args.text,args.kind==='public-key'?'id_export.pub':'it-organizer-einzelpaket.json','text/plain');
 if(command==='import_ssh_key'){const file=await pickFile();if(!file)return null;if(file.size>500_000)throw new Error('Schlüsseldatei ist zu groß.');args={...args,text:await file.text(),filename:file.name};}
 if(command==='preview_full_backup'){const file=await pickFile('.itbackup,.age');if(!file)return null;if(file.size>25_000_000)throw new Error('Sicherung ist größer als 25 MB.');args={...args,base64:to64(await file.arrayBuffer())};}
 const response=await fetch(new URL('api/invoke',document.baseURI),{method:'POST',credentials:'same-origin',headers:{'Content-Type':'application/json','X-IT-Organizer':'1'},body:JSON.stringify({command,args})});
 let result;try{result=await response.json();}catch{throw new Error('Webdienst nicht erreichbar.');}
 if(!response.ok||result.error)throw new Error(result.error||'Anfrage fehlgeschlagen.');
 if(result.file)return download(from64(result.file.base64),result.file.name,result.file.mime);
 return result.value;
}
