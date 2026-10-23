import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {emptyData,validData} from '../model.js';

test('new workspaces contain no records and do not share mutable arrays',()=>{
 const first=emptyData(),second=emptyData();
 assert.ok(validData(first));assert.deepEqual(first,{version:1,servers:[],keys:[]});
 first.servers.push({name:'Own server'});assert.equal(second.servers.length,0);
});
test('production frontend cannot initialize sample records or present a demo choice',async()=>{
 const [model,app,gate]=await Promise.all(['model.js','app.js','gate.js'].map(name=>readFile(new URL('../'+name,import.meta.url),'utf8')));
 assert.doesNotMatch(model,/SHA256:demo-|srv-apps|initialData/);
 assert.doesNotMatch(app,/initialData|firstStart.*demo/);
 assert.doesNotMatch(gate,/name="start"|Demo ansehen|Leer beginnen/);
});
