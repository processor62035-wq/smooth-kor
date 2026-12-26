import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import test from 'node:test';
import vm from 'node:vm';
const usage = readFileSync(new URL('./usage.js', import.meta.url), 'utf8').replace('export function', 'function');
const query = readFileSync(new URL('./query.js', import.meta.url), 'utf8');
const script = '(async () => {\n' + usage + '\nreturn await ' + query + ';\n})()';
async function run({origin = 'https://chatgpt.com', token = 'fixture-token', status = 200, body = {}, sessionAccount = 'fixture-account'} = {}) {
  const requests = [];
  const context = {location:{origin}, AbortSignal, fetch:async (path, options) => {
    requests.push({path,options});
    return {ok: status === 200, status, json:async () => path === '/api/auth/session' ? {accessToken:token,account:{id:sessionAccount}} : body};
  }};
  vm.createContext(context);
  const result = await vm.runInContext(script, context);
  return {result:JSON.parse(JSON.stringify(result)),requests,context};
}
const now = Math.floor(Date.now()/1000);
const body = {rate_limit:{primary_window:{used_percent:37,reset_at:now+300,limit_window_seconds:18000}}};
test('query returns numerical usage without exposing authentication or adding page globals', async () => {
  const x = await run({body});
  assert.equal(x.result.snapshot.windows[0].used_percent,37);
  assert.equal(x.requests[1].options.headers.Authorization,'Bearer fixture-token');
  assert.equal(x.requests[1].path,'/backend-api/wham/usage');
  assert.equal(JSON.stringify(x.result).includes('fixture-token'),false);
  assert.equal(JSON.stringify(x.result).includes('fixture-account'),false);
  assert.equal(x.context.snapshotFromUsage,undefined);
});
test('wrong origins and signed-out sessions never fetch usage', async () => {
  const wrong = await run({origin:'https://chatgpt.com.evil.example'});
  assert.equal(wrong.requests.length,0);
  assert.equal(wrong.result.error,'login');
  const signedOut = await run({token:null});
  assert.equal(signedOut.requests.length,1);
  assert.equal(signedOut.result.error,'login');
});
test('unsupported plans and blocked authentication do not produce a usage percentage', async () => {
  assert.deepEqual((await run({body:{}})).result,{error:'unavailable'});
  assert.deepEqual((await run({status:401})).result,{error:'login'});
  assert.deepEqual((await run({status:403})).result,{error:'login'});
  assert.deepEqual((await run({status:500})).result,{error:'failed'});
});
