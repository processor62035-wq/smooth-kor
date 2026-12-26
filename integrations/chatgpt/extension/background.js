import {snapshotFromUsage} from './usage.js';

const ORIGIN = 'https://chatgpt.com';
const HOST = 'com.smooth.chatgpt';
let running = false;
async function json(path, headers = {}) {
  const response = await fetch(ORIGIN + path, {
    credentials: 'include', cache: 'no-store', redirect: 'error',
    headers: {Accept: 'application/json', ...headers}, signal: AbortSignal.timeout(15000)
  });
  if (!response.ok) throw new Error(`ChatGPT 조회 실패 (${response.status}). 브라우저에서 로그인 상태를 확인하세요.`);
  return response.json();
}
async function refresh() {
  if (running) return;
  running = true;
  try {
    // Authentication is short-lived and used only inside this extension's service worker.
    // No token, cookie, conversation or raw API response is stored or sent to the native host.
    const session = await json('/api/auth/session');
    if (typeof session.accessToken !== 'string' || !session.accessToken) {
      throw new Error('chatgpt.com에 로그인한 뒤 다시 클릭하세요.');
    }
    const headers = {Authorization: `Bearer ${session.accessToken}`};
    const account = await chrome.cookies.get({url: ORIGIN, name: '_account'});
    const accountId = account?.value || session.account?.id;
    if (accountId && /^[a-zA-Z0-9_-]{1,128}$/.test(accountId)) headers['ChatGPT-Account-Id'] = accountId;
    const snapshot = snapshotFromUsage(await json('/backend-api/wham/usage', headers));
    const reply = await chrome.runtime.sendNativeMessage(HOST, snapshot);
    if (reply?.ok !== true) throw new Error('Smooth 연결 프로그램이 데이터를 저장하지 못했습니다. Smooth 설정에서 ChatGPT 연결을 다시 누르세요.');
    await chrome.storage.local.set({lastSuccess: snapshot.captured_at, error: ''});
    await chrome.action.setBadgeText({text: 'OK'});
    await chrome.action.setBadgeBackgroundColor({color: '#26734d'});
    await chrome.action.setTitle({title: 'ChatGPT 사용 한도를 Smooth에 전달했습니다. 클릭하여 새로 고침'});
  } catch (error) {
    // Use a fixed message for native host failures so browser diagnostics never persist a payload.
    const message = String(error?.message ?? '').startsWith('ChatGPT') ||
      String(error?.message ?? '').startsWith('chatgpt.com') ||
      String(error?.message ?? '').startsWith('이 계정') || String(error?.message ?? '').startsWith('Smooth')
      ? error.message : '연결 실패. ChatGPT 로그인과 Smooth 연결 프로그램 설치를 확인하세요.';
    await chrome.storage.local.set({error: message});
    await chrome.action.setBadgeText({text: '!'});
    await chrome.action.setBadgeBackgroundColor({color: '#a64c28'});
    await chrome.action.setTitle({title: message});
  } finally { running = false; }
}
async function schedule() {
  if (!await chrome.alarms.get('smooth-chatgpt')) await chrome.alarms.create('smooth-chatgpt', {periodInMinutes: 5});
}
chrome.runtime.onInstalled.addListener(() => { void schedule(); void refresh(); });
chrome.runtime.onStartup.addListener(() => { void schedule(); void refresh(); });
chrome.alarms.onAlarm.addListener(alarm => { if (alarm.name === 'smooth-chatgpt') void refresh(); });
chrome.action.onClicked.addListener(() => { void refresh(); });
// Recreate alarms if the browser discarded them while the worker was stopped.
void schedule();
