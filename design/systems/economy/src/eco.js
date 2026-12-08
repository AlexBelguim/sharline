// Grid helper for the economy mockups: draws cells and item tiles (rarity band, NEED / WANT flags, the FOUND mark).
// item: [x, y, w, h, icon, rarity, qty, name, extra]  extra: {need:'NEED 2', want:'WANT', found:true, dim:true, cls:''}
const C = 68;
function grid(id, cols, rows, items, cell) {
  const c = cell || C, g = document.getElementById(id);
  g.style.width = (cols * c - 4) + 'px'; g.style.height = (rows * c - 4) + 'px';
  for (let r = 0; r < rows; r++) for (let k = 0; k < cols; k++)
    g.insertAdjacentHTML('beforeend', `<div class="c" style="left:${k * c}px;top:${r * c}px;width:${c - 8}px;height:${c - 8}px"></div>`);
  for (const it of items) {
    const [x, y, w, h, ic, rar, q, nm, ex] = it; const e = ex || {};
    const sz = Math.min(w, h) * (c - 24);
    g.insertAdjacentHTML('beforeend',
      `<div class="item r-${rar} ${e.dim ? 'dim' : ''} ${e.found ? 'found-q' : ''} ${e.cls || ''}" style="left:${x * c}px;top:${y * c}px;width:${w * c - 4}px;height:${h * c - 4}px">` +
      (ic ? `<svg viewBox="0 0 48 48" style="width:${sz}px;height:${sz}px"><use href="#${ic}"/></svg>` : '') +
      `<div class="rb"></div>${e.need || e.want ? '' : '<div class="rc"></div>'}${q ? `<div class="q">${q}</div>` : ''}${nm ? `<div class="nm">${nm}</div>` : ''}` +
      (e.found ? '<div class="found"></div>' : '') + (e.need ? `<div class="need${e.need.length > 7 ? ' long' : ''}">${e.need}</div>` : '') + (e.want ? `<div class="want">${e.want}</div>` : '') +
      `</div>`);
  }
}
