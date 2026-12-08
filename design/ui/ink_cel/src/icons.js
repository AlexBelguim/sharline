// The mockups' icon sprite (original drawings). Two families:
//  - glyphs (viewBox 24): one flat colour (currentColor) with a 2 px ink keyline where they sit on the scene;
//  - item art (viewBox 48): flat fills from the palette, a 2.5 px ink outline, one lit band (the cel look).
// Use: <svg class="i"><use href="#g-beam"/></svg>. In game these are rasterised like today's icons.svg.
(function () {
  const K = '#1B1B2F';
  const S = `stroke="${K}" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round"`;
  const s = `stroke="${K}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"`;
  const sym = {
    // ---------- glyphs, 24
    'g-beam': [24, `<path d="M6 21h12" ${s} fill="none"/><path d="M8 19 12 3l4 16z" fill="currentColor" ${s}/><path d="M9.5 12h5M10.5 8h3" ${s} fill="none"/>`],
    'g-diamond': [24, `<path d="M12 2 22 12 12 22 2 12z" fill="currentColor" ${s}/><circle cx="12" cy="12" r="3" fill="${K}"/>`],
    'g-check': [24, `<path d="M4 12.5 9.5 18 20 6" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>`],
    'g-lock': [24, `<rect x="5" y="10" width="14" height="11" rx="2" fill="currentColor" ${s}/><path d="M8 10V7a4 4 0 0 1 8 0v3" fill="none" ${s}/><circle cx="12" cy="15.5" r="1.6" fill="${K}"/>`],
    'g-skull': [24, `<path d="M4 11a8 8 0 0 1 16 0v4l-3 1v4H7v-4l-3-1z" fill="currentColor" ${s}/><circle cx="9" cy="12" r="2" fill="${K}"/><circle cx="15" cy="12" r="2" fill="${K}"/>`],
    'g-head': [24, `<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/><circle cx="12" cy="12" r="3.2" fill="currentColor"/><path d="M12 1v5M12 18v5M1 12h5M18 12h5" stroke="currentColor" stroke-width="2.5"/>`],
    'g-ping': [24, `<path d="M12 22s7-7.5 7-12.5a7 7 0 0 0-14 0C5 14.5 12 22 12 22z" fill="currentColor" ${s}/><circle cx="12" cy="9.5" r="2.6" fill="${K}"/>`],
    'g-warn': [24, `<path d="M12 3 22 20H2z" fill="currentColor" ${s}/><path d="M12 9v5" stroke="${K}" stroke-width="2.6" stroke-linecap="round"/><circle cx="12" cy="17" r="1.4" fill="${K}"/>`],
    'g-chev': [24, `<path d="M8 4l8 8-8 8" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>`],
    'g-gear': [24, `<path d="M12 2l2 3 3.5-1 .5 3.5L21 9l-1.5 3L21 15l-3 1.5-.5 3.5-3.5-1-2 3-2-3-3.5 1-.5-3.5L3 15l1.5-3L3 9l3-1.5L6.5 4 10 5z" fill="currentColor" ${s}/><circle cx="12" cy="12" r="3" fill="${K}"/>`],
    'g-users': [24, `<circle cx="9" cy="8" r="3.5" fill="currentColor" ${s}/><path d="M2.5 20a6.5 6.5 0 0 1 13 0z" fill="currentColor" ${s}/><circle cx="17" cy="9" r="2.6" fill="currentColor" ${s}/><path d="M16 20h6a5 5 0 0 0-7-4.6" fill="currentColor" ${s}/>`],
    'g-clock': [24, `<circle cx="12" cy="12" r="9" fill="currentColor" ${s}/><path d="M12 7v5l3.5 2.5" stroke="${K}" stroke-width="2.4" fill="none" stroke-linecap="round"/>`],
    'g-shield': [24, `<path d="M12 2 20 5v6c0 5-3.5 9-8 11-4.5-2-8-6-8-11V5z" fill="currentColor" ${s}/>`],
    'g-wrench': [24, `<path d="M14.5 3.5a5 5 0 0 0-5.8 6.6L3 15.8 5.2 18l2.2 2.2 5.7-5.7a5 5 0 0 0 6.6-5.8l-3 3-3-1-1-3z" fill="currentColor" ${s}/>`],
    'g-grenade': [24, `<circle cx="11" cy="14" r="7" fill="currentColor" ${s}/><rect x="9" y="3.5" width="6" height="4" rx="1" fill="currentColor" ${s}/><path d="M15 5.5h4l1 3" fill="none" ${s}/>`],
    'g-bolt': [24, `<path d="M13 2 4 14h7l-1 8 9-12h-7z" fill="currentColor" ${s}/>`],
    'g-map': [24, `<path d="M3 6l6-3 6 3 6-3v15l-6 3-6-3-6 3z" fill="currentColor" ${s}/><path d="M9 3v15M15 6v15" ${s}/>`],
    'g-box': [24, `<path d="M3 8l9-5 9 5v9l-9 5-9-5z" fill="currentColor" ${s}/><path d="M3 8l9 5 9-5M12 13v9" fill="none" ${s}/>`],
    'g-x': [24, `<path d="M5 5l14 14M19 5 5 19" stroke="currentColor" stroke-width="3.5" stroke-linecap="round"/>`],
    'g-arrow': [24, `<path d="M12 2 20 21 12 16.5 4 21z" fill="currentColor" ${s}/>`],
    'g-star': [24, `<path d="M12 2l3 6.5 7 .8-5.2 4.8 1.4 7L12 17.6 5.8 21l1.4-7L2 9.3l7-.8z" fill="currentColor" ${s}/>`],
    // ---------- weapons (side views, 96 x 32)
    'w-mako': [96, `<path d="M6 13h52l3-4h14v4h14v5H74l-2 2H40l-5 9h-8l3-9H18l-6 7H4l2-7z" fill="currentColor" ${S}/><rect x="44" y="6" width="14" height="6" rx="1.5" fill="currentColor" ${S}/><path d="M60 15h12" stroke="${K}" stroke-width="2"/>`, 32],
    'w-pistol': [48, `<path d="M4 9h36v7H24l-3 3-3 11h-8l3-14H4z" fill="currentColor" ${S}/>`, 32],
    // ---------- item art, 48
    'it-core': [48, `<path d="M24 4 41 14v20L24 44 7 34V14z" fill="#B572F5" ${S}/><path d="M24 4 41 14 24 24 7 14z" fill="#D2A6FA" ${S}/><path d="M24 24v20" ${S}/><circle cx="24" cy="24" r="4.5" fill="#F6F2E8" ${S}/>`],
    'it-core2': [48, `<path d="M24 4 41 14v20L24 44 7 34V14z" fill="#4DA6FF" ${S}/><path d="M24 4 41 14 24 24 7 14z" fill="#9CCBFF" ${S}/><path d="M24 24v20" ${S}/><circle cx="24" cy="24" r="4.5" fill="#F6F2E8" ${S}/>`],
    'it-repair': [48, `<rect x="6" y="14" width="36" height="26" rx="4" fill="#E86C56" ${S}/><rect x="6" y="14" width="36" height="8" rx="3" fill="#F29683" ${S}/><path d="M17 14v-5h14v5" fill="none" ${S}/><path d="M24 25v11M18.5 30.5h11" stroke="#F6F2E8" stroke-width="4.5" stroke-linecap="round"/>`],
    'it-cell': [48, `<rect x="13" y="8" width="22" height="34" rx="4" fill="#4DA6FF" ${S}/><rect x="19" y="4" width="10" height="5" rx="1.5" fill="#BEBAAE" ${S}/><path d="M26 14 19 26h6l-2 9 8-13h-6z" fill="#F6F2E8" ${S}/>`],
    'it-frag': [48, `<circle cx="23" cy="29" r="14" fill="#689C4A" ${S}/><path d="M12 24h22M10.5 31h25" stroke="#4E7A36" stroke-width="2.5"/><rect x="18" y="8" width="11" height="8" rx="2" fill="#BEBAAE" ${S}/><path d="M29 11h7l2 6" fill="none" ${S}/>`],
    'it-smoke': [48, `<rect x="14" y="12" width="20" height="30" rx="4" fill="#ECE6D6" ${S}/><rect x="14" y="20" width="20" height="8" fill="#76849C" ${S}/><rect x="18" y="6" width="12" height="6" rx="1.5" fill="#BEBAAE" ${S}/>`],
    'it-rounds': [48, `<rect x="6" y="18" width="36" height="22" rx="3" fill="#C99A5B" ${S}/><path d="M6 25h36" ${S}/><g fill="#FAC02C" ${S}><path d="M11 18v-8a3 3 0 0 1 6 0v8z"/><path d="M21 18v-8a3 3 0 0 1 6 0v8z"/><path d="M31 18v-8a3 3 0 0 1 6 0v8z"/></g>`],
    'it-mag': [48, `<path d="M15 6h16l2 34-6 4H17z" fill="#3B3F5C" ${S}/><path d="M19 12h8v14h-8z" fill="#9DBFEC" ${S}/><path d="M19 20h8" stroke="${K}" stroke-width="2"/><path d="M15 6h16v5H15z" fill="#555A7A" ${S}/>`],
    'it-drive': [48, `<rect x="8" y="12" width="32" height="24" rx="4" fill="#2C9C90" ${S}/><rect x="8" y="12" width="32" height="7" rx="3" fill="#78CEC4" ${S}/><rect x="14" y="25" width="12" height="6" rx="1" fill="#1B1B2F"/><circle cx="33" cy="28" r="2.5" fill="#FAC02C" ${s}/>`],
    'it-keycard': [48, `<rect x="5" y="12" width="38" height="25" rx="4" fill="#FAC02C" ${S}/><rect x="10" y="18" width="10" height="8" rx="1.5" fill="#F6F2E8" ${S}/><path d="M25 20h12M25 26h8M10 31h27" stroke="${K}" stroke-width="2.5" stroke-linecap="round"/>`],
    'it-fuse': [48, `<rect x="16" y="10" width="16" height="28" rx="3" fill="#ECE6D6" ${S}/><rect x="13" y="6" width="22" height="6" rx="2" fill="#BEBAAE" ${S}/><rect x="13" y="36" width="22" height="6" rx="2" fill="#BEBAAE" ${S}/><path d="M24 14v20" stroke="#EE9834" stroke-width="3"/>`],
    'it-scrap': [48, `<path d="M24 5l4 5 6-2 1 6 6 2-3 6 3 6-6 2-1 6-6-2-4 5-4-5-6 2-1-6-6-2 3-6-3-6 6-2 1-6 6 2z" fill="#A6ACBA" ${S}/><circle cx="24" cy="24" r="6" fill="#626878" ${S}/>`],
    'it-board': [48, `<rect x="6" y="9" width="36" height="30" rx="3" fill="#62BE4B" ${S}/><rect x="17" y="18" width="14" height="12" rx="1.5" fill="#1B1B2F"/><path d="M10 15h5M10 33h8M33 15h5M33 33h5M24 9v9M24 30v9" stroke="#F6F2E8" stroke-width="2.4" stroke-linecap="round"/>`],
    'it-cable': [48, `<circle cx="24" cy="24" r="17" fill="#C99A5B" ${S}/><circle cx="24" cy="24" r="11" fill="#CE523E" ${S}/><circle cx="24" cy="24" r="4" fill="#C99A5B" ${S}/>`],
    'it-rig': [48, `<path d="M12 8h24l4 8v24H8V16z" fill="#689C4A" ${S}/><rect x="12" y="20" width="10" height="12" rx="2" fill="#4E7A36" ${S}/><rect x="26" y="20" width="10" height="12" rx="2" fill="#4E7A36" ${S}/><path d="M18 8v-3M30 8v-3" ${S}/>`],
    'it-pack': [48, `<rect x="9" y="10" width="30" height="33" rx="7" fill="#386CB0" ${S}/><rect x="14" y="26" width="20" height="13" rx="3" fill="#5B8DD0" ${S}/><path d="M17 10a7 7 0 0 1 14 0" fill="none" ${S}/>`],
    'it-knife': [48, `<path d="M6 30 30 8l6 4-17 22z" fill="#DCD4C0" ${S}/><path d="M19 34l4 4-6 6-4-4z" fill="#3B3F5C" ${S}/>`],
    'it-ration': [48, `<rect x="9" y="12" width="30" height="26" rx="3" fill="#EE9834" ${S}/><rect x="9" y="12" width="30" height="7" rx="2" fill="#F5B568" ${S}/><path d="M17 27h14" stroke="${K}" stroke-width="2.5" stroke-linecap="round"/>`],
  };
  let out = '<svg xmlns="http://www.w3.org/2000/svg" style="position:absolute;width:0;height:0;overflow:hidden"><defs>';
  for (const [id, [w, body, h]] of Object.entries(sym)) {
    out += `<symbol id="${id}" viewBox="0 0 ${w} ${h || w}">${body}</symbol>`;
  }
  out += '</defs></svg>';
  document.body.insertAdjacentHTML('afterbegin', out);
})();
