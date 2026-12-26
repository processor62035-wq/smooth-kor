import {readFileSync} from 'node:fs';
import test from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';
const {snapshotFromUsage} = await import('data:text/javascript;base64,' + Buffer.from(readFileSync(new URL('./usage.js', import.meta.url))).toString('base64'));
const source = readFileSync(new URL('./background.js', import.meta.url), 'utf8').replace("import {snapshotFromUsage} from './usage.js';", '') + '\nglobalThis.refreshForTest = refresh;';
function setup(usage, failNative = false) {
  const requests = [], payloads = [], storage = [], titles = [];
  const noop = async () => {};
  const context = {snapshotFromUsage, AbortSignal, fetch: async (url, options) => {
    requests.push({url, options});
    return {ok:true, json:async () => url.endsWith('/api/auth/session') ? {accessToken:'fixture-token-never-persist'} : usage};
  }, chrome: {
    alarms:{get:async () => ({}),create:noop,onAlarm:{addListener(){}}},
    runtime:{onInstalled:{addListener(){}},onStartup:{addListener(){}},sendNativeMessage:async (host, payload) => {
      assert.equal(host,'com.smooth.chatgpt'); payloads.push(payload);
      if (failNative) throw new Error('Native host not installed');
      return {ok:true};
    }},
    cookies:{get:async () => ({value:'fixture-account'})}, storage:{local:{set:async v => storage.push(v)}},
    action:{setBadgeText:noop,setBadgeBackgroundColor:noop,setTitle:async v => titles.push(v.title),onClicked:{addListener(){}}}
  }};
  vm.createContext(context); vm.runInContext(source, context);
  return {context,requests,payloads,storage,titles};
}
const now = Math.floor(Date.now()/1000);
const usage = {rate_limit:{primary_window:{used_percent:42,reset_at:now+300,limit_window_seconds:18000}}};
test('auth is used only on chatgpt.com and only normalized numerical data reaches native host', async () => {
  const x = setup(usage); await x.context.refreshForTest();
  assert.equal(x.requests.length, 2);
  assert.equal(x.requests[1].url, 'https://chatgpt.com/backend-api/wham/usage');
  assert.equal(x.requests[1].options.headers.Authorization, 'Bearer fixture-token-never-persist');
  assert.equal(x.payloads.length, 1);
  assert.equal(x.payloads[0].windows[0].used_percent, 42);
  assert.equal(JSON.stringify([x.payloads,x.storage,x.titles]).includes('fixture-token'), false);
  assert.equal(JSON.stringify([x.payloads,x.storage]).includes('fixture-account'), false);
});
test('missing provider data never sends a zero-usage placeholder', async () => {
  const x = setup({}); await x.context.refreshForTest();
  assert.equal(x.payloads.length, 0);
  assert.match(x.storage.at(-1).error,/데이터가 없습니다/);
});
test('native installation errors give a status without persisting authentication', async () => {
  const x = setup(usage, true); await x.context.refreshForTest();
  assert.match(x.storage.at(-1).error,/설치/);
  assert.equal(JSON.stringify(x.storage).includes('fixture-token'), false);
});
