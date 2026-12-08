// The economy mockups' extra icons (original drawings), in the ink-and-cel kit's two families
// (design/ui/ink_cel/src/icons.js): glyphs (viewBox 24, currentColor) and item art (viewBox 48, flat fills, ink outline).
(function () {
  const K = '#1B1B2F';
  const S = `stroke="${K}" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round"`;
  const s = `stroke="${K}" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"`;
  const sym = {
    // ---------- trader glyphs, 24
    't-pell': [24, `<circle cx="12" cy="12" r="9.5" fill="currentColor" ${s}/><path d="M6 13.5c2-4 10-4 12 0" fill="none" ${s}/><circle cx="12" cy="9" r="2.2" fill="${K}"/><path d="M8 17h8" ${s}/>`],
    't-tang': [24, `<rect x="4" y="7" width="16" height="10" rx="2" fill="currentColor" ${s}/><path d="M8 7v10M16 7v10" ${s}/><circle cx="12" cy="12" r="2" fill="${K}"/>`],
    't-hasp': [24, `<rect x="3" y="9" width="11" height="9" rx="2" fill="currentColor" ${s}/><path d="M14 11h4a3 3 0 0 1 0 6h-4" fill="none" ${s}/><circle cx="8.5" cy="13.5" r="1.6" fill="${K}"/><path d="M6 9V6.5a2.5 2.5 0 0 1 5 0V9" fill="none" ${s}/>`],
    't-factor': [24, `<path d="M12 2l2.6 2.4 3.4-.6.9 3.4 3.1 1.6-1.4 3.2 1.4 3.2-3.1 1.6-.9 3.4-3.4-.6L12 22l-2.6-2.4-3.4.6-.9-3.4L2 15.2l1.4-3.2L2 8.8l3.1-1.6.9-3.4 3.4.6z" fill="currentColor" ${s}/><path d="M8.5 12h7M12 8.5v7" stroke="${K}" stroke-width="2.4"/>`],
    't-keel': [24, `<path d="M3 8h18l-4 6H7z" fill="currentColor" ${s}/><path d="M12 14v7" ${s}/><path d="M2 20c2.5-2 4.5-2 7 0s4.5 2 7 0 4.5-2 6 0" fill="none" ${s}/>`],
    // ---------- module glyphs, 24
    'g-cross': [24, `<rect x="3" y="3" width="18" height="18" rx="4" fill="currentColor" ${s}/><path d="M12 7v10M7 12h10" stroke="${K}" stroke-width="3" stroke-linecap="round"/>`],
    'g-press': [24, `<rect x="4" y="3" width="16" height="5" rx="1.5" fill="currentColor" ${s}/><path d="M12 8v6" ${s}/><rect x="7" y="14" width="10" height="3" rx="1" fill="currentColor" ${s}/><rect x="3" y="18" width="18" height="3" rx="1" fill="currentColor" ${s}/>`],
    'g-crystal': [24, `<path d="M12 2 18 9 12 22 6 9z" fill="currentColor" ${s}/><path d="M6 9h12M12 2v20" ${s} fill="none"/>`],
    'g-print': [24, `<rect x="3" y="4" width="18" height="12" rx="2" fill="currentColor" ${s}/><path d="M7 16v5h10v-5" fill="none" ${s}/><path d="M12 8v5M10 11l2 2 2-2" ${s} fill="none"/>`],
    'g-rack': [24, `<rect x="3" y="3" width="18" height="18" rx="2" fill="currentColor" ${s}/><path d="M3 9h18M3 15h18" ${s}/>`],
    'g-frame': [24, `<rect x="8" y="2" width="8" height="6" rx="2" fill="currentColor" ${s}/><path d="M6 10h12l-1 7H7zM8 17v5M16 17v5" fill="currentColor" ${s}/>`],
    'g-eye': [24, `<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" fill="currentColor" ${s}/><circle cx="12" cy="12" r="3.5" fill="${K}"/>`],
    'g-pin': [24, `<path d="M9 2h6l-1 6 4 4H6l4-4z" fill="currentColor" ${s}/><path d="M12 12v10" ${s}/>`],
    'g-found': [24, `<path d="M12 3 21 12 12 21 3 12z" fill="currentColor" ${s}/>`],
    'g-mk': [24, `<path d="M12 2 21 7v10l-9 5-9-5V7z" fill="currentColor" ${s}/><path d="M8 15V9l4 4 4-4v6" fill="none" stroke="${K}" stroke-width="2.2" stroke-linejoin="round"/>`],
    // ---------- item art, 48
    'e-fastener': [48, `<rect x="8" y="14" width="32" height="24" rx="4" fill="#BEBAAE" ${S}/><rect x="8" y="14" width="32" height="7" rx="3" fill="#DCD4C0" ${S}/><circle cx="17" cy="29" r="3.5" fill="#76849C" ${s}/><circle cx="31" cy="29" r="3.5" fill="#76849C" ${s}/><path d="M22 27l4 4M26 27l-4 4" ${s}/>`],
    'e-spring': [48, `<path d="M14 10h20M14 38h20" ${S}/><path d="M16 10c16 2 16 5 0 7s16 5 0 7 16 5 0 7 16 5 0 7" fill="none" stroke="#76849C" stroke-width="4" stroke-linecap="round"/><path d="M16 10c16 2 16 5 0 7s16 5 0 7 16 5 0 7 16 5 0 7" fill="none" stroke="${K}" stroke-width="1.5"/>`],
    'e-spool': [48, `<rect x="8" y="10" width="6" height="28" rx="2" fill="#E86C56" ${S}/><rect x="34" y="10" width="6" height="28" rx="2" fill="#E86C56" ${S}/><rect x="14" y="15" width="20" height="18" fill="#EE9834" ${S}/><path d="M14 20h20M14 25h20M14 30h20" stroke="#B5651A" stroke-width="2"/>`],
    'e-coolant': [48, `<rect x="14" y="5" width="20" height="38" rx="5" fill="#2CA8B6" ${S}/><rect x="14" y="5" width="20" height="8" rx="3" fill="#BEBAAE" ${S}/><rect x="14" y="35" width="20" height="8" rx="3" fill="#BEBAAE" ${S}/><path d="M19 18v12" stroke="#B9F0F0" stroke-width="3.5" stroke-linecap="round"/>`],
    'e-rime': [48, `<path d="M18 6l8 4 4 14-6 18-10-6-4-16z" fill="#D9CCF2" ${S}/><path d="M26 10l12 6-2 14-8 6" fill="#B9A6E8" ${S}/><path d="M18 6l2 18 4 18M10 20l10 4 10 0" fill="none" ${s}/>`],
    'e-servo': [48, `<rect x="4" y="18" width="18" height="12" rx="3" fill="#F6F2E8" ${S}/><rect x="26" y="18" width="18" height="12" rx="3" fill="#F6F2E8" ${S}/><circle cx="24" cy="24" r="8" fill="#EE9834" ${S}/><circle cx="24" cy="24" r="3" fill="${K}"/>`],
    'e-sensor': [48, `<path d="M8 16h32l-4 22H12z" fill="#F6F2E8" ${S}/><circle cx="24" cy="26" r="8" fill="#2C9C90" ${S}/><circle cx="24" cy="26" r="3" fill="#78CEC4"/><path d="M12 16l4-6h16l4 6" fill="#EE9834" ${S}/>`],
    'e-battery': [48, `<rect x="6" y="10" width="36" height="30" rx="8" fill="#F6F2E8" ${S}/><rect x="6" y="10" width="36" height="9" rx="5" fill="#EE9834" ${S}/><path d="M25 22l-6 9h5l-2 7 7-10h-5z" fill="#FAC02C" ${s}/>`],
    'e-chips': [48, `<ellipse cx="24" cy="36" rx="14" ry="5" fill="#CE523E" ${S}/><path d="M10 36v-6M38 36v-6" ${S}/><ellipse cx="24" cy="30" rx="14" ry="5" fill="#386CB0" ${S}/><ellipse cx="24" cy="22" rx="14" ry="5" fill="#FAC02C" ${S}/><path d="M10 30v-8M38 30v-8" ${S}/><ellipse cx="24" cy="22" rx="6" ry="2" fill="none" ${s}/>`],
    'e-photo': [48, `<rect x="7" y="9" width="34" height="30" rx="2" fill="#F6F2E8" ${S}/><rect x="11" y="13" width="26" height="18" fill="#9DBFEC" ${s}/><path d="M11 27h26v4H11z" fill="#2CA8B6"/><circle cx="17" cy="23" r="2.4" fill="#E86C56" ${s}/><circle cx="23" cy="23" r="2.4" fill="#FAC02C" ${s}/><circle cx="29" cy="24" r="2" fill="#689C4A" ${s}/><circle cx="33" cy="17" r="2.5" fill="#FFF3D6" stroke="none"/>`],
    'e-crab': [48, `<ellipse cx="24" cy="28" rx="13" ry="9" fill="#E86C56" ${S}/><path d="M11 26l-5-6M37 26l5-6M14 34l-5 5M34 34l5 5M19 36l-2 5M29 36l2 5" ${S}/><circle cx="20" cy="22" r="2.5" fill="#F6F2E8" ${s}/><circle cx="28" cy="22" r="2.5" fill="#F6F2E8" ${s}/><rect x="22" y="8" width="4" height="8" fill="#BEBAAE" ${s}/>`],
    'e-tag': [48, `<rect x="10" y="12" width="28" height="20" rx="8" fill="#BEBAAE" ${S}/><circle cx="16" cy="22" r="2.5" fill="#F6F2E8" ${s}/><path d="M22 18h11M22 23h9M22 28h6" ${s}/><path d="M16 12c0-6 10-6 10 0" fill="none" stroke="#76849C" stroke-width="2"/>`],
    'e-seedtin': [48, `<rect x="10" y="12" width="28" height="28" rx="4" fill="#689C4A" ${S}/><rect x="8" y="8" width="32" height="7" rx="2" fill="#BEBAAE" ${S}/><rect x="15" y="20" width="18" height="12" rx="2" fill="#F6F2E8" ${s}/><path d="M24 30v-6M24 26c-3 0-4-2-4-4 3 0 4 2 4 4zM24 25c3 0 4-2 4-4-3 0-4 2-4 4z" fill="#689C4A" ${s}/>`],
    'e-manifest': [48, `<path d="M11 6h20l7 7v29H11z" fill="#F6F2E8" ${S}/><path d="M31 6v7h7" fill="none" ${S}/><path d="M16 18h16M16 24h16M16 30h10" ${s}/><rect x="25" y="32" width="9" height="6" rx="1" fill="#E86C56" ${s}/>`],
    'e-lens': [48, `<circle cx="24" cy="24" r="16" fill="#C8DBF2" ${S}/><circle cx="24" cy="24" r="10" fill="#9DBFEC" ${s}/><path d="M16 17a10 10 0 0 1 8-4" stroke="#fff" stroke-width="3" stroke-linecap="round" fill="none"/>`],
    'e-polymer': [48, `<path d="M12 14h24l-2 26H14z" fill="#ECE6D6" ${S}/><path d="M12 14l3-6h18l3 6" fill="#DCD4C0" ${S}/><circle cx="20" cy="26" r="2.5" fill="#FAC02C" ${s}/><circle cx="27" cy="30" r="2.5" fill="#2CA8B6" ${s}/><circle cx="22" cy="34" r="2.5" fill="#E86C56" ${s}/><circle cx="29" cy="23" r="2.5" fill="#689C4A" ${s}/>`],
    'e-propellant': [48, `<rect x="12" y="14" width="24" height="28" rx="4" fill="#76849C" ${S}/><rect x="10" y="8" width="28" height="8" rx="2" fill="#555A7A" ${S}/><rect x="16" y="22" width="16" height="10" rx="1.5" fill="#FAC02C" ${s}/><path d="M24 24l-2 4h4z" fill="${K}"/>`],
    'e-putty': [48, `<rect x="8" y="16" width="15" height="24" rx="4" fill="#78CEC4" ${S}/><rect x="25" y="16" width="15" height="24" rx="4" fill="#FAC02C" ${S}/><rect x="10" y="10" width="11" height="7" rx="2" fill="#BEBAAE" ${S}/><rect x="27" y="10" width="11" height="7" rx="2" fill="#BEBAAE" ${S}/>`],
    'e-printhead': [48, `<rect x="10" y="6" width="28" height="20" rx="3" fill="#386CB0" ${S}/><path d="M18 26h12l-3 10h-6z" fill="#BEBAAE" ${S}/><path d="M24 36v6" stroke="#E86C56" stroke-width="3" stroke-linecap="round"/><path d="M15 12h18M15 18h10" stroke="#9DBFEC" stroke-width="2.5"/>`],
    'e-gold': [48, `<rect x="6" y="16" width="36" height="16" rx="2" fill="#62BE4B" ${S}/><g fill="#FAC02C" ${s}><rect x="10" y="28" width="4" height="8"/><rect x="17" y="28" width="4" height="8"/><rect x="24" y="28" width="4" height="8"/><rect x="31" y="28" width="4" height="8"/></g><rect x="16" y="19" width="16" height="6" rx="1" fill="${K}"/>`],
    'e-legs': [48, `<path d="M8 40 20 22l4-12M16 42l10-16 2-14M26 42l4-16-2-14M36 40l-4-18-6-10" fill="none" stroke="#DCD4C0" stroke-width="5" stroke-linecap="round"/><path d="M8 40 20 22l4-12M16 42l10-16 2-14M26 42l4-16-2-14M36 40l-4-18-6-10" fill="none" stroke="${K}" stroke-width="1.6" stroke-linecap="round"/>`],
    'e-barrel': [48, `<rect x="2" y="20" width="44" height="8" rx="2" fill="#555A7A" ${S}/><rect x="2" y="17" width="10" height="14" rx="2" fill="#EE9834" ${S}/><path d="M18 20v8M26 20v8M34 20v8" stroke="#76849C" stroke-width="2"/>`],
    'e-coil': [48, `<path d="M8 40 20 6h10L22 40z" fill="#B9A6E8" ${S}/><path d="M14 24h12" ${s}/><path d="M26 40l8-26 6 2-8 24z" fill="#555A7A" ${S}/><circle cx="18" cy="16" r="2" fill="#F6F2E8"/>`],
    'e-cap': [48, `<rect x="14" y="8" width="20" height="32" rx="6" fill="#B9A6E8" ${S}/><path d="M20 8V4M28 8V4" ${S}/><path d="M14 18h20M14 30h20" ${s}/><circle cx="24" cy="24" r="3.5" fill="#F6F2E8" ${s}/>`],
    'e-ledger': [48, `<rect x="10" y="4" width="28" height="40" rx="3" fill="#689C4A" ${S}/><rect x="10" y="4" width="7" height="40" rx="2" fill="#4E7A36" ${S}/><rect x="21" y="12" width="12" height="7" rx="1" fill="#FAC02C" ${s}/>`],
    'e-stake': [48, `<path d="M24 46 20 26h8z" fill="#76849C" ${S}/><circle cx="24" cy="16" r="11" fill="#CE523E" ${S}/><path d="M18 16h12M24 10v12" stroke="#F6F2E8" stroke-width="3"/>`],
    'e-card': [48, `<rect x="10" y="8" width="28" height="32" rx="3" fill="#3B3F5C" ${S}/><path d="M10 8h18l10 10" fill="none" ${s}/><g fill="#FAC02C"><rect x="15" y="26" width="3" height="9"/><rect x="21" y="26" width="3" height="9"/><rect x="27" y="26" width="3" height="9"/></g><path d="M31 8l7 7v-7z" fill="#E86C56"/>`],
    'e-musicbox': [48, `<rect x="8" y="20" width="32" height="20" rx="3" fill="#C99A5B" ${S}/><path d="M8 20l4-8h24l4 8z" fill="#E0B77B" ${S}/><path d="M40 28h5" ${S}/><path d="M20 30h8" stroke="#FAC02C" stroke-width="3" stroke-linecap="round"/>`],
    'e-diary': [48, `<rect x="11" y="6" width="26" height="36" rx="3" fill="#E86C56" ${S}/><path d="M17 6v36" ${s}/><rect x="21" y="14" width="12" height="6" rx="1" fill="#F6F2E8" ${s}/>`],
    'e-medal': [48, `<path d="M16 4h6l2 14-6-2zM26 4h6l-2 12-6 2z" fill="#386CB0" ${S}/><circle cx="24" cy="30" r="12" fill="#FAC02C" ${S}/><path d="M24 23l2 5h5l-4 3 1.5 5-4.5-3-4.5 3 1.5-5-4-3h5z" fill="#E3A512" ${s}/>`],
    'e-tally': [48, `<rect x="6" y="10" width="36" height="28" rx="3" fill="#BEBAAE" ${S}/><g fill="${K}"><circle cx="13" cy="18" r="2"/><circle cx="20" cy="18" r="2"/><circle cx="27" cy="25" r="2"/><circle cx="34" cy="18" r="2"/><circle cx="13" cy="31" r="2"/><circle cx="34" cy="31" r="2"/></g>`],
  };
  let out = '<svg xmlns="http://www.w3.org/2000/svg" style="position:absolute;width:0;height:0;overflow:hidden"><defs>';
  for (const [id, [w, body, h]] of Object.entries(sym)) out += `<symbol id="${id}" viewBox="0 0 ${w} ${h || w}">${body}</symbol>`;
  out += '</defs></svg>';
  document.body.insertAdjacentHTML('afterbegin', out);
})();
