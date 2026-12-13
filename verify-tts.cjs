const vm = require('node:vm');
const fs = require('node:fs');
const assert = require('node:assert/strict');
const events = [];
const ctx = vm.createContext({
  document:{addEventListener(){},getElementById(){return null}},
  Audio:class {play(){events.push('play')} pause(){events.push('pause')}},
  window:{speechSynthesis:{getVoices:()=>[]}},
  URL,AbortController,setTimeout,clearTimeout,
  fetch: async (url,opts) => {
    assert.equal(url,'/api/tts');
    const text = JSON.parse(opts.body).text;
    assert(text.length <= 240);
    events.push(text);
    return new Response('mock',{headers:{'Content-Type':'audio/wav'}});
  }
});
vm.runInContext(fs.readFileSync('chatbot.js','utf8'),ctx);
const content = 'Check the written answer. '.repeat(20);
const bubble = {cloneNode(){return {querySelectorAll:()=>[],textContent:content}},textContent:content};
const button = {};
const tick=()=>new Promise(resolve=>setImmediate(resolve));
(async()=>{
  assert.equal(events.length,0);
  assert.equal(ctx.speechChunks(content).join(' '),content.trim());
  ctx.readReply(button,bubble);
  await tick();
  assert.equal(events.at(-1),'play');
  vm.runInContext('playback.audio.onended()',ctx);
  await tick();
  assert.equal(events.length,4);
  ctx.stopReading();
  ctx.readReply(button,bubble);
  ctx.stopReading();
  await tick();
  assert.equal(events.at(-1),'pause');
  ctx.fetch=async()=>new Response('',{status:503});
  ctx.readReply(button,bubble);
  await tick();
  assert.equal(button.textContent,'Retry audio');
  console.log('Playback checks passed');
})().catch(e=>{console.error(e);process.exitCode=1});
