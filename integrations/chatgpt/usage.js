// No estimates or hard-coded plan caps. Keep only numbers supplied by ChatGPT.
export function snapshotFromUsage(body, now = Math.floor(Date.now() / 1000)) {
  const data = body?.data ?? body?.usage ?? body;
  const windows = [];
  const add = (value, label = '') => {
    if (!value || typeof value !== 'object') return;
    const used = value.used_percent;
    const reset = value.reset_at ?? value.resets_at;
    const seconds = value.limit_window_seconds;
    if (typeof used !== 'number' || !Number.isFinite(used) || used < 0 || used > 100 ||
        !Number.isSafeInteger(reset) || reset <= 0 || reset > now + 366 * 86400 ||
        !Number.isSafeInteger(seconds) || seconds <= 0 || seconds > 366 * 86400) return;
    label = String(label).replace(/[\u0000-\u001f\u007f]/g, '').slice(0, 40);
    if (windows.length < 16) windows.push({label, used_percent: used, reset_at: reset, seconds});
  };
  const pair = (limit, label = '') => {
    add(limit?.primary_window, label);
    add(limit?.secondary_window, label);
  };
  pair(data?.rate_limit);
  for (const item of (Array.isArray(data?.additional_rate_limits) ? data.additional_rate_limits : []).slice(0, 8)) {
    pair(item.rate_limit, item.limit_name ?? item.metered_feature ?? 'Additional');
  }
  // Without any actual reported numbers, do not display an empty allowance as zero usage.
  if (!windows.length) throw new Error('이 계정에서 조회 가능한 사용 한도 데이터가 없습니다.');
  return {version: 1, captured_at: now, windows};
}
