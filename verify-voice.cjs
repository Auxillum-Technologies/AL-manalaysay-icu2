const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');
const el = () => ({
  value: '', maxLength: 2000, hidden: true, classList: {remove() {}},
  setAttribute(k,v) {this[k]=v}, addEventListener(k,v) {this[k]=v}
});
const nodes = {};
const document = {...el(),getElementById(id) {return nodes[id] ||= el()}};
const window = {...el(),isSecureContext:true};
const ctx = vm.createContext({document,window,navigator:{language:'en-PH'},setTimeout,clearTimeout});
vm.runInContext(fs.readFileSync('chatbot.js','utf8'),ctx);
const input = document.getElementById('chatbotInput');
const mic = document.getElementById('chatbotMic');
const send = document.getElementById('chatbotSendBtn');
ctx.initVoiceInput(input);
assert(mic.hidden);
let rec;
window.webkitSpeechRecognition = class {
  start(){rec=this;this.onstart()}
  abort(){this.onend()}
  stop(){this.onend()}
  speak(transcript,isFinal=true){this.onresult({results:[{0:{transcript},isFinal}]})}
};
ctx.initVoiceInput(input);
assert(!mic.hidden);
input.value='Explain';
mic.click();
assert(send.disabled && input.readOnly);
rec.speak('dop',false);
ctx.sendChatMessage();
assert.equal(input.value,'Explain');
rec.speak('dopamine');
assert.equal(input.value,'Explain dopamine');
assert(!send.disabled && !input.readOnly);
mic.click();
rec.onerror({error:'not-allowed'});
assert.match(nodes.chatbotVoiceStatus.textContent,/Allow/);
mic.click();mic.click();
assert(!send.disabled);
mic.click();ctx.closeChatbot();rec.speak('late');
assert.equal(input.value,'Explain dopamine');
mic.click();document.hidden=true;document.visibilitychange();
assert(!input.readOnly);
input.value='a'.repeat(1999);
mic.click();rec.speak('extra');
assert.equal(input.value.length,1999);
console.log('Voice tests passed');
