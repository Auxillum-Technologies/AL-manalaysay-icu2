const fs = require('node:fs');
const assert = require('node:assert/strict');
const api = require('./api/chat');
const scenarios = fs.readFileSync('reference/clinical-scenarios.md','utf8');
const seen = new Set();
(async () => {
  for (const block of scenarios.split('## Conversation checks')[0].split('### ').slice(1)) {
    const id = block.split(' ')[0];
    const prompts = block.split('\n').filter(x=>x.startsWith('- ')).map(x=>x.slice(2));
    assert.equal(prompts.length,5);
    for (const content of prompts) {
      assert(!seen.has(content));
      seen.add(content);
      let result = '';
      const res = {setHeader(){},end(t){result=t},write(t){result+=t}};
      await api({method:'POST',headers:{},body:{messages:[{role:'user',content}]}},res);
      assert(result.includes(id),content+' '+result.slice(0,80));
      assert.match(result,/Davis’s Drug Guide for Nurses|Oxford Handbook of Dialysis/);
    }
  }
  assert.equal(seen.size,310);
  console.log('310 questions returned the expected record and book');
})().catch(e=>{console.error(e);process.exitCode=1});
