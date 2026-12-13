const fs=require('fs'),vm=require('vm'),assert=require('assert'),g=require('./lib/drug-reference'),api=require('./api/chat');
const ctx={document:{addEventListener(){}},assert};
vm.runInNewContext(fs.readFileSync('chatbot.js','utf8')+`
for(const id of Object.keys(PHARMACY_KB.monographs)){
 const html=pharmacyReferences('[[ref:'+id+']]',true);
 assert(html.includes('App guide'));
 if(id!=='basicFormulas')assert(html.includes('href="https://'));
}
for(const q of ['dopamine','heparin','furosemide compatible with amiodarone','sepsis','midazolam']){
 const ans=processPharmacyQuery(q);
 assert(ans.includes('[[ref:'),q);
 assert(pharmacyReferences(ans,false).includes('References'));
}
assert(!pharmacyReferences('[[ref:constructor]][[ref:madeup]]',true).includes('href'));
assert(pharmacyReferences('no source',true).includes('No verified'));
assert(pharmacyReferences('[[ref:amioLasix]]',true).includes('Table 3'));
this.reading=GUIDE_READING;
`,ctx);
let n=0;
for(let [id,[section,titles]] of Object.entries(ctx.reading)){
 const q=({isoket:'isosorbide dinitrate',ntg:'nitroglycerin',cordarone:'amiodarone',precedex:'dexmedetomidine',sodium:'hypertonic saline',potassium:'potassium chloride',nahco3:'sodium bicarbonate',mgso4:'magnesium sulfate'})[id]||id;
 const a=g.answerBasicInquiry(q);
 assert(a?.includes('References · Guide v2 §'+section),q);
 for(const t of titles)assert(a.includes('- '+t),q+' '+t);
 n++;
}
assert.equal(n,19);
assert.equal(g.answerBasicInquiry('is dopamine compatible with heparin'),null);
assert.equal(g.answerBasicInquiry('dopamine and dobutamine').match(/References · Guide/g).length,2);
assert(api._internal.buildSystemPrompt().includes('[[ref:KEY]]'));
console.log('OK',n)
