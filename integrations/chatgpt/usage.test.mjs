import {readFileSync} from 'node:fs';
import test from 'node:test';
import assert from 'node:assert/strict';
// Data URL lets this pure browser module run under Node without changing package scope.
const {snapshotFromUsage} = await import('data:text/javascript;base64,' + Buffer.from(readFileSync(new URL('./usage.js', import.meta.url))).toString('base64'));
const now = 2000000;
const window = (used = 42) => ({used_percent: used, reset_at: now + 200, limit_window_seconds: 18000});
test('copies actual shared and model limits, excluding credentials and unrelated data', () => {
  const value = snapshotFromUsage({accessToken: 'never forward', rate_limit: {primary_window: window(), secondary_window: {...window(81), limit_window_seconds: 604800}}, additional_rate_limits: [{limit_name: 'GPT model', rate_limit: {primary_window: window(99)}}]}, now);
  assert.deepEqual(value.windows.map(w => w.used_percent), [42, 81, 99]);
  assert.equal(value.windows[2].label, 'GPT model');
  assert.equal(JSON.stringify(value).includes('accessToken'), false);
  assert.deepEqual(Object.keys(value).sort(), ['captured_at', 'version', 'windows']);
});
test('does not invent quotas when data is unavailable', () => {
  for (const value of [{}, {rate_limit: {}}, {rate_limit: {primary_window: window(101)}}, {rate_limit: {primary_window: window('42')}}]) assert.throws(() => snapshotFromUsage(value, now));
});
test('preserves zero usage and a reached limit as different valid values', () => {
  const value = snapshotFromUsage({rate_limit: {primary_window: window(0), secondary_window: window(100)}}, now);
  assert.deepEqual(value.windows.map(w => w.used_percent), [0,100]);
});
