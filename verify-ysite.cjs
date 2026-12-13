const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict');
const ctx={document:{addEventListener(){}}};
vm.runInNewContext(fs.readFileSync('chatbot.js','utf8')+';this.names=lineDrugs;this.db=lineEvidence',ctx);
const ask=ctx.lineQuestion;
for(const [i,a] of ctx.names.entries()) for(const b of ctx.names.slice(i+1)){
 const r=ask(a+' Y-site '+b);
 assert.equal(r,ask(b+' same IV line '+a));
 assert(r.includes(a+' + '+b),r);
}
const q='Is norepinephrine incompatible with potassium in the same line using the Y port?';
assert.match(ask(q),/^Which potassium/);
assert.match(ask('yes',[{content:q},{content:ask(q)}]),/columns/);
assert.match(ask('KCl Y port regular insulin'),/682/);
assert.match(ask('Lasix compatible with milrinone'),/disagree/);
assert.match(ask('norepi KCl and insulin regular same line'),/Three/);
assert.equal(ask('dopamine indication'),null);
console.log('496 pairs in both orders and follow-ups passed');
