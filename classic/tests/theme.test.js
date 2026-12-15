import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import vm from 'node:vm';
const source=await readFile(new URL('../theme.js',import.meta.url),'utf8');
function start({saved=null,dark=false,denied=false}={}){
 const storage=new Map(saved?[['it-organizer.appearance',saved]]:[]),root={dataset:{}},listeners={};
 const media={matches:dark,addEventListener:(_,fn)=>{media.change=fn;}};
 const document={documentElement:root,querySelector:()=>null,querySelectorAll:()=>[],addEventListener:(name,fn)=>{listeners[name]=fn;}};
 const window={matchMedia:()=>media};
 vm.runInNewContext(source,{window,document,localStorage:{getItem:key=>{if(denied)throw Error('Unavailable');return storage.get(key);},setItem:(key,value)=>{if(denied)throw Error('Unavailable');storage.set(key,value);}}});
 return {theme:window.organizerTheme,root,storage,media,listeners};
}
test('appearance follows system until explicitly chosen and restores that choice after restart',()=>{
 const s=start({dark:false});assert.equal(s.root.dataset.theme,'light');
 s.media.matches=true;s.media.change();assert.equal(s.root.dataset.theme,'dark');
 s.theme.set('light');s.media.change();assert.equal(s.root.dataset.theme,'light');
 assert.deepEqual([...s.storage.keys()],['it-organizer.appearance']);
 assert.equal(start({saved:s.storage.get('it-organizer.appearance'),dark:true}).root.dataset.theme,'light');
});
test('storage failure and invalid stored theme never prevent opening or switching the application',()=>{
 const s=start({saved:'<script>',dark:true,denied:true});assert.equal(s.theme.get(),'dark');
 s.theme.set('light');assert.equal(s.root.dataset.theme,'light');s.theme.set('invalid');assert.equal(s.theme.get(),'light');
 assert.match(s.theme.controls(),/data-theme="light" aria-pressed="true"/);
});
