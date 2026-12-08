// RIMEWELL, drawn flat for the economy mockups (ECONOMY.md 3.4, 9). Map space: 960 x 800 m, SVG y down (north up).
// The layout follows the RIMEWELL plan's places; positions are approximate, for the mockups only.
const RW = (function () {
  const K = '#1B1B2F';
  const P = {
    ship: [450, 118], stilts: [560, 244], drill: [652, 350], brine: [672, 366], cave: [630, 206], catbarn: [690, 470],
    plant: [240, 500], met: [336, 602], radar: [602, 684], crevasse: [130, 420], tower: [760, 428], skiway: [812, 352],
    plane: [880, 246], hangar: [866, 492], saddle: [300, 752],
  };
  const X = { x1: [300, 752, 'X1'], x2: [432, 96, 'X2'], x3: [690, 322, 'X3'], x4: [626, 704, 'X4'], x5: [630, 198, 'X5'] };

  function label(x, y, t, o) {
    o = o || {};
    const fs = o.fs || 15, anchor = o.anchor || 'middle', fill = o.fill || K, halo = o.halo || '#F6F2E8';
    return `<text x="${x}" y="${y}" text-anchor="${anchor}" font-family="Barlow Condensed" font-weight="700" font-size="${fs}" letter-spacing="1.4"
      fill="${fill}" stroke="${halo}" stroke-width="${o.sw || 4}" paint-order="stroke" stroke-linejoin="round">${t}</text>`;
  }

  function defs() {
    return `<defs>
      <pattern id="hatchY" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
        <rect width="10" height="10" fill="rgba(250,192,44,.18)"/><rect width="4" height="10" fill="rgba(227,165,18,.55)"/></pattern>
      <pattern id="ice" width="40" height="40" patternUnits="userSpaceOnUse">
        <rect width="40" height="40" fill="#DDE9F6"/><path d="M4 30l10-6 8 3M24 8l8 5 6-2" stroke="#9DBFEC" stroke-width="2" fill="none"/></pattern>
      <pattern id="rock" width="16" height="16" patternUnits="userSpaceOnUse">
        <rect width="16" height="16" fill="#9AA0B0"/><path d="M0 16L16 0" stroke="#8A90A2" stroke-width="3"/></pattern>
    </defs>`;
  }

  // The base: sea, sea ice, coast, snow, the ridge, the road loop, buildings and names.
  function base(o) {
    o = o || {};
    const names = o.names !== false;
    let s = defs();
    s += `<rect width="960" height="800" fill="#ECE6D6"/>`;
    s += `<rect width="960" height="70" fill="#2CA8B6"/><path d="M0 70h960" stroke="${K}" stroke-width="3"/>`;
    s += `<rect y="70" width="960" height="150" fill="url(#ice)"/>`;
    s += `<path d="M0 222L80 206L160 224L240 200L330 214L400 190L470 206L540 186L600 202L650 216L720 196L800 212L880 192L960 206V800H0Z" fill="#F6F2E8" stroke="${K}" stroke-width="3" stroke-linejoin="round"/>`;
    // snow drifts (flat steps)
    s += `<path d="M40 300C140 280 220 330 300 310S420 290 470 320L440 380C360 360 260 400 160 380S60 360 30 360Z" fill="#ECE6D6"/>`;
    s += `<path d="M720 560C800 540 900 570 950 560V640C880 650 800 630 730 640Z" fill="#ECE6D6"/>`;
    // the ridge (nunataks) to the south, with the saddle
    s += `<path d="M0 740L60 700L120 728L190 690L250 722L290 736L320 738L360 712L430 680L500 716L560 694L640 728L720 692L800 724L880 690L960 716V800H0Z" fill="url(#rock)" stroke="${K}" stroke-width="3" stroke-linejoin="round"/>`;
    s += `<path d="M250 722L290 736L320 738L360 712" fill="none" stroke="#F6F2E8" stroke-width="5" stroke-linecap="round"/>`;
    // crevasse field
    s += `<g stroke="#4284E0" stroke-width="3" stroke-linecap="round" fill="none"><path d="M70 390l40 14 26-8M90 430l50 6 30 16M60 470l36-10 40 12M150 380l30 20"/></g>`;
    s += `<g stroke="#9DBFEC" stroke-width="7" stroke-linecap="round" fill="none" opacity=".55"><path d="M70 390l40 14 26-8M90 430l50 6 30 16M60 470l36-10 40 12"/></g>`;
    // the Traverse Road loop
    const road = `M240 468C280 392 420 330 560 330S700 380 760 410S900 440 880 540S780 640 680 668S470 690 390 650S220 560 240 468Z`;
    s += `<path d="${road}" fill="none" stroke="${K}" stroke-width="15"/><path d="${road}" fill="none" stroke="#BEBAAE" stroke-width="10"/>`;
    s += `<path d="${road}" fill="none" stroke="#F6F2E8" stroke-width="2" stroke-dasharray="10 10"/>`;
    s += `<path d="M560 330L560 262M652 368L690 455M300 760L330 640" stroke="${K}" stroke-width="10"/><path d="M560 330L560 262M652 368L690 455M300 760L330 640" stroke="#BEBAAE" stroke-width="6"/>`;
    // the skiway
    s += `<rect x="730" y="340" width="190" height="26" fill="#C8DBF2" stroke="${K}" stroke-width="3"/><path d="M742 353h166" stroke="#F6F2E8" stroke-width="2.5" stroke-dasharray="12 8"/>`;
    // buildings
    s += `<g stroke="${K}" stroke-width="3" stroke-linejoin="round">
      <path d="M426 110l58-8 6 20-58 10z" fill="#EE9834"/><path d="M446 102l2-22M466 100l2-20" stroke-width="3"/>
      <rect x="522" y="226" width="34" height="24" fill="#E86C56"/><rect x="560" y="222" width="38" height="28" fill="#EE9834"/><rect x="540" y="254" width="40" height="20" fill="#386CB0"/>
      <rect x="626" y="334" width="40" height="34" fill="#626878"/><path d="M646 312l16 22h-32z" fill="#FAC02C"/><circle cx="646" cy="351" r="9" fill="#ECE6D6"/>
      <rect x="664" y="458" width="54" height="30" rx="4" fill="#CE523E"/><path d="M664 473h54"/>
      <rect x="196" y="472" width="92" height="56" fill="#76849C"/><rect x="206" y="446" width="14" height="28" fill="#BEBAAE"/><rect x="230" y="440" width="14" height="34" fill="#BEBAAE"/>
      <rect x="318" y="588" width="34" height="26" fill="#2C9C90"/><path d="M360 590v24M370 596v18" />
      <circle cx="602" cy="680" r="20" fill="#F6F2E8"/><path d="M586 684a16 16 0 0 1 32 0z" fill="#C8DBF2"/>
      <rect x="748" y="414" width="22" height="26" fill="#FAC02C"/><circle cx="759" cy="410" r="7" fill="#F6F2E8"/>
      <rect x="836" y="474" width="62" height="38" rx="10" fill="#386CB0"/>
      <path d="M852 246l58-10M880 222l4 48M862 262l-6 12" stroke-width="7"/><path d="M852 246l58-10M880 222l4 48" stroke="#F6F2E8" stroke-width="3"/>
      <path d="M296 744l8-26 8 26z" fill="#FAC02C"/>
      <circle cx="140" cy="600" r="13" fill="#BEBAAE"/><circle cx="172" cy="612" r="13" fill="#BEBAAE"/><circle cx="150" cy="634" r="13" fill="#BEBAAE"/>
    </g>`;
    // the Brine Hall: below the Drill (dashed outline = an underground place)
    s += `<circle cx="${P.brine[0]}" cy="${P.brine[1]}" r="34" fill="none" stroke="${K}" stroke-width="2" stroke-dasharray="5 5" opacity=".6"/>`;
    if (names) {
      const f = o.fs || 15;
      s += label(456, 160, 'THE SHIP', { fs: f });
      s += label(560, 296, 'THE STILTS', { fs: f });
      s += label(654, 300, 'THE DRILL', { fs: f });
      s += label(650, 204, 'SEA CAVE', { fs: f - 2, anchor: 'start' });
      s += label(692, 512, 'CAT BARN', { fs: f });
      s += label(242, 552, 'POWER PLANT', { fs: f });
      s += label(334, 640, 'MET GARDEN', { fs: f });
      s += label(156, 668, 'FUEL FARM', { fs: f - 2 });
      s += label(536, 676, 'RADAR KNOLL', { fs: f });
      s += label(110, 506, 'CREVASSE FIELD', { fs: f });
      s += label(776, 462, 'TOWER', { fs: f - 2 });
      s += label(826, 334, 'SKIWAY', { fs: f - 2 });
      s += label(882, 296, 'THE PLANE', { fs: f });
      s += label(868, 534, 'HANGAR', { fs: f });
      s += label(300, 790, 'SADDLE', { fs: f - 2 });
      s += label(940, 45, 'SEA ICE', { fs: f - 1, anchor: 'end', fill: '#F6F2E8', halo: K });
      s += label(420, 358, 'TRAVERSE ROAD', { fs: f - 3, fill: '#555A7A' });
    }
    return s;
  }

  // Extract: a green tag; ringed (crane) when a pinned contract's EXTRACT objective accepts it.
  function extract(id, ringed, sc) {
    const [x, y, t] = X[id]; sc = sc || 1;
    let s = '';
    if (ringed) s += `<circle cx="${x}" cy="${y}" r="${21 * sc}" fill="none" stroke="#FAC02C" stroke-width="${5 * sc}"/><circle cx="${x}" cy="${y}" r="${24 * sc}" fill="none" stroke="${K}" stroke-width="${2 * sc}"/>`;
    s += `<rect x="${x - 15 * sc}" y="${y - 12 * sc}" width="${30 * sc}" height="${24 * sc}" rx="${4 * sc}" fill="#3DDC97" stroke="${K}" stroke-width="${3 * sc}"/>`;
    s += `<text x="${x}" y="${y + 6 * sc}" text-anchor="middle" font-family="Barlow Condensed" font-weight="700" font-size="${17 * sc}" fill="${K}">${t}</text>`;
    return s;
  }

  // A contract diamond (exact place). state: 'live' | 'next' (dimmed, ordered) | 'done'
  function diamond(x, y, state, sc, n) {
    sc = sc || 1; const r = 12 * sc;
    const fill = state === 'done' ? '#555A7A' : state === 'next' ? '#F6F2E8' : '#FAC02C';
    let s = `<path d="M${x} ${y - r - 3}l${r + 3} ${r + 3}l${-r - 3} ${r + 3}l${-r - 3} ${-r - 3}z" fill="${K}"/>`;
    s += `<path d="M${x} ${y - r}l${r} ${r}l${-r} ${r}l${-r} ${-r}z" fill="${fill}" ${state === 'next' ? 'stroke="#FAC02C" stroke-width="2"' : ''}/>`;
    if (state === 'done') s += `<path d="M${x - 5 * sc} ${y}l${4 * sc} ${4 * sc}l${7 * sc} ${-8 * sc}" fill="none" stroke="#F6F2E8" stroke-width="${3 * sc}" stroke-linecap="round"/>`;
    else if (n) s += `<text x="${x}" y="${y + 5 * sc}" text-anchor="middle" font-family="Barlow Condensed" font-weight="700" font-size="${14 * sc}" fill="${K}">${n}</text>`;
    return s;
  }

  // A FIND area ring (never centred on the item).
  function area(cx, cy, r, done) {
    const c = done ? '#555A7A' : '#E3A512';
    return `<circle cx="${cx}" cy="${cy}" r="${r}" fill="${done ? 'rgba(85,90,122,.12)' : 'rgba(250,192,44,.22)'}" stroke="${K}" stroke-width="7"/>` +
      `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="${done ? '#76849C' : '#FAC02C'}" stroke-width="4" stroke-dasharray="14 8"/>`;
  }

  // A KILL / SURVIVE zone: the rule's edge, dashed. poly: [[x,y],...] or circle via {c:[x,y],r}
  function zone(z, done) {
    const st = done ? '#76849C' : '#FAC02C';
    if (z.r) return `<circle cx="${z.c[0]}" cy="${z.c[1]}" r="${z.r}" fill="${done ? 'rgba(85,90,122,.10)' : 'rgba(250,192,44,.10)'}" stroke="${K}" stroke-width="6"/>` +
      `<circle cx="${z.c[0]}" cy="${z.c[1]}" r="${z.r}" fill="none" stroke="${st}" stroke-width="3" stroke-dasharray="4 7" stroke-linecap="round"/>`;
    const d = 'M' + z.map(p => p.join(' ')).join('L') + 'Z';
    return `<path d="${d}" fill="${done ? 'rgba(85,90,122,.10)' : 'rgba(250,192,44,.10)'}" stroke="${K}" stroke-width="6" stroke-linejoin="round"/>` +
      `<path d="${d}" fill="none" stroke="${st}" stroke-width="3" stroke-dasharray="4 7" stroke-linecap="round" stroke-linejoin="round"/>`;
  }

  // LIKELY HERE: a hatched place.
  function likely(d) {
    return `<path d="${d}" fill="url(#hatchY)" stroke="#E3A512" stroke-width="2.5" stroke-dasharray="6 4"/>`;
  }

  // A small ink tag on the map.
  function tag(x, y, t, o) {
    o = o || {}; const fs = o.fs || 14, w = o.w || (t.length * fs * 0.56 + 16), h = fs + 10;
    const bg = o.bg || K, fg = o.fg || '#F6F2E8';
    return `<g><rect x="${x - (o.left ? 0 : w / 2)}" y="${y - h / 2}" width="${w}" height="${h}" rx="4" fill="${bg}" ${o.stroke ? `stroke="${K}" stroke-width="2"` : ''}/>` +
      `<text x="${x - (o.left ? 0 : w / 2) + w / 2}" y="${y + fs * 0.36}" text-anchor="middle" font-family="Barlow Condensed" font-weight="700" font-size="${fs}" letter-spacing="1.2" fill="${fg}">${t}</text></g>`;
  }

  // The player arrow.
  function me(x, y, rot, sc) {
    sc = sc || 1;
    return `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${sc})"><path d="M0 -13l10 24-10-6-10 6z" fill="#F6F2E8" stroke="${K}" stroke-width="2.5" stroke-linejoin="round"/></g>`;
  }

  // The contract layers used on the big map, the thumbnail and the minimap (state of the mockups' story):
  // COLD HANDS (TANG, pinned): KILL zone on the shelf 2/3; EXTRACT WITH a sensor head: every extract qualifies.
  // CORE PULL (PELL, pinned): USE the drill console DONE; SURVIVE on the drill floor (zone); EXTRACT at X3 (ringed).
  // BELOW THE LINE (HASP, shown): FIND the roster in the Stilts (area); PLACE a crew tag at the Brine Hall well (diamond).
  // SHIP'S ERRAND (PELL, shown): COLLECT 3 COPPER SPOOL: LIKELY HERE at the Power Plant, the fuel farm, the Hangar.
  const SHELF = [[300, 400], [640, 400], [664, 452], [640, 560], [330, 560], [292, 470]];
  return { P, X, base, extract, diamond, area, zone, likely, tag, label, me, SHELF };
})();
