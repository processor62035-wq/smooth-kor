// Executed only in the dedicated ChatGPT page. Only a sanitized snapshot leaves the page.
(async () => {
  try {
    if (location.origin !== 'https://chatgpt.com') return {error: 'login'};
    const request = async (path, headers = {}) => {
      const response = await fetch(path, {credentials: 'include', cache: 'no-store', redirect: 'error',
        headers: {Accept: 'application/json', ...headers}, signal: AbortSignal.timeout(12000)});
      if (response.status === 401 || response.status === 403) throw new Error('login');
      if (!response.ok) throw new Error('failed');
      return response.json();
    };
    const session = await request('/api/auth/session');
    if (!session.accessToken) return {error: 'login'};
    const headers = {Authorization: `Bearer ${session.accessToken}`};
    const account = session.account?.id;
    if (typeof account === 'string' && /^[a-zA-Z0-9_-]{1,128}$/.test(account)) headers['ChatGPT-Account-Id'] = account;
    const body = await request('/backend-api/wham/usage', headers);
    try { return {snapshot: snapshotFromUsage(body)}; }
    catch { return {error: 'unavailable'}; }
  } catch (error) {
    return {error: error?.message === 'login' ? 'login' : 'failed'};
  }
})()
