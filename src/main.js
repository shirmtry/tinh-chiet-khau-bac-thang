const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const DEF = [{ from: 1, pct: 0 }, { from: 10, pct: 5 }, { from: 50, pct: 12 }];
let tiers = store.get('tiers', DEF);
let last = '';
function renderTiers() {
  $('#tiers').innerHTML = tiers.map((t, i) =>
    '<div class="field"><label>Bậc ' + (i + 1) + ' — từ (cái)</label><input type="number" min="1" value="' + t.from + '" data-i="' + i + '" data-k="from"></div>' +
    '<div class="field"><label>Giảm (%)</label><input type="number" min="0" max="90" value="' + t.pct + '" data-i="' + i + '" data-k="pct"></div><div></div>'
  ).join('');
}
function calc() {
  const price = Math.max(0, Number($('#price').value) || 0);
  const qty = Math.max(1, Number($('#qty').value) || 1);
  const sorted = tiers.slice().sort((a, b) => a.from - b.from);
  let cur = { from: 1, pct: 0 };
  sorted.forEach((t) => { if (qty >= t.from && t.from >= 1) cur = t; });
  const unit = price * (1 - cur.pct / 100);
  const total = unit * qty;
  $('#tier').textContent = cur.from <= 1 && cur.pct === 0 ? 'Lẻ (0%)' : 'Từ ' + cur.from + ' cái · -' + cur.pct + '%';
  $('#unit').textContent = vnd(unit);
  $('#total').textContent = vnd(total);
  $('#save').textContent = 'Khách tiết kiệm ' + vnd(price * qty - total) + ' so với mua lẻ.';
  last = 'Báo giá: ' + qty + ' cái, đơn giá ' + vnd(unit) + ' (giảm ' + cur.pct + '%), tổng ' + vnd(total) + '.';
}
$('#tiers').addEventListener('input', (e) => {
  const t = e.target;
  if (!t.dataset.k) return;
  tiers[Number(t.dataset.i)][t.dataset.k] = Number(t.value) || 0;
  store.set('tiers', tiers); calc();
});
$('#btn-copy').addEventListener('click', () => copy(last));
['price', 'qty'].forEach((id) => $('#' + id).addEventListener('input', calc));
renderTiers(); calc();
