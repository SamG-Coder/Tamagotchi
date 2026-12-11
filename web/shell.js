// Original vector housing. The live LCD and buttons are separate DOM elements.
export function mountShell(host) {
  host.innerHTML = `
  <svg viewBox="0 0 480 620" class="shell" aria-hidden="true">
    <defs>
      <path id="egg" d="M240 84C125 84 30 254 30 383C30 511 121 594 240 594S450 511 450 383C450 254 355 84 240 84Z"/>
      <clipPath id="skin"><use href="#egg"/></clipPath>
      <radialGradient id="resin" cx=".35" cy=".25" r=".8">
        <stop stop-color="#fff8ad"/><stop offset=".25" stop-color="#ffe878"/><stop offset=".57" stop-color="#ffd245"/>
        <stop offset=".76" stop-color="#ffc02b"/><stop offset=".91" stop-color="#efa018"/><stop offset="1" stop-color="#b65b11"/>
      </radialGradient>
      <radialGradient id="edge" cx=".5" cy=".47" r=".53">
        <stop offset=".75" stop-color="#ec8b00" stop-opacity="0"/>
        <stop offset=".9" stop-color="#ee8e00" stop-opacity=".25"/>
        <stop offset=".963" stop-color="#bf6007" stop-opacity=".48"/>
        <stop offset=".986" stop-color="#ffdd8f" stop-opacity=".54"/>
        <stop offset="1" stop-color="#ffa427" stop-opacity=".25"/>
      </radialGradient>
      <linearGradient id="rimLight" x2=".36" y2="1">
        <stop stop-color="#fffce1"/><stop offset=".35" stop-color="#ffea8b"/><stop offset=".72" stop-color="#dd8017"/><stop offset=".92" stop-color="#ac5012"/><stop offset="1" stop-color="#e38d32"/>
      </linearGradient>
      <linearGradient id="purple" x1=".3" x2=".62" y2="1">
        <stop stop-color="#a68bff"/><stop offset=".38" stop-color="#8560e8"/><stop offset=".8" stop-color="#7348d3"/><stop offset="1" stop-color="#6135b2"/>
      </linearGradient>
      <linearGradient id="depth" x2=".3" y2="1">
        <stop stop-color="#3c206e"/><stop offset=".55" stop-color="#5d339e"/><stop offset=".91" stop-color="#b799ff"/><stop offset="1" stop-color="#ecd8ff"/>
      </linearGradient>
      <linearGradient id="steel" x2=".15" y2="1">
        <stop stop-color="#7e7888"/><stop offset=".18" stop-color="#fff"/><stop offset=".4" stop-color="#747483"/>
        <stop offset=".65" stop-color="#35303b"/><stop offset=".86" stop-color="#b8b4b8"/><stop offset="1" stop-color="#474451"/>
      </linearGradient>
      <radialGradient id="metal" cx=".36" cy=".23" r=".78">
        <stop stop-color="white"/><stop offset=".13" stop-color="#fff"/><stop offset=".28" stop-color="#c1c3ce"/>
        <stop offset=".43" stop-color="#8d8e97"/><stop offset=".56" stop-color="#50505e"/><stop offset=".66" stop-color="#302d3d"/>
        <stop offset=".8" stop-color="#aba7b5"/><stop offset=".91" stop-color="#e7e6ed"/><stop offset="1" stop-color="#585361"/>
      </radialGradient>
      <radialGradient id="well" cx=".44" cy=".4" r=".62">
        <stop offset=".66" stop-color="#422044"/><stop offset=".81" stop-color="#ac570a"/><stop offset=".91" stop-color="#fcb023"/><stop offset="1" stop-color="#fff8a9"/>
      </radialGradient>
      <filter id="blur"><feGaussianBlur stdDeviation="5"/></filter>
      <filter id="soft" x="-50%" y="-50%" width="200%" height="220%"><feGaussianBlur stdDeviation="12"/></filter>
      <filter id="gloss"><feGaussianBlur stdDeviation="2.5"/></filter>
      <filter id="beadshadow" x="-30%" y="-40%" width="180%" height="200%"><feDropShadow dx="1" dy="3" stdDeviation="2" flood-color="#302343" flood-opacity=".36"/></filter>
      <path id="trim" d="M120 209L150 213L167 189L189 205L216 186L240 201L267 187L292 204L316 190L330 213L361 208L359 234L381 251L367 273L388 297L370 318L387 341L367 363L381 384L359 397L360 425L333 420L315 443L291 427L266 447L241 431L214 446L190 426L166 443L149 421L120 426L120 399L99 384L112 362L94 341L110 318L92 296L113 272L99 250L121 235Z"/>
      <path id="brandline" d="M111 196 Q240 105 369 196" />
      <path id="star" d="M0 -16 Q2 -2 13 0 Q2 3 0 16 Q-3 3 -13 0 Q-3 -3 0 -16"/>
      <path id="chainline" d="M231 83 C191 72 150 113 103 93 C52 70 86 16 136 20 C185 23 204 18 227 51 Q240 65 250 79"/>
    </defs>
    <ellipse cx="251" cy="589" rx="140" ry="12" fill="#4e3579" opacity=".21" filter="url(#soft)"/>
    <ellipse cx="244" cy="592" rx="91" ry="6" fill="#4c345a" opacity=".24" filter="url(#blur)"/>
    <use href="#chainline" stroke="#6a6771" stroke-width="4" fill="none"/>
    <g id="beads" filter="url(#beadshadow)"></g>
    <rect x="220" y="65" width="40" height="54" rx="18" fill="url(#resin)" stroke="#d57e14" stroke-width="2"/>
    <circle cx="240" cy="82" r="10" fill="#9c5314" stroke="#fff398" stroke-width="2"/>
    <path d="M240 82Q238 65 219 46" fill="none" stroke="url(#steel)" stroke-width="8" stroke-linecap="round"/>
    <circle cx="233" cy="63" r="8" fill="url(#metal)"/>
    <use href="#egg" fill="url(#resin)" stroke="url(#rimLight)" stroke-width="2"/>
    <g clip-path="url(#skin)">
      <use href="#egg" fill="url(#edge)"/>
      <path d="M53 278 Q94 153 184 105 Q240 76 316 113" fill="none" stroke="#fffae2" stroke-width="12" opacity=".58" filter="url(#blur)"/>
      <path d="M75 254C97 196 144 134 173 131Q113 185 75 254" fill="#fff" opacity=".7" filter="url(#gloss)"/>
      <path d="M46 337 Q14 552 223 581 Q57 543 46 337" fill="#fff1aa" opacity=".75" filter="url(#blur)"/>
      <path d="M387 193 Q451 290 445 415 Q435 531 305 576 Q488 480 387 193" fill="#fff3da" opacity=".75" filter="url(#blur)"/>
      <path d="M73 492Q221 676 403 498Q260 690 73 492" fill="#ad5307" opacity=".26" filter="url(#blur)"/>
      <ellipse cx="162" cy="133" rx="44" ry="8" transform="rotate(-34 162 133)" fill="white" opacity=".44" filter="url(#blur)"/>
      <g fill="#fffbee" opacity=".93">
        <use href="#star" transform="translate(126 185) rotate(10) scale(1.05)"/>
        <use href="#star" transform="translate(352 184) rotate(-12) scale(.78)"/>
        <use href="#star" transform="translate(75 327) rotate(6) scale(1.2)"/>
        <use href="#star" transform="translate(405 300) rotate(-13) scale(.92)"/>
        <use href="#star" transform="translate(379 448) rotate(9) scale(.9)"/>
        <use href="#star" transform="translate(99 455) rotate(-6) scale(.72)"/>
        <use href="#star" transform="translate(296 542) rotate(12) scale(.62)"/>
        <circle cx="109" cy="209" r="3.8"/><circle cx="387" cy="222" r="4.5"/>
        <circle cx="61" cy="354" r="3.5"/><circle cx="406" cy="393" r="4"/><circle cx="187" cy="536" r="4"/>
      </g>
      <g fill="#9574e9">
        <use href="#star" transform="translate(77 408) scale(.72)"/>
        <use href="#star" transform="translate(414 360) rotate(7) scale(.87)"/>
        <use href="#star" transform="translate(338 170) scale(.5)"/>
        <circle cx="88" cy="273" r="4"/><circle cx="396" cy="421" r="3"/><circle cx="179" cy="179" r="3"/>
      </g>
      <g font-family="Round,sans-serif" font-weight="700" font-size="35" text-anchor="middle" stroke-linejoin="round">
        <text fill="#643aca" stroke="#fffbea" stroke-width="5" paint-order="stroke"><textPath href="#brandline" startOffset="50%">Tamagotchi</textPath></text>
      </g>
      <g stroke-linejoin="round">
        <use href="#trim" transform="translate(0 5)" fill="#8a3907" stroke="#ab5b06" stroke-width="8" filter="url(#gloss)" opacity=".6"/>
        <use href="#trim" transform="translate(0 3)" fill="#462080" stroke="#51278e" stroke-width="7"/>
        <use href="#trim" fill="url(#purple)" stroke="#bda6ff" stroke-width="5"/>
        <use href="#trim" fill="url(#purple)" stroke="url(#purple)" stroke-width="3"/>
      </g>
      <rect x="129" y="212" width="222" height="209" rx="17" fill="url(#depth)"/>
      <rect x="134" y="217" width="212" height="199" rx="13" fill="#35244e"/>
      <g fill="url(#well)">
        <circle cx="150" cy="481" r="32"/><circle cx="240" cy="506" r="32"/><circle cx="330" cy="481" r="32"/>
      </g>
      <g text-anchor="middle" fill="#9e560d" opacity=".85" font-size="16" font-family="Sans, sans-serif" font-weight="800">
        <text x="150" y="534">A</text><text x="240" y="558">B</text><text x="330" y="534">C</text>
      </g>
    </g>
  </svg>
  <div id="glass"><canvas width="640" height="600" id="lcd" role="img" aria-label="P1 LCD, 32 by 16 pixels and eight status icons"></canvas></div>
  <button class="key" id="keyA" data-pin="4" aria-label="A"></button>
  <button class="key" id="keyB" data-pin="2" aria-label="B"></button>
  <button class="key" id="keyC" data-pin="1" aria-label="C"></button>`;
  const path = host.querySelector('#chainline');
  const beads = host.querySelector('#beads');
  const len = path.getTotalLength();
  for(let i=0;i<=23;i++) {
    const {x,y} = path.getPointAtLength(len * i / 23);
    const bead = document.createElementNS('http://www.w3.org/2000/svg','circle');
    bead.setAttribute('cx',x);
    bead.setAttribute('cy',y);
    bead.setAttribute('r','7.6');
    bead.setAttribute('fill','url(#metal)');
    beads.append(bead);
  }
}
